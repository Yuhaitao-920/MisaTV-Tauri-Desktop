//! 直播 EPG（XMLTV）加载与缓存：对齐上游 `lib/services/epg_service.dart` + `lib/services/epg.dart`。
//!
//! 规则对齐 FongMi/TV `EpgParser.refreshReason`：文件缺失 / 非当天 / 超过 6 小时才回源；
//! 回源失败时退回旧缓存，不阻断直播播放。只保留最近 7 天到未来 1 天的节目，
//! 避免整份 XMLTV 常驻内存。

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// 单档节目（时间已换算成 epoch 毫秒，start / end 是 HH:mm）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EpgProgram {
    pub title: String,
    pub start: String,
    pub end: String,
    pub start_time: i64,
    pub end_time: i64,
}

/// 当前 / 下一档节目（UI 直接按频道键查询）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EpgEntry {
    pub current: Option<EpgProgram>,
    pub next: Option<EpgProgram>,
}

/// 旧版 epg_fetch / epg_parse 命令的返回结构（保持向后兼容）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Programme {
    pub channel: String,
    pub title: String,
    #[serde(default)]
    pub start: String,
    #[serde(default)]
    pub stop: String,
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub category: String,
}

#[derive(Debug, Clone, Default)]
pub struct EpgChannelRef {
    pub tvg_id: String,
    pub tvg_name: String,
    pub name: String,
    pub epg: String,
}

impl EpgChannelRef {
    pub fn from_live(channel: &crate::models::LiveChannel) -> Self {
        Self {
            tvg_id: channel.tvg_id.clone(),
            tvg_name: channel.tvg_name.clone(),
            name: channel.name.clone(),
            epg: channel.epg.clone(),
        }
    }

    pub fn keys(&self) -> [&str; 3] {
        [self.tvg_id.as_str(), self.tvg_name.as_str(), self.name.as_str()]
    }

    pub fn has_key(&self) -> bool {
        !self.tvg_id.is_empty() || !self.tvg_name.is_empty() || !self.name.is_empty()
    }
}

#[derive(Debug, Clone, Default)]
pub struct XmltvChannel {
    pub id: String,
    pub names: Vec<String>,
    pub icon: String,
}

#[derive(Debug, Clone, Default)]
pub struct XmltvProgramme {
    pub channel: String,
    pub start: String,
    pub stop: String,
    pub title: String,
}

#[derive(Debug, Clone, Default)]
pub struct ParsedXmltv {
    pub channels: Vec<XmltvChannel>,
    pub programmes: Vec<XmltvProgramme>,
}

const CACHE_TTL_MS: i64 = 6 * 3600 * 1000;
const FETCH_TIMEOUT_MS: u64 = 30_000;

struct CachedText {
    at_ms: i64,
    text: String,
}

static MEMORY_CACHE: Mutex<Option<HashMap<String, CachedText>>> = Mutex::new(None);

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// `+0800` / `+08:00` / `Z` / `+08` → 分钟偏移；不匹配返回 None。
pub fn parse_tz_offset(offset: &str) -> Option<i32> {
    let s = offset.trim();
    if s.eq_ignore_ascii_case("Z") {
        return Some(0);
    }
    let bytes = s.as_bytes();
    if bytes.len() < 3 || (bytes[0] != b'+' && bytes[0] != b'-') {
        return None;
    }
    let sign = if bytes[0] == b'-' { -1 } else { 1 };
    let rest = s[1..].replace(':', "");
    if rest.len() == 4 && rest.bytes().all(|b| b.is_ascii_digit()) {
        let h: i32 = rest[..2].parse().ok()?;
        let m: i32 = rest[2..].parse().ok()?;
        return Some(sign * (h * 60 + m));
    }
    if rest.len() == 2 && rest.bytes().all(|b| b.is_ascii_digit()) {
        let h: i32 = rest.parse().ok()?;
        return Some(sign * h * 60);
    }
    None
}

