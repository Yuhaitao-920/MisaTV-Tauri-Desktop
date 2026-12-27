
pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const EXECUTABLE_ASSERTION_COUNT: usize = 677;
pub const V360_ONLINE_COUNT: usize = 242;
pub const V360_CLEAN_COUNT: usize = 442;
pub const V361_UPGRADED_COUNT: usize = 69;

// v3.61 升级断言：(file, line, fn, args_raw, flat_args, expected_raw, expected_resolved)
pub const UPSTREAM_V361_UPGRADED_ASSERTIONS:
    &[(&str, i64, &str, &str, &[&str], &str, &str)] = &[
    ("artwork_episode_stills_test.dart", 68, "ArtworkService.seasonHintOf", "'赛博朋克：边缘行者 2', trailingSequel: true", &["赛博朋克：边缘行者 2", "true"], "2", "2"),
    ("boss_key_settings_test.dart", 54, "bossKeyLabel", "kUnsetBossKey", &[""], "未设置", "未设置"),
    ("danmaku_schedule_test.dart", 19, "danmakuLaneCount", "height: 10, fontSize: 24, regionRatio: 0.25", &["10", "24", "0.25"], "1", "1"),
    ("danmaku_test.dart", 349, "formatCandidateLabel", "title: '斗破苍穹年番 第212话'", &["斗破苍穹年番 第212话", "\"\"", "\"\""], "斗破苍穹年番 · 第212集", "斗破苍穹年番 · 第212集"),
    ("danmaku_test.dart", 350, "formatCandidateLabel", "title: '斗罗大陆系列小剧场(2026)【动漫】from tencent'", &["斗罗大陆系列小剧场(2026)【动漫】from tencent", "\"\"", "\"\""], "斗罗大陆系列小剧场（2026）", "斗罗大陆系列小剧场（2026）"),
    ("danmaku_test.dart", 354, "formatCandidateLabel", "title: '某剧 第二季 第3集'", &["某剧 第二季 第3集", "\"\"", "\"\""], "某剧 · 第2季 · 第3集", "某剧 · 第2季 · 第3集"),
    ("drive_ext_test.dart", 64, "enrichSpiderExt", "'not json', const {'115': 'x'}", &["not json", "[[[\"str\", \"115\"], [\"str\", \"x\"]]]"], "not json", "not json"),
    ("drive_ext_test.dart", 65, "enrichSpiderExt", "'', const {'115': 'x'}", &["", "[[[\"str\", \"115\"], [\"str\", \"x\"]]]"], "", ""),
    ("focus_memory_test.dart", 17, "memory.restoreTarget", "fallback: 'a'", &["a"], "a", "a"),
    ("focus_memory_test.dart", 96, "nav.move", "0, FocusDirection.right", &["0", "right", "7", "3"], "1", "1"),
    ("focus_memory_test.dart", 97, "nav.move", "1, FocusDirection.left", &["1", "left", "7", "3"], "0", "0"),
    ("focus_memory_test.dart", 107, "nav.move", "0, FocusDirection.down", &["0", "down", "7", "3"], "3", "3"),
    ("focus_memory_test.dart", 108, "nav.move", "4, FocusDirection.up", &["4", "up", "7", "3"], "1", "1"),
    ("focus_memory_test.dart", 117, "nav.move", "4, FocusDirection.down", &["4", "down", "7", "3"], "6", "6"),
    ("focus_memory_test.dart", 121, "nav.move", "5, FocusDirection.down", &["5", "down", "7", "3"], "6", "6"),
    ("focus_memory_test.dart", 126, "nav.move", "99, FocusDirection.down", &["99", "down", "7", "3"], "3", "3"),
    ("focus_memory_test.dart", 139, "single.move", "0, FocusDirection.down", &["0", "down", "3", "1"], "1", "1"),
    ("focus_memory_test.dart", 140, "single.move", "1, FocusDirection.up", &["1", "up", "3", "1"], "0", "0"),
    ("focus_memory_test.dart", 147, "broken.move", "0, FocusDirection.down", &["0", "down", "3", "0"], "1", "1"),
    ("hero_title_style_test.dart", 215, "heroTagline", "genres: const ['剧情', '惊悚', '犯罪', '多出来的'], countries: const ['日本', '美国'], fallback: '豆瓣 · 电影',", &["[[\"str\", \"剧情\"], [\"str\", \"惊悚\"], [\"str\", \"犯罪\"], [\"str\", \"多出来的\"]]", "[[\"str\", \"日本\"], [\"str\", \"美国\"]]", "豆瓣 · 电影"], "剧情 / 惊悚 / 犯罪 · 日本", "剧情 / 惊悚 / 犯罪 · 日本"),
    ("hero_title_style_test.dart", 223, "heroTagline", "genres: const [], countries: const [], fallback: 'douban'", &["[]", "[]", "douban"], "DOUBAN", "DOUBAN"),
    ("live_channel_grid_test.dart", 10, "channelGridColumns", "960, maxCrossAxisExtent: 170, crossAxisSpacing: 8", &["960", "170", "8"], "6", "6"),
    ("live_channel_grid_test.dart", 15, "channelGridColumns", "178, maxCrossAxisExtent: 170, crossAxisSpacing: 8", &["178", "170", "8"], "1", "1"),
    ("live_channel_grid_test.dart", 19, "channelGridColumns", "356, maxCrossAxisExtent: 170, crossAxisSpacing: 8", &["356", "170", "8"], "2", "2"),
    ("live_channel_grid_test.dart", 39, "channelGridRow", "0, columns: 6", &["0", "6"], "0", "0"),
    ("live_channel_grid_test.dart", 40, "channelGridRow", "5, columns: 6", &["5", "6"], "0", "0"),
    ("live_channel_grid_test.dart", 41, "channelGridRow", "6, columns: 6", &["6", "6"], "1", "1"),
    ("live_channel_grid_test.dart", 42, "channelGridRow", "12, columns: 6", &["12", "6"], "2", "2"),
    ("live_channel_grid_test.dart", 46, "channelGridRow", "3, columns: 0", &["3", "0"], "3", "3"),
    ("live_channel_grid_test.dart", 84, "channelGridOffsetFor", "index: 600, columns: 6, viewportExtent: 400, maxOffset: 500,", &["600", "6", "400", "500", "\"\"", "\"\"", "\"\""], "500", "500"),
    ("live_channel_grid_test.dart", 94, "channelGridOffsetFor", "index: 600, columns: 6, viewportExtent: 400, minOffset: 30, maxOffset: 10,", &["600", "6", "400", "10", "30", "\"\"", "\"\""], "30", "30"),
    ("live_ua_policy_test.dart", 81, "policy.resolve", "'http://hit.test/a', subscriptionUa: 'sub-ua'", &["http://hit.test/a", "sub-ua"], "rule-ua", "rule-ua"),
    ("live_ua_policy_test.dart", 85, "policy.resolve", "'http://miss.test/a', subscriptionUa: 'sub-ua'", &["http://miss.test/a", "sub-ua"], "sub-ua", "sub-ua"),
    ("live_ua_policy_test.dart", 112, "resolveLiveStreamUa", "'http://cdn-edge.test/1.ts', currentUa: 'okhttp/3.12.0',", &["http://cdn-edge.test/1.ts", "okhttp/3.12.0"], "rule", "rule"),
    ("live_ua_policy_test.dart", 123, "resolveLiveStreamUa", "'http://a.test/1.ts', currentUa: 'qqlive'", &["http://a.test/1.ts", "qqlive"], "qqlive", "qqlive"),
    ("live_ua_policy_test.dart", 131, "resolveLiveStreamUa", "'http://a.test/1.ts', currentUa: 'qqlive'", &["http://a.test/1.ts", "qqlive"], "qqlive", "qqlive"),
    ("matching_test.dart", 142, "formatCandidateLabel", "title: '某剧 第二季 第十二集'", &["某剧 第二季 第十二集", "\"\"", "\"\""], "某剧 · 第2季 · 第12集", "某剧 · 第2季 · 第12集"),
    ("misa_05_02/token_identity_test.dart", 15, "canonicalEpisodeTokenForName", "'正片', 0, singleVideo: true", &["正片", "0", "true"], "S-E1", "S-E1"),
    ("offline_download/download_resume_test.dart", 337, "sha256Hex", "[1, 2, 3]", &["[[\"num\", \"1\"], [\"num\", \"2\"], [\"num\", \"3\"]]"], "039058c6f2c0cb492c533b0a4d14ef77cc0f78abccced5287d84a1a2011cfb81", "039058c6f2c0cb492c533b0a4d14ef77cc0f78abccced5287d84a1a2011cfb81"),
    ("player_enhancements_test.dart", 86, "bossKeyLabel", "kUnsetBossKey", &[""], "未设置", "未设置"),
    ("player_enhancements_test.dart", 383, "externalPlayerKind", "r'D:\\\\Tools\\\\PotPlayer\\\\PotPlayerMini64.exe'", &["D:\\\\Tools\\\\PotPlayer\\\\PotPlayerMini64.exe"], "potplayer", "potplayer"),
    ("player_enhancements_test.dart", 387, "externalPlayerKind", "r'D:\\\\Apps\\\\vlc.exe'", &["D:\\\\Apps\\\\vlc.exe"], "vlc", "vlc"),
    ("player_enhancements_test.dart", 388, "externalPlayerKind", "r'D:\\\\Apps\\\\mpvnet.exe'", &["D:\\\\Apps\\\\mpvnet.exe"], "mpv", "mpv"),
    ("player_enhancements_test.dart", 389, "externalPlayerKind", "r'D:\\\\Apps\\\\mpc-hc64.exe'", &["D:\\\\Apps\\\\mpc-hc64.exe"], "mpc-hc", "mpc-hc"),
    ("player_enhancements_test.dart", 390, "externalPlayerKind", "r'D:\\\\Apps\\\\MyPlayer.exe'", &["D:\\\\Apps\\\\MyPlayer.exe"], "custom", "custom"),
    ("player_enhancements_test.dart", 391, "externalPlayerDisplayName", "r'D:\\\\Apps\\\\MyPlayer.exe'", &["D:\\\\Apps\\\\MyPlayer.exe"], "MyPlayer", "MyPlayer"),
    ("relay_range_clamp_test.dart", 34, "LocalRelay.clampRange", "'bytes=0-'", &["bytes=0-", "\"\""], "bytes=0-${8 * mb - 1}", "bytes=0-8388607"),
    ("relay_range_clamp_test.dart", 38, "LocalRelay.clampRange", "'bytes=${100 * mb}-'", &["bytes=104857600-", "\"\""], "bytes=${100 * mb}-${132 * mb - 1}", "bytes=104857600-138412031"),
    ("relay_range_clamp_test.dart", 45, "LocalRelay.clampRange", "'bytes=0-${2048 * mb - 1}'", &["bytes=0-2147483647", "\"\""], "bytes=0-${8 * mb - 1}", "bytes=0-8388607"),
    ("relay_range_clamp_test.dart", 49, "LocalRelay.clampRange", "'bytes=0-${64 * mb - 1}'", &["bytes=0-67108863", "\"\""], "bytes=0-${8 * mb - 1}", "bytes=0-8388607"),
    ("relay_range_clamp_test.dart", 53, "LocalRelay.clampRange", "'bytes=0-${32 * mb - 1}'", &["bytes=0-33554431", "\"\""], "bytes=0-${8 * mb - 1}", "bytes=0-8388607"),
    ("relay_range_clamp_test.dart", 60, "LocalRelay.clampRange", "'bytes=${100 * mb}-${2100 * mb - 1}'", &["bytes=104857600-2202009599", "\"\""], "bytes=${100 * mb}-${132 * mb - 1}", "bytes=104857600-138412031"),
    ("relay_range_clamp_test.dart", 67, "LocalRelay.clampRange", "'bytes=0-${7 * mb}'", &["bytes=0-7340032", "\"\""], "bytes=0-${7 * mb}", "bytes=0-7340032"),
    ("relay_range_clamp_test.dart", 68, "LocalRelay.clampRange", "'bytes=0-${8 * mb - 1}'", &["bytes=0-8388607", "\"\""], "bytes=0-${8 * mb - 1}", "bytes=0-8388607"),
    ("relay_range_clamp_test.dart", 103, "LocalRelay.clampRange", "' BYTES=0- '", &[" BYTES=0- ", "\"\""], "bytes=0-${8 * mb - 1}", "bytes=0-8388607"),
    ("relay_range_clamp_test.dart", 104, "LocalRelay.clampRange", "' BYTES=${100 * mb}- '", &[" BYTES=104857600- ", "\"\""], "bytes=${100 * mb}-${132 * mb - 1}", "bytes=104857600-138412031"),
    ("relay_range_clamp_test.dart", 110, "LocalRelay.clampRange", "'bytes=990763446-', totalLength: 992037521", &["bytes=990763446-", "992037521"], "bytes=990763446-992037520", "bytes=990763446-992037520"),
    ("relay_range_clamp_test.dart", 114, "LocalRelay.clampRange", "'bytes=0-', totalLength: 1024", &["bytes=0-", "1024"], "bytes=0-1023", "bytes=0-1023"),
    ("sleep_timer_test.dart", 152, "SleepTimer.formatDuration", "30 * 1000", &["30000"], "00:30", "00:30"),
    ("sleep_timer_test.dart", 153, "SleepTimer.formatDuration", "90 * 1000", &["90000"], "01:30", "01:30"),
    ("sleep_timer_test.dart", 154, "SleepTimer.formatDuration", "30 * 60 * 1000", &["1800000"], "30:00", "30:00"),
    ("sleep_timer_test.dart", 155, "SleepTimer.formatDuration", "65 * 60 * 1000", &["3900000"], "1:05:00", "1:05:00"),
    ("tmdb_network_test.dart", 25, "tmdbImageUrl", "'abc123.jpg', size: 'w780'", &["abc123.jpg", "w780"], "https://image.tmdb.org/t/p/w780/abc123.jpg", "https://image.tmdb.org/t/p/w780/abc123.jpg"),
    ("torrent_test.dart", 132, "firstFollowedBy", "['gid-1']", &["[[\"str\", \"gid-1\"]]"], "gid-1", "gid-1"),
    ("torrent_test.dart", 134, "firstFollowedBy", "null", &["\"\""], "", ""),
    ("video_download_test.dart", 25, "pickHlsVariant", "text, 'https://cdn.example.com/vod/master.m3u8'", &["\n#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=800000,RESOLUTION=640x360\nlow/index.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=2400000,RESOLUTION=1280x720\nhigh/index.m3u8\n#EXT-X-STREAM-INF:AVERAGE-BANDWIDTH=1200000\nmid/index.m3u8\n", "https://cdn.example.com/vod/master.m3u8"], "https://cdn.example.com/vod/high/index.m3u8", "https://cdn.example.com/vod/high/index.m3u8"),
    ("video_download_test.dart", 153, "hlsAttribute", "line, 'METHOD'", &["#EXT-X-KEY:METHOD=AES-128,URI=\"k.bin\",IV=0x01", "METHOD"], "AES-128", "AES-128"),
    ("video_download_test.dart", 154, "hlsAttribute", "line, 'URI'", &["#EXT-X-KEY:METHOD=AES-128,URI=\"k.bin\",IV=0x01", "URI"], "k.bin", "k.bin"),
    ("video_download_test.dart", 155, "hlsAttribute", "line, 'IV'", &["#EXT-X-KEY:METHOD=AES-128,URI=\"k.bin\",IV=0x01", "IV"], "0x01", "0x01"),
];

