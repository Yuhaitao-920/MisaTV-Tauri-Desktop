use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadSpiderArgs {
    pub paths: Vec<String>,
    pub class_name: String,
    #[serde(default)]
    pub ext: String,
    #[serde(default)]
    pub cache_dir: String,
    #[serde(default)]
    pub instance_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvokeArgs {
    pub method: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub class_name: String,
    #[serde(default)]
    pub instance_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncDriveArgs {
    #[serde(default)]
    pub cookies: HashMap<String, String>,
    #[serde(default)]
    pub seed: HashMap<String, String>,
    #[serde(default)]
    pub cache_dir: String,
}

/// Kotlin 侧返回的统一信封。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpiderResult {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub data: String,
    #[serde(default)]
    pub error: String,
    #[serde(default)]
    pub proxy_port: i32,
    #[serde(default)]
    pub debug: String,
}
