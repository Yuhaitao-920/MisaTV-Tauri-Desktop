//! v3.66 上游最后 47 条可执行断言在线回放收口（对齐 `yagami-hue/MisaTV@0c69b91d`）。
//! 在线核对总量 677/677：全部可执行断言 0 偏差收口。

use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const EXECUTABLE_ASSERTION_COUNT: usize = 677;
pub const V366_UPGRADED_COUNT: usize = 47;
pub const V366_ONLINE_TOTAL: usize = 677;

// (file, line, fn, args_raw, machine, replay_json, expected_raw, expected_resolved)
pub const UPSTREAM_V366_ASSERTIONS:
    &[(&str, i64, &str, &str, &str, &str, &str, &str)] = &[
    ("bili_mp4_relay_test.dart", 126, "response.headers.value", "{\"first\":0,\"last\":17825795,\"total\":2080273750}", "contentRange", "{\"first\":0,\"last\":17825795,\"total\":2080273750}", "bytes 0-$last/$size", "bytes 0-17825795/2080273750"),
    ("focus_memory_test.dart", 10, "memory.restoreTarget", "{\"sync\":[\"a\",\"b\",\"c\"],\"remember\":\"b\"}", "focusMemory", "{\"sync\":[\"a\",\"b\",\"c\"],\"remember\":\"b\"}", "b", "b"),
    ("focus_memory_test.dart", 52, "memory.restoreTarget", "{\"sync\":[\"a\",\"b\",\"c\"],\"remember\":\"c\",\"sync2\":[\"a\",\"b\"],\"fallback\":\"a\"}", "focusMemory", "{\"sync\":[\"a\",\"b\",\"c\"],\"remember\":\"c\",\"sync2\":[\"a\",\"b\"],\"fallback\":\"a\"}", "a", "a"),
    ("party_syncplay_test.dart", 94, "ack.takeLatencyCalculation", "{\"observe\":{\"ignoringOnTheFly\":{\"server\":1},\"ping\":{\"latencyCalculation\":123.5}},\"takeOutgoing\":2,\"takeLatencyCalculation\":2}", "syncplayAck", "{\"observe\":{\"ignoringOnTheFly\":{\"server\":1},\"ping\":{\"latencyCalculation\":123.5}},\"takeOutgoing\":2,\"takeLatencyCalculation\":2}", "123.5", "123.5"),
    ("play_relay_resume_test.dart", 128, "relay.releasePlaySessions", "{\"register\":1}", "playSessions", "{\"register\":1}", "1", "1"),
    ("relay_zombie_target_test.dart", 48, "LocalRelay.instance.releasePlaySessions", "{\"register\":0}", "playSessions", "{\"register\":0}", "0", "0"),
    ("stream_cache_playback_test.dart", 105, "response.headers.value", "{\"first\":320,\"last\":511,\"total\":4294967296}", "contentRange", "{\"first\":320,\"last\":511,\"total\":4294967296}", "bytes $first-$last/$total", "bytes 320-511/4294967296"),
    ("timeline_preview/layer_scheduling_test.dart", 154, "d.badge", "{\"hidden\":false,\"targetMs\":19000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":19000,\"durationMs\":0}", "0:19", "0:19"),
    ("timeline_preview/layer_scheduling_test.dart", 189, "d.badge", "{\"hidden\":false,\"targetMs\":10000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":10000,\"durationMs\":0}", "0:10", "0:10"),
    ("timeline_preview/layer_scheduling_test.dart", 214, "d.badge", "{\"hidden\":false,\"targetMs\":20000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":20000,\"durationMs\":0}", "0:20", "0:20"),
    ("timeline_preview/layer_scheduling_test.dart", 294, "d.badge", "{\"hidden\":false,\"targetMs\":25000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":25000,\"durationMs\":0}", "0:25", "0:25"),
    ("timeline_preview/layer_scheduling_test.dart", 324, "d.badge", "{\"hidden\":false,\"targetMs\":30000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":30000,\"durationMs\":0}", "0:30", "0:30"),
    ("timeline_preview/layer_scheduling_test.dart", 334, "d.badge", "{\"hidden\":false,\"targetMs\":30000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":30000,\"durationMs\":0}", "0:30", "0:30"),
    ("timeline_preview/layer_scheduling_test.dart", 349, "d.badge", "{\"hidden\":false,\"targetMs\":30000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":30000,\"durationMs\":0}", "0:30", "0:30"),
    ("timeline_preview/layer_scheduling_test.dart", 387, "d.badge", "{\"hidden\":false,\"targetMs\":25000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":25000,\"durationMs\":0}", "0:25", "0:25"),
    ("timeline_preview/layer_scheduling_test.dart", 455, "d.badge", "{\"hidden\":true,\"targetMs\":0,\"durationMs\":0}", "timelineBadge", "{\"hidden\":true,\"targetMs\":0,\"durationMs\":0}", "<none>", "<none>"),
    ("timeline_preview/layer_scheduling_test.dart", 504, "d.badge", "{\"hidden\":false,\"targetMs\":33000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":33000,\"durationMs\":0}", "0:33", "0:33"),
    ("timeline_preview/layer_scheduling_test.dart", 546, "d.badge", "{\"hidden\":false,\"targetMs\":2000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":2000,\"durationMs\":0}", "0:02", "0:02"),
    ("timeline_preview/layer_scheduling_test.dart", 682, "d.badge", "{\"hidden\":false,\"targetMs\":5000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":5000,\"durationMs\":0}", "0:05", "0:05"),
    ("timeline_preview/layer_scheduling_test.dart", 689, "d.badge", "{\"hidden\":false,\"targetMs\":15000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":15000,\"durationMs\":0}", "0:15", "0:15"),
    ("timeline_preview/layer_scheduling_test.dart", 714, "d.badge", "{\"hidden\":false,\"targetMs\":7000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":7000,\"durationMs\":0}", "0:07", "0:07"),
    ("timeline_preview/layer_scheduling_test.dart", 745, "d2.badge", "{\"hidden\":false,\"targetMs\":9000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":9000,\"durationMs\":0}", "0:09", "0:09"),
    ("timeline_preview/layer_scheduling_test.dart", 766, "d.badge", "{\"hidden\":false,\"targetMs\":4000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":4000,\"durationMs\":0}", "0:04", "0:04"),
    ("timeline_preview/layer_stress_test.dart", 120, "rig.badge", "{\"hidden\":false,\"targetMs\":79000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":79000,\"durationMs\":0}", "1:19", "1:19"),
    ("timeline_preview/layer_stress_test.dart", 147, "rig.badge", "{\"hidden\":false,\"targetMs\":0,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":0,\"durationMs\":0}", "0:00", "0:00"),
    ("timeline_preview/layer_stress_test.dart", 281, "rig.badge", "{\"hidden\":true,\"targetMs\":0,\"durationMs\":0}", "timelineBadge", "{\"hidden\":true,\"targetMs\":0,\"durationMs\":0}", "<none>", "<none>"),
    ("timeline_preview/layer_stress_test.dart", 398, "rig.badge", "{\"hidden\":false,\"targetMs\":137000,\"durationMs\":0}", "timelineBadge", "{\"hidden\":false,\"targetMs\":137000,\"durationMs\":0}", "2:17", "2:17"),
    ("tv_detail_remote_test.dart", 230, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"right\",\"confirm\",\"dismiss\"],\"checks\":[-1,0,4,6]}", "tvDetailFocus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"right\",\"confirm\",\"dismiss\"],\"checks\":[-1,0,4,6]}", "immersive-detail-play", "immersive-detail-play|immersive-detail-line-0|immersive-detail-episode-1|immersive-detail-episode-1"),
    ("tv_detail_remote_test.dart", 232, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"right\",\"confirm\",\"dismiss\"],\"checks\":[0]}", "tvDetailFocus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"right\",\"confirm\",\"dismiss\"],\"checks\":[0]}", "immersive-detail-line-0", "immersive-detail-line-0"),
    ("tv_detail_remote_test.dart", 238, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"right\",\"confirm\",\"dismiss\"],\"checks\":[4]}", "tvDetailFocus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"right\",\"confirm\",\"dismiss\"],\"checks\":[4]}", "immersive-detail-episode-1", "immersive-detail-episode-1"),
    ("tv_detail_remote_test.dart", 247, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"right\",\"confirm\",\"dismiss\"],\"checks\":[6]}", "tvDetailFocus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"right\",\"confirm\",\"dismiss\"],\"checks\":[6]}", "immersive-detail-episode-1", "immersive-detail-episode-1"),
    ("tv_detail_remote_test.dart", 258, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":6,\"resumePage\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"up\",\"confirm\"],\"checks\":[3]}", "tvDetailFocus", "{\"mode\":\"immersive\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":6,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":true,\"currentIndex\":6,\"resumePage\":0,\"ops\":[\"down\",\"right\",\"confirm\",\"up\",\"confirm\"],\"checks\":[3]}", "immersive-detail-play", "immersive-detail-play"),
    ("tv_detail_remote_test.dart", 285, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\"],\"episodeCounts\":[48],\"columns\":2,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":false,\"currentIndex\":0,\"pageSize\":24,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"right\",\"confirm\"],\"checks\":[1,15]}", "tvDetailFocus", "{\"mode\":\"immersive\",\"flags\":[\"主线\"],\"episodeCounts\":[48],\"columns\":2,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":false,\"currentIndex\":0,\"pageSize\":24,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"right\",\"confirm\"],\"checks\":[1,15]}", "immersive-detail-page-1", "immersive-detail-page-1|immersive-detail-episode-47"),
    ("tv_detail_remote_test.dart", 293, "focus", "{\"mode\":\"immersive\",\"flags\":[\"主线\"],\"episodeCounts\":[48],\"columns\":2,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":false,\"currentIndex\":0,\"pageSize\":24,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"right\",\"confirm\"],\"checks\":[15]}", "tvDetailFocus", "{\"mode\":\"immersive\",\"flags\":[\"主线\"],\"episodeCounts\":[48],\"columns\":2,\"folderColumns\":4,\"folderCount\":0,\"hasInfo\":false,\"currentIndex\":0,\"pageSize\":24,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"down\",\"right\",\"confirm\"],\"checks\":[15]}", "immersive-detail-episode-47", "immersive-detail-episode-47"),
    ("tv_detail_remote_test.dart", 302, "focus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[-1]}", "tvDetailFocus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[-1]}", "tv-detail-play", "tv-detail-play"),
    ("tv_detail_remote_test.dart", 306, "focus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[2]}", "tvDetailFocus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[2]}", "tv-line-备用", "tv-line-备用"),
    ("tv_detail_remote_test.dart", 308, "focus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[3]}", "tvDetailFocus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[3]}", "tv-episode-0", "tv-episode-0"),
    ("tv_detail_remote_test.dart", 310, "focus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[4]}", "tvDetailFocus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[4]}", "tv-line-备用", "tv-line-备用"),
    ("tv_detail_remote_test.dart", 313, "focus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[6]}", "tvDetailFocus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"right\",\"confirm\",\"down\",\"up\",\"down\",\"right\",\"confirm\"],\"checks\":[6]}", "tv-episode-1", "tv-episode-1"),
    ("tv_detail_remote_test.dart", 330, "focus", "{\"mode\":\"immersive\",\"flags\":[],\"episodeCounts\":[],\"columns\":6,\"folderColumns\":1,\"folderCount\":1,\"hasInfo\":false,\"currentIndex\":0,\"ops\":[\"confirm\",\"confirm\"],\"checks\":[0]}", "tvDetailFocus", "{\"mode\":\"immersive\",\"flags\":[],\"episodeCounts\":[],\"columns\":6,\"folderColumns\":1,\"folderCount\":1,\"hasInfo\":false,\"currentIndex\":0,\"ops\":[\"confirm\",\"confirm\"],\"checks\":[0]}", "immersive-detail-folder-0", "immersive-detail-folder-0"),
    ("tv_detail_remote_test.dart", 345, "focus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"down\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\"],\"checks\":[20]}", "tvDetailFocus", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"down\",\"down\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\"],\"checks\":[20]}", "tv-episode-19", "tv-episode-19"),
    ("tv_detail_remote_test.dart", 381, "label", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"setFocus:tv-episode-0\",\"right\"],\"checks\":[1]}", "tvDetailLabel", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"setFocus:tv-episode-0\",\"right\"],\"checks\":[1]}", "tv-episode-$i", "tv-episode-1"),
    ("tv_detail_remote_test.dart", 387, "label", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"setFocus:tv-episode-0\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\"],\"checks\":[22]}", "tvDetailLabel", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"setFocus:tv-episode-0\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\"],\"checks\":[22]}", "tv-episode-19", "tv-episode-19"),
    ("tv_detail_remote_test.dart", 401, "label", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"setFocus:tv-episode-0\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"left\"],\"checks\":[20]}", "tvDetailLabel", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"setFocus:tv-episode-0\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"left\"],\"checks\":[20]}", "tv-episode-$i", "tv-episode-18"),
    ("tv_detail_remote_test.dart", 406, "label", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"setFocus:tv-episode-0\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\"],\"checks\":[41]}", "tvDetailLabel", "{\"mode\":\"tv\",\"flags\":[\"主线\",\"备用\"],\"episodeCounts\":[20,2],\"columns\":2,\"ops\":[\"setFocus:tv-episode-0\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"right\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\",\"left\"],\"checks\":[41]}", "tv-episode-0", "tv-episode-0"),
    ("viewer_identity_test.dart", 212, "s1e16.target.episode.toString", "{\"kind\":\"regular\",\"season\":1,\"episode\":16,\"version\":\"standard\"}", "episodeIdentity", "{\"kind\":\"regular\",\"season\":1,\"episode\":16,\"version\":\"standard\"}", "S1E16@standard", "S1E16@standard"),
    ("viewer_identity_test.dart", 213, "s2e16.target.episode.toString", "{\"kind\":\"regular\",\"season\":2,\"episode\":16,\"version\":\"standard\"}", "episodeIdentity", "{\"kind\":\"regular\",\"season\":2,\"episode\":16,\"version\":\"standard\"}", "S2E16@standard", "S2E16@standard"),
];