/// 常见 IANA 时区 → 固定分钟偏移；未知返回 None（按本机时区解释，中国场景回退 +480）。
pub fn zone_offset_minutes(time_zone: &str) -> Option<i32> {
    let t = time_zone.trim();
    if t.is_empty() {
        return None;
    }
    match t {
        "UTC" | "GMT" | "Etc/UTC" | "Europe/London" => Some(0),
        "Asia/Shanghai" | "Asia/Chongqing" | "Asia/Harbin" | "Asia/Hong_Kong"
        | "Asia/Macau" | "Asia/Taipei" | "Asia/Singapore" | "PRC" => Some(480),
        "Asia/Tokyo" | "Asia/Seoul" => Some(540),
        "Asia/Kolkata" => Some(330),
        "Europe/Paris" => Some(60),
        "America/New_York" => Some(-300),
        "America/Los_Angeles" => Some(-480),
        _ => parse_tz_offset(t),
    }
}

/// 把 epoch 毫秒格式化成 HH:mm（按 timeZone 或默认东八区展示）。
pub fn clock_of(epoch_ms: i64, time_zone: &str) -> String {
    let offset_min = zone_offset_minutes(time_zone).unwrap_or(480) as i64;
    let local_sec = (epoch_ms / 1000 + offset_min * 60).rem_euclid(86_400);
    let hh = local_sec / 3600;
    let mm = (local_sec % 3600) / 60;
    format!("{hh:02}:{mm:02}")
}

/// 把 UTC 日历字段换算成 epoch 毫秒（无 chrono 依赖）。
fn utc_epoch(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> Option<i64> {
    // Howard Hinnant 的 days_from_civil 算法，1970-01-01 = 0。
    let y = y as i64 - if mo <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = mo as i64 + if mo > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 * 1000 + h as i64 * 3_600_000 + mi as i64 * 60_000 + s as i64 * 1000)
}

/// XMLTV 时间串 → epoch 毫秒（对齐 FongMi `EpgParser.parseFull`）。
pub fn parse_xmltv_epoch(source: &str, time_zone: &str) -> Option<i64> {
    let s = source.trim();
    if s.len() < 14 {
        return None;
    }
    let digits = &s[..14];
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let y: i32 = digits[0..4].parse().ok()?;
    let mo: u32 = digits[4..6].parse().ok()?;
    let d: u32 = digits[6..8].parse().ok()?;
    let h: u32 = digits[8..10].parse().ok()?;
    let mi: u32 = digits[10..12].parse().ok()?;
    let sec: u32 = digits[12..14].parse().ok()?;
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || sec > 59 {
        return None;
    }
    let base = utc_epoch(y, mo, d, h, mi, sec)?;
    let rest = s[14..].trim();
    if !rest.is_empty() {
        let offset = parse_tz_offset(rest)?;
        return Some(base - offset as i64 * 60_000);
    }
    if let Some(zone) = zone_offset_minutes(time_zone) {
        return Some(base - zone as i64 * 60_000);
    }
    // 无时区声明且未指定 timeZone：按中国场景默认东八区解释。
    Some(base - 480 * 60_000)
}

/// 收集本线路要用的 XMLTV 地址：线路级 epg（逗号分隔）为主，频道级 epg 兜底。
/// 含 `{` 的模板地址、非 http 地址、不含 xml / gz 的条目一律跳过（对齐上游 collectEpgUrls）。
pub fn collect_epg_urls(live_epg: &str, refs: &[EpgChannelRef]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |raw: &str| {
        let t = raw.trim();
        if t.is_empty() || t.contains('{') {
            return;
        }
        let lower = t.to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return;
        }
        if !lower.contains("xml") && !lower.contains("gz") {
            return;
        }
        if !out.iter().any(|x| x == t) {
            out.push(t.to_string());
        }
    };
    for item in live_epg.split(',') {
        push(item);
    }
    for r in refs {
        push(&r.epg);
    }
    out
}

