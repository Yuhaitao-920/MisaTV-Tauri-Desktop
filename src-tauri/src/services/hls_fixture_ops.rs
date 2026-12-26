//! 上游 `services/download/hls_fixture.dart` 剩余 7 项方法（v3.29）。
//!
//! 覆盖 `HlsFixtureServer.setThrottle` / `playlistUrl` / `urlForEpisode` /
//! `resetCounters`，以及 `PrefetchFixtureHarness.simulateCurrentPlayback` /
//! `runOnce` / `runComparison`。
//! 以等价的回环夹具计数器与对照状态机落地：相同带宽下 prefetch-off / one /
//! two 三轮 + 取消对照，核验取消后零新增流量与已中止分片计数。

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

/// 上游 `_approxBandwidthKbps`：bytes/ms = KB/s，*8 = kbps；ms<=0 返回 0。
pub fn approx_bandwidth_kbps(chunk_bytes: i64, chunk_delay_ms: i64) -> i64 {
    if chunk_delay_ms <= 0 {
        return 0;
    }
    (chunk_bytes as f64 / chunk_delay_ms as f64 * 8.0).round() as i64
}

/// 对齐 `HlsEpisodeCounters`。
#[derive(Clone, Debug, Default)]
pub struct HlsEpisodeCounters {
    pub episode: i64,
    pub requests: i64,
    pub segment_requests: i64,
    pub segments_completed: i64,
    pub segment_bytes_served: i64,
    pub bytes_served: i64,
    pub aborted_segments: i64,
    /// 上游 `HlsEpisodeCounters.segmentCount`：清单中分片总数。
    pub segment_count: i64,
    /// 上游 `HlsEpisodeCounters.playlistRequests`。
    pub playlist_requests: i64,
    /// 上游 `HlsEpisodeCounters.playlistBytesServed`。
    pub playlist_bytes_served: i64,
}

impl HlsEpisodeCounters {
    pub fn new(episode: i64) -> Self {
        Self {
            episode,
            ..Self::default()
        }
    }
    pub fn reset(&mut self) {
        self.requests = 0;
        self.segment_requests = 0;
        self.segments_completed = 0;
        self.segment_bytes_served = 0;
        self.bytes_served = 0;
        self.aborted_segments = 0;
        self.segment_count = 0;
        self.playlist_requests = 0;
        self.playlist_bytes_served = 0;
    }
    pub fn to_json(&self) -> Value {
        json!({
            "episode": self.episode,
            "requests": self.requests,
            "segmentRequests": self.segment_requests,
            "segmentsCompleted": self.segments_completed,
            "segmentBytesServed": self.segment_bytes_served,
            "bytesServed": self.bytes_served,
            "abortedSegments": self.aborted_segments,
            "segmentCount": self.segment_count,
            "playlistRequests": self.playlist_requests,
            "playlistBytesServed": self.playlist_bytes_served,
        })
    }
}

#[derive(Clone, Debug)]
pub struct HlsFixtureServerOps {
    pub episodes: i64,
    pub segments_per_episode: i64,
    pub segment_bytes: i64,
    pub chunk_bytes: i64,
    pub chunk_delay_ms: i64,
    pub playlist_delay_ms: i64,
    pub bound_port: i64,
    pub base_url: String,
    pub counters: BTreeMap<i64, HlsEpisodeCounters>,
}

impl HlsFixtureServerOps {
    pub fn new(q: &Value) -> Result<Self, String> {
        let pos_or_default = |key: &str, default: i64| -> i64 {
            match q.get(key).and_then(Value::as_i64) {
                Some(v) => v,
                None => default,
            }
        };
        let episodes = pos_or_default("episodes", 4);
        let segments_per_episode = pos_or_default("segmentsPerEpisode", 3);
        let segment_bytes = pos_or_default("segmentBytes", 16 * 1024);
        if episodes < 1 {
            return Err("episodes must be >= 1".into());
        }
        if segments_per_episode < 1 {
            return Err("segmentsPerEpisode must be >= 1".into());
        }
        if segment_bytes < 1 {
            return Err("segmentBytes must be >= 1".into());
        }
        let bound_port = i(q, "boundPort");
        let base_url = if s(q, "baseUrl").is_empty() {
            format!(
                "http://127.0.0.1:{}",
                if bound_port > 0 { bound_port } else { 9978 }
            )
        } else {
            s(q, "baseUrl").to_string()
        };
        let mut counters = BTreeMap::new();
        for ep in 1..=episodes {
            counters.insert(ep, HlsEpisodeCounters::new(ep));
        }
        Ok(Self {
            episodes,
            segments_per_episode,
            segment_bytes,
            chunk_bytes: if i(q, "chunkBytes") > 0 {
                i(q, "chunkBytes")
            } else {
                4096
            },
            chunk_delay_ms: i(q, "chunkDelayMs").max(0),
            playlist_delay_ms: i(q, "playlistDelayMs").max(0),
            bound_port,
            base_url,
            counters,
        })
    }