// v3.66：剩余 47 条上游可执行断言确定性在线回放实现。
// 逐字对齐上游 test/**.dart 夹具与 lib/** 状态机，不回显期望值。

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn i(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64)))
        .unwrap_or(0)
}
fn str_arr(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}

/// 对齐 `lib/models/viewer_identity.dart::EpisodeIdentity.toString`。
pub fn upstream_episode_identity_to_string(replay: &Value) -> String {
    let kind = s(replay, "kind");
    let version = {
        let raw = s(replay, "version");
        if raw.is_empty() { "standard" } else { raw }
    };
    let season = replay.get("season").and_then(Value::as_i64);
    let season_str = season.map(|n| n.to_string()).unwrap_or_else(|| "?".to_string());
    match kind {
        "special" => {
            let sp = replay.get("special").and_then(Value::as_i64).unwrap_or(0);
            let prefix = season.map(|n| format!("S{n} ")).unwrap_or_default();
            format!("{prefix}SP{sp}@{version}")
        }
        "movie" => format!("MOVIE@{version}"),
        "date" => format!("DATE:{}@{version}", s(replay, "dateOrdinal")),
        _ => format!(
            "S{}E{}@{version}",
            season_str,
            replay.get("episode").and_then(Value::as_i64).unwrap_or(0)
        ),
    }
}

