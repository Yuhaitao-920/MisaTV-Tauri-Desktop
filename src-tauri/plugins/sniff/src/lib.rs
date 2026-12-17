use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

pub use models::*;

#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;

mod commands;
mod error;
mod models;

pub use error::{Error, Result};

#[cfg(desktop)]
use desktop::Sniff;
#[cfg(mobile)]
use mobile::Sniff;

pub trait SniffExt<R: Runtime> {
    fn sniff(&self) -> &Sniff<R>;
}

impl<R: Runtime, T: Manager<R>> SniffExt<R> for T {
    fn sniff(&self) -> &Sniff<R> {
        self.state::<Sniff<R>>().inner()
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("sniff")
        .invoke_handler(tauri::generate_handler![
            commands::sniff,
            commands::drive_login,
            commands::window_insets
        ])
        .setup(|app, api| {
            #[cfg(mobile)]
            let sniff = mobile::init(app, api)?;
            #[cfg(desktop)]
            let sniff = desktop::init(app, api)?;
            app.manage(sniff);
            Ok(())
        })
        .build()
}
