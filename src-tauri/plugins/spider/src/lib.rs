use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

pub use models::*;

#[cfg(desktop)]
mod desktop;
#[cfg(desktop)]
mod desktop_bridge;
#[cfg(desktop)]
mod desktop_jar;
#[cfg(desktop)]
mod desktop_runtime;
#[cfg(desktop)]
mod drive_sync;
#[cfg(desktop)]
mod fetch;
#[cfg(mobile)]
mod mobile;

mod commands;
mod error;
mod models;

pub use error::{Error, Result};

#[cfg(desktop)]
use desktop::Spider;
#[cfg(mobile)]
use mobile::Spider;

pub trait SpiderExt<R: Runtime> {
    fn spider(&self) -> &Spider<R>;
}

impl<R: Runtime, T: Manager<R>> SpiderExt<R> for T {
    fn spider(&self) -> &Spider<R> {
        self.state::<Spider<R>>().inner()
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("spider")
        .invoke_handler(tauri::generate_handler![
            commands::load_spider,
            commands::invoke_spider,
            commands::sync_drive,
            commands::unload,
            commands::proxy_port,
        ])
        .setup(|app, api| {
            #[cfg(mobile)]
            let spider = mobile::init(app, api)?;
            #[cfg(desktop)]
            let spider = desktop::init(app, api)?;
            app.manage(spider);
            Ok(())
        })
        .build()
}
