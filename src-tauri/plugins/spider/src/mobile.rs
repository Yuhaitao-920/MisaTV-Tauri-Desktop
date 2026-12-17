use serde::de::DeserializeOwned;
use tauri::{
    plugin::{PluginApi, PluginHandle},
    AppHandle, Runtime,
};

use crate::{models::*, Error, Result};

pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> Result<Spider<R>> {
    #[cfg(target_os = "android")]
    {
        let handle = api.register_android_plugin("com.misatv.plugin.spider", "SpiderPlugin")?;
        Ok(Spider(handle))
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = api;
        Err(Error::Unavailable)
    }
}

pub struct Spider<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> Spider<R> {
    pub fn load_spider(&self, payload: LoadSpiderArgs) -> Result<SpiderResult> {
        self.0.run_mobile_plugin("loadSpider", payload).map_err(Into::into)
    }

    pub fn invoke(&self, payload: InvokeArgs) -> Result<SpiderResult> {
        self.0.run_mobile_plugin("invokeSpider", payload).map_err(Into::into)
    }

    pub fn sync_drive(&self, payload: SyncDriveArgs) -> Result<SpiderResult> {
        self.0.run_mobile_plugin("syncDrive", payload).map_err(Into::into)
    }

    pub fn unload(&self) -> Result<SpiderResult> {
        self.0
            .run_mobile_plugin("unloadSpider", serde_json::json!({}))
            .map_err(Into::into)
    }

    pub fn proxy_port(&self) -> i32 {
        self.0
            .run_mobile_plugin::<i32>("proxyPort", serde_json::json!({}))
            .unwrap_or(0)
    }
}