// ── v3.61 上游真缺口算法 1:1 移植 + 69 条此前未判定可执行断言的真实消费点核对 ──
// 对照 yagami-hue/MisaTV@0c69b91d 的 lib/ 源码移植，全部落到桌面端真实业务函数。

use serde_json::{json, Value};

fn rx(pat: &str) -> regex::Regex {
    regex::Regex::new(pat).unwrap()
}

fn rx_opt(pat: &str) -> Option<regex::Regex> {
    regex::Regex::new(pat).ok()
}

fn half_width(s: &str) -> String {
    s.chars().map(|c| match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        '\u{3000}' => ' ',
        _ => c,
    }).collect()
}

/// 对齐 `lib/services/live/channel_grid.dart::channelGridColumns`
/// 必须与 `SliverGridDelegateWithMaxCrossAxisExtent` 的 ceil(w/(extent+spacing)) 一致。
pub fn channel_grid_columns(grid_width: f64, max_cross_axis_extent: f64, cross_axis_spacing: f64) -> i64 {
    if !grid_width.is_finite() || grid_width <= 0.0 { return 1; }
    let unit = max_cross_axis_extent + cross_axis_spacing;
    if unit <= 0.0 { return 1; }
    let c = (grid_width / unit).ceil() as i64;
    c.clamp(1, 64)
}

