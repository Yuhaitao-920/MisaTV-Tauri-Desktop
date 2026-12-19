//! 桌面端 mpv 插件实现。
//!
//! 对齐上游桌面版「应用内播放」体验：mpv.exe + JSON IPC 控制，
//! 前端 16 个命令契约与 Android 插件完全一致。安装包不再内置 123MB 播放器；
//! 首次播放时按需下载到可写数据目录，之后复用；也兼容随包资源（旧包/自定义构建）
//! 与系统 PATH / 常见安装目录 / MISATV_MPV 环境变量。

use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use tauri::{plugin::PluginApi, AppHandle, Manager, Runtime};

use crate::{
    ipc::MpvSession, EmptyRequest, Error, GetPropertyRequest, LoadFileRequest, OrientationRequest,
    PlaybackState, PropertyResult, Result, ScreenshotResult, SeekRequest, SetPropertyRequest,
    SetRateRequest, SetVolumeRequest, SubtitleRequest, TrackInfo, TracksResult,
};

pub struct Mpv<R: Runtime> {
    session: Arc<Mutex<Option<MpvSession>>>,
    /// mpv 自己的视频窗口 HWND（--wid 的子窗口），用于压到 WebView2 之下。
    #[cfg(windows)]
    video_hwnd: Arc<Mutex<Option<isize>>>,
    mpv_dir: PathBuf,
    /// 保存句柄以便首次播放时触发 mpv.exe 按需下载与进度事件。
    app: AppHandle<R>,
    _marker: std::marker::PhantomData<fn() -> R>,
}

pub fn init<R: Runtime, C: DeserializeOwned>(
    app: &AppHandle<R>,
    _api: PluginApi<R, C>,
) -> Result<Mpv<R>> {
    let data_dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    let mpv_dir = data_dir.join("mpv");
    let _ = std::fs::create_dir_all(&mpv_dir);

    // 兼容旧包/自定义构建：若随包仍带 mpv.exe（bundle.resources），首次启动时
    // 释放到可写数据目录；新包不再内置，这部分自然跳过，改由 create 时按需下载。
    if let Ok(res_dir) = app.path().resource_dir() {
        let target = mpv_dir.join("mpv.exe");
        let candidates = [
            res_dir.join("mpv.exe"),
            res_dir.join("resources").join("mpv.exe"),
        ];
        if let Some(bundled) = candidates.iter().find(|p| p.exists()) {
            let need_copy = match (std::fs::metadata(bundled), std::fs::metadata(&target)) {
                (Ok(a), Ok(b)) => a.len() != b.len(),
                _ => true,
            };
            if need_copy {
                if let Ok(bytes) = std::fs::read(bundled) {
                    let _ = std::fs::write(&target, &bytes);
                }
            }
        }
    }

    Ok(Mpv {
        session: Arc::new(Mutex::new(None)),
        #[cfg(windows)]
        video_hwnd: Arc::new(Mutex::new(None)),
        mpv_dir,
        app: app.clone(),
        _marker: std::marker::PhantomData,
    })
}

impl<R: Runtime> Mpv<R> {
    fn with_session<T>(&self, f: impl FnOnce(&mut MpvSession) -> Result<T>) -> Result<T> {
        let mut guard = self
            .session
            .lock()
            .map_err(|_| Error::Ipc("lock poisoned".into()))?;
        let s = guard
            .as_mut()
            .ok_or_else(|| Error::Ipc("播放器未初始化，请先 create".into()))?;
        f(s)
    }

    /// 定位 mpv.exe：数据目录已释放 > 资源目录 > PATH > 常见安装路径。
    fn locate_mpv(&self) -> Option<PathBuf> {
        let candidates = [
            self.mpv_dir.join("mpv.exe"),
            PathBuf::from("mpv.exe"),
            PathBuf::from(r"C:\Program Files\mpv\mpv.exe"),
            PathBuf::from(r"C:\Program Files (x86)\mpv\mpv.exe"),
        ];
        for p in candidates {
            if p.exists() {
                return Some(p);
            }
        }
        if let Ok(p) = std::env::var("MISATV_MPV") {
            let pb = PathBuf::from(p);
            if pb.exists() {
                return Some(pb);
            }
        }
        None
    }

