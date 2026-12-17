use tauri::{command, AppHandle, Runtime};

use crate::{models::*, SpiderExt};

#[command]
pub(crate) fn load_spider<R: Runtime>(app: AppHandle<R>, args: LoadSpiderArgs) -> crate::Result<SpiderResult> {
    app.spider().load_spider(args)
}

#[command]
pub(crate) fn invoke_spider<R: Runtime>(app: AppHandle<R>, args: InvokeArgs) -> crate::Result<SpiderResult> {
    app.spider().invoke(args)
}

#[command]
pub(crate) fn sync_drive<R: Runtime>(app: AppHandle<R>, args: SyncDriveArgs) -> crate::Result<SpiderResult> {
    app.spider().sync_drive(args)
}

#[command]
pub(crate) fn unload<R: Runtime>(app: AppHandle<R>) -> crate::Result<SpiderResult> {
    app.spider().unload()
}

#[command]
pub(crate) fn proxy_port<R: Runtime>(app: AppHandle<R>) -> i32 {
    #[cfg(mobile)]
    {
        app.spider().proxy_port()
    }
    #[cfg(not(mobile))]
    {
        let _ = app;
        0
    }
}
