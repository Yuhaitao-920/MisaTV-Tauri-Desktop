use serde::de::DeserializeOwned;
use tauri::{AppHandle, Runtime};

use crate::{models::*, Error, Result};

pub struct Sniff<R: Runtime>(std::marker::PhantomData<fn() -> R>);

impl<R: Runtime> Sniff<R> {
    pub fn sniff(&self, _payload: SniffArgs) -> Result<SniffResult> {
        Err(Error::Unavailable)
    }

    pub fn drive_login(&self, _payload: DriveLoginArgs) -> Result<DriveLoginResult> {
        Err(Error::Unavailable)
    }

    pub fn window_insets(&self) -> Result<WindowInsets> {
        Ok(WindowInsets::default())
    }
}

pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    _api: tauri::plugin::PluginApi<R, C>,
) -> Result<Sniff<R>> {
    Ok(Sniff(std::marker::PhantomData))
}