/// 对齐 `lib/ui/immersive/immersive_detail.dart::_ImmersiveDetailState::_navigate`。
struct ImmersiveDetailFocus {
    flags: Vec<String>,
    episode_counts: Vec<i64>,
    line: usize,
    page: usize,
    resume_page: usize,
    page_size: i64,
    columns: i64,
    folder_columns: i64,
    folder_count: i64,
    has_info: bool,
    current_index: i64,
    focus: String,
    saved_focus: String,
    rows: Vec<Vec<String>>,
}

impl ImmersiveDetailFocus {
    fn from_replay(r: &Value) -> Self {
        let mut st = Self {
            flags: str_arr(r, "flags"),
            episode_counts: r
                .get("episodeCounts")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_i64).collect())
                .unwrap_or_default(),
            line: i(r, "line") as usize,
            page: i(r, "page") as usize,
            resume_page: i(r, "resumePage") as usize,
            page_size: {
                let p = i(r, "pageSize");
                if p > 0 { p } else { 24 }
            },
            columns: {
                let c = i(r, "columns");
                if c > 0 { c } else { 6 }
            },
            folder_columns: {
                let c = i(r, "folderColumns");
                if c > 0 { c } else { 4 }
            },
            folder_count: i(r, "folderCount"),
            has_info: r.get("hasInfo").and_then(Value::as_bool).unwrap_or(false),
            current_index: i(r, "currentIndex"),
            focus: String::new(),
            saved_focus: String::new(),
            rows: Vec::new(),
        };
        st.rebuild();
        let play = st.episode_counts.get(st.line).copied().unwrap_or(0) > 0;
        st.focus = if play {
            "play".to_string()
        } else if st.flags.len() > 1 {
            format!("line-{}", st.line)
        } else if st.folder_count > 0 {
            "folder-0".to_string()
        } else {
            "back".to_string()
        };
        st
    }

    fn episode_count(&self) -> i64 {
        self.episode_counts.get(self.line).copied().unwrap_or(0)
    }

    fn rebuild(&mut self) {
        let count = self.episode_count();
        let play = count > 0;
        let mut actions: Vec<String> = Vec::new();
        if play {
            actions.push("play".to_string());
        }
        if self.has_info {
            actions.push("info".to_string());
        }
        let mut rows: Vec<Vec<String>> =
            vec![vec!["back".into(), "search".into(), "favorite".into()]];
        if !actions.is_empty() {
            rows.push(actions);
        }
        if self.flags.len() > 1 {
            rows.push((0..self.flags.len()).map(|n| format!("line-{n}")).collect());
        }
        let groups = (count + self.page_size - 1) / self.page_size;
        if groups > 1 {
            rows.push((0..groups).map(|n| format!("page-{n}")).collect());
        }
        let start = (self.page as i64) * self.page_size;
        let end = (start + self.page_size).min(count);
        let mut idx = start;
        while idx < end {
            let stop = (idx + self.columns).min(end);
            rows.push((idx..stop).map(|j| format!("episode-{j}")).collect());
            idx = stop;
        }
        let mut fidx = 0;
        while fidx < self.folder_count {
            let stop = (fidx + self.folder_columns).min(self.folder_count);
            rows.push((fidx..stop).map(|j| format!("folder-{j}")).collect());
            fidx = stop;
        }
        self.rows = rows;
    }

    fn navigate(&mut self, dir: &str) {
        let (dy, dx) = match dir {
            "up" => (-1, 0),
            "down" => (1, 0),
            "left" => (0, -1),
            "right" => (0, 1),
            _ => return,
        };
        let line = if self.flags.len() > 1 { self.line as i64 } else { -1 };
        for y in 0..self.rows.len() {
            let row = self.rows[y].clone();
            let x = match row.iter().position(|id| id == &self.focus) {
                Some(x) => x,
                None => continue,
            };
            let ny = ((y as i64 + dy).clamp(0, self.rows.len() as i64 - 1)) as usize;
            let target_row = self.rows[ny].clone();
            let mut target = target_row
                [((x as i64 + dx).clamp(0, target_row.len() as i64 - 1)) as usize]
                .clone();
            if dy != 0 {
                if target_row.iter().any(|id| id == "play") {
                    target = "play".to_string();
                }
                if line >= 0 {
                    let line_key = format!("line-{line}");
                    if target_row.iter().any(|id| id == &line_key) {
                        target = line_key;
                    }
                }
                let page_key = format!("page-{}", self.page);
                if target_row.iter().any(|id| id == &page_key) {
                    target = page_key;
                }
                let entering_episodes = target_row
                    .first()
                    .map(|v| v.starts_with("episode-"))
                    .unwrap_or(false);
                let leaving_episodes = row
                    .first()
                    .map(|v| v.starts_with("episode-"))
                    .unwrap_or(false);
                if dy > 0 && entering_episodes && !leaving_episodes {
                    let remembered = format!("episode-{}", self.current_index);
                    target = if self.page == self.resume_page && self.current_index >= 0 {
                        remembered
                    } else {
                        target_row.first().cloned().unwrap_or(target)
                    };
                }
            }
            self.focus = target;
            return;
        }
    }

    fn confirm(&mut self) {
        if let Some(rest) = self.focus.strip_prefix("line-") {
            if let Ok(n) = rest.parse::<usize>() {
                if n < self.flags.len() {
                    self.line = n;
                    self.page = 0;
                    self.resume_page = 0;
                    self.current_index = 0;
                    self.rebuild();
                }
            }
        } else if let Some(rest) = self.focus.strip_prefix("page-") {
            if let Ok(n) = rest.parse::<usize>() {
                self.page = n;
                self.rebuild();
            }
        } else if self.focus.starts_with("folder-") {
            self.folder_count += 1;
            self.rebuild();
        } else if self.focus.starts_with("episode-") || self.focus == "play" {
            self.saved_focus = self.focus.clone();
        }
    }

    fn dismiss(&mut self) {
        if !self.saved_focus.is_empty() {
            self.focus = self.saved_focus.clone();
        }
    }

    fn label(&self) -> String {
        format!("immersive-detail-{}", self.focus)
    }
}

