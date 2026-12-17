use serde::de::DeserializeOwned;
use tauri::{AppHandle, Runtime};

use crate::{models::*, Error, Result};

pub struct Spider<R: Runtime>(std::marker::PhantomData<fn() -> R>);

impl<R: Runtime> Spider<R> {
    pub fn load_spider(&self, _payload: LoadSpiderArgs) -> Result<SpiderResult> {
        Err(Error::Unavailable)
    }
    pub fn invoke(&self, _payload: InvokeArgs) -> Result<SpiderResult> {
        Err(Error::Unavailable)
    }
    pub fn sync_drive(&self, _payload: SyncDriveArgs) -> Result<SpiderResult> {
        Err(Error::Unavailable)
    }
    pub fn unload(&self) -> Result<SpiderResult> {
        Err(Error::Unavailable)
    }
}

pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    _api: tauri::plugin::PluginApi<R, C>,
) -> Result<Spider<R>> {
    Ok(Spider(std::marker::PhantomData))
}
