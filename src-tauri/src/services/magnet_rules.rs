//! 磁力/BT 纯函数层（对齐上游 `services/torrent/magnet.dart`）。
//!
//! 负责 infoHash 归一（40 hex / 32 base32 → 40 小写 hex）、magnet URI 解析、
//! 公共 tracker 追加、种子内文件偏移累加与选片、内置播放器容器判定、
//! aria2 bitfield 的 MSB-first piece 门控，以及 `/bt/<hash>/<index>` 路由。

use serde_json::{json, Value};

/// 兜底公共 tracker（仅在磁力自带 tracker 之外追加缺失项）。
pub const PUBLIC_TRACKERS: &[&str] = &[
    "udp://tracker.opentrackr.org:1337/announce",
    "udp://open.tracker.cl:1337/announce",
    "udp://tracker.openbittorrent.com:6969/announce",
    "udp://opentracker.i2p.rocks:6969/announce",
    "udp://explodie.org:6969/announce",
    "udp://tracker.torrent.eu.org:451/announce",
];

const VIDEO_EXTS: &[&str] = &[
    "mp4", "m4v", "mkv", "avi", "mov", "wmv", "flv", "ts", "m2ts", "webm", "rmvb", "rm", "mpg",
    "mpeg", "vob", "3gp",
];

const WEB_PLAYABLE_EXTS: &[&str] = &["mp4", "m4v", "webm"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MagnetInfo {
    pub raw: String,
    pub info_hash: String,
    pub display_name: String,
    pub trackers: Vec<String>,
}

fn base32_to_hex(b32: &str) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut bits = String::with_capacity(160);
    for b in b32.bytes() {
        let Some(v) = ALPHABET.iter().position(|&c| c == b) else {
            return String::new();
        };
        bits.push_str(&format!("{:05b}", v));
    }
    if bits.len() < 160 {
        return String::new();
    }
    let mut hex = String::with_capacity(40);
    for chunk in bits.as_bytes().chunks(4) {
        let s: String = chunk.iter().map(|&c| c as char).collect();
        let Ok(n) = u8::from_str_radix(&s, 2) else {
            return String::new();
        };
        hex.push_str(&format!("{n:01x}"));
    }
    hex
}

/// 40 位 hex 或 32 位 base32 → 40 位小写 hex；非法返回空串。
pub fn normalize_btih(raw: &str) -> String {
    let s = raw.trim();
    if s.len() == 40 && s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return s.to_ascii_lowercase();
    }
    if s.len() == 32
        && s.bytes()
            .all(|c| (b'A'..=b'Z').contains(&c) || (b'2'..=b'7').contains(&c))
    {
        let hex = base32_to_hex(&s.to_ascii_uppercase());
        if hex.len() == 40 {
            return hex;
        }
    }
    String::new()
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(a), Some(b)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push(a * 16 + b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// 解析 magnet URI；非法（非 magnet / 缺 btih / 哈希非法）返回 None。
pub fn parse_magnet_info(uri: &str) -> Option<MagnetInfo> {
    let raw = uri.trim();
    if !raw.to_ascii_lowercase().starts_with("magnet:?") {
        return None;
    }
    let query = &raw[raw.find('?')? + 1..];
    let mut info_hash = String::new();
    let mut display_name = String::new();
    let mut trackers: Vec<String> = Vec::new();
    for part in query.split('&') {
        if part.is_empty() {
            continue;
        }
        let (k, v) = match part.split_once('=') {
            Some(p) => p,
            None => (part, ""),
        };
        let k = k.to_ascii_lowercase();
        if k == "xt" && info_hash.is_empty() {
            let decoded = percent_decode(v);
            if decoded.to_ascii_lowercase().starts_with("urn:btih:") {
                info_hash = normalize_btih(&decoded["urn:btih:".len()..]);
            }
        } else if k == "tr" {
            let t = percent_decode(v).trim().to_string();
            if !t.is_empty() && !trackers.contains(&t) {
                trackers.push(t);
            }
        } else if k == "dn" && display_name.is_empty() {
            display_name = percent_decode(v).trim().to_string();
        }
    }
    if info_hash.is_empty() {
        return None;
    }
    Some(MagnetInfo {
        raw: raw.to_string(),
        info_hash,
        display_name,
        trackers,
    })
}

/// 追加缺失的公共 tracker，保留原参数顺序与其它参数。
pub fn with_trackers(magnet: &str, extra: &[String]) -> String {
    let Some(info) = parse_magnet_info(magnet) else {
        return magnet.to_string();
    };
    let add: Vec<&str> = extra
        .iter()
        .map(|s| s.as_str())
        .filter(|t| !t.is_empty() && !info.trackers.iter().any(|x| x == t))
        .collect();
    if add.is_empty() {
        return magnet.to_string();
    }
    let sep = if magnet.contains('?') { '&' } else { '?' };
    let mut out = magnet.to_string();
    out.push(sep);
    for (i, t) in add.iter().enumerate() {
        if i > 0 {
            out.push('&');
        }
        out.push_str("tr=");
        out.push_str(&percent_encode(t));
    }
    out
}

fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct TorrentFile {
    pub index: u64,
    pub path: String,
    pub length: u64,
    pub offset: u64,
}

/// 按 aria2 `getFiles` 顺序累加 torrent 内偏移（padding 文件同样占位）。
pub fn with_torrent_offsets(files: &[Value]) -> Vec<TorrentFile> {
    let mut offset = 0u64;
    let mut out = Vec::with_capacity(files.len());
    for (i, f) in files.iter().enumerate() {
        let length = f.get("length").and_then(Value::as_u64).unwrap_or(0);
        let path = f.get("path").and_then(Value::as_str).unwrap_or("").to_string();
        let index = f.get("index").and_then(Value::as_u64).unwrap_or((i + 1) as u64);
        out.push(TorrentFile {
            index,
            path,
            length,
            offset,
        });
        offset = offset.saturating_add(length);
    }
    out
}

pub fn ext_of(name: &str) -> String {
    let base = name.rsplit(['\\', '/']).next().unwrap_or(name);
    let Some(dot) = base.rfind('.') else {
        return String::new();
    };
    if dot == 0 || dot + 1 >= base.len() {
        return String::new();
    }
    base[dot + 1..].to_ascii_lowercase()
}

pub fn stem_key(name: &str) -> String {
    let base = name.rsplit(['\\', '/']).next().unwrap_or(name);
    let ext = ext_of(base);
    let no_ext = if ext.is_empty() {
        base
    } else {
        &base[..base.len() - ext.len() - 1]
    };
    no_ext
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || ('\u{4e00}'..='\u{9fff}').contains(c))
        .flat_map(|c| c.to_lowercase())
        .collect()
}