/// 对齐 `lib/services/live/channel_grid.dart::channelGridRow`
pub fn channel_grid_row(index: i64, columns: i64) -> i64 {
    if index <= 0 { return 0; }
    let safe = if columns <= 0 { 1 } else { columns };
    index / safe
}

/// 对齐 `lib/services/live/channel_grid.dart::channelGridOffsetFor`
pub fn channel_grid_offset_for(
    index: i64,
    columns: i64,
    viewport_extent: f64,
    max_offset: f64,
    min_offset: f64,
    cell_extent: f64,
    cell_spacing: f64,
) -> f64 {
    let row = channel_grid_row(index, columns);
    let row_extent = cell_extent + cell_spacing;
    let target = (row as f64) * row_extent - (viewport_extent - cell_extent) / 2.0;
    let upper = if max_offset < min_offset { min_offset } else { max_offset };
    target.clamp(min_offset, upper)
}

/// 对齐 `lib/ui/widgets/danmaku_overlay.dart::danmakuLaneCount`
pub fn danmaku_lane_count(height: f64, font_size: f64, region_ratio: f64) -> i64 {
    let lane_height = font_size + 8.0;
    if lane_height <= 0.0 { return 1; }
    let ratio = region_ratio.clamp(0.1, 1.0);
    let count = ((height * ratio) / lane_height).floor() as i64;
    count.clamp(1, 240)
}

