use serde::de::DeserializeOwned;
use tauri::{
    plugin::{PluginApi, PluginHandle},
    AppHandle, Runtime,
};

use crate::{
    EmptyRequest, GetPropertyRequest, LoadFileRequest, OrientationRequest, PlaybackState,
    PropertyResult, Result, ScreenshotResult, SeekRequest, SetPropertyRequest, SetRateRequest,
    SetVolumeRequest, SubtitleRequest, TracksResult,
};

pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> Result<Mpv<R>> {
    #[cfg(target_os = "android")]
    {
        let handle = api.register_android_plugin("com.misatv.plugin.mpv", "MpvPlugin")?;
        Ok(Mpv(handle))
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = api;
        Err(crate::Error::Unsupported)
    }
}

pub struct Mpv<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> Mpv<R> {
    pub fn create(&self, payload: EmptyRequest) -> Result<()> {
        self.0
            .run_mobile_plugin("create", payload)
            .map_err(Into::into)
    }

    pub fn load_file(&self, payload: LoadFileRequest) -> Result<()> {
        self.0
            .run_mobile_plugin("loadFile", payload)
            .map_err(Into::into)
    }

    pub fn play(&self, payload: EmptyRequest) -> Result<()> {
        self.0
            .run_mobile_plugin("play", payload)
            .map_err(Into::into)
    }

    pub fn pause(&self, payload: EmptyRequest) -> Result<()> {
        self.0
            .run_mobile_plugin("pause", payload)
            .map_err(Into::into)
    }

    pub fn seek(&self, payload: SeekRequest) -> Result<()> {
        self.0
            .run_mobile_plugin("seek", payload)
            .map_err(Into::into)
    }

    pub fn set_rate(&self, payload: SetRateRequest) -> Result<()> {
        self.0
            .run_mobile_plugin("setRate", payload)
            .map_err(Into::into)
    }

    pub fn set_volume(&self, payload: SetVolumeRequest) -> Result<()> {
        self.0
            .run_mobile_plugin("setVolume", payload)
            .map_err(Into::into)
    }

    pub fn set_orientation(&self, payload: OrientationRequest) -> Result<()> {
        self.0
            .run_mobile_plugin("setOrientation", payload)
            .map_err(Into::into)
    }

    pub fn destroy(&self, payload: EmptyRequest) -> Result<()> {
        self.0
            .run_mobile_plugin("destroy", payload)
            .map_err(Into::into)
    }

    pub fn get_state(&self, payload: EmptyRequest) -> Result<PlaybackState> {
        self.0
            .run_mobile_plugin("getState", payload)
            .map_err(Into::into)
    }

    pub fn get_property(&self, payload: GetPropertyRequest) -> Result<PropertyResult> {
        self.0
            .run_mobile_plugin("getProperty", payload)
            .map_err(Into::into)
    }

    pub fn set_property(&self, payload: SetPropertyRequest) -> Result<()> {
        self.0
            .run_mobile_plugin("setProperty", payload)
            .map_err(Into::into)
    }

    pub fn tracks(&self, payload: EmptyRequest) -> Result<TracksResult> {
        self.0
            .run_mobile_plugin("tracks", payload)
            .map_err(Into::into)
    }

    pub fn add_subtitle(&self, payload: SubtitleRequest) -> Result<()> {
        self.0
            .run_mobile_plugin("addSubtitle", payload)
            .map_err(Into::into)
    }

    pub fn screenshot(&self, payload: EmptyRequest) -> Result<ScreenshotResult> {
        self.0
            .run_mobile_plugin("screenshot", payload)
            .map_err(Into::into)
    }

    /// 视口矩形同步仅桌面端需要：桌面用 --wid 嵌入原生 mpv 子窗口后，要把
    /// 它压到 WebView2 之下（desktop.rs sync_video_rect）。Android 原生插件
    /// （MpvPlugin）自己管理 Surface 的层级与布局，无需同步，命令保持注册
    /// 一致，调用时为 no-op。
    pub fn sync_video_rect(&self) -> Result<()> {
        Ok(())
    }
}
