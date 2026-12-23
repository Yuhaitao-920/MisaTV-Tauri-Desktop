//! 运行时 / 支持库下载线路择优（移植上游 `core/net/download_mirrors.dart`）。
//!
//! 之前每类下载按固定顺序试镜像，GitHub / 镜像站一被网络挡住就整条安装失败。
//! 这里先并发对候选线路做 256KB / 5s 的 Range 探测，按实测速率降序返回可用地址；
//! 调用方继续按该顺序逐个尝试，失败仍有原顺序兜底。
//!
//! 本模块只依赖 `reqwest` 与 `std`，可由主 crate 与各插件 crate 共用。

use std::io::Read;
use std::thread;
use std::time::{Duration, Instant};

pub const USER_AGENT: &str = "MisaTV/0.1";
pub const PROBE_BYTES: usize = 256 * 1024;
pub const MIN_PROBE_BYTES: usize = 32 * 1024;
pub const PROBE_WINDOW_MS: u64 = 5000;

/// 并发测速候选线路，按实测速率（bytes/ms）降序返回**可用**地址。
/// 全部不可达时返回空列表，调用方回落到原始顺序。
pub fn rank_mirrors<I: IntoIterator<Item = String>>(urls: I) -> Vec<String> {
    let list: Vec<String> = {
        let mut seen = std::collections::HashSet::new();
        urls.into_iter().filter(|u| seen.insert(u.clone())).collect()
    };
    if list.len() <= 1 {
        return list;
    }
    let mut scores: Vec<(String, f64)> = thread::scope(|scope| {
        let handles: Vec<_> = list
            .iter()
            .map(|url| scope.spawn(move || (url.clone(), probe_speed(url))))
            .collect();
        handles
            .into_iter()
            .filter_map(|h| h.join().ok())
            .collect()
    });
    scores.retain(|(_, speed)| *speed > 0.0);
    scores.sort_by(|a, b| b.1.total_cmp(&a.1));
    scores.into_iter().map(|(u, _)| u).collect()
}

/// 单条线路实测速率（bytes/ms）；不可达 / 内容过小返回 0。
pub fn probe_speed(url: &str) -> f64 {
    let client = match reqwest::blocking::Client::builder()
        .timeout(Duration::from_millis(9000))
        .connect_timeout(Duration::from_secs(6))
        .danger_accept_invalid_certs(true)
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
    {
        Ok(c) => c,
        Err(_) => return 0.0,
    };
    let mut resp = match client
        .get(url)
        .header("User-Agent", USER_AGENT)
        .header("Accept-Encoding", "identity")
        .header("Range", format!("bytes=0-{}", PROBE_BYTES - 1))
        .send()
    {
        Ok(r) => r,
        Err(_) => return 0.0,
    };
    if resp.status().as_u16() >= 400 {
        return 0.0;
    }
    let started = Instant::now();
    let mut buf = [0u8; 32 * 1024];
    let mut bytes: usize = 0;
    loop {
        if started.elapsed().as_millis() >= PROBE_WINDOW_MS as u128 || bytes >= PROBE_BYTES {
            break;
        }
        match resp.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => bytes += n,
            Err(_) => break,
        }
    }
    if bytes < MIN_PROBE_BYTES {
        return 0.0;
    }
    let ms = started.elapsed().as_millis().max(1) as f64;
    bytes as f64 / ms
}

/// 先测速排序，再附加未测速的剩余原始地址（保证不会漏掉可用兜底）。
pub fn rank_with_fallback<I: IntoIterator<Item = String>>(urls: I) -> Vec<String> {
    let original: Vec<String> = urls.into_iter().collect();
    let ranked = rank_mirrors(original.iter().cloned());
    if ranked.is_empty() {
        return original;
    }
    let mut out = ranked;
    for u in original {
        if !out.contains(&u) {
            out.push(u);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_url_returned_as_is() {
        assert_eq!(rank_mirrors(vec!["https://a.test/x".into()]), vec!["https://a.test/x"]);
        assert!(rank_mirrors(Vec::<String>::new()).is_empty());
    }

    #[test]
    fn duplicates_removed() {
        let out = rank_mirrors(vec!["https://a.test/x".into(), "https://a.test/x".into()]);
        assert_eq!(out.len(), 1);
    }

    #[test]
    fn fallback_preserves_all_urls() {
        let urls = vec!["https://a.test/1".into(), "https://b.test/2".into()];
        let out = rank_with_fallback(urls.clone());
        assert_eq!(out.len(), urls.len());
        assert!(out.contains(&urls[0]));
        assert!(out.contains(&urls[1]));
    }
}