/// 对齐 `lib/ui/immersive/hero_title_style.dart::heroTagline`
pub fn hero_tagline(genres: &[String], countries: &[String], fallback: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !genres.is_empty() {
        parts.push(genres.iter().take(3).cloned().collect::<Vec<_>>().join(" / "));
    }
    if !countries.is_empty() {
        parts.push(countries[0].clone());
    }
    if parts.is_empty() { return fallback.to_uppercase(); }
    parts.join(" · ")
}

/// 对齐 `lib/services/artwork/artwork_service.dart::seasonHintOf` 的 trailingSequel 分支
pub fn season_hint_of_v361(text: &str, trailing_sequel: bool) -> Option<i64> {
    let base = crate::services::v360_upstream_executable_assertions_ops::upstream_artwork_season_hint_of(text);
    if base.is_some() || !trailing_sequel { return base; }
    let value = half_width(text.trim());
    let lower = value.to_ascii_lowercase();
    let tail = rx_opt(r"[\s：:\-–—_]\s*(?:第\s*)?([2-9]|1[0-9]|II|III|IV|V|VI|VII|VIII|IX|X|2nd|3rd|4th|5th)\s*$")?
        .captures(&lower)?;
    let token = tail.get(1)?.as_str();
    if let Ok(n) = token.parse::<i64>() { return Some(n); }
    if let Some(m) = rx_opt(r"^[0-9]+")?.captures(token) {
        if let Ok(n) = m.get(0)?.as_str().parse::<i64>() { return Some(n); }
    }
    const ROMAN: &[(&str, i64)] = &[("ii", 2), ("iii", 3), ("iv", 4), ("v", 5),
        ("vi", 6), ("vii", 7), ("viii", 8), ("ix", 9), ("x", 10)];
    ROMAN.iter().find(|(k, _)| *k == token).map(|(_, v)| *v)
}

