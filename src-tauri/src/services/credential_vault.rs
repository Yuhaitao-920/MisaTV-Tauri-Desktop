//! 本地凭据加密，对齐上游 `lib/core/platform/credential_vault_io.dart`。
//!
//! Windows 走 DPAPI（`CryptProtectData`，绑定当前 Windows 用户），密文带 `dpapi1:` 前缀；
//! 其他平台或 DPAPI 不可用时退化为 `plain1:` + base64，只保证「不直接出现明文」。
//! 兼容旧数据：没有前缀的值按原明文返回，下一次落盘时自动转成密文。
//! 解密失败（换电脑 / 换用户 / 数据损坏）返回 None，由调用方按「未配置」处理。

use base64::Engine;

const DPAPI_PREFIX: &str = "dpapi1:";
const PLAIN_PREFIX: &str = "plain1:";
const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

#[cfg(target_os = "windows")]
#[repr(C)]
struct DataBlob {
    cb_data: u32,
    pb_data: *mut u8,
}

#[cfg(target_os = "windows")]
extern "system" {
    fn CryptProtectData(
        p_data_in: *const DataBlob,
        sz_data_descr: *const u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut std::ffi::c_void,
        p_prompt_struct: *mut std::ffi::c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;
    fn CryptUnprotectData(
        p_data_in: *const DataBlob,
        p_sz_data_descr: *mut *mut u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut std::ffi::c_void,
        p_prompt_struct: *mut std::ffi::c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;
    fn LocalFree(h_mem: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
}

#[cfg(target_os = "windows")]
fn dpapi_protect(plain: &[u8]) -> Option<Vec<u8>> {
    let mut input = DataBlob {
        cb_data: plain.len() as u32,
        pb_data: plain.as_ptr() as *mut u8,
    };
    let mut output = DataBlob { cb_data: 0, pb_data: std::ptr::null_mut() };
    // SAFETY: input.pb_data 指向有效字节切片，output 由 DPAPI 填充，失败时 pb_data 为 null。
    let ok = unsafe {
        CryptProtectData(
            &input,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    };
    if ok == 0 || output.pb_data.is_null() {
        if !output.pb_data.is_null() {
            unsafe { LocalFree(output.pb_data as *mut std::ffi::c_void) };
        }
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(output.pb_data, output.cb_data as usize) }.to_vec();
    unsafe { LocalFree(output.pb_data as *mut std::ffi::c_void) };
    input.pb_data = std::ptr::null_mut();
    Some(bytes)
}

#[cfg(target_os = "windows")]
fn dpapi_unprotect(cipher: &[u8]) -> Option<Vec<u8>> {
    let mut input = DataBlob {
        cb_data: cipher.len() as u32,
        pb_data: cipher.as_ptr() as *mut u8,
    };
    let mut output = DataBlob { cb_data: 0, pb_data: std::ptr::null_mut() };
    // SAFETY: input.pb_data 指向有效字节切片，output 由 DPAPI 填充，失败时 pb_data 为 null。
    let ok = unsafe {
        CryptUnprotectData(
            &input,
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    };
    if ok == 0 || output.pb_data.is_null() {
        if !output.pb_data.is_null() {
            unsafe { LocalFree(output.pb_data as *mut std::ffi::c_void) };
        }
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(output.pb_data, output.cb_data as usize) }.to_vec();
    unsafe { LocalFree(output.pb_data as *mut std::ffi::c_void) };
    input.pb_data = std::ptr::null_mut();
    Some(bytes)
}

#[cfg(not(target_os = "windows"))]
fn dpapi_protect(_plain: &[u8]) -> Option<Vec<u8>> {
    None
}

#[cfg(not(target_os = "windows"))]
fn dpapi_unprotect(_cipher: &[u8]) -> Option<Vec<u8>> {
    None
}

/// 加密明文；空串返回空串。
pub fn protect(plaintext: &str) -> String {
    if plaintext.is_empty() {
        return String::new();
    }
    if let Some(cipher) = dpapi_protect(plaintext.as_bytes()) {
        return format!("{DPAPI_PREFIX}{}", base64::engine::general_purpose::STANDARD.encode(cipher));
    }
    format!(
        "{PLAIN_PREFIX}{}",
        base64::engine::general_purpose::STANDARD.encode(plaintext.as_bytes())
    )
}

/// 解密落盘值；失败返回 None，调用方按「未配置」处理。
pub fn unprotect(stored: &str) -> Option<String> {
    if stored.is_empty() {
        return Some(String::new());
    }
    if let Some(rest) = stored.strip_prefix(DPAPI_PREFIX) {
        let cipher = base64::engine::general_purpose::STANDARD.decode(rest).ok()?;
        let plain = dpapi_unprotect(&cipher)?;
        return String::from_utf8(plain).ok();
    }
    if let Some(rest) = stored.strip_prefix(PLAIN_PREFIX) {
        let plain = base64::engine::general_purpose::STANDARD.decode(rest).ok()?;
        return String::from_utf8(plain).ok();
    }
    // 兼容旧明文，下次 save 会自动升级为密文。
    Some(stored.to_string())
}

/// 值是否已经受过凭据保护（用来保证重复落盘幂等，不嵌套加密）。
pub fn is_protected(stored: &str) -> bool {
    stored.starts_with(DPAPI_PREFIX) || stored.starts_with(PLAIN_PREFIX)
}

/// 落盘前保护 state.json 中的敏感凭据（媒体服务器 apiKey、代理密码）。
pub fn protect_state(value: &mut serde_json::Value) {
    if let Some(servers) = value.get_mut("mediaServers").and_then(|v| v.as_array_mut()) {
        for server in servers {
            if let Some(key) = server.get_mut("apiKey").and_then(|v| v.as_str()) {
                if !is_protected(key) {
                    let encoded = protect(key);
                    *server.get_mut("apiKey").unwrap() = serde_json::Value::String(encoded);
                }
            }
        }
    }
    // WebDAV 服务器凭据同样经 DPAPI 加密落盘（对齐 models/dav.dart）。
    if let Some(webdavs) = value.get_mut("webdavs").and_then(|v| v.as_array_mut()) {
        for server in webdavs {
            if let Some(password) = server.get_mut("password").and_then(|v| v.as_str()) {
                if !is_protected(password) {
                    let encoded = protect(password);
                    *server.get_mut("password").unwrap() = serde_json::Value::String(encoded);
                }
            }
        }
    }
    if let Some(password) = value
        .get_mut("settings")
        .and_then(|s| s.get_mut("proxyPassword"))
        .and_then(|v| v.as_str())
    {
        if !is_protected(password) {
            let encoded = protect(password);
            *value.get_mut("settings").unwrap().get_mut("proxyPassword").unwrap() =
                serde_json::Value::String(encoded);
        }
    }
}

/// 读取 state.json 后还原凭据；解密失败按「未配置」清空，避免把密文当令牌发给服务器。
pub fn unprotect_state(value: &mut serde_json::Value) {
    if let Some(servers) = value.get_mut("mediaServers").and_then(|v| v.as_array_mut()) {
        for server in servers {
            if let Some(key) = server.get_mut("apiKey").and_then(|v| v.as_str()) {
                let decoded = unprotect(key).unwrap_or_default();
                *server.get_mut("apiKey").unwrap() = serde_json::Value::String(decoded);
            }
        }
    }
    if let Some(webdavs) = value.get_mut("webdavs").and_then(|v| v.as_array_mut()) {
        for server in webdavs {
            if let Some(password) = server.get_mut("password").and_then(|v| v.as_str()) {
                let decoded = unprotect(password).unwrap_or_default();
                *server.get_mut("password").unwrap() = serde_json::Value::String(decoded);
            }
        }
    }
    if let Some(password) = value
        .get_mut("settings")
        .and_then(|s| s.get_mut("proxyPassword"))
        .and_then(|v| v.as_str())
    {
        let decoded = unprotect(password).unwrap_or_default();
        *value.get_mut("settings").unwrap().get_mut("proxyPassword").unwrap() =
            serde_json::Value::String(decoded);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_roundtrip() {
        assert_eq!(protect(""), "");
        assert_eq!(unprotect(""), Some(String::new()));
    }

    #[test]
    fn plain_prefix_roundtrip() {
        let encoded = protect("s3cr3t-令牌");
        assert!(encoded.starts_with(DPAPI_PREFIX) || encoded.starts_with(PLAIN_PREFIX));
        assert_eq!(unprotect(&encoded).as_deref(), Some("s3cr3t-令牌"));
        assert!(!encoded.contains("s3cr3t"));
    }

    #[test]
    fn legacy_plaintext_is_compatible() {
        assert_eq!(unprotect("legacy-token").as_deref(), Some("legacy-token"));
    }

    #[test]
    fn corrupted_cipher_returns_none() {
        assert_eq!(unprotect(&format!("{DPAPI_PREFIX}@@@not-base64@@@")), None);
        assert_eq!(unprotect(&format!("{PLAIN_PREFIX}@@@not-base64@@@")), None);
        assert_eq!(unprotect(&format!("{DPAPI_PREFIX}AAAA")), None);
    }

    #[test]
    fn state_roundtrip_protects_credentials() {
        let mut v = serde_json::json!({
            "mediaServers": [
                { "id": "m1", "apiKey": "tok-123" },
                { "id": "m2", "apiKey": "plain1:dG9rLTQ1Ng==" }
            ],
            "settings": { "proxyPassword": "pw-789" }
        });
        protect_state(&mut v);
        assert!(!v["mediaServers"][0]["apiKey"].as_str().unwrap().contains("tok-123"));
        assert!(!v["settings"]["proxyPassword"].as_str().unwrap().contains("pw-789"));
        unprotect_state(&mut v);
        assert_eq!(v["mediaServers"][0]["apiKey"], "tok-123");
        assert_eq!(v["mediaServers"][1]["apiKey"], "tok-456");
        assert_eq!(v["settings"]["proxyPassword"], "pw-789");
    }

    #[test]
    fn undecryptable_state_field_is_cleared() {
        let mut v = serde_json::json!({
            "mediaServers": [{ "apiKey": "dpapi1:AAAA" }],
            "settings": { "proxyPassword": "dpapi1:AAAA" }
        });
        unprotect_state(&mut v);
        assert_eq!(v["mediaServers"][0]["apiKey"], "");
        assert_eq!(v["settings"]["proxyPassword"], "");
    }
}
