//! B 站「壳只下发 DASH」的回退取流。
//!
//! 对齐上游 `lib/services/jar_spider/bili_dash_fallback.dart`：部分 wex 壳的
//! `playerContent` 只返回 `127.0.0.1:<jvm>/proxy?do=bili&aid=..&cid=..&qn=..&type=mpd`
//! 且 format 为 `application/dash+xml`，换成 m3u8/mp4 仍回 DASH。内置 mpv 无法解 MPD，
//! 这里把壳地址解析出 aid/cid，依次按 720P/480P/360P 请求官方 `fnval=1` 的 durl
//! 单文件 mp4（音轨已内嵌），不碰需要 wbi 签名的 `fnval=16`。

use std::time::Duration;

use serde_json::Value;

pub const QUALITY_LADDER: [i32; 3] = [64, 32, 16];

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36";

/// 壳的 DASH 代理地址特征：本机 /proxy + type=mpd。
pub fn looks_like_shell_dash(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    if lower.is_empty() || !lower.contains("/proxy") {
        return false;
    }
    lower.contains("type=mpd") || lower.contains("type%3dmpd")
}

/// 从壳的地址里解出 aid / cid。
pub fn parse_ids(url: &str) -> Option<(i64, i64)> {
    let parsed = url::Url::parse(url.trim()).ok()?;
    let mut aid = None;
    let mut cid = None;
    for (k, v) in parsed.query_pairs() {
        match k.as_ref() {
            "aid" | "avid" | "av" if aid.is_none() => aid = v.trim().parse::<i64>().ok(),
            "cid" if cid.is_none() => cid = v.trim().parse::<i64>().ok(),
            _ => {}
        }
    }
    let (aid, cid) = (aid?, cid?);
    if aid > 0 && cid > 0 {
        Some((aid, cid))
    } else {
        None
    }
}

/// 从官方 playurl 响应里取首段 durl 直链。
pub fn pick_durl(json: &Value) -> Option<String> {
    if json.get("code").and_then(Value::as_i64) != Some(0) {
        return None;
    }
    let first = json.get("data")?.get("durl")?.as_array()?.first()?;
    let url = first.get("url")?.as_str()?.trim();
    if url.starts_with("http://") || url.starts_with("https://") {
        Some(url.to_string())
    } else {
        None
    }
}

/// 按画质阶梯依次尝试，返回带音轨的单文件 mp4 直链。
pub async fn resolve(shell_url: &str, cookie: &str) -> Option<String> {
    let (aid, cid) = parse_ids(shell_url)?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());
    for qn in QUALITY_LADDER {
        let url = format!(
            "https://api.bilibili.com/x/player/playurl?avid={aid}&cid={cid}\
&qn={qn}&fnval=1&fnver=0&fourk=0&platform=html5"
        );
        let mut req = client
            .get(&url)
            .header("Referer", "https://www.bilibili.com/")
            .header("User-Agent", UA);
        if !cookie.trim().is_empty() {
            req = req.header("Cookie", cookie.trim());
        }
        let Ok(resp) = req.send().await else { continue };
        let Ok(text) = resp.text().await else { continue };
        let Ok(json) = serde_json::from_str::<Value>(&text) else { continue };
        if let Some(direct) = pick_durl(&json) {
            return Some(direct);
        }
    }
    None
}

#[cfg(test)]
mod tests_bili_dash {
    use super::*;

    #[test]
    fn detects_shell_dash_url() {
        assert!(looks_like_shell_dash("http://127.0.0.1:9978/proxy?do=bili&aid=1&cid=2&type=mpd"));
        assert!(looks_like_shell_dash("http://127.0.0.1:9978/proxy?aid=1&cid=2&type%3Dmpd"));
        assert!(!looks_like_shell_dash("http://127.0.0.1:9978/proxy?aid=1&cid=2&type=m3u8"));
        assert!(!looks_like_shell_dash("https://api.bilibili.com/x/player/playurl?type=mpd"));
    }

    #[test]
    fn parses_aid_and_cid() {
        assert_eq!(
            parse_ids("http://127.0.0.1:9978/proxy?do=bili&avid=12345&cid=67890&type=mpd"),
            Some((12345, 67890))
        );
        assert_eq!(parse_ids("http://127.0.0.1:9978/proxy?aid=0&cid=1"), None);
        assert_eq!(parse_ids("http://127.0.0.1:9978/proxy?aid=1"), None);
    }

    #[test]
    fn picks_durl_only_on_success() {
        assert_eq!(
            pick_durl(&serde_json::json!({"code": 0, "data": {"durl": [{"url": "https://upos/mp4"}]}})),
            Some("https://upos/mp4".into())
        );
        assert_eq!(pick_durl(&serde_json::json!({"code": -404, "data": {"durl": []}})), None);
        assert_eq!(pick_durl(&serde_json::json!({"code": 0, "data": {"dash": {}}})), None);
    }
}
