use tauri::{command, AppHandle, Runtime};

use crate::{models::*, SniffExt};

#[command]
pub(crate) fn sniff<R: Runtime>(app: AppHandle<R>, args: SniffArgs) -> crate::Result<SniffResult> {
    app.sniff().sniff(args)
}

#[command]
pub(crate) fn window_insets<R: Runtime>(app: AppHandle<R>) -> crate::Result<WindowInsets> {
    app.sniff().window_insets()
}

#[command]
pub(crate) fn drive_login<R: Runtime>(
    app: AppHandle<R>,
    args: DriveLoginArgs,
) -> crate::Result<DriveLoginResult> {
    log::info!(
        "[drive-login] 收到扫码请求 provider={} loginUrl={} isolate={}",
        args.provider,
        args.login_url,
        args.isolate
    );
    let result = app.sniff().drive_login(args);
    match &result {
        Ok(r) => log::info!(
            "[drive-login] 扫码结果 ok={} error={}",
            r.ok,
            r.error
        ),
        Err(e) => log::warn!("[drive-login] 扫码命令失败: {e}"),
    }
    result
}
