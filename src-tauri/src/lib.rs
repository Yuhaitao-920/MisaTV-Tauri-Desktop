mod commands;
mod models;
mod services;
mod state;

use std::fs;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_mpv::init())
        .plugin(tauri_plugin_spider::init())
        .plugin(tauri_plugin_sniff::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    services::boss_key::on_hotkey(app, event.state);
                })
                .build(),
        )
        .setup(|app| {
            let dir = app.path().app_data_dir().expect("app data dir unavailable");
            services::app_log::init(&dir.join("logs"));
            log::info!("MisaTV-Rust 启动, 数据目录: {}", dir.display());

            // 版本升级后清除 WebView2 缓存：覆盖安装时 WebView2 会复用旧的资源缓存，
            // 导致前端 JS/CSS 仍是上一版（表现为"关于页显示新版本号、界面却是旧布局"）。
            // 关键：clear_all_browsing_data 对 tauri://localhost 的 index.html 缓存并不可靠，
            // 必须同时把主窗口导航到带版本号 query 的入口 URL，强制重新拉取 index.html
            // 与它引用的新版 hash JS/CSS。标记文件记录上次启动的版本，仅版本变化执行一次。
            let ver = env!("CARGO_PKG_VERSION");
            let ver_marker = dir.join("webview-cache-version");
            let prev_ver = fs::read_to_string(&ver_marker).ok().unwrap_or_default();
            if prev_ver.trim() != ver {
                log::info!(
                    "检测到版本变化 {} -> {}，清除 WebView 缓存并强制刷新入口",
                    prev_ver.trim(),
                    ver
                );
                for (_label, window) in app.webview_windows() {
                    match window.clear_all_browsing_data() {
                        Ok(_) => log::info!("WebView 缓存已清除: {}", window.label()),
                        Err(e) => log::warn!("WebView 缓存清除失败 {}: {}", window.label(), e),
                    }
                }
                let _ = fs::write(&ver_marker, ver);
            }
            // 每次启动都确保主窗口入口带当前版本 query，彻底杜绝旧 index.html 缓存。
            if let Some(main) = app.get_webview_window("main") {
                if let Ok(mut url) = main.url() {
                    let want = format!("v={ver}");
                    if url.query() != Some(want.as_str()) {
                        url.set_query(Some(&want));
                        if let Err(e) = main.navigate(url.clone()) {
                            log::warn!("入口强制刷新失败: {e}");
                        } else {
                            log::info!("入口已按版本刷新: {}", url.as_str());
                        }
                    }
                }
            }
            // 恢复上次记住的窗口尺寸（设置页「记住当前窗口尺寸」写入 state.window_size）。
            // 只恢复尺寸、不恢复位置，避免多显示器环境把窗口放到已断开的屏幕上。
            let saved_state = state::StateStore::load(dir.join("state.json"));
            if let Some(ws) = saved_state.snapshot().window_size {
                if ws.width > 0 && ws.height > 0 {
                    if let Some(window) = app.get_webview_window("main") {
                        // 存的是逻辑尺寸，恢复时按当前显示器缩放换算回物理像素。
                        let scale = window.scale_factor().unwrap_or(1.0);
                        let _ = window.set_size(tauri::PhysicalSize::new(
                            (ws.width as f64 * scale).round() as u32,
                            (ws.height as f64 * scale).round() as u32,
                        ));
                        log::info!("恢复已记住的窗口尺寸 {}x{} (logical)", ws.width, ws.height);
                    }
                }
            }
            app.manage(saved_state);
            app.manage(services::boss_key::BossKeyState::default());
            app.manage(services::sync::SyncState::default());
            app.manage(services::lan_sync::LanState::default());
            // 源阶梯熔断状态：跨启动保留冷却记录（对齐上游 SourceCircuitBreaker 单独偏好）。
            app.manage(services::source_circuit::CircuitState::load(
                dir.join("circuit_breaker.json"),
            ));
            // 老板键需要在窗口与消息循环就绪后初始化；失败只记日志，不影响启动。
            let boss_key = app
                .state::<state::StateStore>()
                .snapshot()
                .settings
                .boss_key
                .clone();
            services::boss_key::init(&app.handle(), &boss_key);
            let shutdown_handle = app.handle().clone();
            if let Some(window) = app.get_webview_window("main") {
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::Destroyed = event {
                        services::boss_key::shutdown(&shutdown_handle);
                    }
                });
            }
            services::relay::start();
            // 封面图床普遍校验 Referer/UA，WebView 直接 <img src> 全是破图；
            // 本机代理（与 /chunk 共用端口）带桌面 UA 抓图并落盘缓存（对齐上游 LocalRelay /img）。
            services::chunk_proxy::set_img_cache_dir(dir.join("img-cache"));
            // 壳的 /chunk 响应带重复 Content-Length，mpv demuxer 会判 ErrorUnknownFormat；
            // 本机流式代理规范化响应头后交给 mpv（对齐上游 LocalRelay）。
            services::chunk_proxy::start();
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::set_state,
            commands::set_boss_key,
            commands::open_external,
            commands::launch_external_player,
            commands::import_subscription,
            commands::list_sites,
            commands::fetch_home,
            commands::probe_sites,
            commands::fetch_home_cached,
            commands::home_cache_age,
            commands::fetch_detail,
            commands::resolve_play,
            commands::resolve_parse,
            commands::search_vods,
            commands::circuit_snapshot,
            commands::circuit_reset,
            commands::toggle_favorite,
            commands::update_favorite,
            commands::mark_favorite_seen,
            commands::check_favorite_updates,
            commands::toggle_live_favorite,
            commands::record_history,
            commands::clear_history,
            commands::remove_history,
            commands::update_history_progress,
            commands::record_search,
            commands::clear_search_history,
            commands::export_backup,
            commands::validate_backup,
            commands::import_backup,
            commands::save_skip_segment,
            commands::export_skip_segments,
            commands::import_skip_segments,
            commands::clear_skip_segments,
            commands::import_live,
            commands::fetch_live_subscription,
            commands::resolve_live_url,
            commands::netdisk_qr,
            commands::netdisk_web_login_config,
            commands::netdisk_web_login_open,
            commands::netdisk_web_login_bounds,
            commands::netdisk_web_login_reload,
            commands::netdisk_web_login_cookies,
            commands::netdisk_web_login_close,
            commands::netdisk_poll,
            commands::netdisk_providers,
            commands::netdisk_resolve,
            commands::save_netdisk,
            commands::delete_netdisk,
            commands::uc_tv_create,
            commands::uc_tv_poll,
            commands::uc_tv_exchange,
            commands::webdav_list,
            commands::save_webdav,
            commands::webdav_sync,
            commands::webdav_upload_subscriptions,
            commands::webdav_read_subscriptions,
            commands::parse_magnet,
            commands::probe_range,
            commands::spider_runtimes,
            commands::spider_execute,
            commands::spider_shell_info,
            commands::epg_fetch,
            commands::epg_parse,
            commands::sync_create,
            commands::sync_join,
            commands::sync_command,
            commands::sync_list,
            commands::sync_position,
            commands::media_server_test,
            commands::media_server_libraries,
            commands::media_server_items,
            commands::media_server_episodes,
            commands::media_server_image_url,
            commands::media_server_stream_url,
            commands::media_server_sign_in,
            commands::media_server_resolve_episode,
            commands::export_logs,
            commands::export_report,
            commands::fetch_text,
            commands::read_logs,
            commands::window_minimize,
            commands::window_toggle_maximize,
            commands::window_toggle_fullscreen,
            commands::window_close,
            commands::window_set_always_on_top,
            commands::window_toggle_pip,
            commands::window_start_drag,
            commands::log_frontend,
            commands::clear_play_cache,
            commands::window_save_size,
            commands::window_get_size,
            commands::download_start,
            commands::download_pause,
            commands::download_resume,
            commands::download_cancel,
            commands::download_remove,
            commands::download_local_ip,
            commands::download_open_dir,
            commands::prefetch_url,
            commands::tv_assist_start,
            commands::tv_assist_stop,
            commands::tv_assist_refresh,
            commands::tv_assist_state,
            commands::tv_assist_pending,
            commands::tv_assist_approve,
            commands::tv_assist_reject,
            commands::tv_assist_action_result,
            commands::syncplay_connect,
            commands::syncplay_disconnect,
            commands::syncplay_status,
            commands::syncplay_set_file,
            commands::syncplay_publish,
            commands::syncplay_chat,
            commands::syncplay_request_list,
            commands::local_media_scan,
            commands::lan_start_server,
            commands::lan_stop_server,
            commands::lan_status,
            commands::lan_addresses,
            commands::lan_ping,
            commands::lan_sync,
            commands::lan_set_receive_enabled,
            commands::lan_flow_start,
            commands::lan_flow_stop,
            commands::lan_flow_devices,
            commands::lan_flow_push,
            commands::lan_flow_progress,
            commands::lan_flow_decision,
            commands::xunlei_login,
            commands::xunlei_send_sms,
            commands::xunlei_login_sms,
            commands::xunlei_login_refresh,
            commands::xunlei_logout,
            commands::xunlei_set_enabled,
        ])
        .run(tauri::generate_context!())
        .expect("error while running MisaTV-Rust");
}