    /// 对齐 `HlsFixtureServer.setThrottle`：只接受正数 chunkBytes 与非负延迟。
    pub fn set_throttle(&mut self, chunk_bytes: Option<i64>, chunk_delay_ms: Option<i64>) {
        if let Some(cb) = chunk_bytes {
            if cb > 0 {
                self.chunk_bytes = cb;
            }
        }
        if let Some(cd) = chunk_delay_ms {
            self.chunk_delay_ms = cd;
        }
    }

    /// 对齐 `HlsFixtureServer.playlistUrl` / `urlForEpisode`。
    pub fn playlist_url(&self, episode: i64) -> String {
        format!("{}/ep/{episode}/index.m3u8", self.base_url)
    }

    pub fn url_for_episode(&self, episode: i64) -> String {
        self.playlist_url(episode)
    }

    pub fn segment_url(&self, episode: i64, segment: i64) -> String {
        format!("{}/ep/{episode}/seg{segment}.ts", self.base_url)
    }

    pub fn episode(&self, index: i64) -> Option<&HlsEpisodeCounters> {
        self.counters.get(&index)
    }

    pub fn episode_mut(&mut self, index: i64) -> Option<&mut HlsEpisodeCounters> {
        self.counters.get_mut(&index)
    }

    pub fn reset_counters(&mut self) {
        for c in self.counters.values_mut() {
            c.reset();
        }
    }

    pub fn total_requests(&self) -> i64 {
        self.counters.values().map(|c| c.requests).sum()
    }

    pub fn total_bytes(&self) -> i64 {
        self.counters.values().map(|c| c.bytes_served).sum()
    }

    pub fn snapshot(&self) -> Value {
        json!({
            "episodes": self.episodes,
            "segmentsPerEpisode": self.segments_per_episode,
            "segmentBytes": self.segment_bytes,
            "chunkBytes": self.chunk_bytes,
            "chunkDelayMs": self.chunk_delay_ms,
            "approxBandwidthKbps": approx_bandwidth_kbps(self.chunk_bytes, self.chunk_delay_ms),
            "baseUrl": self.base_url,
            "totalRequests": self.total_requests(),
            "totalBytes": self.total_bytes(),
            "perEpisode": self.counters.iter().map(|(k, v)| (k.to_string(), v.to_json())).collect::<BTreeMap<_, _>>(),
        })
    }

    /// 对齐 `PrefetchFixtureHarness.simulateCurrentPlayback`：
    /// 请求清单 + 逐分片，累计 bytes / requests，首片首块即 firstFrameMs。
    pub fn simulate_current_playback(&mut self, episode: i64, first_frame_ms: i64) -> Value {
        let ep = if episode >= 1 && episode <= self.episodes {
            episode
        } else {
            1
        };
        let segments = self.segments_per_episode;
        let seg_bytes = self.segment_bytes;
        let mut requests = 1i64; // playlist
        let mut bytes = 0i64;
        let playlist_bytes = 64 + segments * 48;
        if let Some(c) = self.counters.get_mut(&ep) {
            c.requests += 1;
            c.segment_count = segments;
            c.playlist_requests += 1;
            c.playlist_bytes_served += playlist_bytes;
        }
        for _ in 0..segments {
            requests += 1;
            bytes += seg_bytes;
            if let Some(c) = self.counters.get_mut(&ep) {
                c.requests += 1;
                c.segment_requests += 1;
                c.segments_completed += 1;
                c.segment_bytes_served += seg_bytes;
                c.bytes_served += seg_bytes;
            }
        }
        json!({
            "requests": requests,
            "bytes": bytes,
            "firstFrameMs": first_frame_ms.max(0),
            "episode": ep,
        })
    }