pub fn is_video_file(name: &str) -> bool {
    VIDEO_EXTS.contains(&ext_of(name).as_str())
}

/// 先按集名线索匹配，其次取体积最大的正片。
pub fn pick_video_file(files: &[TorrentFile], prefer_name: &str) -> Option<TorrentFile> {
    let mut videos: Vec<&TorrentFile> = files
        .iter()
        .filter(|f| f.length > 0 && is_video_file(&f.path))
        .collect();
    if videos.is_empty() {
        return None;
    }
    let hint = stem_key(prefer_name);
    if !hint.is_empty() {
        for f in &videos {
            let key = stem_key(&f.path);
            if !key.is_empty() && (key.contains(&hint) || hint.contains(&key)) {
                return Some((*f).clone());
            }
        }
    }
    videos.sort_by(|a, b| b.length.cmp(&a.length));
    videos.first().map(|f| (*f).clone())
}

/// 不能交给内置播放器直连时返回人话原因；None 表示可播。
pub fn web_play_block_reason(name: &str) -> Option<String> {
    let ext = ext_of(name);
    if !WEB_PLAYABLE_EXTS.contains(&ext.as_str()) {
        return Some(format!(
            "{} 容器内置播放器不支持",
            if ext.is_empty() { "未知".to_string() } else { ext.to_ascii_uppercase() }
        ));
    }
    let base = name.rsplit(['\\', '/']).next().unwrap_or(name).to_ascii_lowercase();
    let bytes = base.as_bytes();
    let hevc = ["hevc", "x265", "h265", "h.265"];
    for needle in hevc {
        for (i, _) in bytes.iter().enumerate() {
            if !base[i..].starts_with(needle) {
                continue;
            }
            let before = if i == 0 { ' ' } else { bytes[i - 1] as char };
            let after = bytes.get(i + needle.len()).copied().unwrap_or(b' ') as char;
            if !before.is_ascii_alphanumeric() && !after.is_ascii_alphanumeric() {
                return Some("HEVC（H.265）编码内置播放器多数环境不支持".to_string());
            }
        }
    }
    None
}

/// aria2 bitfield 为 hex 串，位序 MSB-first（`mask = 128 >> (index % 8)`）。
pub fn is_piece_set(hex: &str, piece: u64) -> bool {
    let idx = (piece >> 2) as usize;
    let Some(ch) = hex.as_bytes().get(idx) else {
        return false;
    };
    let Some(nibble) = hex_val(*ch) else {
        return false;
    };
    ((nibble >> (3 - (piece & 3))) & 1) == 1
}

