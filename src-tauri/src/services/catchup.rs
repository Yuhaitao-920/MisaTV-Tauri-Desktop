//! 直播回看（catchup）地址生成，对齐上游 `yagami-hue/MisaTV`
//! `lib/services/live/catchup.dart` 的 `buildCatchupUrl`。
//!
//! 支持 M3U 常见 catchup 约定：
//! - `append` / 未写类型：把 `catchup-source` 作为后缀或完整模板；
//! - `shift`：给直播地址追加 `utc` / `lutc`；
//! - `xc` / `xtream`：拼 Xtream Codes 的 `/timeshift/...` 地址；
//! - `flussonic`：改写为 `timeshift_abs-<开始秒>.m3u8`；
//! - `default` / 未写 kind：按 `catchup-source` 模板处理。
//!
//! 纯函数、无网络与状态依赖，时区偏移由调用方（本地 JS getTimezoneOffset）
//! 传入，便于离线单测。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatchupResult {
    pub url: String,
    pub kind: String,
}

/// 节目时段（毫秒），对齐上游 EpgProgram.startTime / endTime。
#[derive(Debug, Clone, Copy)]
pub struct CatchupProgram {
    pub start_ms: i64,
    pub end_ms: i64,
}

fn two(v: u32) -> String {
    format!("{v:02}")
}

/// 纯 civil-from-days（ Howard Hinnant 算法），把带时区偏移的秒数拆成本地年月日时分秒。
fn local_parts(epoch_sec: i64, tz_offset_sec: i64) -> (i64, u32, u32, u32, u32, u32) {
    let local = epoch_sec + tz_offset_sec;
    let days = local.div_euclid(86400);
    let rem = local.rem_euclid(86400);
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let y = if m <= 2 { y + 1 } else { y };
    let h = (rem / 3600) as u32;
    let min = ((rem / 60) % 60) as u32;
    let s = (rem % 60) as u32;
    (y, m, d, h, min, s)
}

fn template_values(
    start_sec: i64,
    end_sec: i64,
    now_sec: i64,
    duration_sec: i64,
    tz_offset_sec: i64,
) -> std::collections::HashMap<String, String> {
    let (y, m, d, h, min, s) = local_parts(start_sec, tz_offset_sec);
    let ym = format!("{y}-{}", two(m));
    let hm = format!("{}-{}", two(h), two(min));
    let mut v = std::collections::HashMap::new();
    v.insert("utc".into(), start_sec.to_string());
    v.insert("lutc".into(), now_sec.to_string());
    v.insert("start".into(), start_sec.to_string());
    v.insert("end".into(), end_sec.to_string());
    v.insert("duration".into(), duration_sec.to_string());
    v.insert("offset".into(), (now_sec - start_sec).to_string());
    v.insert("Y".into(), y.to_string());
    v.insert("m".into(), two(m));
    v.insert("d".into(), two(d));
    v.insert("H".into(), two(h));
    v.insert("M".into(), two(min));
    v.insert("S".into(), two(s));
    v.insert("Ymd".into(), format!("{y}{}{}", two(m), two(d)));
    v.insert("YmdHis".into(), format!("{y}{}{}{}{}{}", two(m), two(d), two(h), two(min), two(s)));
    v.insert("Y-m-d".into(), ym.clone());
    v.insert("H-M".into(), hm.clone());
    v.insert("Y-m-d:H-M".into(), format!("{ym}:{hm}"));
    v
}