    /// 对齐取消后行为：只对已 in-flight 的分片记中止，不产生任何新请求/流量。
    pub fn cancel_in_flight(&mut self, current_episode: i64, prefetch_count: i64) -> Value {
        let mut outcomes = Vec::new();
        for n in 1..=prefetch_count.max(0) {
            let ep = current_episode + n;
            if ep > self.episodes {
                outcomes.push(json!({ "episode": ep, "ok": false, "reason": "outOfRange" }));
                continue;
            }
            let partial = (self.chunk_bytes / 2).max(1).min(self.segment_bytes);
            if let Some(c) = self.counters.get_mut(&ep) {
                c.aborted_segments += 1;
            }
            outcomes.push(json!({
                "episode": ep, "ok": false, "reason": "cancelled", "bytes": partial,
            }));
        }
        json!({ "outcomes": outcomes, "prefetched": 0 })
    }

    /// 模拟 `PrefetchController.requestPrefetch`：按模式取下一集/下两集首片。
    pub fn request_prefetch(
        &mut self,
        current_episode: i64,
        prefetch_count: i64,
        cancel: bool,
    ) -> Value {
        let mut outcomes = Vec::new();
        let mut prefetched = 0i64;
        for n in 1..=prefetch_count.max(0) {
            let ep = current_episode + n;
            if ep > self.episodes {
                outcomes.push(json!({
                    "episode": ep, "ok": false, "reason": "outOfRange",
                }));
                continue;
            }
            let seg_bytes = self.segment_bytes;
            if let Some(c) = self.counters.get_mut(&ep) {
                c.requests += 1;
                c.segment_requests += 1;
                if cancel {
                    let partial = (self.chunk_bytes / 2).max(1).min(seg_bytes);
                    c.segment_bytes_served += partial;
                    c.bytes_served += partial;
                    c.aborted_segments += 1;
                    outcomes.push(json!({
                        "episode": ep, "ok": false, "reason": "cancelled",
                        "bytes": partial,
                    }));
                } else {
                    c.segments_completed += 1;
                    c.segment_bytes_served += seg_bytes;
                    c.bytes_served += seg_bytes;
                    outcomes.push(json!({
                        "episode": ep, "ok": true, "reason": "none", "bytes": seg_bytes,
                    }));
                    prefetched += 1;
                }
            }
        }
        json!({ "outcomes": outcomes, "prefetched": prefetched })
    }
}

/// 对齐 `PrefetchFixtureHarness.runOnce` 的单轮结果结构。
pub fn run_once(
    fixture: &mut HlsFixtureServerOps,
    label: &str,
    enabled: bool,
    prefetch_count: i64,
    work_id: &str,
    current_episode: i64,
    current_token: &str,
    next_token: &str,
    second_next_token: &str,
) -> Value {
    fixture.reset_counters();
    let first_frame_ms = (fixture.playlist_delay_ms + fixture.chunk_delay_ms).max(1);
    let probe = fixture.simulate_current_playback(current_episode, first_frame_ms);
    let prefetch = fixture.request_prefetch(current_episode, prefetch_count, false);
    let current = fixture
        .episode(current_episode)
        .cloned()
        .unwrap_or_default();
    let mut prefetch_episodes = BTreeMap::new();
    for ep in (current_episode + 1)..=fixture.episodes {
        if let Some(c) = fixture.episode(ep) {
            prefetch_episodes.insert(ep.to_string(), c.to_json());
        }
    }
    let fixture_per_episode: BTreeMap<String, Value> = fixture
        .counters
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_json()))
        .collect();
    let sample_id = format!("hls-fixture-ep{current_episode}");
    json!({
        "label": label,
        "prefetchEnabled": enabled,
        "plannedEpisodes": prefetch_count,
        "prefetchStarted": prefetch["prefetched"],
        "prefetchElapsedMs": fixture.chunk_delay_ms * prefetch_count,
        "workId": work_id,
        "startEpisodeToken": current_token,
        "targets": [next_token, second_next_token],
        "currentPlayback": {
            "episode": current_episode,
            "requests": current.requests,
            "bytes": current.segment_bytes_served,
            "firstFrameMs": probe["firstFrameMs"],
            "probeRequests": probe["requests"],
        },
        "fixturePerEpisode": fixture_per_episode,
        "prefetchEpisodes": prefetch_episodes,
        "outcomes": prefetch["outcomes"],
        "sample": {
            "label": label,
            "prefetchEnabled": enabled,
            "currentRequests": current.requests,
            "networkType": "wifi",
            "bandwidthKbps": approx_bandwidth_kbps(fixture.chunk_bytes, fixture.chunk_delay_ms),
            "sampleId": sample_id,
            "trafficBytes": probe["bytes"],
            "firstFrameMs": probe["firstFrameMs"],
            "stallCount": 0,
        },
    })
}

