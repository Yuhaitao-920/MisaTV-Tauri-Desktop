mod commands;
mod models;
mod services;
mod state;

use std::fs;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        // 海绵源滑块验证页的 HTTPS 本地桥（https://hyms.localhost/{session,verify}），
        // 详见 services/hyms_captcha.rs；仅由验证子 WebView 使用。
        .register_uri_scheme_protocol("hyms", services::hyms_captcha::protocol_handler)
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_mpv::init())
        .plugin(tauri_plugin_spider::init())
        .plugin(tauri_plugin_sniff::init());
    // 全局快捷键（老板键）是桌面专属插件：Android 上该 crate 不导出 Builder，
    // 注册点连同 on_hotkey 回调一起 cfg 掉。
    #[cfg(desktop)]
    let builder = builder.plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(|app, _shortcut, event| {
                services::boss_key::on_hotkey(app, event.state);
            })
            .build(),
    );
    builder
        .setup(|app| {
            let dir = app.path().app_data_dir().expect("app data dir unavailable");
            // 旧版（Kniephos）数据目录迁移：必须在读取 state.json 之前完成，
            // 否则订阅/网盘登录态会"凭空消失"（对齐 support_dir_migration_io.dart）。
            let migration = services::support_dir_migration::migrate_on_startup(&dir);
            if migration.migrated || migration.webview_migrated {
                log::info!("旧目录迁移完成: {:?}", migration);
            }
            services::download::configure_data_dir(&dir);
            services::playback_in_use::configure(&dir.join("playback_in_use.json"));
            services::system_notification::install(app.handle());
            services::app_log::init(&dir.join("logs"));
            log::info!("MisaTV-Rust 启动, 数据目录: {}", dir.display());

            // 版本升级后清除 WebView2 缓存：覆盖安装时 WebView2 会复用旧的资源缓存，
            // 导致前端 JS/CSS 仍是上一版（表现为"关于页显示新版本号、界面却是旧布局"）。
            // 入口 URL 的 ?v=<version> 由 tauri.conf.json 的 windows[0].url 直接携带，
            // 绝不在 setup 阶段对主窗口再调用 navigate：此时 WebView 尚处于 about:blank，
            // 二次导航会打断 Tauri 的初始加载，导致启动白屏/卡死（v2.81 真机事故）。
            // 标记文件记录上次启动的版本，仅版本变化执行一次清缓存。
            let ver = env!("CARGO_PKG_VERSION");
            let ver_marker = dir.join("webview-cache-version");
            let prev_ver = fs::read_to_string(&ver_marker).ok().unwrap_or_default();
            if prev_ver.trim() != ver {
                log::info!(
                    "检测到版本变化 {} -> {}，清除 WebView 缓存",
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
            // 恢复上次记住的窗口尺寸（设置页「记住当前窗口尺寸」写入 state.window_size）。
            // 只恢复尺寸、不恢复位置，避免多显示器环境把窗口放到已断开的屏幕上。
            let saved_state = state::StateStore::load(dir.join("state.json"));
            if let Some(ws) = saved_state.snapshot().window_size {
                if ws.width > 0 && ws.height > 0 {
                    if let Some(window) = app.get_webview_window("main") {
                        // 存的是逻辑尺寸，恢复时按当前显示器缩放换算回物理像素；
                        // 并按当前显示器工作区收一收，避免换到小屏后窗口比屏幕还大
                        // （对齐上游 `_startupWindowSize`）。
                        let scale = window.scale_factor().unwrap_or(1.0);
                        let work = window
                            .current_monitor()
                            .ok()
                            .flatten()
                            .map(|m| {
                                let area = m.work_area();
                                (area.size.width, area.size.height)
                            })
                            .unwrap_or((u32::MAX, u32::MAX));
                        let (w, h) = services::window_layout::clamp_to_work_area(
                            (ws.width as f64 * scale).round() as u32,
                            (ws.height as f64 * scale).round() as u32,
                            work.0,
                            work.1,
                        );
                        let _ = window.set_size(tauri::PhysicalSize::new(w, h));
                        log::info!("恢复已记住的窗口尺寸 {}x{} (logical, clamped)", ws.width, ws.height);
                    }
                }
            }
            // 网络代理：启动时把持久化的 ProxyConfig 应用到全部出站 HTTP 客户端与蜘蛛子进程。
            services::proxy::apply_from_settings(&saved_state.snapshot().settings);
            services::doh::apply_from_settings(&saved_state.snapshot().settings);
            app.manage(saved_state);
            app.manage(services::boss_key::BossKeyState::default());
            app.manage(services::sync::SyncState::default());
            app.manage(services::lan_sync::LanState::default());
            app.manage(services::spider_debug::SpiderDebugState::default());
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
                        services::sleep_inhibitor::release_all();
                        services::boss_key::shutdown(&shutdown_handle);
                    }
                });
            }
            let initial_snapshot = app.state::<state::StateStore>().snapshot();
            let _ = services::proxy_rules::configure_from_state(&initial_snapshot);
            let initial_settings = initial_snapshot.settings;
            // 边播边缓存：启动时读回上次开关与配额，预热受控缓存目录索引（对齐 stream_cache_io.dart）。
            services::stream_cache::init(
                dir.clone(),
                initial_settings.edge_cache,
                initial_settings.cache_limit_mb.max(1) as u64,
            );
            services::relay::start(dir.clone());
            // 封面图床普遍校验 Referer/UA，WebView 直接 <img src> 全是破图；
            // 本机代理（与 /chunk 共用端口）带桌面 UA 抓图并落盘缓存（对齐上游 LocalRelay /img）。
            services::chunk_proxy::set_img_cache_dir(dir.join("img-cache"));
            // 壳的 /chunk 响应带重复 Content-Length，mpv demuxer 会判 ErrorUnknownFormat；
            // 本机流式代理规范化响应头后交给 mpv（对齐上游 LocalRelay）。
            services::chunk_proxy::start();
            // JAR 源启动预热（对齐上游 warmup_plan.dart）：后台异步、最多 3 个、
            // 未装 JRE 时自动跳过，绝不阻塞窗口就绪。
            {
                let handle = app.handle().clone();
                let snap = app.state::<state::StateStore>().snapshot();
                tauri::async_runtime::spawn(async move {
                    let n = services::spider_runtime::warmup(
                        &handle,
                        &snap.site_configs,
                        &snap.spider_url,
                    )
                    .await;
                    if n > 0 {
                        log::info!("启动预热完成: {} 个 JAR 源", n);
                    }
                    // 全量后台预热：首页磁盘缓存让蜘蛛实例全部冷启动，第一次
                    // 聚合搜索会被几十个站点的逐个 init 拖到 1–3 分钟。
                    // 这里把所有可搜索蜘蛛站点的实例在启动后建好，此后搜索零初始化。
                    let n2 = services::spider_runtime::warmup_all(
                        &handle,
                        &snap.site_configs,
                        &snap.spider_url,
                    )
                    .await;
                    if n2 > 0 {
                        log::info!("启动全量预热完成: {} 个蜘蛛实例", n2);
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::set_state,
            commands::proxy_status,
            commands::doh_status,
            commands::doh_diagnose,
            commands::tmdb_backdrop,
            commands::tmdb_credential_label,
            commands::window_reset_size,
            commands::mpv_extension_status,
            commands::mpv_extension_install,
            commands::epg_status,
            commands::seek_probe_status,
            commands::seek_probe_reset,
            commands::relay_access_token,
            commands::relay_speed_status,
            commands::relay_speed_reset,
            commands::chunk_proxy_url,
            commands::sleep_inhibitor_acquire,
            commands::sleep_inhibitor_release,
            commands::sleep_inhibitor_release_all,
            commands::sleep_inhibitor_status,
            commands::credential_vault_status,
            commands::set_boss_key,
            commands::open_external,
            commands::launch_external_player,
            commands::local_import_rewrite,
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
            commands::live_export,
            commands::resolve_live_url,
            commands::probe_live_stream,
            commands::live_prepare_url,
            commands::netdisk_qr,
            commands::netdisk_web_login_config,
            commands::netdisk_web_login_open,
            commands::netdisk_web_login_bounds,
            commands::netdisk_web_login_reload,
            commands::netdisk_web_login_cookies,
            commands::netdisk_refresh_session,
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
            commands::subtitle_search,
            commands::subtitle_download,
            commands::subtitle_select_cached,
            commands::subtitle_sidecar_load,
            commands::subtitle_sidecars_for_local,
            commands::subtitle_sidecars_for_alist,
            commands::subtitle_sidecars_for_webdav,
            commands::live_catchup_url,
            commands::sync_create,
            commands::sync_join,
            commands::sync_command,
            commands::sync_list,
            commands::sync_position,
            commands::media_server_test,
            commands::media_server_libraries,
            commands::media_server_open_libraries,
            commands::media_server_items,
            commands::media_server_episodes,
            commands::media_server_image_url,
            commands::media_server_stream_url,
            commands::media_server_sign_in,
            commands::media_server_resolve_episode,
            commands::media_server_timeline_fetch,
            commands::export_logs,
            commands::open_log_dir,
            commands::open_download_folder,
            commands::backup_import_preview,
            commands::play_response_watch_start,
            commands::play_response_watch_status,
            commands::play_response_watch_close,
            commands::playback_warm_start,
            commands::playback_warm_detach,
            commands::export_report,
            commands::fetch_text,
            commands::read_logs,
            commands::window_minimize,
            commands::window_toggle_maximize,
            commands::window_toggle_fullscreen,
            commands::window_close,
            commands::window_set_always_on_top,
            commands::window_toggle_pip,
            commands::window_fit_video,
            commands::window_start_drag,
            commands::log_frontend,
            commands::clear_play_cache,
            commands::stream_cache_info,
            commands::stream_cache_compress,
            commands::stream_cache_pin,
            commands::proxy_rules_match,
            commands::proxy_rules_rewrite,
            commands::window_save_size,
            commands::window_get_size,
            commands::download_start,
            commands::download_pause,
            commands::download_resume,
            commands::download_cancel,
            commands::download_remove,
            commands::download_local_ip,
            commands::download_open_dir,
            commands::network_kind,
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
            commands::local_media_scan_report,
            commands::local_media_toggle_playlist,
            commands::local_media_reset_index,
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
            commands::xunlei_open_magnet,
            commands::create_party_invite,
            commands::parse_party_invite,
            commands::playback_in_use_add,
            commands::playback_in_use_remove,
            commands::playback_in_use_paths,
            commands::playback_in_use_is_locked,
            commands::migrate_legacy_support_dir,
            commands::spider_debug_start,
            commands::spider_debug_cancel,
            commands::spider_debug_snapshot,
            commands::timeline_preview_data,
            commands::assistant_episode_state_key,
            commands::assistant_watch_apply,
            commands::assistant_watch_mark,
            commands::assistant_watch_status,
            commands::assistant_bookmarks_dedupe,
            commands::assistant_series_speed,
            commands::preload_next_episode,
            commands::offline_playback_check,
            commands::offline_source_refresh,
            commands::cache_download_identity,
            commands::progress_merge_authorize,
            commands::progress_merge_revoke,
            commands::progress_merge_open_session,
            commands::progress_merge_apply,
            commands::progress_merge_maintenance,
            commands::persistent_playback_check,
            commands::viewing_events_append,
            commands::association_decide,
            commands::association_suggest,
            commands::association_undo,
            commands::association_list,
            commands::drive_guest_plan,
            commands::external_playlist_create,
            commands::tv_assist_guard_set,
            commands::tv_assist_intent_dispatch,
            commands::import_live_text,
            commands::download_update,
            commands::install_update,
            commands::subtitle_export_shifted,
            commands::episode_match_evaluate,
            commands::history_progress_apply,
            commands::history_progress_update_in_store,
            commands::history_snapshot_merge,
            commands::history_personal_snapshot_merge,
            commands::follow_catalog_parse_token,
            commands::follow_catalog_build,
            commands::follow_catalog_plan_launch,
            commands::follow_catalog_auto_mark,
            commands::jar_payload_select,
            commands::jar_payload_first_category,
            commands::jar_payload_class_count,
            commands::source_adapter_resolve,
            commands::source_adapter_matrix,
            commands::source_adapter_supports_method,
            commands::web_sniffer_scripts,
            commands::web_sniffer_parse_result,
            commands::spider_action_invoke,
            commands::vod_playable_check,
            commands::vod_contract_aggregate,
            commands::kazumi_fetch_index,
            commands::kazumi_fetch_rule,
            commands::kazumi_merge_rules,
            commands::config_profiles_list,
            commands::config_profile_delete,
            commands::config_profile_merge_export,
            commands::config_profile_export_to_file,
            commands::hyms_resolve,
            commands::hyms_captcha_open,
            commands::hyms_captcha_bounds,
            commands::hyms_captcha_status,
            commands::hyms_captcha_close,
            commands::hyms_verify,
            commands::bili_dash_resolve,
            commands::source_ranking_flags,
            commands::source_auto_switch_verdict,
            commands::source_clarity_resolution_filter,
            commands::media_server_timeline_parse,
            commands::episode_continuation_resolve,
            commands::episode_continuation_locate,
            commands::episode_continuation_pair_key,
            commands::media_server_resume_plan,
            commands::media_server_playback_outcome,
            commands::mirror_rank,
            commands::spider_failure_classify,
            commands::subtitle_pick_entries,
            commands::download_delete_decision,
            commands::download_scope_preview,
            commands::media_server_sync_plan,
            commands::media_server_sync_enqueue,
            commands::media_server_sync_status,
            commands::media_server_sync_flush,
            commands::process_job_adopt,
            commands::parse_json_lenient,
            commands::system_notification_supported,
            commands::system_notification_permission,
            commands::system_notification_show,
            commands::system_notification_cancel,
            commands::system_notification_cancel_all,
            commands::follow_notification_click_handle,
            commands::follow_work_ended_from_remarks,
            commands::home_cache_store_prune,
            commands::home_cache_store_status,
            commands::drive_guest_resolve,
            commands::drive_ext_inspect,
            commands::drive_ext_enrich,
            commands::serve_pool_key,
            commands::history_playlist_locate,
            commands::file_url_convert,
            commands::bt_stream_decide,
            commands::cat_config_read_cookies,
            commands::cat_config_import_cookies,
            commands::assrt_search_parse,
            commands::assrt_detail_parse,
            commands::subtitle_archive_detect,
            commands::subtitle_query_normalize,
            commands::subtitle_offset_ephemeral,
            commands::windows_render_decide,
            commands::offline_source_refresh_plan,
            commands::player_fit_decide,
            commands::magnet_rules_handle,
            commands::baidu_share_rules_handle,
            commands::proxy_host_policy_decide,
            commands::js_asset_key_resolve,
            commands::syncplay_endpoint_parse,
            commands::node_cat_vod_rules_handle,
            commands::artwork_metadata_handle,
            commands::player_defaults_handle,
            commands::follow_group_rules_handle,
            commands::media_library_member_decide,
            commands::cat_vod_script_validate,
            commands::live_key_map_decide,
            commands::push_headers_parse,
            commands::drive_share_push_parse,
            commands::manifest_child_guard_decide,
            commands::search_query_syntax_parse,
            commands::download_path_guard_decide,
            commands::tv_assist_push_decide,
            commands::aria2_args_decide,
            commands::search_health_decide,
            commands::config_parser_rules_decide,
            commands::discover_vocab_decide,
            commands::js_curl_http_handle,
            commands::download_identity_handle,
            commands::follow_host_store_handle,
            commands::frame_capture_handle,
            commands::audio_loudness_capability_handle,
            commands::backup_restore_flow_handle,
            commands::default_external_player_handle,
            commands::archive_extract_handle,
            commands::immersive_metrics_handle,
            commands::follow_format_handle,
            commands::media_info_compat_handle,
            commands::app_theme_handle,
            commands::app_http_rules_handle,
            commands::artwork_probe_rules_handle,
            commands::baidu_native_handle,
            commands::cache_scope_handle,
            commands::config_parser_rules_ex_handle,
            commands::discover_service_handle,
            commands::download_batch_rules_handle,
            commands::follow_book_handle,
            commands::follow_reminder_models_handle,
            commands::migration_drill_handle,
            commands::media_library_index_handle,
            commands::member_runtime_handle,
            commands::player_assistant_prefs_handle,
            commands::portable_app_data_handle,
            commands::viewer_identity_handle,
            commands::family_allowed_works_handle,
            commands::family_backup_handle,
            commands::follow_panels_handle,
            commands::follow_reminder_panel_handle,
            commands::folder_browse_handle,
            commands::live_catchup_sheet_handle,
            commands::live_ua_policy_handle,
            commands::offline_record_tile_handle,
            commands::prefetch_controls_handle,
            commands::repo_picker_handle,
            commands::site_favorites_handle,
            commands::sleep_timer_sheet_handle,
            commands::text_utils_handle,
            commands::content_filter_rules_handle,
            commands::download_task_model_handle,
            commands::family_backup_picker_rules_handle,
            commands::immersive_group_rules_handle,
            commands::name_input_rules_handle,
            commands::play_diagnosis_rules_handle,
            commands::player_window_rules_handle,
            commands::poster_image_rules_handle,
            commands::spider_dialog_rules_handle,
            commands::torrent_play_rules_handle,
            commands::update_dialog_rules_handle,
            commands::video_download_io_rules_handle,
            commands::watch_party_rules_handle,
            commands::window_service_rules_handle,
            commands::xunlei_verify_rules_handle,
            commands::auto_line_switch_handle,
            commands::chapter_timeline_handle,
            commands::danmaku_settings_rules_handle,
            commands::danmaku_xml_handle,
            commands::episode_target_handle,
            commands::follow_calendar_rules_handle,
            commands::follow_reminder_scheduler_handle,
            commands::log_redact_handle,
            commands::network_speed_smoother_handle,
            commands::payload_selection_handle,
            commands::play_page_unwrap_handle,
            commands::play_performance_handle,
            commands::playback_progress_handle,
            commands::player_window_session_handle,
            commands::share_listing_handle,
            commands::skip_segments_handle,
            commands::track_language_handle,
            commands::tv_assist_types_handle,
            commands::cache_quota_sync_handle,
            commands::danmaku_search_handle,
            commands::danmaku_service_rules_handle,
            commands::danmaku_selection_handle,
            commands::detail_opener_rules_handle,
            commands::history_episode_index_handle,
            commands::media_library_platform_rules_handle,
            commands::media_server_history_handle,
            commands::next_episode_preload_rules_handle,
            commands::player_chrome_prefs_handle,
            commands::player_sheet_rules_handle,
            commands::source_web_fallback_handle,
            commands::subtitle_package_cache_handle,
            commands::tv_assist_danmaku_handle,
            commands::tv_file_store_handle,
            commands::timeline_preview_painter_handle,
            commands::custom_subtitle_provider_handle,
            commands::dav_rules_handle,
            commands::drive_cookie_input_handle,
            commands::drive_cookie_merge_handle,
            commands::esm_transform_handle,
            commands::external_players_handle,
            commands::flow_payload_handle,
            commands::hls_playlist_handle,
            commands::json_repair_handle,
            commands::kazumi_rule_handle,
            commands::local_vtt_index_handle,
            commands::movie_parser_handle,
            commands::party_media_handle,
            commands::play_result_parser_handle,
            commands::subtitle_archive_kind_handle,
            commands::subtitle_offset_files_handle,
            commands::subtitle_package_store_handle,
            commands::tv_assist_push_wait_handle,
            commands::uc_tv_token_handle,
            commands::url_utils_handle,
            commands::follow_calendar_format_handle,
            commands::follow_models_rules_handle,
            commands::hero_fonts_rules_handle,
            commands::jar_spider_rules_handle,
            commands::live_rules_handle,
            commands::progress_service_rules_handle,
            commands::runtime_extension_handle,
            commands::sleep_timer_handle,
            commands::subtitle_shift_handle,
            commands::subtitle_text_handle,
            commands::update_asset_rules_handle,
            commands::viewing_stats_handle,
            commands::follow_catalog_state_key_token,
            commands::follow_catalog_auto_mark_finished,
            commands::baidu_native_resolve_handle,
            commands::aria2_sidecar_handle,
            commands::download_manager_handle,
            commands::kazumi_source_handle,
            commands::stream_cache_scope_handle,
            commands::download_storage_guard_handle,
            commands::update_reveal_handle,
            commands::play_diagnosis_recent_handle,
            commands::next_episode_preload_state_handle,
            commands::migration_drill_io_handle,
            commands::tv_assist_operation_handle,
            commands::media_server_sync_queue_handle,
            commands::player_assistant_state_handle,
            commands::follow_book_state_handle,
            commands::viewer_progress_service_handle,
            commands::local_relay_io_ext_handle,
            commands::local_import_io_handle,
            commands::discover_state_handle,
            commands::tv_assist_session_host_handle,
            commands::tv_assist_action_router_handle,
            commands::xunlei_cloud_auth_handle,
            commands::file_dialog_io_handle,
            commands::watch_party_state_handle,
            commands::runtime_install_state_handle,
            commands::viewer_progress_merge_state_handle,
            commands::hero_fonts_state_handle,
            commands::lan_discovery_state_handle,
            commands::portable_app_data_state_handle,
            commands::boss_key_state_handle,
            commands::content_filter_state_handle,
            commands::js_spider_state_handle,
            commands::media_library_service_state_handle,
            commands::jar_spider_host_handle,
            commands::play_diagnosis_recorder_handle,
            commands::proxy_bridge_reader_handle,
            commands::jar_serve_host_runtime_handle,
            commands::tv_assist_contract_v2_handle,
            commands::local_store_catalog_handle,
            commands::app_state_profile_ops_handle,
            commands::app_state_viewer_ops_handle,
            commands::app_state_runtime_ops_handle,
            commands::player_session_lifecycle_handle,
            commands::player_controller_ops_handle,
            commands::video_download_manager_ops_handle,
            commands::hls_fixture_ops_handle,
            commands::tv_assist_candidate_parsers_handle,
            commands::detail_page_ops_handle,
            commands::upstream_core_platform_ops_handle,
            commands::upstream_model_helpers_handle,
            commands::upstream_source_runtime_ops_handle,
            commands::upstream_discover_download_ops_handle,
            commands::upstream_follow_reminder_ops_handle,
            commands::upstream_spider_runtime_ops_handle,
            commands::upstream_media_library_ops_handle,
            commands::upstream_player_prefetch_ops_handle,
            commands::upstream_relay_cache_ops_handle,
            commands::upstream_subtitle_sync_ops_handle,
            commands::upstream_tv_assist_viewer_ops_handle,
            commands::upstream_immersive_ui_ops_handle,
            commands::video_download_lifecycle_handle,
            commands::member_runtime_host_handle,
            commands::local_store_scope_handle,
            commands::app_state_aggregation_handle,
            commands::v331_window_shell_ops_handle,
            commands::v331_standalone_player_ops_handle,
            commands::v331_play_routing_ops_handle,
            commands::v331_playback_decision_ops_handle,
            commands::v331_subtitle_service_ops_handle,
            commands::v331_net_transport_ops_handle,
            commands::v331_spider_bridge_ops_handle,
            commands::v332_viewer_progress_ops_handle,
            commands::v332_media_library_ops_handle,
            commands::v332_drive_share_ops_handle,
            commands::v332_spider_host_ops_handle,
            commands::v332_xunlei_cloud_ops_handle,
            commands::v332_download_rules_ops_handle,
            commands::v332_subtitle_discover_ops_handle,
            commands::v332_follow_ops_handle,
            commands::v332_playback_ops_handle,
            commands::v335_ui_parity_ops_handle,
            commands::v336_upstream_parity_ops_handle,
            commands::v337_panel_action_ops_handle,
            commands::v338_upstream_copy_ops_handle,
            commands::v339_upstream_ui_ops_handle,
            commands::v340_upstream_contract_ops_handle,
            commands::v341_upstream_runtime_contract_ops_handle,
            commands::v342_upstream_full_contract_ops_handle,
            commands::v343_upstream_atom_contract_ops_handle,
            commands::v344_upstream_structure_contract_ops_handle,
            commands::v345_upstream_call_contract_ops_handle,
            commands::v346_settings_error_parity_ops_handle,
            commands::v347_page_interaction_ops_handle,
            commands::v348_immersive_interaction_ops_handle,
            commands::v349_upstream_model_contract_ops_handle,
            commands::v350_upstream_model_fields_ops_handle,
            commands::v351_upstream_json_parity_ops_handle,
            commands::v352_upstream_algorithm_ops_handle,
            commands::v353_upstream_sync_ops_handle,
            commands::v354_upstream_final_ops_handle,
            commands::v355_platform_parity_ops_handle,
            commands::v356_build_supply_chain_ops_handle,
            commands::v357_upstream_test_expectations_ops_handle,
            commands::v358_assets_tests_parity_ops_handle,
            commands::v360_upstream_executable_assertions_ops_handle,
            commands::v361_upstream_assertion_upgrade_ops_handle,
            commands::v362_upstream_assertion_fixtures_ops_handle,
            commands::v363_pure_assertions_final_ops_handle,
            commands::v364_stateful_replay_ops_handle,
            commands::v365_upstream_assertion_ops_handle,
            commands::v366_full_assertions_ops_handle,
            commands::v375_vod_transfer_ops_handle,
            commands::v374_upstream_range_sync_ops_handle,
            commands::v373_private_algorithm_ops_handle,
            commands::v372_upstream_remaining_ops_handle,
            commands::v371_upstream_sync_ops_handle,
            commands::v370_upstream_final_ops_handle,
            commands::v369_production_algorithm_batch_ops_handle,
            commands::v368_production_algorithm_batch_ops_handle,
            commands::v367_production_algorithm_ops_handle,
            commands::v359_upstream_literals_ops_handle,
            commands::artwork_json_parity_handle,
        ])
        .run(tauri::generate_context!())
        .expect("error while running MisaTV-Rust");
}