fn expand(template: &str, values: &std::collections::HashMap<String, String>) -> String {
    let mut out = String::new();
    let bytes = template.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let start = if bytes[i] == b'$' && bytes.get(i + 1) == Some(&b'{') {
            Some(i + 2)
        } else if bytes[i] == b'{' {
            Some(i + 1)
        } else {
            None
        };
        if let Some(start) = start {
            if let Some(rel_end) = template[start..].find('}') {
                let end = start + rel_end;
                let key = &template[start..end];
                if !key.is_empty()
                    && key.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '-'))
                {
                    if let Some(val) = values.get(key) {
                        out.push_str(val);
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        let ch = template[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn is_http(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

fn append_suffix(base: &str, suffix: &str) -> String {
    let raw = suffix.trim();
    if raw.is_empty() {
        return base.to_string();
    }
    if raw.starts_with('&') {
        return format!("{base}{raw}");
    }
    if raw.starts_with('?') {
        return if base.contains('?') {
            format!("{base}&{}", &raw[1..])
        } else {
            format!("{base}{raw}")
        };
    }
    format!("{base}{}{}", if base.contains('?') { '&' } else { '?' }, raw)
}

fn with_query(base: &str, extra: &[(&str, String)]) -> Option<String> {
    let mut url = reqwest::Url::parse(base).ok()?;
    {
        let mut q = url.query_pairs_mut();
        for (k, v) in extra {
            q.append_pair(k, v);
        }
    }
    Some(url.to_string())
}

fn encode_component(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Xtream Codes: `/timeshift/<user>/<pass>/<分钟>/<YYYY-MM-DD:HH-mm>/<streamId>.<ext>`
fn build_xtream(live_url: &str, start_sec: i64, duration_sec: i64, tz_offset_sec: i64) -> Option<String> {
    let url = reqwest::Url::parse(live_url).ok()?;
    let segs: Vec<String> = url.path_segments()?.map(|s| s.to_string()).collect();
    let live_idx = segs.iter().position(|s| s.eq_ignore_ascii_case("live"))?;
    if live_idx + 3 >= segs.len() {
        return None;
    }
    let user = &segs[live_idx + 1];
    let pass = &segs[live_idx + 2];
    let stream = &segs[live_idx + 3];
    if user.is_empty() || pass.is_empty() || stream.is_empty() {
        return None;
    }
    let stream_name = if stream.contains('.') {
        stream.clone()
    } else {
        format!("{stream}.ts")
    };
    let minutes = ((duration_sec as f64 / 60.0).ceil() as i64).clamp(1, 24 * 60);
    let (y, m, d, h, min, _) = local_parts(start_sec, tz_offset_sec);
    let stamp = format!("{y}-{}-{}:{}-{}", two(m), two(d), two(h), two(min));
    let authority = match url.port() {
        Some(p) => format!("{}:{}", url.host_str().unwrap_or(""), p),
        None => url.host_str().unwrap_or("").to_string(),
    };
    Some(format!(
        "{}://{}/timeshift/{}/{}/{}/{}/{}",
        url.scheme(),
        authority,
        encode_component(user),
        encode_component(pass),
        minutes,
        stamp,
        encode_component(&stream_name)
    ))
}

/// Flussonic 直播地址：`/stream/index.m3u8` → `/stream/timeshift_abs-<秒>.m3u8`。
fn flussonic_absolute(live_url: &str, start_sec: i64) -> Option<String> {
    let mut url = reqwest::Url::parse(live_url).ok()?;
    let segs: Vec<String> = url.path_segments()?.map(|s| s.to_string()).collect();
    let last = segs.last()?.to_ascii_lowercase();
    if !last.ends_with(".m3u8") {
        return None;
    }
    let stream = if matches!(last.as_str(), "index.m3u8" | "mono.m3u8" | "playlist.m3u8") {
        None
    } else {
        Some(last[..last.len() - ".m3u8".len()].to_string())
    };
    let mut base = segs;
    match stream {
        None => {
            if base.len() < 2 {
                return None;
            }
            let dir = base[base.len() - 2].clone();
            base.pop();
            base.pop();
            base.push(dir);
        }
        Some(s) => {
            base.pop();
            base.push(s);
        }
    }
    base.push(format!("timeshift_abs-{start_sec}.m3u8"));
    url.set_path(&format!("/{}", base.join("/")));
    Some(url.to_string())
}

/// 根据频道声明与 EPG 节目生成回看地址；识别不了或频道没有提供回看能力时返回 None。
pub fn build_catchup_url(
    live_url: &str,
    catchup_source: &str,
    catchup_type: &str,
    program: CatchupProgram,
    now_ms: i64,
    tz_offset_sec: i64,
) -> Option<CatchupResult> {
    let live = live_url.trim();
    let source = catchup_source.trim();
    let kind = catchup_type.trim().to_ascii_lowercase();
    if live.is_empty() || program.end_ms <= program.start_ms {
        return None;
    }
    if source.is_empty() && kind.is_empty() {
        return None;
    }
    let start_sec = program.start_ms / 1000;
    let end_sec = program.end_ms / 1000;
    let now_sec = now_ms / 1000;
    let duration_sec = (end_sec - start_sec).clamp(1, 24 * 3600);
    let values = template_values(start_sec, end_sec, now_sec, duration_sec, tz_offset_sec);

    if kind == "shift" || kind == "timeshift" {
        let url = with_query(live, &[("utc", start_sec.to_string()), ("lutc", now_sec.to_string())])?;
        return Some(CatchupResult { url, kind: "shift".into() });
    }
    if kind == "xc" || kind == "xtream" {
        let url = build_xtream(live, start_sec, duration_sec, tz_offset_sec)?;
        return Some(CatchupResult { url, kind: "xc".into() });
    }
    if kind == "flussonic" {
        if !source.is_empty() {
            let expanded = expand(source, &values);
            let url = if is_http(&expanded) {
                expanded
            } else {
                append_suffix(live, &expanded)
            };
            return Some(CatchupResult { url, kind: "flussonic".into() });
        }
        let url = flussonic_absolute(live, start_sec)?;
        return Some(CatchupResult { url, kind: "flussonic".into() });
    }
    if source.is_empty() {
        return None;
    }
    let expanded = expand(source, &values);
    if is_http(&expanded) {
        Some(CatchupResult {
            url: expanded,
            kind: if kind.is_empty() { "default".into() } else { kind },
        })
    } else {
        Some(CatchupResult {
            url: append_suffix(live, &expanded),
            kind: if kind.is_empty() { "append".into() } else { kind },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_adds_utc_and_lutc() {
        let r = build_catchup_url(
            "https://iptv.example/live/cctv1.m3u8",
            "",
            "shift",
            CatchupProgram { start_ms: 1_700_000_000_000, end_ms: 1_700_003_600_000 },
            1_700_004_000_000,
            8 * 3600,
        )
        .unwrap();
        assert_eq!(r.kind, "shift");
        assert!(r.url.contains("utc=1700000000"));
        assert!(r.url.contains("lutc=1700004000"));
    }

    #[test]
    fn append_expands_template() {
        let r = build_catchup_url(
            "https://iptv.example/live/cctv1.m3u8",
            "?timeshift=${utc}&duration={duration}",
            "append",
            CatchupProgram { start_ms: 1_700_000_000_000, end_ms: 1_700_003_600_000 },
            1_700_004_000_000,
            8 * 3600,
        )
        .unwrap();
        assert_eq!(r.kind, "append");
        assert!(r.url.contains("timeshift=1700000000"));
        assert!(r.url.contains("duration=3600"));
    }

    #[test]
    fn xtream_builds_timeshift_path() {
        let r = build_catchup_url(
            "https://iptv.example/live/user/pass/1234.ts",
            "",
            "xc",
            CatchupProgram { start_ms: 1_700_000_000_000, end_ms: 1_700_001_800_000 },
            1_700_004_000_000,
            8 * 3600,
        )
        .unwrap();
        assert_eq!(r.kind, "xc");
        assert!(r.url.contains("/timeshift/user/pass/30/"));
        assert!(r.url.ends_with("/1234.ts"));
    }

    #[test]
    fn flussonic_absolute_rewrites_stream() {
        let r = build_catchup_url(
            "https://iptv.example/stream/index.m3u8",
            "",
            "flussonic",
            CatchupProgram { start_ms: 1_700_000_000_000, end_ms: 1_700_003_600_000 },
            1_700_004_000_000,
            8 * 3600,
        )
        .unwrap();
        assert_eq!(r.url, "https://iptv.example/stream/timeshift_abs-1700000000.m3u8");
    }

    #[test]
    fn no_capability_returns_none() {
        assert!(build_catchup_url(
            "https://iptv.example/live/cctv1.m3u8",
            "",
            "",
            CatchupProgram { start_ms: 1_700_000_000_000, end_ms: 1_700_003_600_000 },
            1_700_004_000_000,
            8 * 3600,
        )
        .is_none());
    }
}