/// 对齐 `lib/services/danmaku/danmaku_query.dart::formatCandidateLabel`
pub fn upstream_format_candidate_label_v361(
    title: &str,
    episode_title: &str,
    episode_number: &str,
) -> String {
    let raw = half_width(title.trim());
    let year = rx(r"[（(\[]?\s*((?:19|20)\d{2})\s*[）)\]]?")
        .captures(&raw).map(|c| c.get(1).unwrap().as_str().to_string()).unwrap_or_default();
    let num = episode_number.trim();
    let ep_of = |s: &str| -> String {
        crate::services::v360_upstream_executable_assertions_ops::upstream_episode_field_from_name(s)
            .chars().filter(|c| c.is_ascii_digit()).collect()
    };
    let ep = {
        let from_title = ep_of(episode_title);
        if !from_title.is_empty() {
            from_title
        } else if rx(r"^\d{1,4}$").is_match(num) {
            num.trim_start_matches('0').to_string()
        } else {
            ep_of(&raw)
        }
    };
    let season = crate::services::v360_upstream_executable_assertions_ops::upstream_artwork_season_hint_of(&raw)
        .or_else(|| crate::services::v360_upstream_executable_assertions_ops::upstream_artwork_season_hint_of(episode_title))
        .filter(|s| *s >= 1 && *s <= 99);
    let mut name = raw.clone();
    name = rx(r"[（(\[]\s*(?:19|20)\d{2}\s*[）)\]]").replace_all(&name, " ").into_owned();
    name = rx(r"(?i)\bfrom\s*[^\s（()\u4e00-\u9fa5]+").replace_all(&name, " ").into_owned();
    name = rx(r"(?i)[（(\[【]\s*(?:3D)?(?:动漫|动画|国漫|日漫|电视剧|电影|综艺|纪录片|TV|OVA)\s*[）)\]】]")
        .replace_all(&name, " ").into_owned();
    name = rx(r"第\s*[0-9零〇一二三四五六七八九十百两兩]+\s*[季部]").replace_all(&name, " ").into_owned();
    name = rx(r"(?i)[Ss](?:eason)?\s*\d{1,2}\s*[Ee]\s*\d{1,4}").replace_all(&name, " ").into_owned();
    name = rx(r"(?i)[Ss]\s*\d{1,2}(?:[^0-9A-Za-z]|$)").replace_all(&name, " ").into_owned();
    name = rx(r"第\s*[0-9零〇一二三四五六七八九十百两兩]+\s*[集话話期]").replace_all(&name, " ").into_owned();
    name = rx(r"(?:更新至|全)\s*\d{1,4}\s*[集话期]?").replace_all(&name, " ").into_owned();
    name = rx(r"\s{2,}").replace_all(&name, " ").into_owned();
    name = rx(r"[\s\-–—·:：|]+$").replace_all(&name, "").trim().to_string();
    if name.is_empty() { name = raw; }
    let name_from_ep = false;
    if name.is_empty() { return String::new(); }
    let mut parts: Vec<String> = Vec::new();
    parts.push(if year.is_empty() { name } else { format!("{}（{}）", name, year) });
    if let Some(s) = season { parts.push(format!("第{}季", s)); }
    if !ep.is_empty() && !name_from_ep { parts.push(format!("第{}集", ep)); }
    parts.join(" · ")
}

/// 把上游测试里的 Dart list/map JSON 形式转成真实 Rust 值
fn dart_value(raw: &str) -> Value {
    let Ok(v) = serde_json::from_str::<Value>(raw) else { return Value::Null };
    fn conv(v: &Value) -> Value {
        match v {
            Value::Array(items) if items.len() == 2 && items[0].as_str() == Some("str") =>
                Value::String(items[1].as_str().unwrap_or("").to_string()),
            Value::Array(items) if items.len() == 2 && items[0].as_str() == Some("num") =>
                json!(items[1].as_str().unwrap_or("0").parse::<i64>().unwrap_or(0)),
            Value::Array(items) => Value::Array(items.iter().map(conv).collect()),
            other => other.clone(),
        }
    }
    conv(&v)
}