pub fn is_piece_range_set(hex: &str, first: u64, last: u64) -> bool {
    if last < first {
        return true;
    }
    (first..=last).all(|i| is_piece_set(hex, i))
}

pub fn pieces_for_byte_range(
    file_offset: u64,
    piece_length: u64,
    start: u64,
    end: u64,
) -> (u64, u64) {
    if piece_length == 0 {
        return (0, 0);
    }
    let abs_start = file_offset.saturating_add(start);
    let abs_end = file_offset.saturating_add(end);
    (abs_start / piece_length, abs_end / piece_length)
}

/// 解析 `/bt/<40hex>/<index>`；非法返回 None。
pub fn parse_bt_route(pathname: &str) -> Option<(String, u64)> {
    let path = pathname.trim().trim_end_matches('/');
    let rest = path.strip_prefix("/bt/")?;
    let (hash, idx) = rest.split_once('/')?;
    if hash.len() != 40 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    if idx.is_empty() || idx.len() > 6 || !idx.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let index: u64 = idx.parse().ok()?;
    if index == 0 {
        return None;
    }
    Some((hash.to_ascii_lowercase(), index))
}

pub fn bt_stream_url(player_base: &str, info_hash: &str, file_index: u64) -> String {
    format!(
        "{}/bt/{}/{}",
        player_base.trim().trim_end_matches('/'),
        info_hash.to_ascii_lowercase(),
        file_index
    )
}

/// 统一命令入口：`action` 为 parse / normalizeBtih / withTrackers / offsets /
/// pickFile / blockReason / pieceSet / pieceRange / route / streamUrl。
/// 上游 `magnetKey`：磁力链 infoHash，解析失败返回空串。
pub fn magnet_key(magnet: &str) -> String {
    parse_magnet_info(magnet).map(|i| i.info_hash).unwrap_or_default()
}

/// 上游 `firstFollowedBy`：aria2 1.37 返回数组，早期版本返回字符串，兼容取首个非空。
pub fn first_followed_by(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Array(list)) => list
            .iter()
            .find_map(|v| v.as_str().map(str::trim).filter(|s| !s.is_empty()))
            .unwrap_or("")
            .to_string(),
        _ => String::new(),
    }
}

