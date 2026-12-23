use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use crate::models::AppState;

/// 可克隆的状态仓库：局域网服务 / 流转服务需要在后台线程持有同一份状态。
#[derive(Clone)]
pub struct StateStore {
    inner: Arc<Mutex<AppState>>,
    file: Arc<PathBuf>,
}

impl StateStore {
    pub fn load(file: PathBuf) -> Self {
        let state = fs::read_to_string(&file)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .map(|mut v| {
                // 落盘凭据用 DPAPI 加密（对齐上游 CredentialVault），旧明文自动兼容。
                crate::services::credential_vault::unprotect_state(&mut v);
                serde_json::from_value::<AppState>(v).unwrap_or_default()
            })
            .unwrap_or_default();
        Self {
            inner: Arc::new(Mutex::new(state)),
            file: Arc::new(file),
        }
    }

    pub fn snapshot(&self) -> AppState {
        self.inner.lock().expect("state lock poisoned").clone()
    }

    pub fn patch(&self, patch: serde_json::Value) -> Result<AppState, String> {
        let mut current = self.inner.lock().expect("state lock poisoned");
        let mut value = serde_json::to_value(current.clone()).map_err(|e| e.to_string())?;
        merge(&mut value, patch);
        let next: AppState = serde_json::from_value(value).map_err(|e| e.to_string())?;
        self.persist(&mut current, next)
    }

    /// 原子修改：闭包可直接增删改 AppState 字段（patch 的递归 merge 无法删除 key，
    /// 用于「资源级片头片尾设置」这类先清旧记录再写入的场景，对齐上游 putResourceSkipRecord）。
    pub fn mutate<F>(&self, f: F) -> Result<AppState, String>
    where
        F: FnOnce(&mut AppState),
    {
        let mut current = self.inner.lock().expect("state lock poisoned");
        let mut next = current.clone();
        f(&mut next);
        self.persist(&mut current, next)
    }

    fn persist(&self, current: &mut AppState, next: AppState) -> Result<AppState, String> {
        if let Some(parent) = self.file.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut disk = serde_json::to_value(&next).map_err(|e| e.to_string())?;
        crate::services::credential_vault::protect_state(&mut disk);
        fs::write(&*self.file, serde_json::to_vec_pretty(&disk).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        *current = next.clone();
        Ok(next)
    }
}

fn merge(base: &mut serde_json::Value, patch: serde_json::Value) {
    match (base, patch) {
        (serde_json::Value::Object(a), serde_json::Value::Object(b)) => {
            for (k, v) in b {
                match a.get_mut(&k) {
                    Some(target) => merge(target, v),
                    None => {
                        a.insert(k, v);
                    }
                }
            }
        }
        (slot, value) => *slot = value,
    }
}