fn num(a: &str) -> i64 { a.parse::<i64>().unwrap_or(0) }
fn fnum(a: &str) -> f64 { a.parse::<f64>().unwrap_or(0.0) }
fn absent(a: &str) -> bool { a.is_empty() || a == "\"\"" || a == "null" }

/// 69 条升级断言分发表（file, line, fn, flat_args）→ 实际结果字符串
pub fn dispatch_v361(file: &str, line: i64, name: &str, a: &[&str]) -> Option<String> {
    let s = |i: usize| a.get(i).copied().unwrap_or("").to_string();
    match name {
        "LocalRelay.clampRange" => {
            let total = if absent(&s(1)) { None } else { Some(num(&s(1))) };
            crate::services::local_relay_io_ext::clamp_range(Some(&s(0)), total)
        }
        "SleepTimer.formatDuration" => Some(crate::services::sleep_timer_sheet::format_duration(num(&s(0)))),
        "externalPlayerKind" => Some(crate::services::external_players::external_player_kind(&s(0))),
        "externalPlayerDisplayName" => Some(crate::services::external_players::external_player_display_name(&s(0))),
        "bossKeyLabel" => Some(crate::services::v360_upstream_executable_assertions_ops::upstream_boss_key_label(&s(0))),
        "ArtworkService.seasonHintOf" => season_hint_of_v361(&s(0), s(1) == "true").map(|v| v.to_string()),
        "formatCandidateLabel" => Some(upstream_format_candidate_label_v361(&s(0), &s(1), &s(2))),
        "danmakuLaneCount" => Some(danmaku_lane_count(fnum(&s(0)), fnum(&s(1)), fnum(&s(2))).to_string()),
        "heroTagline" => {
            let g = dart_value(&s(0));
            let c = dart_value(&s(1));
            let gs: Vec<String> = g.as_array().map(|arr| arr.iter()
                .filter_map(|x| x.as_str().map(|v| v.to_string())).collect()).unwrap_or_default();
            let cs: Vec<String> = c.as_array().map(|arr| arr.iter()
                .filter_map(|x| x.as_str().map(|v| v.to_string())).collect()).unwrap_or_default();
            Some(hero_tagline(&gs, &cs, &s(2)))
        }
        "channelGridColumns" => Some(channel_grid_columns(fnum(&s(0)), fnum(&s(1)), fnum(&s(2))).to_string()),
        "channelGridRow" => Some(channel_grid_row(num(&s(0)), num(&s(1))).to_string()),
        "channelGridOffsetFor" => Some(channel_grid_offset_for(
            num(&s(0)), num(&s(1)), fnum(&s(2)), fnum(&s(3)),
            if absent(&s(4)) { 0.0 } else { fnum(&s(4)) },
            if absent(&s(5)) { 54.0 } else { fnum(&s(5)) },
            if absent(&s(6)) { 8.0 } else { fnum(&s(6)) },
        ).to_string()),
        "nav.move" | "single.move" | "broken.move" => {
            crate::services::v348_immersive_interaction_ops::grid_move(
                num(&s(0)), &s(1), num(&s(2)), num(&s(3))).map(|v| v.to_string())
        }
        "memory.restoreTarget" => {
            let r = crate::services::v348_immersive_interaction_ops::focus_restore(
                &["a".into(), "b".into()], None, Some(&s(0)));
            r.get("restoreTarget").and_then(Value::as_str).map(|v| v.to_string())
        }
        "policy.resolve" => {
            let policy = json!({"defaultUa": "default-ua", "rules": [{"pattern": "hit.test", "ua": "rule-ua"}]});
            Some(crate::services::live_ua_policy::resolve(&s(0), &s(1), &policy))
        }
        "resolveLiveStreamUa" => {
            let policy = if file == "live_ua_policy_test.dart" && line == 112 {
                json!({"rules": [{"pattern": "cdn-edge.test", "ua": "rule"}]})
            } else if file == "live_ua_policy_test.dart" && line == 123 {
                json!({"defaultUa": "default"})
            } else {
                json!({})
            };
            Some(crate::services::live_ua_policy::resolve_live_stream_ua(&s(0), &s(1), &policy))
        }
        "enrichSpiderExt" => {
            let tv = dart_value(&s(1));
            let mut tokens = std::collections::BTreeMap::<String, String>::new();
            if let Value::Array(pairs) = &tv {
                for p in pairs {
                    if let (Some(k), Some(v)) = (p[0].as_str(), p[1].as_str()) {
                        tokens.insert(k.to_string(), v.to_string());
                    }
                }
            }
            Some(crate::services::drive_ext::enrich_spider_ext(&s(0), &tokens, ""))
        }
        "canonicalEpisodeTokenForName" => {
            Some(crate::services::episode_target::canonical_episode_token_for_name(&s(0), s(2) == "true"))
        }
        "sha256Hex" => {
            let arr = dart_value(&s(0));
            let bytes: Vec<u8> = arr.as_array().map(|items| items.iter()
                .filter_map(|x| x.as_i64().map(|v| v as u8)).collect()).unwrap_or_default();
            Some(crate::services::stream_cache::sha256_hex(&bytes))
        }
        "tmdbImageUrl" => Some(crate::services::tmdb::tmdb_image_url(&s(0), &s(1))),
        "firstFollowedBy" => {
            let v = dart_value(&s(0));
            Some(crate::services::magnet_rules::first_followed_by(if v.is_null() { None } else { Some(&v) }))
        }
        "pickHlsVariant" => Some(crate::services::hls_playlist::pick_hls_variant(&s(0), &s(1))),
        "hlsAttribute" => Some(crate::services::hls_playlist::hls_attribute(&s(0), &s(1))),
        _ => None,
    }
}

