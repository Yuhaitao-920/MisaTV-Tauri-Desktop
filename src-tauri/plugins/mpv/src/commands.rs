use tauri::{command, AppHandle, Runtime};

use crate::{
    EmptyRequest, GetPropertyRequest, LoadFileRequest, MpvExt, OrientationRequest, PlaybackState,
    PropertyResult, Result, ScreenshotResult, SeekRequest, SetPropertyRequest, SetRateRequest,
    SetVolumeRequest, SubtitleRequest, TracksResult,
};

#[command]
pub(crate) fn create<R: Runtime>(app: AppHandle<R>, payload: Option<EmptyRequest>) -> Result<()> {
    app.mpv().create(payload.unwrap_or_default())
}

#[command]
pub(crate) fn sync_video<R: Runtime>(app: AppHandle<R>) -> Result<()> {
    app.mpv().sync_video_rect()
}

#[command]
pub(crate) fn load_file<R: Runtime>(app: AppHandle<R>, payload: LoadFileRequest) -> Result<()> {
    app.mpv().load_file(payload)
}

#[command]
pub(crate) fn play<R: Runtime>(app: AppHandle<R>, payload: Option<EmptyRequest>) -> Result<()> {
    app.mpv().play(payload.unwrap_or_default())
}

#[command]
pub(crate) fn pause<R: Runtime>(app: AppHandle<R>, payload: Option<EmptyRequest>) -> Result<()> {
    app.mpv().pause(payload.unwrap_or_default())
}

#[command]
pub(crate) fn seek<R: Runtime>(app: AppHandle<R>, payload: SeekRequest) -> Result<()> {
    app.mpv().seek(payload)
}

#[command]
pub(crate) fn set_rate<R: Runtime>(app: AppHandle<R>, payload: SetRateRequest) -> Result<()> {
    app.mpv().set_rate(payload)
}

#[command]
pub(crate) fn set_volume<R: Runtime>(app: AppHandle<R>, payload: SetVolumeRequest) -> Result<()> {
    app.mpv().set_volume(payload)
}

#[command]
pub(crate) fn destroy<R: Runtime>(app: AppHandle<R>, payload: Option<EmptyRequest>) -> Result<()> {
    app.mpv().destroy(payload.unwrap_or_default())
}

#[command]
pub(crate) fn set_orientation<R: Runtime>(
    app: AppHandle<R>,
    payload: OrientationRequest,
) -> Result<()> {
    app.mpv().set_orientation(payload)
}

#[command]
pub(crate) fn get_state<R: Runtime>(
    app: AppHandle<R>,
    payload: Option<EmptyRequest>,
) -> Result<PlaybackState> {
    app.mpv().get_state(payload.unwrap_or_default())
}

#[command]
pub(crate) fn get_property<R: Runtime>(
    app: AppHandle<R>,
    payload: GetPropertyRequest,
) -> Result<PropertyResult> {
    app.mpv().get_property(payload)
}

#[command]
pub(crate) fn set_property<R: Runtime>(
    app: AppHandle<R>,
    payload: SetPropertyRequest,
) -> Result<()> {
    app.mpv().set_property(payload)
}

#[command]
pub(crate) fn tracks<R: Runtime>(
    app: AppHandle<R>,
    payload: Option<EmptyRequest>,
) -> Result<TracksResult> {
    app.mpv().tracks(payload.unwrap_or_default())
}

#[command]
pub(crate) fn select_track<R: Runtime>(
    app: AppHandle<R>,
    payload: SetPropertyRequest,
) -> Result<()> {
    // payload.key = "aid" | "sid" | "vid"，payload.value = track id
    app.mpv().set_property(payload)
}

#[command]
pub(crate) fn add_subtitle<R: Runtime>(app: AppHandle<R>, payload: SubtitleRequest) -> Result<()> {
    app.mpv().add_subtitle(payload)
}

#[command]
pub(crate) fn screenshot<R: Runtime>(
    app: AppHandle<R>,
    payload: Option<EmptyRequest>,
) -> Result<ScreenshotResult> {
    app.mpv().screenshot(payload.unwrap_or_default())
}