    pub fn create(&self, _: EmptyRequest) -> Result<()> {
        // 新包不含播放器：数据目录无 mpv.exe 时按镜像回退下载。同步执行在
        // Tauri 命令线程池中，不阻塞 UI；进度通过 runtime://download 事件推送。
        if !self.locate_mpv().is_some() {
            crate::fetch::ensure_mpv(&self.app, &self.mpv_dir).map_err(Error::Ipc)?;
        }
        let mpv = self.locate_mpv().ok_or_else(|| {
            Error::Ipc("未找到 mpv.exe：下载失败，请检查网络或设置 MISATV_MPV 环境变量".into())
        })?;
        let mut guard = self
            .session
            .lock()
            .map_err(|_| Error::Ipc("lock poisoned".into()))?;
        if let Some(old) = guard.as_mut() {
            // 先同步 kill + wait，确认旧 mpv 与旧命名管道都已释放，再启动新会话。
            old.terminate();
        }
        *guard = None;
        // Windows：把 mpv 画面嵌进 Tauri 主窗口。主窗口 HWND 作为 --wid 传入，
        // mpv 会创建自己的视频子窗口；随后 sync_video_rect() 把它压到 WebView2 之下。
        #[cfg(windows)]
        let wid = self
            .app
            .get_webview_window("main")
            .and_then(|w| w.hwnd().ok())
            .map(|h| h.0 as isize);
        #[cfg(not(windows))]
        let wid = None;

        log::info!("[Mpv] create: 启动 mpv exe={} wid={:?}", mpv.display(), wid);
        let mut session = MpvSession::start(&mpv, "", &Default::default(), wid)?;
        log::info!("[Mpv] create: MpvSession::start 返回，IPC 已连接");

        #[cfg(windows)]
        {
            if let Ok(id) = session.get_property_i64("window-id") {
                log::info!("[Mpv] create: window-id={}", id);
                if id > 0 {
                    *self.video_hwnd.lock().unwrap_or_else(|e| e.into_inner()) = Some(id as isize);
                }
            } else {
                log::info!("[Mpv] create: window-id 暂不可用（idle 态无 VO，loadFile 后重建）");
            }
        }

        *guard = Some(session);
        // 【2026-12-19 黑屏根因 ①】必须先释放 session 锁：sync_video_rect() 内部
        // 会再次 self.session.lock()，而 std::sync::Mutex 不可重入，持锁调用必死锁。
        drop(guard);
        // 【黑屏根因 ②】create 里不再调用 sync_video_rect()：它内部还要再发一次
        // IPC 查 window-id，而 IPC 写管道没有超时；mpv 刚启动时偶发不读管道会让
        // create command 再次永久挂起（v2.19 现场：日志停在“准备 syncVideoRect”）。
        // window-id 已在上面取到并缓存，窗口层级交给前端显式的 syncVideo 命令完成。
        log::info!("[Mpv] create: session 锁已释放，窗口层级由前端 syncVideo 同步");
        Ok(())
    }

    /// 把 mpv 视频子窗口调整到主窗口客户区大小，并压到 WebView2 之下。
    /// 透明 WebView2 负责绘制控制栏，视频从下层透出，二者共用一个窗口。
    ///
    /// 【2026-12-19】不再在此发 IPC 查 window-id。原因：IPC 写管道无超时，mpv
    /// 偶发不读管道时本函数会永久挂起（v2.19 黑屏第二根因）。改用 create() 时
    /// 已缓存的 window-id；loadFile / 切集导致 VO 重建、子窗口 HWND 变化时，
    /// 由 Windows 的 `IsWindow` 检测失效，前端下一次 syncVideo 前先调
    /// `refresh_video_hwnd` 用一次带超时的 IPC 刷新（见下）。
    #[cfg(windows)]
    pub fn sync_video_rect(&self) -> Result<()> {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            IsWindow, SetWindowPos, HWND_BOTTOM, SWP_FRAMECHANGED, SWP_NOACTIVATE,
            SWP_NOOWNERZORDER,
        };

        let window = self
            .app
            .get_webview_window("main")
            .ok_or_else(|| Error::Ipc("main window not found".into()))?;
        let main_hwnd = window.hwnd().ok().map(|h| h.0 as isize).unwrap_or(0);