/// 解析单份 XMLTV（容错：结构不符 / 非法 XML → 空结果，不抛）。
pub fn parse_xmltv(xml: &str) -> ParsedXmltv {
    use quick_xml::events::Event;
    use quick_xml::reader::Reader;
    let mut out = ParsedXmltv::default();
    if xml.trim().is_empty() || !xml.contains("<tv") {
        return out;
    }
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut in_tv = false;
    let mut cur_channel: Option<XmltvChannel> = None;
    let mut cur_programme: Option<XmltvProgramme> = None;
    let mut capture: Option<String> = None;
    let mut text_buf = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => match e.name().as_ref() {
                b"tv" => in_tv = true,
                b"channel" if in_tv => {
                    cur_channel = Some(XmltvChannel {
                        id: attr_of(&e, "id"),
                        ..Default::default()
                    });
                }
                b"display-name" if cur_channel.is_some() => {
                    capture = Some("display-name".into());
                    text_buf.clear();
                }
                b"icon" if cur_channel.is_some() => {
                    if let Some(ch) = cur_channel.as_mut() {
                        if ch.icon.is_empty() {
                            ch.icon = attr_of(&e, "src");
                        }
                    }
                }
                b"programme" if in_tv => {
                    cur_programme = Some(XmltvProgramme {
                        channel: attr_of(&e, "channel"),
                        start: attr_of(&e, "start"),
                        stop: attr_of(&e, "stop"),
                        ..Default::default()
                    });
                }
                b"title" if cur_programme.is_some() => {
                    capture = Some("title".into());
                    text_buf.clear();
                }
                _ => {}
            },
            Ok(Event::Empty(e)) if e.name().as_ref() == b"icon" && cur_channel.is_some() => {
                if let Some(ch) = cur_channel.as_mut() {
                    if ch.icon.is_empty() {
                        ch.icon = attr_of(&e, "src");
                    }
                }
            }
            Ok(Event::Text(e)) => {
                if capture.is_some() {
                    text_buf.push_str(&e.unescape().unwrap_or_default());
                }
            }
            Ok(Event::End(e)) => match e.name().as_ref() {
                b"display-name" if capture.as_deref() == Some("display-name") => {
                    capture = None;
                    let name = text_buf.trim().to_string();
                    if let Some(ch) = cur_channel.as_mut() {
                        if !name.is_empty() && !ch.names.contains(&name) {
                            ch.names.push(name);
                        }
                    }
                }
                b"title" if capture.as_deref() == Some("title") => {
                    capture = None;
                    if let Some(p) = cur_programme.as_mut() {
                        p.title = text_buf.trim().to_string();
                    }
                }
                b"channel" => {
                    if let Some(ch) = cur_channel.take() {
                        out.channels.push(ch);
                    }
                }
                b"programme" => {
                    if let Some(p) = cur_programme.take() {
                        out.programmes.push(p);
                    }
                }
                b"tv" => in_tv = false,
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    out
}

fn attr_of(e: &quick_xml::events::BytesStart, key: &str) -> String {
    for a in e.attributes().flatten() {
        if a.key.as_ref() == key.as_bytes() {
            return String::from_utf8_lossy(&a.value).trim().to_string();
        }
    }
    String::new()
}

/// 把多份 XMLTV 匹配到直播频道：`键 → 节目表（按开始时间升序）`。
pub fn build_epg_map(
    docs: &[ParsedXmltv],
    refs: &[EpgChannelRef],
    time_zone: &str,
    from_ms: Option<i64>,
    to_ms: Option<i64>,
) -> HashMap<String, Vec<EpgProgram>> {
    let mut out: HashMap<String, Vec<EpgProgram>> = HashMap::new();
    if docs.is_empty() || refs.is_empty() {
        return out;
    }
    let mut key_to_idx: HashMap<String, usize> = HashMap::new();
    for (i, r) in refs.iter().enumerate() {
        for key in r.keys() {
            if !key.is_empty() {
                key_to_idx.entry(key.to_string()).or_insert(i);
            }
        }
    }
    let mut xml_channel_by_id: HashMap<String, &XmltvChannel> = HashMap::new();
    for doc in docs {
        for ch in &doc.channels {
            if !ch.id.is_empty() {
                xml_channel_by_id.entry(ch.id.clone()).or_insert(ch);
            }
        }
    }
    let mut lists: Vec<Vec<EpgProgram>> = vec![Vec::new(); refs.len()];
    let mut seen: Vec<std::collections::HashSet<String>> = vec![Default::default(); refs.len()];
    for doc in docs {
        for p in &doc.programmes {
            if p.channel.is_empty() {
                continue;
            }
            let mut idx = key_to_idx.get(&p.channel).copied();
            if idx.is_none() {
                if let Some(ch) = xml_channel_by_id.get(&p.channel) {
                    for name in &ch.names {
                        if let Some(hit) = key_to_idx.get(name) {
                            idx = Some(*hit);
                            break;
                        }
                    }
                }
            }
            let Some(i) = idx else { continue };
            let Some(start) = parse_xmltv_epoch(&p.start, time_zone) else { continue };
            let Some(stop) = parse_xmltv_epoch(&p.stop, time_zone) else { continue };
            if stop <= start {
                continue;
            }
            if from_ms.is_some_and(|f| stop < f) || to_ms.is_some_and(|t| start > t) {
                continue;
            }
            let dedupe = format!("{start}|{stop}|{}", p.title);
            if !seen[i].insert(dedupe) {
                continue;
            }
            lists[i].push(EpgProgram {
                title: p.title.clone(),
                start: clock_of(start, time_zone),
                end: clock_of(stop, time_zone),
                start_time: start,
                end_time: stop,
            });
        }
    }
    for (i, list) in lists.iter_mut().enumerate() {
        if list.is_empty() {
            continue;
        }
        list.sort_by_key(|p| p.start_time);
        for key in refs[i].keys() {
            if !key.is_empty() {
                out.insert(key.to_string(), list.clone());
            }
        }
    }
    out
}

/// 当前节目 = 落在 `[start, end]` 内的第一条；下一档 = 其后第一条。
pub fn pick_current_next(programs: Option<&[EpgProgram]>, now_ms: i64) -> EpgEntry {
    let Some(programs) = programs else { return EpgEntry::default() };
    let mut entry = EpgEntry::default();
    for p in programs {
        if entry.current.is_none() && p.start_time <= now_ms && now_ms <= p.end_time {
            entry.current = Some(p.clone());
        }
        if entry.next.is_none() && p.start_time > now_ms {
            entry.next = Some(p.clone());
        }
    }
    entry
}

/// 按 `tvg-id → tvg-name → 频道名` 的顺序取节目表。
pub fn lookup_epg<'a>(by_key: &'a HashMap<String, Vec<EpgProgram>>, r: &EpgChannelRef) -> Option<&'a [EpgProgram]> {
    for key in r.keys() {
        if !key.is_empty() {
            if let Some(hit) = by_key.get(key) {
                return Some(hit.as_slice());
            }
        }
    }
    None
}