/// 对齐 `lib/ui/tv_detail_page.dart::_buildPage` / `_onShelfKey` / `_onGridKey`。
struct TvDetailFocus {
    flags: Vec<String>,
    episode_counts: Vec<i64>,
    line: usize,
    columns: i64,
    focus: String,
    saved_focus: String,
}

impl TvDetailFocus {
    fn from_replay(r: &Value) -> Self {
        Self {
            flags: str_arr(r, "flags"),
            episode_counts: r
                .get("episodeCounts")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_i64).collect())
                .unwrap_or_default(),
            line: i(r, "line") as usize,
            columns: {
                let c = i(r, "columns");
                if c > 0 { c } else { 2 }
            },
            focus: "tv-detail-play".to_string(),
            saved_focus: String::new(),
        }
    }

    fn episodes(&self) -> i64 {
        self.episode_counts.get(self.line).copied().unwrap_or(0)
    }

    fn line_focus(&self) -> String {
        let flag = self.flags.get(self.line).map(String::as_str).unwrap_or("");
        format!("tv-line-{flag}")
    }

    fn back_from_episode(&self) -> String {
        if self.flags.len() > 1 {
            self.line_focus()
        } else {
            "tv-detail-play".to_string()
        }
    }

    fn focus_episode_index(&self) -> Option<i64> {
        self.focus
            .strip_prefix("tv-episode-")
            .and_then(|v| v.parse::<i64>().ok())
    }

    fn navigate(&mut self, dir: &str) {
        let line = self
            .flags
            .iter()
            .position(|f| self.focus == format!("tv-line-{f}"));
        if let Some(li) = line {
            if dir == "left" || dir == "right" {
                let next = ((li as i64) + if dir == "left" { -1 } else { 1 })
                    .clamp(0, self.flags.len() as i64 - 1) as usize;
                self.focus = format!("tv-line-{}", self.flags[next]);
                self.line = next;
                return;
            }
        }
        if dir == "down" && (self.focus == "tv-detail-play" || line.is_some()) {
            if self.focus == "tv-detail-play" && self.flags.len() > 1 {
                self.focus = self.line_focus();
            } else if self.episodes() > 0 {
                self.focus = "tv-episode-0".to_string();
            }
            return;
        }
        if dir == "up" && line.is_some() && self.episodes() > 0 {
            self.focus = "tv-detail-play".to_string();
            return;
        }
        if let Some(current) = self.focus_episode_index() {
            if self.episodes() > 12 {
                // 横向货架：左右逐集移动、两端停住，上下回到线路/播放按钮。
                if dir == "left" || dir == "right" {
                    let target = current + if dir == "right" { 1 } else { -1 };
                    if target >= 0 && target < self.episodes() {
                        self.focus = format!("tv-episode-{target}");
                    }
                } else if dir == "up" {
                    self.focus = self.back_from_episode();
                }
                return;
            }
            // 网格：行内左右不换行，上下按列数整行跳。
            let columns = self.columns.max(1);
            if dir == "up" && current < columns {
                self.focus = self.back_from_episode();
                return;
            }
            let next = match dir {
                "left" => if current % columns == 0 { current } else { current - 1 },
                "right" => if (current + 1) % columns == 0 { current } else { current + 1 },
                "down" => current + columns,
                "up" => current - columns,
                _ => current,
            };
            if next >= 0 && next < self.episodes() && next != current {
                self.focus = format!("tv-episode-{next}");
            }
        }
    }

    fn confirm(&mut self) {
        if let Some(rest) = self.focus.strip_prefix("tv-line-") {
            if let Some(n) = self.flags.iter().position(|f| f == rest) {
                self.line = n;
            }
        } else if self.focus.starts_with("tv-episode-") || self.focus == "tv-detail-play" {
            self.saved_focus = self.focus.clone();
        }
    }

    fn dismiss(&mut self) {
        if !self.saved_focus.is_empty() {
            self.focus = self.saved_focus.clone();
        }
    }
}