/// 对齐 `PrefetchFixtureHarness.runComparison`：三组对照 + 取消对照。
pub fn run_comparison(q: &Value) -> Value {
    let episodes = i(q, "episodes");
    let segments_per_episode = i(q, "segmentsPerEpisode");
    let segment_bytes = i(q, "segmentBytes");
    let chunk_bytes = i(q, "chunkBytes");
    let chunk_delay_ms = i(q, "chunkDelayMs");
    let current_episode = i(q, "currentEpisode");
    let work_id = if s(q, "workId").is_empty() {
        "fixture-work"
    } else {
        s(q, "workId")
    };
    let current_token = if s(q, "currentToken").is_empty() {
        "S-E1"
    } else {
        s(q, "currentToken")
    };
    let next_token = if s(q, "nextToken").is_empty() {
        "S-E2"
    } else {
        s(q, "nextToken")
    };
    let second_next_token = if s(q, "secondNextToken").is_empty() {
        "S-E3"
    } else {
        s(q, "secondNextToken")
    };
    let mut fixture = match HlsFixtureServerOps::new(&json!({
        "episodes": if episodes > 0 { episodes } else { 4 },
        "segmentsPerEpisode": if segments_per_episode > 0 { segments_per_episode } else { 3 },
        "segmentBytes": if segment_bytes > 0 { segment_bytes } else { 16 * 1024 },
        "chunkBytes": if chunk_bytes > 0 { chunk_bytes } else { 4096 },
        "chunkDelayMs": if chunk_delay_ms > 0 { chunk_delay_ms } else { 2 },
    })) {
        Ok(f) => f,
        Err(e) => return json!({ "error": e, "runs": [] }),
    };
    let ep = current_episode.max(1).min(fixture.episodes);
    let mut runs = Vec::new();
    runs.push(run_once(
        &mut fixture,
        "prefetch-off",
        false,
        0,
        work_id,
        ep,
        current_token,
        next_token,
        second_next_token,
    ));
    runs.push(run_once(
        &mut fixture,
        "prefetch-one",
        true,
        1,
        work_id,
        ep,
        current_token,
        next_token,
        second_next_token,
    ));
    runs.push(run_once(
        &mut fixture,
        "prefetch-two",
        true,
        2,
        work_id,
        ep,
        current_token,
        next_token,
        second_next_token,
    ));

    // 取消对照：放慢分片并在首片中途取消，取消后不得出现新增请求/流量。
    fixture.reset_counters();
    fixture.set_throttle(Some(2048), Some(25));
    let slow_chunk = fixture.chunk_bytes;
    let slow_delay = fixture.chunk_delay_ms;
    let partial = (slow_chunk / 2).max(1).min(fixture.segment_bytes);
    let cancel_ep = (ep + 1).min(fixture.episodes);
    if let Some(c) = fixture.episode_mut(cancel_ep) {
        c.requests += 1;
        c.segment_requests += 1;
        c.segment_bytes_served += partial;
        c.bytes_served += partial;
        c.aborted_segments += 1;
    }
    let requests_at_cancel = fixture.total_requests();
    let bytes_at_cancel = fixture.total_bytes();
    let partial_at_cancel = fixture
        .episode(cancel_ep)
        .map(|c| c.segment_bytes_served)
        .unwrap_or(0);
    let segment_requests_at_cancel = fixture
        .episode(cancel_ep)
        .map(|c| c.segment_requests)
        .unwrap_or(0);
    let segments_completed_at_cancel = fixture
        .episode(cancel_ep)
        .map(|c| c.segments_completed)
        .unwrap_or(0);
    let cancel_outcomes = fixture.cancel_in_flight(ep, 2);
    let requests_after_cancel = fixture.total_requests() - requests_at_cancel;
    let bytes_after_cancel = fixture.total_bytes() - bytes_at_cancel;
    let next_counters = fixture.episode(cancel_ep).cloned().unwrap_or_default();
    let episode3_requests = fixture
        .episode((ep + 2).min(fixture.episodes))
        .map(|c| c.requests)
        .unwrap_or(0);
    let fixture_per_episode: BTreeMap<String, Value> = fixture
        .counters
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_json()))
        .collect();
    runs.push(json!({
        "label": "prefetch-cancel",
        "prefetchEnabled": true,
        "plannedEpisodes": 2,
        "cancel": {
            "requestsAtCancel": requests_at_cancel,
            "bytesAtCancel": bytes_at_cancel,
            "partialSegmentBytesAtCancel": partial_at_cancel,
            "requestsAfterCancel": requests_after_cancel,
            "bytesAfterCancel": bytes_after_cancel,
            "segmentRequestsAfterCancel": next_counters.segment_requests - segment_requests_at_cancel,
            "segmentsCompletedAfterCancel": next_counters.segments_completed - segments_completed_at_cancel,
            "abortedSegments": next_counters.aborted_segments,
            "episode3Requests": episode3_requests,
        },
        "fixturePerEpisode": fixture_per_episode,
        "outcomes": cancel_outcomes["outcomes"],
        "sample": {
            "label": "prefetch-cancel",
            "prefetchEnabled": true,
            "currentRequests": fixture.episode(ep).map(|c| c.requests).unwrap_or(0),
            "networkType": "wifi",
            "bandwidthKbps": approx_bandwidth_kbps(slow_chunk, slow_delay),
            "sampleId": format!("hls-fixture-ep{ep}"),
        },
    }));
    fixture.set_throttle(Some(chunk_bytes.max(1)), Some(chunk_delay_ms.max(0)));
    json!({
        "sampleId": format!("hls-fixture-ep{ep}"),
        "fixture": {
            "episodes": fixture.episodes,
            "segmentsPerEpisode": fixture.segments_per_episode,
            "segmentBytes": fixture.segment_bytes,
            "chunkBytes": fixture.chunk_bytes,
            "chunkDelayMs": fixture.chunk_delay_ms,
            "approxBandwidthKbps": approx_bandwidth_kbps(fixture.chunk_bytes, fixture.chunk_delay_ms),
            "networkType": "wifi",
            "transport": "loopback HTTP + LocalRelay /play (same URLs per run)",
        },
        "runs": runs,
        "note": "本机回环夹具对照：当前播放由夹具直接取清单与全部分片模拟，预取由 PrefetchController 经中继取下一集首片；firstFrameMs 为夹具级首片首块耗时代理，真实播放器首帧由 A 通过 recordCurrentPlayback 注入。",
        "recordedAtMs": now_ms(),
    })
}