pub fn handle(args: &Value) -> Value {
    let action = args.get("action").and_then(Value::as_str).unwrap_or("");
    match action {
        "magnetKey" => json!({ "key": magnet_key(args.get("magnet").and_then(Value::as_str).unwrap_or("")) }),
        "firstFollowedBy" => json!({ "url": first_followed_by(args.get("value")) }),
        "normalizeBtih" => {
            json!({ "hash": normalize_btih(args.get("hash").and_then(Value::as_str).unwrap_or("")) })
        }
        "parse" => {
            let uri = args.get("magnet").and_then(Value::as_str).unwrap_or("");
            match parse_magnet_info(uri) {
                Some(info) => json!({
                    "infoHash": info.info_hash,
                    "displayName": info.display_name,
                    "trackers": info.trackers,
                    "key": info.info_hash,
                }),
                None => json!({ "infoHash": "", "displayName": "", "trackers": [], "key": "" }),
            }
        }
        "withTrackers" => {
            let magnet = args.get("magnet").and_then(Value::as_str).unwrap_or("");
            let extra: Vec<String> = args
                .get("extra")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(|s| s.to_string())
                        .collect()
                })
                .unwrap_or_else(|| PUBLIC_TRACKERS.iter().map(|s| s.to_string()).collect());
            json!({ "magnet": with_trackers(magnet, &extra) })
        }
        "offsets" => {
            let files = args.get("files").and_then(Value::as_array).cloned().unwrap_or_default();
            let out: Vec<Value> = with_torrent_offsets(&files)
                .into_iter()
                .map(|f| json!({ "index": f.index, "path": f.path, "length": f.length, "offset": f.offset }))
                .collect();
            json!({ "files": out })
        }
        "pickFile" => {
            let files = args.get("files").and_then(Value::as_array).cloned().unwrap_or_default();
            let prefer = args.get("preferName").and_then(Value::as_str).unwrap_or("");
            match pick_video_file(&with_torrent_offsets(&files), prefer) {
                Some(f) => json!({ "index": f.index, "path": f.path, "length": f.length, "offset": f.offset }),
                None => Value::Null,
            }
        }
        "blockReason" => {
            let name = args.get("name").and_then(Value::as_str).unwrap_or("");
            json!({ "reason": web_play_block_reason(name) })
        }
        "pieceSet" => {
            let hex = args.get("bitfield").and_then(Value::as_str).unwrap_or("");
            let piece = args.get("piece").and_then(Value::as_u64).unwrap_or(0);
            json!({ "covered": is_piece_set(hex, piece) })
        }
        "pieceRange" => {
            let hex = args.get("bitfield").and_then(Value::as_str).unwrap_or("");
            let first = args.get("first").and_then(Value::as_u64).unwrap_or(0);
            let last = args.get("last").and_then(Value::as_u64).unwrap_or(0);
            json!({ "covered": is_piece_range_set(hex, first, last) })
        }
        "route" => match parse_bt_route(args.get("pathname").and_then(Value::as_str).unwrap_or("")) {
            Some((hash, index)) => json!({ "infoHash": hash, "fileIndex": index }),
            None => Value::Null,
        },
        "streamUrl" => {
            let base = args.get("playerBase").and_then(Value::as_str).unwrap_or("");
            let hash = args.get("infoHash").and_then(Value::as_str).unwrap_or("");
            let index = args.get("fileIndex").and_then(Value::as_u64).unwrap_or(0);
            json!({ "url": bt_stream_url(base, hash, index) })
        }
        _ => json!({ "error": "unknown magnet action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_btih_accepts_hex_and_base32() {
        let hex = "0123456789abcdef0123456789abcdef01234567";
        assert_eq!(normalize_btih(&hex.to_ascii_uppercase()), hex);
        // 20 zero bytes → base32 32 个 A
        assert_eq!(normalize_btih("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"), "0".repeat(40));
        assert_eq!(normalize_btih("invalid"), "");
    }

    #[test]
    fn parses_magnet_and_appends_public_trackers() {
        let m = "magnet:?xt=urn:btih:JZFQ7HU3VPCBXUKZQRPXEXY2DNFVCOXG&dn=Demo%20Movie&tr=udp://a:1337/announce";
        let info = parse_magnet_info(m).unwrap();
        assert_eq!(info.info_hash.len(), 40);
        assert_eq!(info.display_name, "Demo Movie");
        assert_eq!(info.trackers.len(), 1);
        let with = with_trackers(m, &["udp://a:1337/announce".into(), "udp://b:1337/announce".into()]);
        assert_eq!(with.matches("udp://a:1337/announce").count(), 1);
        assert!(with.contains("tr=udp%3A%2F%2Fb%3A1337%2Fannounce"));
    }

    #[test]
    fn offsets_and_pick_video_file() {
        let files = json!([
            {"index": 1, "path": "readme.nfo", "length": 100},
            {"index": 2, "path": "Show/E03.mkv", "length": 500},
            {"index": 3, "path": "Show/E05.mp4", "length": 400}
        ]);
        let arr = files.as_array().unwrap();
        let list = with_torrent_offsets(arr);
        assert_eq!(list[1].offset, 100);
        assert_eq!(list[2].offset, 600);
        let picked = pick_video_file(&list, "第03集").unwrap();
        assert_eq!(picked.index, 2);
        assert_eq!(ext_of("a/b/EP01.MKV"), "mkv");
        assert_eq!(stem_key("a/b/EP01.MKV"), "ep01");
    }

    #[test]
    fn web_play_block_reason_distinguishes_hevc() {
        assert_eq!(web_play_block_reason("movie.mp4"), None);
        assert!(web_play_block_reason("movie.mkv").unwrap().contains("MKV"));
        assert!(web_play_block_reason("movie.x265.mp4").unwrap().contains("HEVC"));
    }

    #[test]
    fn bitfield_and_bt_route() {
        // nibble 8 = 1000 → piece 0 covered, piece 1 not
        assert!(is_piece_set("80", 0));
        assert!(!is_piece_set("80", 1));
        assert!(is_piece_range_set("f0", 0, 3));
        assert!(!is_piece_range_set("f0", 0, 4));
        assert_eq!(pieces_for_byte_range(100, 256, 10, 300), (0, 1));
        let hash = "a".repeat(40);
        assert_eq!(
            parse_bt_route(&format!("/bt/{hash}/2/")),
            Some((hash.clone(), 2))
        );
        assert_eq!(parse_bt_route("/bt/short/1"), None);
        assert!(bt_stream_url("http://127.0.0.1:9978/", &hash, 2).ends_with("/bt/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/2"));
    }

    #[test]
    fn magnet_key_and_first_followed_by() {
        let hash = "a".repeat(40);
        assert_eq!(magnet_key(&format!("magnet:?xt=urn:btih:{hash}&dn=test")), hash);
        assert_eq!(magnet_key("not a magnet"), "");
        assert_eq!(first_followed_by(Some(&json!("http://a.b/1"))), "http://a.b/1");
        assert_eq!(first_followed_by(Some(&json!(["", "http://a.b/2", "http://a.b/3"]))), "http://a.b/2");
    }
}