        let hwnd = *self
            .video_hwnd
            .lock()
            .map_err(|_| Error::Ipc("lock poisoned".into()))?;
        log::info!(
            "[Mpv] syncVideoRect hwnd={:?} main_hwnd={}（用缓存 window-id，不发 IPC）",
            hwnd,
            main_hwnd
        );
        let Some(hwnd) = hwnd else { return Ok(()) };
        // 缓存的 HWND 若已随 VO 重建销毁，跳过，避免把 SetWindowPos 打到无效窗口。
        if unsafe { IsWindow(hwnd as *mut std::ffi::c_void) } == 0 {
            log::info!("[Mpv] syncVideoRect: 缓存 HWND 已失效，等待 refresh_video_hwnd 刷新");
            return Ok(());
        }
        // mpv 返回的若就是主窗口本身，绝不能把它压到桌面 z-order 最底层。
        if main_hwnd != 0 && hwnd == main_hwnd {
            log::info!("[Mpv] syncVideoRect: hwnd==main_hwnd，跳过 SetWindowPos（--wid 模式视频画在主窗口内）");
            return Ok(());
        }

        let size = window.inner_size().map_err(|e| Error::Ipc(e.to_string()))?;
        let scale = window.scale_factor().unwrap_or(1.0);
        let w = (size.width as f64 * scale).round() as i32;
        let h = (size.height as f64 * scale).round() as i32;