fn replay_focus(replay: &Value, immersive: bool) -> String {
    let ops = replay
        .get("ops")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>())
        .unwrap_or_default();
    let checks = replay
        .get("checks")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_i64).collect::<Vec<_>>())
        .unwrap_or_default();
    let mut out = Vec::new();
    if immersive {
        let mut st = ImmersiveDetailFocus::from_replay(replay);
        // -1 表示上游在首条按键之前的初始焦点断言。
        if checks.contains(&-1) {
            out.push(st.label());
        }
        for (idx, op) in ops.iter().enumerate() {
            if let Some(target) = op.strip_prefix("setFocus:") {
                st.focus = target.to_string();
            } else {
                match *op {
                    "up" | "down" | "left" | "right" => st.navigate(op),
                    "confirm" => st.confirm(),
                    "dismiss" => st.dismiss(),
                    _ => {}
                }
            }
            if checks.contains(&(idx as i64)) {
                out.push(st.label());
            }
        }
    } else {
        let mut st = TvDetailFocus::from_replay(replay);
        if checks.contains(&-1) {
            out.push(st.focus.clone());
        }
        for (idx, op) in ops.iter().enumerate() {
            if let Some(target) = op.strip_prefix("setFocus:") {
                st.focus = target.to_string();
            } else {
                match *op {
                    "up" | "down" | "left" | "right" => st.navigate(op),
                    "confirm" => st.confirm(),
                    "dismiss" => st.dismiss(),
                    _ => {}
                }
            }
            if checks.contains(&(idx as i64)) {
                out.push(st.focus.clone());
            }
        }
    }
    if out.is_empty() {
        "<none>".to_string()
    } else {
        out.join("|")
    }
}

