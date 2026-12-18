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
        let candidates = [res_dir.join("mpv.exe"), res_dir.join("resources").join("mpv.exe")];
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
            crate::fetch::ensure_mpv(&self.app, &self.mpv_dir)
                .map_err(Error::Ipc)?;
        }
        let mpv = self.locate_mpv().ok_or_else(|| {
            Error::Ipc("未找到 mpv.exe：下载失败，请检查网络或设置 MISATV_MPV 环境变量".into())
        })?;
        let mut guard = self
            .session
            .lock()
            .map_err(|_| Error::Ipc("lock poisoned".into()))?;
        if guard.is_some() {
            let _ = guard.as_mut().unwrap().command(json!(["quit"]));
            *guard = None;
        }
        let session = MpvSession::start(&mpv, "", &Default::default())?;
        *guard = Some(session);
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
            s.command(json!(["loadfile", payload.url, "replace"]))?;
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
            let _ = s.command(json!(["quit"]));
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
