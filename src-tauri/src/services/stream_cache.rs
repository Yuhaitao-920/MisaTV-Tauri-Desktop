//! 播放中继的磁盘缓存（对齐上游 `lib/services/relay/stream_cache_io.dart` 核心契约）。
//!
//! 「边播边缓存」把播放器已经下行的整段 GET 小文件（HLS 分片、封面图之类）
//! 顺手写到本地：重看、拖回看过的位置时直接读盘不再回源。
//!
//! 关键约束：
//! - 只缓存整段 GET 的小文件；带 Range 的请求、m3u8 清单、gzip 响应与超过 64MB 的响应都不进缓存；
//! - 键为 URL 的 SHA-1，条目布局 `<root>/<key前2位>/<key>` + `<key>.json` 元数据（长度 + SHA-256）；
//! - 保留（retained）/ 固定（pinned）项不被 LRU 淘汰、不被清缓存；
//! - 只操作受控缓存目录内、非链接/目录联接的已知缓存条目与半截 `.tmp`，
//!   绝不触碰 `downloads/`、外部原片或任何不属于缓存布局的文件。

use std::sync::OnceLock;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// 单条上限：分片一般 2–8MB，超过 64MB 的多半是整片 MP4，不缓存。
pub const MAX_ENTRY_BYTES: u64 = 64 * 1024 * 1024;
pub const DEFAULT_LIMIT_MB: u64 = 1024;

static GLOBAL: OnceLock<Mutex<StreamDiskCache>> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(false);
static LIMIT_MB: AtomicU64 = AtomicU64::new(DEFAULT_LIMIT_MB);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// 纯 Rust SHA-1（NIST FIPS 180-4），用于缓存键；避免引入新 crate 影响离线锁定。
pub fn sha1_hex(data: &[u8]) -> String {
    let mut h: [u32; 5] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A82_7999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = String::with_capacity(40);
    for v in h {
        out.push_str(&format!("{v:08x}"));
    }
    out
}

pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// 缓存键：地址的 SHA-1（分片地址通常自带签名，随清单变化，直接哈希即可）。
pub fn key_of(url: &str) -> String {
    sha1_hex(url.as_bytes())
}

