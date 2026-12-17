use serde::de::DeserializeOwned;
use tauri::{
    plugin::{PluginApi, PluginHandle},
    AppHandle, Runtime,
};

use crate::{models::*, Error, Result};

pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> Result<Sniff<R>> {
    #[cfg(target_os = "android")]
    {
        let handle = api.register_android_plugin("com.misatv.plugin.sniff", "SniffPlugin")?;
        Ok(Sniff(handle))
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = api;
        Err(Error::Unavailable)
    }
}

pub struct Sniff<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> Sniff<R> {
    pub fn sniff(&self, payload: SniffArgs) -> Result<SniffResult> {
        self.0
            .run_mobile_plugin("sniff", payload)
            .map_err(Into::into)
    }

    pub fn drive_login(&self, payload: DriveLoginArgs) -> Result<DriveLoginResult> {
        self.0
            .run_mobile_plugin("drive_login", payload)
            .map_err(Into::into)
    }

    pub fn window_insets(&self) -> Result<WindowInsets> {
        self.0
            .run_mobile_plugin("window_insets", ())
            .map_err(Into::into)
    }
}