        unsafe {
            SetWindowPos(
                hwnd as *mut std::ffi::c_void,
                HWND_BOTTOM,
                0,
                0,
                w,
                h,
                SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
            );
        }
        Ok(())
    }

    #[cfg(not(windows))]
    pub fn sync_video_rect(&self) -> Result<()> {
        Ok(())
    }

    pub fn load_file(&self, payload: LoadFileRequest) -> Result<()> {
        self.with_session(|s| {
            if !payload.headers.is_empty() {
                let hs = payload
                    .headers
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k, v))
                    .collect::<Vec<_>>()
                    .join(", ");
                s.set_property("http-header-fields", json!(hs))?;
                if let Some(ua) = payload
                    .headers
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("User-Agent"))
                {
                    s.set_property("user-agent", json!(ua.1))?;
                }
                if let Some(rf) = payload
                    .headers
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("Referer"))
                {
                    s.set_property("referrer", json!(rf.1))?;
                }
            }
            log::info!(
                "[Mpv] load_file: url={} headers={}",
                &payload.url,
                payload.headers.len()
            );
            // 【v2.21 心跳】loadfile 之前先发一条轻量 IPC。若这条就写超时，
            // 说明 IPC 通道在 create 之后、loadfile 之前已经死了（与 loadfile 内容无关）；
            // 若心跳成功而 loadfile 失败，则问题由 loadfile 命令本身触发。
            let hb = s.command(json!(["get_property", "idle-active"]));
            log::info!(
                "[MpvDiag] loadfile 前心跳 idle-active={:?}",
                hb.as_ref().map(|v| v.is_some())
            );
            let t0 = std::time::Instant::now();
            // 对齐上游 openEpisode(startMs: resume)：换源重取带 start 续播，
            // 不再从头播。mpv loadfile 第 4 个参数是 options 串（start=秒）。
            if payload.start > 0.0 {
                let opts = format!("start={:.3}", payload.start);
                log::info!("[Mpv] load_file: 续播 start={:.3}s", payload.start);
                s.command(json!(["loadfile", payload.url, "replace", opts]))?;
            } else {
                s.command(json!(["loadfile", payload.url, "replace"]))?;
            }
            log::info!(
                "[Mpv] load_file: loadfile 命令返回 ms={}",
                t0.elapsed().as_millis()
            );
            // VO 在 loadfile 后可能重建子窗口、HWND 变化：刷新缓存 window-id。
            // 此 IPC 走 command()（4s 超时），绝不会像 create 里的第二次 IPC 那样
            // 无超时挂死；失败则保留 create 时的缓存，syncVideo 的 IsWindow 会兜底。
            #[cfg(windows)]
            if let Ok(id) = s.get_property_i64("window-id") {
                if id > 0 {
                    *self.video_hwnd.lock().unwrap_or_else(|e| e.into_inner()) = Some(id as isize);
                    log::info!("[Mpv] load_file: 刷新 window-id={}", id);
                }
            }
            Ok(())
        })
    }

    pub fn play(&self, _: EmptyRequest) -> Result<()> {
        self.with_session(|s| {
            s.set_property("pause", json!(false))?;
            Ok(())
        })
    }

    pub fn pause(&self, _: EmptyRequest) -> Result<()> {
        self.with_session(|s| {
            s.set_property("pause", json!(true))?;
            Ok(())
        })
    }

    pub fn seek(&self, payload: SeekRequest) -> Result<()> {
        self.with_session(|s| {
            s.command(json!(["seek", payload.seconds, "relative"]))?;
            Ok(())
        })
    }

    pub fn set_rate(&self, payload: SetRateRequest) -> Result<()> {
        self.with_session(|s| {
            s.set_property("speed", json!(payload.rate))?;
            Ok(())
        })
    }

    pub fn set_volume(&self, payload: SetVolumeRequest) -> Result<()> {
        self.with_session(|s| {
            s.set_property("volume", json!(payload.volume))?;
            Ok(())
        })
    }

    pub fn set_orientation(&self, _: OrientationRequest) -> Result<()> {
        Ok(())
    }

    pub fn destroy(&self, _: EmptyRequest) -> Result<()> {
        let mut guard = self
            .session
            .lock()
            .map_err(|_| Error::Ipc("lock poisoned".into()))?;
        if let Some(s) = guard.as_mut() {
            s.terminate();
        }
        *guard = None;
        Ok(())
    }

    pub fn get_state(&self, _: EmptyRequest) -> Result<PlaybackState> {
        self.with_session(|s| {
            let time_pos = s.get_property_num("time-pos").unwrap_or(0.0);
            let duration = s.get_property_num("duration").unwrap_or(0.0);
            let paused = s.get_property_bool("pause").unwrap_or(false);
            let eof_reached = s.get_property_bool("eof-reached").unwrap_or(false);
            let path = s.get_property_str("path").unwrap_or_default();
            Ok(PlaybackState {
                time_pos,
                duration,
                paused,
                eof_reached,
                path,
            })
        })
    }

    pub fn get_property(&self, payload: GetPropertyRequest) -> Result<PropertyResult> {
        self.with_session(|s| {
            let value = s.get_property_str(&payload.key).unwrap_or_default();
            Ok(PropertyResult { value })
        })
    }

    pub fn set_property(&self, payload: SetPropertyRequest) -> Result<()> {
        self.with_session(|s| {
            let v: Value =
                serde_json::from_str(&payload.value).unwrap_or_else(|_| json!(payload.value));
            s.set_property(&payload.key, v)?;
            Ok(())
        })
    }

    pub fn tracks(&self, _: EmptyRequest) -> Result<TracksResult> {
        self.with_session(|s| {
            let data = s
                .command(json!(["get_property", "track-list"]))?
                .unwrap_or_else(|| json!([]));
            let mut tracks = Vec::new();
            if let Some(list) = data.as_array() {
                for (i, t) in list.iter().enumerate() {
                    let id = t.get("id").and_then(|v| v.as_i64()).unwrap_or(i as i64);
                    let kind = t
                        .get("type")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let title = t
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let lang = t
                        .get("lang")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let selected = t.get("selected").and_then(|v| v.as_bool()).unwrap_or(false);
                    let external = t.get("external").and_then(|v| v.as_bool()).unwrap_or(false);
                    tracks.push(TrackInfo {
                        id,
                        kind,
                        title,
                        lang,
                        selected,
                        external,
                    });
                }
            }
            Ok(TracksResult { tracks })
        })
    }

    pub fn add_subtitle(&self, payload: SubtitleRequest) -> Result<()> {
        self.with_session(|s| {
            s.command(json!([
                "sub-add",
                payload.url,
                "select",
                payload.title,
                payload.lang
            ]))?;
            Ok(())
        })
    }

    pub fn screenshot(&self, _: EmptyRequest) -> Result<ScreenshotResult> {
        let shot_dir = self.mpv_dir.join("screenshots");
        let _ = std::fs::create_dir_all(&shot_dir);
        let name = format!(
            "misatv-{}.png",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
        );
        let path = shot_dir.join(&name);
        self.with_session(|s| {
            s.command(json!([
                "screenshot-to-file",
                path.to_string_lossy(),
                "video"
            ]))?;
            Ok(())
        })?;
        Ok(ScreenshotResult {
            path: path.to_string_lossy().to_string(),
        })
    }
}