pub fn is_valid_key(key: &str) -> bool {
    key.len() == 40 && key.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

/// 可被转为离线副本的 Content-Type（对齐 stream_cache_io.dart::isConvertibleContentType）。
pub fn is_convertible_content_type(content_type: &str) -> bool {
    let value = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if value.is_empty()
        || value.starts_with("image/")
        || value.starts_with("audio/")
        || value.contains("mpegurl")
        || value.contains("mp2t")
        || value.contains("octet-stream")
    {
        return false;
    }
    matches!(
        value.as_str(),
        "video/mp4"
            | "video/x-matroska"
            | "video/quicktime"
            | "video/webm"
            | "video/x-msvideo"
            | "video/x-flv"
            | "video/mpeg"
            | "video/x-m4v"
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Eligibility {
    Accept { persistable: bool, reason: String },
    Skip(String),
}

/// 决定一个中继响应能否进入边播缓存。
pub fn check_eligibility(
    status: u16,
    range_requested: bool,
    content_type: &str,
    content_encoding: Option<&str>,
    length: u64,
    is_m3u8: bool,
) -> Eligibility {
    if status != 200 {
        return Eligibility::Skip("non200".into());
    }
    if range_requested {
        return Eligibility::Skip("range".into());
    }
    if is_m3u8
        || content_type.to_ascii_lowercase().contains("mpegurl")
        || content_type.to_ascii_lowercase().contains("mp2t")
    {
        return Eligibility::Skip("playlist".into());
    }
    if let Some(enc) = content_encoding {
        let e = enc.trim().to_ascii_lowercase();
        if !e.is_empty() && e != "identity" {
            return Eligibility::Skip("encoded".into());
        }
    }
    if length == 0 || length > MAX_ENTRY_BYTES {
        return Eligibility::Skip("size".into());
    }
    if is_convertible_content_type(content_type) {
        Eligibility::Accept {
            persistable: true,
            reason: String::new(),
        }
    } else {
        Eligibility::Accept {
            persistable: false,
            reason: "contentTypeNotConvertible".into(),
        }
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn parent_dir_name(path: &Path) -> String {
    path.parent()
        .and_then(|p| p.file_name())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// 条目布局：`<root>/<key前2位>/<40位小写十六进制>`。
pub fn is_cache_entry_layout(path: &Path) -> bool {
    let name = file_name(path);
    if !is_valid_key(&name) {
        return false;
    }
    parent_dir_name(path) == &name[..2]
}

/// 半截临时文件布局：`<root>/<key前2位>/<40位小写十六进制>.tmp`。
pub fn is_cache_tmp_layout(path: &Path) -> bool {
    let name = file_name(path);
    let Some(key) = name.strip_suffix(".tmp") else {
        return false;
    };
    if !is_valid_key(key) {
        return false;
    }
    parent_dir_name(path) == &key[..2]
}

#[derive(Debug, Clone)]
pub struct CacheMeta {
    pub content_type: String,
    pub length: u64,
    pub sha256: String,
    pub persistable: bool,
    pub not_persistable_reason: String,
    pub whole_resource: bool,
    pub owner: String,
    pub touched_ms: u64,
    pub pinned: bool,
    pub retained: bool,
    pub retained_owner: String,
    pub owner_uncertain: bool,
    pub local_copy: String,
}

impl CacheMeta {
    fn complete(&self) -> bool {
        self.length > 0 && self.persistable && !self.sha256.is_empty()
    }

    fn to_json(&self) -> Value {
        json!({
            "type": self.content_type.as_str(),
            "length": self.length,
            "sha256": self.sha256.as_str(),
            "persistable": self.persistable,
            "notPersistableReason": self.not_persistable_reason.as_str(),
            "wholeResource": self.whole_resource,
            "owner": self.owner.as_str(),
            "ownerUncertain": self.owner_uncertain,
            "localCopy": self.local_copy.as_str(),
            "touchedAt": self.touched_ms,
            "pinned": self.pinned,
            "retained": self.retained,
            "retainedOwner": self.retained_owner.as_str(),
        })
    }

    fn from_json(v: &Value) -> Option<Self> {
        let content_type = v.get("type")?.as_str()?.to_string();
        let length = v.get("length")?.as_u64()?;
        let sha256 = v.get("sha256").and_then(|x| x.as_str()).unwrap_or("").to_string();
        Some(Self {
            content_type,
            length,
            sha256,
            persistable: v.get("persistable").and_then(|x| x.as_bool()).unwrap_or(false),
            not_persistable_reason: v
                .get("notPersistableReason")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            whole_resource: v.get("wholeResource").and_then(|x| x.as_bool()).unwrap_or(false),
            owner: v.get("owner").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            touched_ms: v.get("touchedAt").and_then(|x| x.as_u64()).unwrap_or(0),
            pinned: v.get("pinned").and_then(|x| x.as_bool()).unwrap_or(false),
            retained: v.get("retained").and_then(|x| x.as_bool()).unwrap_or(false),
            retained_owner: v
                .get("retainedOwner")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            owner_uncertain: v.get("ownerUncertain").and_then(|x| x.as_bool()).unwrap_or(false),
            local_copy: v.get("localCopy").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        })
    }
}

#[derive(Debug, Clone)]
struct IndexEntry {
    length: u64,
    touched_ms: u64,
    content_type: String,
    sha256: String,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheEntryInfo {
    pub key: String,
    pub length: u64,
    pub content_type: String,
    pub sha256: String,
    pub persistable: bool,
    pub touched_ms: u64,
    pub pinned: bool,
    pub retained: bool,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheCompactionResult {
    pub reclaimed_bytes: u64,
    pub evicted_entries: usize,
    pub remaining_bytes: u64,
    pub limit_bytes: u64,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheInfo {
    pub enabled: bool,
    pub limit_mb: u64,
    pub limit_bytes: u64,
    pub entries: usize,
    pub bytes: u64,
    pub pinned: usize,
    pub retained: usize,
}

pub struct StreamDiskCache {
    dir: PathBuf,
    enabled: bool,
    limit_mb: u64,
    pinned: HashSet<String>,
    retained: HashMap<String, String>,
    index: HashMap<PathBuf, IndexEntry>,
    indexed: bool,
}

impl StreamDiskCache {
    pub fn new(dir: PathBuf, enabled: bool, limit_mb: u64) -> Self {
        Self {
            dir,
            enabled,
            limit_mb: limit_mb.max(1),
            pinned: HashSet::new(),
            retained: HashMap::new(),
            index: HashMap::new(),
            indexed: false,
        }
    }

    fn downloads_prefix(&self) -> PathBuf {
        self.dir.join("downloads")
    }

    fn inside_root(root: &Path, path: &Path) -> bool {
        let root = normalize_path(root);
        let target = normalize_path(path);
        if root.as_os_str().is_empty() || target.as_os_str().is_empty() {
            return false;
        }
        let r = root.to_string_lossy().to_ascii_lowercase();
        let t = target.to_string_lossy().to_ascii_lowercase();
        if r == t {
            return true;
        }
        let sep = if r.contains('\\') { '\\' } else { '/' };
        let prefix = if r.ends_with(sep) { r } else { format!("{r}{sep}") };
        t.starts_with(&prefix)
    }

    fn inside_dir(&self, path: &Path) -> bool {
        Self::inside_root(&self.dir, path)
    }

    fn is_safe_regular_file(&self, path: &Path) -> bool {
        if !self.inside_dir(path) {
            return false;
        }
        let meta = match fs::symlink_metadata(path) {
            Ok(m) => m,
            Err(_) => return false,
        };
        if !meta.file_type().is_file() {
            return false;
        }
        // 目录联接 / 符号链接解析后仍必须留在受控根内（兼容 Windows 8.3 短路径与长路径）。
        let root = fs::canonicalize(&self.dir).unwrap_or_else(|_| normalize_path(&self.dir));
        match fs::canonicalize(path) {
            Ok(real) => Self::inside_root(&root, &real),
            Err(_) => false,
        }
    }

    fn entry_path(&self, key: &str) -> PathBuf {
        self.dir.join(&key[..2]).join(key)
    }

    fn meta_path(&self, key: &str) -> PathBuf {
        let mut p = self.entry_path(key).into_os_string();
        p.push(".json");
        PathBuf::from(p)
    }

    fn tmp_path(&self, key: &str) -> PathBuf {
        let mut p = self.entry_path(key).into_os_string();
        p.push(".tmp");
        PathBuf::from(p)
    }

    fn key_of_path(path: &Path) -> String {
        file_name(path)
    }

    fn is_protected(&self, path: &Path) -> bool {
        let key = Self::key_of_path(path);
        self.pinned.contains(&key) || self.retained.contains_key(&key)
    }

    fn read_meta(&self, key: &str) -> Option<CacheMeta> {
        let text = fs::read_to_string(self.meta_path(key)).ok()?;
        let v: Value = serde_json::from_str(&text).ok()?;
        CacheMeta::from_json(&v)
    }

    fn write_meta(&self, key: &str, meta: &CacheMeta) -> Result<(), String> {
        let path = self.meta_path(key);
        let text = serde_json::to_string(&meta.to_json()).map_err(|e| e.to_string())?;
        fs::write(path, text).map_err(|e| e.to_string())
    }

    /// 启动后预热索引：只扫受控布局内的普通文件，跳过 downloads/ 与链接。
    pub fn warm_up(&mut self) {
        if self.indexed || !self.dir.exists() {
            return;
        }
        self.indexed = true;
        let downloads = self.downloads_prefix();
        let downloads_lower = downloads.to_string_lossy().to_ascii_lowercase();
        let mut stack = vec![self.dir.clone()];
        while let Some(dir) = stack.pop() {
            let entries = match fs::read_dir(&dir) {
                Ok(e) => e,
                Err(_) => continue,
            };
            for item in entries.flatten() {
                let path = item.path();
                let lower = path.to_string_lossy().to_ascii_lowercase();
                if lower == downloads_lower || lower.starts_with(&format!("{downloads_lower}/")) {
                    continue;
                }
                let ft = match fs::symlink_metadata(&path) {
                    Ok(m) => m.file_type(),
                    Err(_) => continue,
                };
                if ft.is_dir() {
                    stack.push(path);
                } else if ft.is_file() && is_cache_entry_layout(&path) && self.is_safe_regular_file(&path) {
                    let key = Self::key_of_path(&path);
                    let meta = self.read_meta(&key);
                    let length = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                    if length == 0 {
                        continue;
                    }
                    if let Some(ref m) = meta {
                        if m.pinned {
                            self.pinned.insert(key.clone());
                        }
                        if m.retained {
                            self.retained.insert(key.clone(), m.retained_owner.clone());
                        }
                    }
                    self.index.insert(
                        path.clone(),
                        IndexEntry {
                            length,
                            touched_ms: meta.as_ref().map(|m| m.touched_ms).unwrap_or(0),
                            content_type: meta
                                .as_ref()
                                .map(|m| m.content_type.clone())
                                .unwrap_or_else(|| "application/octet-stream".into()),
                            sha256: meta.as_ref().map(|m| m.sha256.clone()).unwrap_or_default(),
                        },
                    );
                }
            }
        }
    }

    fn put(&mut self, path: PathBuf, entry: IndexEntry) {
        if let Some(old) = self.index.insert(path.clone(), entry) {
            let _ = old;
        }
    }

    fn evict_for(&mut self, incoming: u64) {
        let limit = self.limit_mb.saturating_mul(1024 * 1024);
        if limit == 0 || self.bytes() + incoming <= limit {
            return;
        }
        let mut paths: Vec<PathBuf> = self
            .index
            .keys()
            .filter(|p| !self.is_protected(p))
            .cloned()
            .collect();
        paths.sort_by_key(|p| self.index.get(p).map(|e| e.touched_ms).unwrap_or(0));
        for path in paths {
            if self.bytes() + incoming <= limit {
                break;
            }
            self.delete_entry(&path);
        }
    }

    /// 删除一条已知缓存条目（含元数据），返回实际回收字节；受保护项不删。
    fn delete_entry(&mut self, path: &Path) -> u64 {
        if !is_cache_entry_layout(path) || !self.is_safe_regular_file(path) || self.is_protected(path) {
            return 0;
        }
        let key = Self::key_of_path(path);
        let mut reclaimed = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        let _ = fs::remove_file(path);
        let meta_path = self.meta_path(&key);
        if self.is_safe_regular_file(&meta_path) {
            reclaimed += fs::metadata(&meta_path).map(|m| m.len()).unwrap_or(0);
            let _ = fs::remove_file(&meta_path);
        }
        self.index.remove(path);
        reclaimed
    }

    pub fn bytes(&self) -> u64 {
        self.index.values().map(|e| e.length).sum()
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn limit_mb(&self) -> u64 {
        self.limit_mb
    }

    pub fn set_limit_mb(&mut self, limit_mb: u64) {
        self.limit_mb = limit_mb.max(1);
        if self.indexed {
            self.compress_to_quota(None, false);
        }
    }

    /// 命中缓存：校验布局、安全普通文件、长度与元数据摘要，并刷新访问时间。
    pub fn lookup(&mut self, key: &str) -> Option<(Vec<u8>, String)> {
        if !self.enabled || !is_valid_key(key) {
            return None;
        }
        self.warm_up();
        let path = self.entry_path(key);
        let meta = self.read_meta(key)?;
        let stat = fs::metadata(&path).ok()?;
        if stat.len() == 0 || stat.len() != meta.length {
            if !self.is_protected(&path) {
                self.delete_entry(&path);
            }
            return None;
        }
        if !self.is_safe_regular_file(&path) {
            return None;
        }
        let data = fs::read(&path).ok()?;
        if !meta.sha256.is_empty() && sha256_hex(&data) != meta.sha256 {
            if !self.is_protected(&path) {
                self.delete_entry(&path);
            }
            return None;
        }
        let touched = now_ms();
        self.put(
            path.clone(),
            IndexEntry {
                length: stat.len(),
                touched_ms: touched,
                content_type: meta.content_type.clone(),
                sha256: meta.sha256.clone(),
            },
        );
        // 命中是高频路径，只更新内存访问时间；元数据 touchedAt 落盘由写入/压缩承担。
        Some((data, meta.content_type))
    }

    /// 写入一条缓存：先淘汰留出空间，再写 `.tmp`、校验长度与摘要、原子改名并写元数据。
    pub fn write_entry(
        &mut self,
        key: &str,
        content_type: &str,
        bytes: &[u8],
        persistable: bool,
        not_persistable_reason: &str,
        whole_resource: bool,
        owner: &str,
    ) -> Result<(), String> {
        if !self.enabled || !is_valid_key(key) {
            return Err("cache disabled or invalid key".into());
        }
        let len = bytes.len() as u64;
        if len == 0 || len > MAX_ENTRY_BYTES {
            return Err("entry size out of range".into());
        }
        self.warm_up();
        self.evict_for(len);
        let entry = self.entry_path(key);
        let tmp = self.tmp_path(key);
        if let Some(parent) = entry.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        if tmp.exists() {
            let _ = fs::remove_file(&tmp);
        }
        fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
        let sha = sha256_hex(bytes);
        let meta = CacheMeta {
            content_type: content_type.to_string(),
            length: len,
            sha256: sha.clone(),
            persistable,
            not_persistable_reason: not_persistable_reason.to_string(),
            whole_resource,
            owner: owner.to_string(),
            touched_ms: now_ms(),
            pinned: self.pinned.contains(key),
            retained: self.retained.contains_key(key),
            retained_owner: self.retained.get(key).cloned().unwrap_or_default(),
            owner_uncertain: false,
            local_copy: String::new(),
        };
        if fs::rename(&tmp, &entry).is_err() {
            let _ = fs::remove_file(&tmp);
            return Err("cache rename failed".into());
        }
        if let Err(e) = self.write_meta(key, &meta) {
            let _ = fs::remove_file(&entry);
            return Err(e);
        }
        self.put(
            entry,
            IndexEntry {
                length: len,
                touched_ms: meta.touched_ms,
                content_type: meta.content_type,
                sha256: sha,
            },
        );
        Ok(())
    }

    pub fn pin_key(&mut self, key: &str) {
        if !is_valid_key(key) {
            return;
        }
        self.pinned.insert(key.to_string());
        if let Some(mut meta) = self.read_meta(key) {
            meta.pinned = true;
            let _ = self.write_meta(key, &meta);
        }
    }

    pub fn unpin_key(&mut self, key: &str) {
        if !is_valid_key(key) {
            return;
        }
        self.pinned.remove(key);
        if let Some(mut meta) = self.read_meta(key) {
            meta.pinned = false;
            let _ = self.write_meta(key, &meta);
        }
    }

    pub fn is_pinned(&self, key: &str) -> bool {
        self.pinned.contains(key)
    }

    pub fn retain_key(&mut self, key: &str, owner: &str) -> bool {
        if !is_valid_key(key) {
            return false;
        }
        let path = self.entry_path(key);
        if !self.is_safe_regular_file(&path) {
            return false;
        }
        self.retained.insert(key.to_string(), owner.to_string());
        if let Some(mut meta) = self.read_meta(key) {
            meta.retained = true;
            meta.retained_owner = owner.to_string();
            let _ = self.write_meta(key, &meta);
        }
        true
    }

    pub fn release_key(&mut self, key: &str) {
        if !is_valid_key(key) {
            return;
        }
        self.retained.remove(key);
        if let Some(mut meta) = self.read_meta(key) {
            meta.retained = false;
            meta.retained_owner.clear();
            let _ = self.write_meta(key, &meta);
        }
    }

    pub fn is_retained(&self, key: &str) -> bool {
        self.retained.contains_key(key)
    }

    pub fn remove_entry(&mut self, key: &str, allow_retained: bool) -> u64 {
        if !is_valid_key(key) {
            return 0;
        }
        self.warm_up();
        let path = self.entry_path(key);
        if !allow_retained && self.is_protected(&path) {
            return 0;
        }
        let was_retained = self.retained.remove(key);
        let was_pinned = self.pinned.remove(key);
        let reclaimed = self.delete_entry(&path);
        if (was_retained.is_some() || was_pinned) && reclaimed == 0 {
            // 条目已不在磁盘也要清掉保护标记
            let _ = fs::remove_file(self.meta_path(key));
        }
        reclaimed
    }

    pub fn entries(&mut self) -> Vec<CacheEntryInfo> {
        self.warm_up();
        let mut out = Vec::new();
        for path in self.index.keys() {
            let key = Self::key_of_path(path);
            if let Some(meta) = self.read_meta(&key) {
                out.push(CacheEntryInfo {
                    key: key.clone(),
                    length: meta.length,
                    content_type: meta.content_type,
                    sha256: meta.sha256,
                    persistable: meta.persistable,
                    touched_ms: meta.touched_ms,
                    pinned: self.pinned.contains(&key),
                    retained: self.retained.contains_key(&key),
                });
            }
        }
        out.sort_by(|a, b| b.touched_ms.cmp(&a.touched_ms));
        out
    }

    /// 带成员归属 / 转换资格 / 本地副本引用的完整条目视图（对齐上游 StreamCacheEntryInfo）。
    pub fn scoped_entries(&mut self) -> Vec<Value> {
        self.warm_up();
        let mut out = Vec::new();
        for path in self.index.keys() {
            let key = Self::key_of_path(path);
            let Some(meta) = self.read_meta(&key) else { continue };
            let convertible = meta.complete()
                && meta.persistable
                && meta.whole_resource
                && meta.local_copy.is_empty()
                && !meta.owner_uncertain
                && is_convertible_content_type(&meta.content_type);
            out.push(json!({
                "key": key,
                "filePath": path.to_string_lossy(),
                "sizeBytes": meta.length,
                "lastUsedAtMs": meta.touched_ms,
                "contentType": meta.content_type,
                "sha256": meta.sha256,
                "complete": meta.complete(),
                "persistable": meta.persistable,
                "notPersistableReason": meta.not_persistable_reason,
                "retained": self.retained.contains_key(&key),
                "pinned": self.pinned.contains(&key),
                "convertible": convertible,
                "wholeResource": meta.whole_resource,
                "owner": meta.owner,
                "ownerUncertain": meta.owner_uncertain,
                "hasLocalCopy": !meta.local_copy.is_empty(),
                "localCopy": meta.local_copy,
            }));
        }
        out.sort_by(|a, b| b["lastUsedAtMs"].as_u64().cmp(&a["lastUsedAtMs"].as_u64()));
        out
    }

    pub fn set_owner(&mut self, key: &str, owner: &str, uncertain: bool) -> bool {
        if !is_valid_key(key) { return false; }
        let Some(mut meta) = self.read_meta(key) else { return false };
        meta.owner = owner.to_string();
        meta.owner_uncertain = uncertain;
        self.write_meta(key, &meta).is_ok()
    }

    pub fn set_local_copy(&mut self, key: &str, local_copy: &str) -> bool {
        if !is_valid_key(key) { return false; }
        let Some(mut meta) = self.read_meta(key) else { return false };
        meta.local_copy = local_copy.to_string();
        self.write_meta(key, &meta).is_ok()
    }

    pub fn entry_file(&self, key: &str) -> Option<PathBuf> {
        if !is_valid_key(key) { return None; }
        let p = self.entry_path(key);
        p.is_file().then_some(p)
    }

    /// 旧版本元数据迁移：无 owner 字段的旧条目标记 `ownerUncertain`，保守不跨成员展示。
    pub fn migrate_legacy_metadata(&mut self) -> usize {
        self.warm_up();
        let mut changed = 0usize;
        for path in self.index.keys() {
            let key = Self::key_of_path(path);
            let Some(mut meta) = self.read_meta(&key) else { continue };
            if meta.owner.is_empty() && !meta.owner_uncertain {
                meta.owner_uncertain = true;
                if self.write_meta(&key, &meta).is_ok() { changed += 1; }
            }
        }
        changed
    }

    pub fn info(&mut self) -> CacheInfo {
        self.warm_up();
        CacheInfo {
            enabled: self.enabled,
            limit_mb: self.limit_mb,
            limit_bytes: self.limit_mb.saturating_mul(1024 * 1024),
            entries: self.index.len(),
            bytes: self.bytes(),
            pinned: self.pinned.len(),
            retained: self.retained.len(),
        }
    }

    /// 压缩到配额上限，按最久未使用顺序淘汰；返回实际回收字节与条目数。
    pub fn compress_to_quota(
        &mut self,
        quota_mb: Option<u64>,
        include_retained: bool,
    ) -> CacheCompactionResult {
        let limit_bytes = quota_mb.unwrap_or(self.limit_mb).saturating_mul(1024 * 1024);
        if !self.dir.exists() {
            return CacheCompactionResult {
                reclaimed_bytes: 0,
                evicted_entries: 0,
                remaining_bytes: 0,
                limit_bytes,
            };
        }
        self.compress_to_bytes(limit_bytes, include_retained)
    }

    /// 按字节上限压缩（供配额管理与单测直接验证 LRU / 保护语义）。
    pub fn compress_to_bytes(&mut self, limit_bytes: u64, include_retained: bool) -> CacheCompactionResult {
        self.warm_up();
        let mut reclaimed = 0u64;
        let mut evicted = 0usize;
        if limit_bytes > 0 {
            let mut candidates: Vec<PathBuf> = self
                .index
                .keys()
                .filter(|p| {
                    let key = Self::key_of_path(p);
                    if self.pinned.contains(&key) {
                        return false;
                    }
                    if self.retained.contains_key(&key) && !include_retained {
                        return false;
                    }
                    true
                })
                .cloned()
                .collect();
            candidates.sort_by_key(|p| self.index.get(p).map(|e| e.touched_ms).unwrap_or(0));
            for path in candidates {
                if self.bytes() <= limit_bytes {
                    break;
                }
                let key = Self::key_of_path(&path);
                reclaimed += self.delete_entry(&path);
                evicted += 1;
                if include_retained {
                    self.retained.remove(&key);
                }
            }
        }
        CacheCompactionResult {
            reclaimed_bytes: reclaimed,
            evicted_entries: evicted,
            remaining_bytes: self.bytes(),
            limit_bytes,
        }
    }

    /// 清缓存：只删除已知且未受保护的条目与遗留 `.tmp`，不触碰 downloads/ 与外部文件。
    pub fn clear_with_result(&mut self, include_retained: bool) -> u64 {
        if !self.dir.exists() {
            return 0;
        }
        self.warm_up();
        let targets: Vec<(PathBuf, String)> = self
            .index
            .keys()
            .filter(|p| {
                let key = Self::key_of_path(p);
                if self.pinned.contains(&key) {
                    return false;
                }
                if self.retained.contains_key(&key) && !include_retained {
                    return false;
                }
                true
            })
            .map(|p| (p.clone(), Self::key_of_path(p)))
            .collect();
        let mut reclaimed = 0u64;
        for (path, key) in targets {
            reclaimed += self.delete_entry(&path);
            if include_retained {
                self.retained.remove(&key);
            }
        }
        // 清理半截 .tmp（仅缓存分片临时文件，不跟随链接，不碰 downloads/）。
        let mut stack = vec![self.dir.clone()];
        let downloads = self.downloads_prefix();
        let downloads_lower = downloads.to_string_lossy().to_ascii_lowercase();
        while let Some(dir) = stack.pop() {
            let entries = match fs::read_dir(&dir) {
                Ok(e) => e,
                Err(_) => continue,
            };
            for item in entries.flatten() {
                let path = item.path();
                let lower = path.to_string_lossy().to_ascii_lowercase();
                if lower == downloads_lower || lower.starts_with(&format!("{downloads_lower}/")) {
                    continue;
                }
                if let Ok(ft) = fs::symlink_metadata(&path) {
                    if ft.is_dir() {
                        stack.push(path);
                    } else if ft.is_file() && is_cache_tmp_layout(&path) && self.is_safe_regular_file(&path) {
                        reclaimed += ft.len();
                        let _ = fs::remove_file(&path);
                    }
                }
            }
        }
        reclaimed
    }
}

/// 规范化路径（不要求路径已存在，消解 `.` / `..` 与 Windows `\\?\` 扩展前缀）。
fn normalize_path(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let sep = if cfg!(windows) { '\\' } else { '/' };
    let unified = if sep == '\\' { stripped.replace('/', "\\") } else { stripped.replace('\\', "/") };
    let mut out = PathBuf::new();
    for comp in Path::new(&unified).components() {
        match comp {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 全局实例（供中继与命令共享）
// ---------------------------------------------------------------------------

pub fn init(data_dir: PathBuf, enabled: bool, limit_mb: u64) {
    let mut cache = StreamDiskCache::new(data_dir.join("cache").join("stream"), enabled, limit_mb);
    cache.warm_up();
    ENABLED.store(enabled, Ordering::Relaxed);
    LIMIT_MB.store(limit_mb.max(1), Ordering::Relaxed);
    let _ = GLOBAL.set(Mutex::new(cache));
}

fn global() -> Option<&'static Mutex<StreamDiskCache>> {
    GLOBAL.get()
}

pub fn configure(enabled: bool, limit_mb: u64) {
    ENABLED.store(enabled, Ordering::Relaxed);
    LIMIT_MB.store(limit_mb.max(1), Ordering::Relaxed);
    if let Some(g) = global() {
        if let Ok(mut c) = g.lock() {
            c.set_enabled(enabled);
            c.set_limit_mb(limit_mb);
        }
    }
}

pub fn is_enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn limit_mb() -> u64 {
    LIMIT_MB.load(Ordering::Relaxed)
}

pub fn lookup(key: &str) -> Option<(Vec<u8>, String)> {
    global()?.lock().ok()?.lookup(key)
}

pub fn store_response(
    url: &str,
    content_type: &str,
    bytes: &[u8],
    persistable: bool,
    not_persistable_reason: &str,
    whole_resource: bool,
) -> Result<(), String> {
    let key = key_of(url);
    global()
        .ok_or_else(|| "stream cache not initialized".to_string())?
        .lock()
        .map_err(|e| e.to_string())?
        .write_entry(
            &key,
            content_type,
            bytes,
            persistable,
            not_persistable_reason,
            whole_resource,
            "",
        )
}

pub fn info() -> CacheInfo {
    match global() {
        Some(g) => g.lock().map(|mut c| c.info()).unwrap_or(CacheInfo {
            enabled: is_enabled(),
            limit_mb: limit_mb(),
            limit_bytes: limit_mb().saturating_mul(1024 * 1024),
            entries: 0,
            bytes: 0,
            pinned: 0,
            retained: 0,
        }),
        None => CacheInfo {
            enabled: is_enabled(),
            limit_mb: limit_mb(),
            limit_bytes: limit_mb().saturating_mul(1024 * 1024),
            entries: 0,
            bytes: 0,
            pinned: 0,
            retained: 0,
        },
    }
}

pub fn entries() -> Vec<CacheEntryInfo> {
    global().and_then(|g| g.lock().ok()).map(|mut c| c.entries()).unwrap_or_default()
}

pub fn clear(include_retained: bool) -> u64 {
    global()
        .and_then(|g| g.lock().ok())
        .map(|mut c| c.clear_with_result(include_retained))
        .unwrap_or(0)
}

pub fn compress(quota_mb: Option<u64>, include_retained: bool) -> CacheCompactionResult {
    global()
        .and_then(|g| g.lock().ok())
        .map(|mut c| c.compress_to_quota(quota_mb, include_retained))
        .unwrap_or(CacheCompactionResult {
            reclaimed_bytes: 0,
            evicted_entries: 0,
            remaining_bytes: 0,
            limit_bytes: quota_mb.unwrap_or(limit_mb()).saturating_mul(1024 * 1024),
        })
}

pub fn pin(key: &str, pinned: bool, retained: bool) -> bool {
    let Some(g) = global() else { return false };
    let Ok(mut c) = g.lock() else { return false };
    if !is_valid_key(key) {
        return false;
    }
    if pinned {
        c.pin_key(key);
    } else {
        c.unpin_key(key);
    }
    if retained {
        c.retain_key(key, "")
    } else {
        c.release_key(key);
        true
    }
}

pub fn scoped_entries() -> Vec<Value> {
    global().and_then(|g| g.lock().ok()).map(|mut c| c.scoped_entries()).unwrap_or_default()
}

pub fn set_owner(key: &str, owner: &str, uncertain: bool) -> bool {
    global().and_then(|g| g.lock().ok()).map(|mut c| c.set_owner(key, owner, uncertain)).unwrap_or(false)
}

pub fn set_local_copy(key: &str, local_copy: &str) -> bool {
    global().and_then(|g| g.lock().ok()).map(|mut c| c.set_local_copy(key, local_copy)).unwrap_or(false)
}

pub fn entry_file(key: &str) -> Option<PathBuf> {
    global().and_then(|g| g.lock().ok()).and_then(|c| c.entry_file(key))
}

pub fn migrate_legacy_metadata() -> usize {
    global().and_then(|g| g.lock().ok()).map(|mut c| c.migrate_legacy_metadata()).unwrap_or(0)
}

pub fn remove_by_key(key: &str, allow_retained: bool) -> u64 {
    global().and_then(|g| g.lock().ok()).map(|mut c| c.remove_entry(key, allow_retained)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha1_nist_vectors() {
        assert_eq!(sha1_hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            sha1_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "84983e441c3bd26ebaae4aa1f95129e5e54670f1"
        );
    }

    #[test]
    fn eligibility_rules() {
        assert_eq!(
            check_eligibility(200, false, "video/mp4", None, 1024, false),
            Eligibility::Accept { persistable: true, reason: String::new() }
        );
        assert_eq!(check_eligibility(206, true, "video/mp4", None, 1024, false), Eligibility::Skip("non200".into()));
        assert_eq!(check_eligibility(200, true, "video/mp4", None, 1024, false), Eligibility::Skip("range".into()));
        assert_eq!(check_eligibility(200, false, "application/vnd.apple.mpegurl", None, 1024, false), Eligibility::Skip("playlist".into()));
        assert_eq!(check_eligibility(200, false, "video/mp4", Some("gzip"), 1024, false), Eligibility::Skip("encoded".into()));
        assert_eq!(check_eligibility(200, false, "video/mp4", None, MAX_ENTRY_BYTES + 1, false), Eligibility::Skip("size".into()));
        assert_eq!(
            check_eligibility(200, false, "application/octet-stream", None, 1024, false),
            Eligibility::Accept { persistable: false, reason: "contentTypeNotConvertible".into() }
        );
    }

    #[test]
    fn layouts_and_roundtrip() {
        let tmp = std::env::temp_dir().join(format!("misatv_stream_cache_test_{}", now_ms()));
        let cache_dir = tmp.join("cache").join("stream");
        let downloads = cache_dir.join("downloads");
        fs::create_dir_all(&downloads).unwrap();
        fs::write(downloads.join("keep.mp4"), b"do not delete").unwrap();
        let mut c = StreamDiskCache::new(cache_dir.clone(), true, 1);
        let key = key_of("https://example.com/seg1.ts");
        assert_eq!(c.write_entry(&key, "video/mp2t", b"hello-cache-payload", false, "", false, ""), Ok(()));
        let (data, ct) = c.lookup(&key).unwrap();
        assert_eq!(data, b"hello-cache-payload");
        assert_eq!(ct, "video/mp2t");
        assert!(is_cache_entry_layout(&c.entry_path(&key)));
        assert!(is_cache_tmp_layout(&c.tmp_path(&key)));
        let expect_reclaimed = 18 + fs::metadata(c.meta_path(&key)).unwrap().len();
        assert!(c.clear_with_result(false) >= expect_reclaimed);
        assert!(!c.entry_path(&key).exists());
        assert_eq!(fs::read(downloads.join("keep.mp4")).unwrap(), b"do not delete");
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn quota_and_protection() {
        let tmp = std::env::temp_dir().join(format!("misatv_stream_cache_quota_{}", now_ms()));
        let cache_dir = tmp.join("cache").join("stream");
        let mut c = StreamDiskCache::new(cache_dir, true, 1);
        let k1 = key_of("https://example.com/a.ts");
        let k2 = key_of("https://example.com/b.ts");
        c.write_entry(&k1, "video/mp2t", &vec![1u8; 100], false, "", false, "").unwrap();
        c.pin_key(&k1);
        c.write_entry(&k2, "video/mp2t", &vec![2u8; 100], false, "", false, "").unwrap();
        assert!(c.lookup(&k1).is_some());
        assert!(c.lookup(&k2).is_some());
        let res = c.compress_to_bytes(50, false);
        assert_eq!(res.evicted_entries, 1);
        assert!(c.lookup(&k1).is_some());
        assert!(c.lookup(&k2).is_none());
        let _ = fs::remove_dir_all(tmp);
    }
}