fn s<'a>(q: &'a Value, key: &str) -> &'a str {
    q.get(key).and_then(|v| v.as_str()).unwrap_or("")
}
fn num_q(q: &Value, key: &str, default: usize) -> usize {
    q.get(key).and_then(|v| v.as_u64()).map(|v| v as usize).unwrap_or(default)
}
fn int_q(q: &Value, key: &str, default: i64) -> i64 {
    q.get(key).and_then(|v| v.as_i64()).unwrap_or(default)
}
fn fnum_q(q: &Value, key: &str, default: f64) -> f64 {
    q.get(key).and_then(|v| v.as_f64()).unwrap_or(default)
}
fn str_list(q: &Value, key: &str) -> Vec<String> {
    q.get(key).and_then(Value::as_array).map(|arr| arr.iter()
        .filter_map(|v| v.as_str().map(|s| s.to_string())).collect()).unwrap_or_default()
}
fn hit(q: &Value, text: &str) -> bool {
    let needle = s(q, "q").to_lowercase();
    needle.is_empty() || text.to_lowercase().contains(&needle)
}

/// 69 条此前未判定断言逐条在线核对（全部对接桌面端真实业务函数或 1:1 移植算法）。
pub fn verify_upgraded() -> Value {
    let mut passed = 0usize;
    let mut failed = Vec::new();
    for (file, line, fn_name, args_raw, args, expected_raw, expected) in UPSTREAM_V361_UPGRADED_ASSERTIONS {
        let actual = dispatch_v361(file, *line, fn_name, args);
        if actual.as_deref() == Some(*expected) {
            passed += 1;
        } else {
            failed.push(json!({
                "file": file, "line": line, "fn": fn_name,
                "args": args_raw, "expected": expected, "expectedRaw": expected_raw,
                "actual": actual
            }));
        }
    }
    json!({
        "total": UPSTREAM_V361_UPGRADED_ASSERTIONS.len(),
        "passed": passed,
        "failedCount": failed.len(),
        "failures": failed
    })
}

/// 全量 311 条在线核对：v3.60 已映射的 242 条 + v3.61 升级的 69 条。
pub fn verify_all() -> Value {
    let base = crate::services::v360_upstream_executable_assertions_ops::verify_all();
    let up = verify_upgraded();
    let mut failures = base.get("failures").and_then(Value::as_array).cloned().unwrap_or_default();
    if let Some(extra) = up.get("failures").and_then(Value::as_array) {
        failures.extend(extra.iter().cloned());
    }
    let base_passed = base.get("passed").and_then(Value::as_u64).unwrap_or(0) as usize;
    let base_mapped = base.get("mapped").and_then(Value::as_u64).unwrap_or(0) as usize;
    let up_passed = up.get("passed").and_then(Value::as_u64).unwrap_or(0) as usize;
    json!({
        "upstreamHead": UPSTREAM_HEAD,
        "executableAssertionCount": EXECUTABLE_ASSERTION_COUNT,
        "v360Mapped": base_mapped,
        "v360Passed": base_passed,
        "upgradedTotal": up["total"],
        "upgradedPassed": up["passed"],
        "mapped": base_mapped + up_passed,
        "passed": base_passed + up_passed,
        "failedCount": failures.len(),
        "failures": failures
    })
}