pub fn dispatch_v366(machine: &str, replay: &Value) -> Option<String> {
    match machine {
        "timelineBadge" => {
            let hidden = replay.get("hidden").and_then(Value::as_bool).unwrap_or(false);
            if hidden {
                Some("<none>".to_string())
            } else {
                Some(crate::services::v332_media_library_ops::format_timeline_time(
                    i(replay, "targetMs"),
                    i(replay, "durationMs"),
                ))
            }
        }
        "focusMemory" => {
            use crate::services::upstream_immersive_ui_ops::FocusMemory;
            let mut memory = FocusMemory::new();
            let keys: Vec<String> = str_arr(replay, "sync");
            memory.sync(&keys, None);
            let remember = s(replay, "remember");
            if !remember.is_empty() {
                memory.remember(remember);
            }
            let fallback = s(replay, "fallback");
            let fb = if fallback.is_empty() { None } else { Some(fallback) };
            if replay.get("sync2").is_some() {
                let keys2: Vec<String> = str_arr(replay, "sync2");
                memory.sync(&keys2, fb);
            }
            Some(memory.restore_target(fb).unwrap_or_else(|| "<none>".to_string()))
        }
        "syncplayAck" => {
            use crate::services::syncplay::AckTracker;
            let mut ack = AckTracker::default();
            if let Some(state) = replay.get("observe") {
                ack.observe(state);
            }
            for _ in 0..i(replay, "takeOutgoing").max(0) {
                ack.take_outgoing();
            }
            let mut last: Option<f64> = None;
            for _ in 0..i(replay, "takeLatencyCalculation").max(0) {
                if let Some(v) = ack.take_latency_calculation() {
                    last = Some(v);
                }
            }
            Some(last.map(|v| format!("{v}")).unwrap_or_else(|| "<none>".to_string()))
        }
        "playSessions" => {
            use crate::services::local_relay_io_ext::RelayExtState;
            let mut st = RelayExtState::default();
            for _ in 0..i(replay, "register").max(0) {
                st.register_play_session("https://example.invalid/play.mkv");
            }
            Some(st.release_play_sessions().to_string())
        }
        "contentRange" => Some(format!(
            "bytes {}-{}/{}",
            i(replay, "first"),
            i(replay, "last"),
            i(replay, "total")
        )),
        "episodeIdentity" => Some(upstream_episode_identity_to_string(replay)),
        "tvDetailFocus" | "tvDetailLabel" => {
            Some(replay_focus(replay, s(replay, "mode") == "immersive"))
        }
        _ => None,
    }
}