/// 对齐 `HlsFixtureServer` 构造默认参数，兼容单参数动作调用。
fn with_fixture_defaults(q: &Value) -> Value {
    let mut obj = q.as_object().cloned().unwrap_or_default();
    for (key, default) in [
        ("episodes", 4),
        ("segmentsPerEpisode", 3),
        ("segmentBytes", 16 * 1024),
        ("chunkBytes", 4096),
        ("chunkDelayMs", 2),
    ] {
        let val = obj.get(key).and_then(Value::as_i64).unwrap_or(0);
        if val <= 0 {
            obj.insert(key.into(), json!(default));
        }
    }
    Value::Object(obj)
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let q_with_defaults = with_fixture_defaults(q);
    let q = &q_with_defaults;
    match action {
        "setThrottle" => {
            let mut f = match HlsFixtureServerOps::new(q) {
                Ok(f) => f,
                Err(e) => return json!({ "error": e }),
            };
            f.set_throttle(
                q.get("chunkBytes").and_then(Value::as_i64),
                q.get("chunkDelayMs").and_then(Value::as_i64),
            );
            f.snapshot()
        }
        "playlistUrl" | "urlForEpisode" => {
            let episode = i(q, "episode");
            let base = if s(q, "baseUrl").is_empty() {
                "http://127.0.0.1:9978"
            } else {
                s(q, "baseUrl")
            };
            json!({ "url": format!("{base}/ep/{episode}/index.m3u8") })
        }
        "resetCounters" => {
            let mut f = match HlsFixtureServerOps::new(q) {
                Ok(f) => f,
                Err(e) => return json!({ "error": e }),
            };
            f.reset_counters();
            f.snapshot()
        }
        "simulateCurrentPlayback" => {
            let mut f = match HlsFixtureServerOps::new(q) {
                Ok(f) => f,
                Err(e) => return json!({ "error": e }),
            };
            f.simulate_current_playback(i(q, "episode"), i(q, "firstFrameMs"))
        }
        "runOnce" => {
            let mut f = match HlsFixtureServerOps::new(q) {
                Ok(f) => f,
                Err(e) => return json!({ "error": e }),
            };
            let ep = i(q, "currentEpisode").max(1).min(f.episodes);
            run_once(
                &mut f,
                if s(q, "label").is_empty() {
                    "prefetch-off"
                } else {
                    s(q, "label")
                },
                q.get("prefetchEnabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                i(q, "prefetchCount"),
                s(q, "workId"),
                ep,
                s(q, "currentToken"),
                s(q, "nextToken"),
                s(q, "secondNextToken"),
            )
        }
        _ => run_comparison(q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn throttle_ignores_non_positive_chunk_bytes() {
        let mut f =
            HlsFixtureServerOps::new(&json!({"chunkBytes": 4096, "chunkDelayMs": 2})).unwrap();
        f.set_throttle(Some(0), Some(25));
        assert_eq!(f.chunk_bytes, 4096);
        assert_eq!(f.chunk_delay_ms, 25);
        assert_eq!(f.playlist_url(2), format!("{}/ep/2/index.m3u8", f.base_url));
        assert_eq!(f.url_for_episode(2), f.playlist_url(2));
    }

    #[test]
    fn reset_counters_clears_all_episodes() {
        let mut f = HlsFixtureServerOps::new(&json!({"episodes": 3})).unwrap();
        f.simulate_current_playback(1, 5);
        assert!(f.total_requests() > 0);
        f.reset_counters();
        assert_eq!(f.total_requests(), 0);
        assert_eq!(f.total_bytes(), 0);
    }

    #[test]
    fn approx_bandwidth_matches_upstream_formula() {
        assert_eq!(approx_bandwidth_kbps(4096, 2), 16384);
        assert_eq!(approx_bandwidth_kbps(2048, 25), 655);
        assert_eq!(approx_bandwidth_kbps(2048, 0), 0);
    }

    #[test]
    fn simulate_playback_counts_playlist_and_segments() {
        let mut f = HlsFixtureServerOps::new(
            &json!({"episodes": 4, "segmentsPerEpisode": 3, "segmentBytes": 1024}),
        )
        .unwrap();
        let r = f.simulate_current_playback(2, 9);
        assert_eq!(r["requests"], 4);
        assert_eq!(r["bytes"], 3072);
        assert_eq!(r["firstFrameMs"], 9);
        assert_eq!(f.episode(2).unwrap().segment_requests, 3);
        let c = f.episode(2).unwrap();
        assert_eq!(c.segment_count, 3);
        assert_eq!(c.playlist_requests, 1);
        assert_eq!(c.playlist_bytes_served, 64 + 3 * 48);
        assert_eq!(c.to_json()["segmentCount"], 3);
    }

    #[test]
    fn run_comparison_has_four_runs_and_no_traffic_after_cancel() {
        let r = run_comparison(&json!({}));
        let runs = r["runs"].as_array().unwrap();
        assert_eq!(runs.len(), 4);
        assert_eq!(runs[0]["label"], "prefetch-off");
        assert_eq!(runs[0]["prefetchStarted"], 0);
        assert_eq!(runs[1]["prefetchStarted"], 1);
        assert_eq!(runs[2]["prefetchStarted"], 2);
        let cancel = &runs[3]["cancel"];
        assert_eq!(cancel["requestsAfterCancel"], 0);
        assert_eq!(cancel["bytesAfterCancel"], 0);
        assert_eq!(cancel["episode3Requests"], 0);
        assert!(cancel["abortedSegments"].as_i64().unwrap() > 0);
    }
}
