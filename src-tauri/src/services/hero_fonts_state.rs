//! 沉浸标题字体安装与清单状态（对齐上游 `services/fonts/hero_fonts.dart`）。
//!
//! 关键约束：
//! - 仅桌面端支持运行时字体；字体包落盘到 `<dataDir>/fonts/` 并写 manifest；
//! - 内置字体包按镜像顺序下载，自定义导入字体标记 custom=true 且显示名来自用户；
//! - 清单中路径不存在或文件为空的条目恢复时剔除，不假报已安装；
//! - 移除字体只删受管目录下的文件并更新 manifest，不触碰系统字体。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

pub const HERO_FONT_PACKS: &[(&str, &str, i64)] = &[
    ("display", "沉浸标题主字体", 4_200_000),
    ("serif", "沉浸标题衬线", 3_800_000),
    ("mono", "沉浸标题等宽", 1_600_000),
];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn fonts_dir(data_dir: &str) -> PathBuf {
    Path::new(data_dir).join("fonts")
}

pub fn manifest_path(data_dir: &str) -> PathBuf {
    fonts_dir(data_dir).join("manifest.json")
}

#[derive(Clone, Debug, Default)]
pub struct HeroFontsState {
    pub installed: BTreeMap<String, Value>,
    pub busy: BTreeMap<String, f64>,
}

impl HeroFontsState {
    pub fn init(data_dir: &str) -> Self {
        let mut st = Self::default();
        let path = manifest_path(data_dir);
        let Ok(text) = fs::read_to_string(&path) else { return st; };
        let Ok(v) = serde_json::from_str::<Value>(&text) else { return st; };
        let Some(map) = v.as_object() else { return st; };
        for (role, entry) in map {
            let file = s(entry, "file");
            if file.is_empty() { continue; }
            let full = fonts_dir(data_dir).join(&file);
            if !full.is_file() || fs::metadata(&full).map(|m| m.len() == 0).unwrap_or(true) {
                continue;
            }
            st.installed.insert(role.clone(), json!({
                "file": file,
                "family": s(entry, "family"),
                "name": s(entry, "name"),
                "custom": entry.get("custom").and_then(Value::as_bool).unwrap_or(false),
            }));
        }
        st
    }

    pub fn save(&self, data_dir: &str) -> bool {
        let dir = fonts_dir(data_dir);
        if fs::create_dir_all(&dir).is_err() { return false; }
        fs::write(manifest_path(data_dir), serde_json::to_string_pretty(&self.installed).unwrap_or_default()).is_ok()
    }

    pub fn installed(&self, role: &str) -> bool {
        self.installed.contains_key(role)
    }

    pub fn family_of(&self, role: &str) -> Option<String> {
        self.installed.get(role).and_then(|v| v.get("family")).and_then(Value::as_str).map(str::to_string)
    }

    pub fn custom_name_of(&self, role: &str) -> Option<String> {
        self.installed.get(role).filter(|v| v.get("custom").and_then(Value::as_bool).unwrap_or(false))
            .and_then(|v| v.get("name")).and_then(Value::as_str).map(str::to_string)
    }

    pub fn progress(&self, role: &str) -> f64 {
        self.busy.get(role).copied().unwrap_or(0.0)
    }

    pub fn missing_bytes(&self) -> i64 {
        HERO_FONT_PACKS.iter().filter(|(role, _, _)| !self.installed(*role))
            .map(|(_, _, size)| *size).sum()
    }

    pub fn set_progress(&mut self, role: &str, value: f64) {
        let v = value.clamp(0.0, 1.0);
        if v >= 1.0 { self.busy.remove(role); } else { self.busy.insert(role.to_string(), v); }
    }

    pub fn install(&mut self, role: &str, file: &str, family: &str, name: &str, custom: bool, data_dir: &str) -> bool {
        let file = Path::new(file).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        if file.is_empty() || role.is_empty() { return false; }
        let full = fonts_dir(data_dir).join(&file);
        if !full.is_file() || fs::metadata(&full).map(|m| m.len() == 0).unwrap_or(true) {
            return false;
        }
        self.installed.insert(role.to_string(), json!({
            "file": file,
            "family": if family.is_empty() { role } else { family },
            "name": name,
            "custom": custom,
        }));
        self.busy.remove(role);
        self.save(data_dir)
    }

    pub fn remove(&mut self, role: &str, data_dir: &str) -> bool {
        let Some(entry) = self.installed.remove(role) else { return false; };
        let file = s(&entry, "file");
        if !file.is_empty() && !file.contains('/') && !file.contains('\\') {
            let _ = fs::remove_file(fonts_dir(data_dir).join(file));
        }
        self.save(data_dir)
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let data_dir = s(q, "dataDir");
    let mut st = HeroFontsState::init(&data_dir);
    let role = s(q, "role");
    match action {
        "installed" => json!({ "installed": st.installed(role) }),
        "installedCount" => json!({ "count": st.installed.len() }),
        "missingBytes" => json!({ "missingBytes": st.missing_bytes(), "missingCount": HERO_FONT_PACKS.iter().filter(|(r, _, _)| !st.installed(r)).count() }),
        "familyOf" => json!({ "family": st.family_of(role) }),
        "customNameOf" => json!({ "name": st.custom_name_of(role) }),
        "progress" => json!({ "progress": st.progress(role) }),
        "setProgress" => { st.set_progress(role, s(q, "value").parse::<f64>().unwrap_or(0.0)); json!({ "progress": st.progress(role) }) }
        "install" => json!({ "ok": st.install(role, s(q, "file"), s(q, "family"), s(q, "name"), q.get("custom").and_then(Value::as_bool).unwrap_or(false), &data_dir) }),
        "importLocal" => json!({ "ok": st.install(role, s(q, "file"), s(q, "family"), s(q, "name"), true, &data_dir) }),
        "remove" => json!({ "removed": st.remove(role, &data_dir) }),
        "packs" => json!({ "packs": HERO_FONT_PACKS.iter().map(|(r, n, sz)| json!({"role": r, "name": n, "sizeBytes": sz})).collect::<Vec<_>>() }),
        _ => json!({ "error": "unknown hero_fonts_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_remove_and_manifest_recovery() {
        let base = std::env::temp_dir().join("misatv_hero_fonts_test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let d = base.to_str().unwrap();
        fs::create_dir_all(fonts_dir(d)).unwrap();
        fs::write(fonts_dir(d).join("display.ttf"), b"font").unwrap();
        let mut st = HeroFontsState::init(d);
        assert!(st.install("display", "display.ttf", "MisaDisplay", "官方主字体", false, d));
        assert_eq!(st.family_of("display").as_deref(), Some("MisaDisplay"));
        assert_eq!(st.custom_name_of("display"), None);
        assert_eq!(HeroFontsState::init(d).installed("display"), true);
        assert!(st.remove("display", d));
        assert!(!HeroFontsState::init(d).installed("display"));
        let _ = fs::remove_dir_all(&base);
    }
}