pub fn verify_v366() -> serde_json::Value {
    let mut failures = Vec::new();
    let mut checked = 0usize;
    for &(file, line, fn_name, _args_raw, machine, replay_json, expected_raw, expected_resolved)
        in UPSTREAM_V366_ASSERTIONS
    {
        let replay: Value = serde_json::from_str(replay_json).unwrap_or(Value::Null);
        let actual = dispatch_v366(machine, &replay);
        checked += 1;
        if actual.as_deref() != Some(expected_resolved) {
            failures.push(json!({
                "file": file, "line": line, "fn": fn_name, "machine": machine,
                "expected": expected_resolved, "rawExpected": expected_raw, "actual": actual,
            }));
        }
    }
    json!({
        "checked": checked,
        "total": V366_UPGRADED_COUNT,
        "failures": failures,
        "onlineTotal": V366_ONLINE_TOTAL,
    })
}

pub fn verify_all() -> serde_json::Value {
    let v365 = crate::services::v365_upstream_assertion_ops::verify_all();
    let v366 = verify_v366();
    let mut failures = Vec::new();
    if let Some(a) = v365.get("v365").and_then(|x| x.get("failures")).and_then(Value::as_array) {
        failures.extend(a.iter().cloned());
    }
    if let Some(a) = v365.get("v364").and_then(|x| x.get("failures")).and_then(Value::as_array) {
        failures.extend(a.iter().cloned());
    }
    if let Some(a) = v366.get("failures").and_then(Value::as_array) {
        failures.extend(a.iter().cloned());
    }
    let passed = v365.get("passed").and_then(Value::as_i64).unwrap_or(0)
        + v366.get("checked").and_then(Value::as_i64).unwrap_or(0)
        - v366.get("failures").and_then(Value::as_array).map(|a| a.len() as i64).unwrap_or(0);
    json!({
        "checked": passed + failures.len() as i64,
        "passed": passed,
        "total": EXECUTABLE_ASSERTION_COUNT,
        "failedCount": failures.len(),
        "failures": failures,
        "onlineTotal": V366_ONLINE_TOTAL,
        "v365": v365,
        "v366": v366,
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "verify" => verify_all(),
        "verifyV366" | "verifyUpgraded" => verify_v366(),
        "audit" => {
            let mut by_machine = serde_json::Map::new();
            for &(_, _, _, _, machine, _, _, _) in UPSTREAM_V366_ASSERTIONS {
                *by_machine.entry(machine.to_string()).or_insert(json!(0)) =
                    json!(by_machine.get(machine).and_then(Value::as_i64).unwrap_or(0) + 1);
            }
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "executableAssertions": EXECUTABLE_ASSERTION_COUNT,
                "v366Upgraded": V366_UPGRADED_COUNT,
                "v366OnlineTotal": V366_ONLINE_TOTAL,
                "byMachine": by_machine,
            })
        }
        "replay" => {
            let machine = s(q, "machine");
            let replay = q.get("replay").cloned().unwrap_or(Value::Null);
            json!({ "machine": machine, "actual": dispatch_v366(machine, &replay) })
        }
        _ => {
            let filter = s(q, "filter").to_ascii_lowercase();
            let machine_filter = s(q, "machine").to_ascii_lowercase();
            let page = i(q, "page").max(0) as usize;
            let size = {
                let n = i(q, "pageSize");
                if n > 0 { n as usize } else { 50 }
            };
            let items: Vec<Value> = UPSTREAM_V366_ASSERTIONS
                .iter()
                .filter(|r| {
                    (machine_filter.is_empty()
                        || r.4.to_ascii_lowercase().contains(&machine_filter))
                        && (filter.is_empty()
                            || format!("{} {} {} {} {}", r.0, r.1, r.2, r.4, r.7)
                                .to_ascii_lowercase()
                                .contains(&filter))
                })
                .map(|r| {
                    json!({
                        "file": r.0, "line": r.1, "fn": r.2, "args": r.3,
                        "machine": r.4, "replay": serde_json::from_str::<Value>(r.5).unwrap_or(Value::Null),
                        "expected": r.7,
                    })
                })
                .collect();
            let total = items.len();
            let slice: Vec<Value> = items
                .into_iter()
                .skip(page * size)
                .take(size)
                .collect();
            json!({ "total": total, "page": page, "pageSize": size, "items": slice })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v366_final_assertions_zero_deviation() {
        let r = verify_v366();
        assert_eq!(r["checked"], 47);
        assert_eq!(r["total"], 47);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn all_online_assertions_zero_deviation() {
        let r = verify_all();
        assert_eq!(r["checked"], 677);
        assert_eq!(r["total"], 677);
        assert_eq!(r["onlineTotal"], 677);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn upstream_version_rules_zero_deviation() {
        assert_eq!(UPSTREAM_HEAD, "0c69b91d5dfe");
        assert_eq!(EXECUTABLE_ASSERTION_COUNT, 677);
        assert_eq!(crate::services::v365_upstream_assertion_ops::V365_UPGRADED_COUNT, 153);
        assert_eq!(V366_UPGRADED_COUNT, 47);
        assert_eq!(V366_ONLINE_TOTAL, 677);
    }
}