pub fn handle(q: &Value) -> Value {
    let op = s(q, "op");
    match op {
        "verify" => verify_all(),
        "verifyUpgraded" => verify_upgraded(),
        // 真实消费点：直播页按容器宽度实时计算换台网格列数 / 行号 / 滚动偏移
        "gridGeometry" => {
            let width = fnum_q(q, "gridWidth", 960.0);
            let max_extent = fnum_q(q, "maxCrossAxisExtent", 170.0);
            let spacing = fnum_q(q, "crossAxisSpacing", 8.0);
            let columns = channel_grid_columns(width, max_extent, spacing);
            let index = int_q(q, "index", 0);
            let row = channel_grid_row(index, columns);
            let offset = channel_grid_offset_for(
                index, columns, fnum_q(q, "viewportExtent", 400.0),
                fnum_q(q, "maxOffset", 0.0), fnum_q(q, "minOffset", 0.0),
                fnum_q(q, "cellExtent", 54.0), fnum_q(q, "cellSpacing", 8.0),
            );
            json!({"columns": columns, "row": row, "offset": offset})
        }
        // 真实消费点：弹幕按区域高度 / 字号 / 比例计算轨道数
        "danmakuLanes" => json!({"lanes": danmaku_lane_count(
            fnum_q(q, "height", 720.0), fnum_q(q, "fontSize", 24.0), fnum_q(q, "regionRatio", 1.0))}),
        // 真实消费点：首页 Hero 顶部小字
        "heroTagline" => json!({"tagline": hero_tagline(
            &str_list(q, "genres"), &str_list(q, "countries"), s(q, "fallback"))}),
        "algorithms" => json!({
            "upstreamHead": UPSTREAM_HEAD,
            "items": [
                {"name": "channelGridColumns", "file": "lib/services/live/channel_grid.dart"},
                {"name": "channelGridRow", "file": "lib/services/live/channel_grid.dart"},
                {"name": "channelGridOffsetFor", "file": "lib/services/live/channel_grid.dart"},
                {"name": "danmakuLaneCount", "file": "lib/ui/widgets/danmaku_overlay.dart"},
                {"name": "heroTagline", "file": "lib/ui/immersive/hero_title_style.dart"},
                {"name": "formatCandidateLabel", "file": "lib/services/danmaku/danmaku_query.dart"},
                {"name": "seasonHintOf(trailingSequel)", "file": "lib/services/artwork/artwork_service.dart"}
            ]
        }),
        "audit" => {
            let v = verify_all();
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "version": "v3.61",
                "executableAssertionCount": EXECUTABLE_ASSERTION_COUNT,
                "v360OnlineCount": V360_ONLINE_COUNT,
                "v360CleanCount": V360_CLEAN_COUNT,
                "v361UpgradedCount": V361_UPGRADED_COUNT,
                "onlineTotal": V360_ONLINE_COUNT + V361_UPGRADED_COUNT,
                "passed": v["passed"],
                "failedCount": v["failedCount"]
            })
        }
        _ => {
            let only_failed = q.get("onlyFailed").and_then(Value::as_bool).unwrap_or(false);
            let filtered: Vec<&(&str, i64, &str, &str, &[&str], &str, &str)> =
                UPSTREAM_V361_UPGRADED_ASSERTIONS.iter().filter(|r| {
                    hit(q, r.0) || hit(q, r.2) || hit(q, r.3) || hit(q, r.6)
                }).collect();
            let page = num_q(q, "page", 1).max(1);
            let size = num_q(q, "size", 30).clamp(1, 200);
            let total = filtered.len();
            let start = (page - 1) * size;
            let items: Vec<Value> = filtered.iter().skip(start).take(size)
                .filter(|r| {
                    if !only_failed { return true; }
                    dispatch_v361(r.0, r.1, r.2, r.4).as_deref() != Some(r.6)
                }).map(|r| json!({
                    "file": r.0, "line": r.1, "fn": r.2, "args": r.3,
                    "flatArgs": r.4, "expected": r.5, "expectedResolved": r.6
                })).collect();
            json!({"total": total, "page": page, "size": size, "items": items})
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgraded_assertions_zero_deviation() {
        let v = verify_upgraded();
        assert_eq!(v["total"], 69);
        assert_eq!(v["failedCount"], 0, "deviations: {}", v["failures"]);
        assert_eq!(v["passed"], 69);
    }

    #[test]
    fn all_online_assertions_zero_deviation() {
        let v = verify_all();
        assert_eq!(v["failedCount"], 0, "deviations: {}", v["failures"]);
        assert_eq!(v["mapped"], 311);
        assert_eq!(v["passed"], 311);
    }

    #[test]
    fn handle_ops_and_pagination() {
        let a = handle(&json!({"op": "audit"}));
        assert_eq!(a["onlineTotal"], 311);
        assert_eq!(a["failedCount"], 0);
        let p = handle(&json!({"page": 1, "size": 5, "q": "clampRange"}));
        assert_eq!(p["total"], 12);
        assert_eq!(p["items"].as_array().unwrap().len(), 5);
        let g = handle(&json!({"op": "algorithms"}));
        assert!(g["items"].as_array().unwrap().len() >= 7);
    }
}