pub fn build_epg_entries(by_programs: &HashMap<String, Vec<EpgProgram>>, now_ms: i64) -> HashMap<String, EpgEntry> {
    by_programs.iter()
        .map(|(k, v)| (k.clone(), pick_current_next(Some(v), now_ms)))
        .collect()
}

fn cache_dir() -> std::path::PathBuf {
    let base = std::env::var("APPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    base.join("com.misatv.rust").join("epg")
}

fn hash_url(url: &str) -> String {
    format!("{:x}", md5::compute(url.as_bytes()))
        .chars()
        .take(16)
        .collect()
}

fn same_day(a_ms: i64, b_ms: i64) -> bool {
    // 东八区日界；仅用于「今天是否回源」的粗判定。
    let day = |ms: i64| (ms + 8 * 3600 * 1000).div_euclid(86_400 * 1000);
    day(a_ms) == day(b_ms)
}

/// XMLTV 文本解码：gzip 魔数解压 + 按 XML 声明选 GBK / UTF-8。
fn decode_xml(bytes: &[u8]) -> String {
    let plain: std::borrow::Cow<[u8]> = if bytes.len() > 2 && bytes[0] == 0x1f && bytes[1] == 0x8b {
        use std::io::Read;
        let mut out = Vec::new();
        match flate2::read::GzDecoder::new(bytes).read_to_end(&mut out) {
            Ok(_) => std::borrow::Cow::Owned(out),
            Err(_) => std::borrow::Cow::Borrowed(bytes),
        }
    } else {
        std::borrow::Cow::Borrowed(bytes)
    };
    let head = String::from_utf8_lossy(&plain[..plain.len().min(256)]);
    let encoding = regex::Regex::new(r#"(?i)encoding\s*=\s*["']([\w-]+)["']"#)
        .ok()
        .and_then(|re| re.captures(&head).and_then(|c| c.get(1)).map(|m| m.as_str().to_ascii_lowercase()))
        .unwrap_or_else(|| "utf-8".into());
    let text = if matches!(encoding.as_str(), "gbk" | "gb2312" | "gb18030") {
        let (cow, _, _) = encoding_rs::GBK.decode(&plain);
        cow.into_owned()
    } else {
        String::from_utf8_lossy(&plain).into_owned()
    };
    text.trim_start_matches('\u{feff}').to_string()
}

fn read_memory(url: &str, now: i64, refresh: bool) -> Option<String> {
    let guard = MEMORY_CACHE.lock().ok()?;
    let map = guard.as_ref()?;
    let hit = map.get(url)?;
    if !refresh && now - hit.at_ms < CACHE_TTL_MS {
        Some(hit.text.clone())
    } else {
        None
    }
}

fn write_memory(url: &str, text: String, now: i64) {
    if let Ok(mut guard) = MEMORY_CACHE.lock() {
        guard.get_or_insert_with(HashMap::new).insert(
            url.to_string(),
            CachedText { at_ms: now, text },
        );
    }
}

async fn load_text(url: &str, refresh: bool) -> Result<String, String> {
    let now = now_ms();
    if !refresh {
        if let Some(text) = read_memory(url, now, false) {
            return Ok(text);
        }
    }
    let file = cache_dir().join(format!("{}.xml", hash_url(url)));
    let stale = std::fs::metadata(&file).ok().and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64);
    if !refresh {
        if let Some(mtime) = stale {
            if now - mtime < CACHE_TTL_MS && same_day(mtime, now) {
                if let Ok(text) = std::fs::read_to_string(&file) {
                    write_memory(url, text.clone(), now);
                    return Ok(text);
                }
            }
        }
    }

    let fetched: Result<String, String> = async {
        let client = crate::services::proxy::client_builder()
            .timeout(Duration::from_millis(FETCH_TIMEOUT_MS))
            .danger_accept_invalid_certs(true)
            .build()
            .map_err(|e| e.to_string())?;
        let resp = client.get(url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36")
            .header("Accept", "*/*")
            .send().await
            .map_err(|e| format!("EPG 拉取失败: {e}"))?;
        if resp.status().as_u16() >= 400 {
            return Err(format!("EPG HTTP {}", resp.status().as_u16()));
        }
        let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
        Ok(decode_xml(&bytes))
    }.await;

    match fetched {
        Ok(text) => {
            if let Err(e) = std::fs::create_dir_all(cache_dir()) {
                log::warn!("[epg] 创建缓存目录失败: {e}");
            } else if let Err(e) = std::fs::write(&file, &text) {
                log::warn!("[epg] 写入缓存失败: {e}");
            }
            write_memory(url, text.clone(), now);
            Ok(text)
        }
        Err(err) => {
            if let Ok(text) = std::fs::read_to_string(&file) {
                write_memory(url, text.clone(), now);
                Ok(text)
            } else {
                Err(err)
            }
        }
    }
}

/// 对齐上游 EpgService.loadProgramsFor：只保留最近 7 天到未来 1 天，单源失败不影响其它来源。
pub async fn load_programs_for(
    live_epg: &str,
    time_zone: &str,
    refs: &[EpgChannelRef],
    refresh: bool,
) -> HashMap<String, Vec<EpgProgram>> {
    let urls = collect_epg_urls(live_epg, refs);
    if urls.is_empty() || refs.iter().all(|r| !r.has_key()) {
        return HashMap::new();
    }
    let mut docs = Vec::new();
    for url in urls {
        match load_text(&url, refresh).await {
            Ok(xml) => {
                let parsed = parse_xmltv(&xml);
                if !parsed.programmes.is_empty() {
                    docs.push(parsed);
                }
            }
            Err(e) => log::warn!("[epg] 忽略失败来源 {url}: {e}"),
        }
    }
    if docs.is_empty() {
        return HashMap::new();
    }
    let now = now_ms();
    build_epg_map(&docs, refs, time_zone, Some(now - 7 * 86_400 * 1000), Some(now + 86_400 * 1000))
}

/// 对齐上游 EpgService.loadFor：频道 → 当前 / 下一档。
pub async fn load_entries_for(
    live_epg: &str,
    time_zone: &str,
    refs: &[EpgChannelRef],
    refresh: bool,
) -> HashMap<String, EpgEntry> {
    let programs = load_programs_for(live_epg, time_zone, refs, refresh).await;
    build_epg_entries(&programs, now_ms())
}

/// 旧版 epg_fetch 命令：拉取 XML 并按频道过滤（保留原始 start/stop 字符串）。
pub async fn fetch(url: &str, channel: Option<&str>) -> Result<Vec<Programme>, String> {
    let text = load_text(url, false).await?;
    parse_legacy_xmltv(&text, channel)
}

pub fn parse_legacy_xmltv(xml: &str, channel: Option<&str>) -> Result<Vec<Programme>, String> {
    use quick_xml::events::Event;
    use quick_xml::reader::Reader;
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut out = Vec::new();
    let mut cur: Option<Programme> = None;
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Empty(e)) if e.name().as_ref() == b"programme" => {
                if let Some(p) = parse_programme_attrs(&e) {
                    if channel.is_none_or(|c| p.channel.contains(c)) {
                        out.push(p);
                    }
                }
            }
            Ok(Event::Start(e)) if e.name().as_ref() == b"programme" => {
                cur = parse_programme_attrs(&e);
            }
            Ok(Event::Start(e)) => {
                if cur.is_none() {
                    continue;
                }
                let text = read_text(&mut reader);
                if let Some(p) = cur.as_mut() {
                    match e.name().as_ref() {
                        b"title" => p.title = text,
                        b"desc" => p.desc = text,
                        b"category" => p.category = text,
                        _ => {}
                    }
                }
            }
            Ok(Event::End(e)) if e.name().as_ref() == b"programme" => {
                if let Some(p) = cur.take() {
                    if channel.is_none_or(|c| p.channel.contains(c)) {
                        out.push(p);
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(out)
}

fn parse_programme_attrs(e: &quick_xml::events::BytesStart) -> Option<Programme> {
    let mut channel = String::new();
    let mut start = String::new();
    let mut stop = String::new();
    for a in e.attributes().flatten() {
        match a.key.as_ref() {
            b"channel" => channel = String::from_utf8_lossy(&a.value).into_owned(),
            b"start" => start = String::from_utf8_lossy(&a.value).into_owned(),
            b"stop" => stop = String::from_utf8_lossy(&a.value).into_owned(),
            _ => {}
        }
    }
    if channel.is_empty() {
        return None;
    }
    Some(Programme {
        channel,
        title: String::new(),
        start,
        stop,
        desc: String::new(),
        category: String::new(),
    })
}

fn read_text(reader: &mut quick_xml::reader::Reader<&[u8]>) -> String {
    use quick_xml::events::Event;
    let mut s = String::new();
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Text(e)) => {
                s.push_str(&e.unescape().unwrap_or_default());
                break;
            }
            Ok(Event::End(_)) | Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    s
}

pub fn parse_xmltv_legacy(xml: &str, channel: Option<&str>) -> Result<Vec<Programme>, String> {
    parse_legacy_xmltv(xml, channel)
}

#[cfg(test)]
mod tests_epg {
    use super::*;

    #[test]
    fn parses_tz_offsets() {
        assert_eq!(parse_tz_offset("Z"), Some(0));
        assert_eq!(parse_tz_offset("+0800"), Some(480));
        assert_eq!(parse_tz_offset("+08:00"), Some(480));
        assert_eq!(parse_tz_offset("-0500"), Some(-300));
        assert_eq!(parse_tz_offset("+08"), Some(480));
        assert_eq!(parse_tz_offset("bad"), None);
        assert_eq!(zone_offset_minutes("Asia/Shanghai"), Some(480));
        assert_eq!(zone_offset_minutes("America/New_York"), Some(-300));
    }

    #[test]
    fn parses_xmltv_epoch() {
        let epoch = parse_xmltv_epoch("20261222120000 +0800", "").unwrap();
        assert_eq!(clock_of(epoch, "Asia/Shanghai"), "12:00");
        assert_eq!(parse_xmltv_epoch("20261222120000", "Asia/Shanghai"), Some(epoch));
        assert_eq!(parse_xmltv_epoch("2026-12-22", ""), None);
    }

    #[test]
    fn collects_epg_urls() {
        let refs = vec![EpgChannelRef {
            epg: "http://h/c.xml".into(),
            ..Default::default()
        }];
        let urls = collect_epg_urls("http://h/a.xml.gz, http://h/{id}.xml, ftp://h/b.xml, http://h/c.xml", &refs);
        assert_eq!(urls, vec!["http://h/a.xml.gz", "http://h/c.xml"]);
    }

    #[test]
    fn parses_xmltv_channels_and_programmes() {
        let xml = r#"<tv><channel id="CCTV1"><display-name>央视综合</display-name><icon src="http://i/1.png"/></channel>
          <programme channel="CCTV1" start="20261222120000 +0800" stop="20261222130000 +0800"><title>新闻</title></programme></tv>"#;
        let doc = parse_xmltv(xml);
        assert_eq!(doc.channels.len(), 1);
        assert_eq!(doc.channels[0].names, vec!["央视综合"]);
        assert_eq!(doc.programmes.len(), 1);
        assert_eq!(doc.programmes[0].title, "新闻");
    }

    #[test]
    fn builds_epg_map_and_picks_current_next() {
        let xml = r#"<tv><channel id="CCTV1"><display-name>央视综合</display-name></channel>
          <programme channel="CCTV1" start="20261222120000 +0800" stop="20261222130000 +0800"><title>新闻</title></programme>
          <programme channel="CCTV1" start="20261222130000 +0800" stop="20261222140000 +0800"><title>电视剧</title></programme></tv>"#;
        let doc = parse_xmltv(xml);
        let refs = vec![EpgChannelRef { tvg_id: "CCTV1".into(), name: "CCTV1".into(), ..Default::default() }];
        let map = build_epg_map(&[doc], &refs, "", None, None);
        let list = lookup_epg(&map, &refs[0]).unwrap();
        assert_eq!(list.len(), 2);
        let now = parse_xmltv_epoch("20261222123000 +0800", "").unwrap();
        let entry = pick_current_next(Some(list), now);
        assert_eq!(entry.current.unwrap().title, "新闻");
        assert_eq!(entry.next.unwrap().title, "电视剧");
    }
}
