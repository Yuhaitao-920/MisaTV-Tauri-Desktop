//! 媒体服务器时间轴：章节 / Trickplay 拼图索引 / 片头片尾区间与跳过判定。
//!
//! 对齐上游 `services/timeline_preview/media_server_timeline.dart` +
//! `chapter_timeline.dart`。纯逻辑，不发网络请求：
//! - 只解析服务器返回的有限字段，缺图、越界或损坏时降级并记录 issues，不抛异常；
//! - 章节按开始时间排序，重叠/越界只记录问题，不为未映射时间合成封面；
//! - Trickplay 按 intervalMs 与 tile 尺寸计算 sheet 索引与裁剪坐标；
//! - 只有长度 5s~10min、起止在时长内、且片头片尾不重叠/乱序的区间才允许自动跳过。

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaServerChapterInfo {
    #[serde(default)]
    pub name: String,
    pub start_ms: i64,
    pub end_ms: i64,
    #[serde(default)]
    pub image_tag: String,
}

impl MediaServerChapterInfo {
    pub fn valid(&self) -> bool {
        self.start_ms >= 0 && self.end_ms > self.start_ms
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaServerTrickplayInfo {
    pub tile_width: i64,
    pub tile_height: i64,
    pub columns: i64,
    pub rows: i64,
    pub interval_ms: i64,
    pub tile_count: i64,
}

impl MediaServerTrickplayInfo {
    pub fn image_width(&self) -> i64 {
        self.tile_width * self.columns
    }
    pub fn image_height(&self) -> i64 {
        self.tile_height * self.rows
    }
    pub fn tiles_per_sheet(&self) -> i64 {
        self.columns * self.rows
    }
    pub fn sheet_count(&self) -> i64 {
        let per = self.tiles_per_sheet();
        if per <= 0 {
            0
        } else {
            (self.tile_count + per - 1) / per
        }
    }
    pub fn valid(&self) -> bool {
        self.tile_width > 0
            && self.tile_height > 0
            && self.columns > 0
            && self.rows > 0
            && self.interval_ms > 0
            && self.tile_count > 0
    }

    /// 给定位置（毫秒）→ 平铺索引、sheet 序号、sheet 内 x/y 与裁剪宽高。
    pub fn tile_at(&self, time_ms: i64) -> Option<(i64, i64, i64, i64, i64, i64)> {
        if !self.valid() || time_ms < 0 {
            return None;
        }
        let index = time_ms / self.interval_ms;
        if index >= self.tile_count {
            return None;
        }
        let per = self.tiles_per_sheet();
        let sheet = index / per;
        let pos = index % per;
        let col = pos % self.columns;
        let row = pos / self.columns;
        Some((
            index,
            sheet,
            col * self.tile_width,
            row * self.tile_height,
            self.tile_width,
            self.tile_height,
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaServerSkipSegment {
    pub kind: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub reliable: bool,
    #[serde(default)]
    pub reason: String,
}

impl MediaServerSkipSegment {
    pub fn label(&self) -> &'static str {
        if self.kind == "intro" { "片头" } else { "片尾" }
    }
    pub fn with_state(&self, reliable: bool, reason: &str) -> Self {
        Self {
            kind: self.kind.clone(),
            start_ms: self.start_ms,
            end_ms: self.end_ms,
            reliable,
            reason: reason.to_string(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaServerTimelineData {
    pub item_id: String,
    pub duration_ms: i64,
    #[serde(default)]
    pub chapters: Vec<MediaServerChapterInfo>,
    #[serde(default)]
    pub trickplay: Option<MediaServerTrickplayInfo>,
    #[serde(default)]
    pub intro: Option<MediaServerSkipSegment>,
    #[serde(default)]
    pub outro: Option<MediaServerSkipSegment>,
    #[serde(default)]
    pub issues: Vec<String>,
}

impl MediaServerTimelineData {
    pub fn has_chapters(&self) -> bool {
        self.chapters.iter().any(|c| c.valid())
    }
    pub fn has_trickplay(&self) -> bool {
        self.trickplay.as_ref().map(|t| t.valid()).unwrap_or(false)
    }
    pub fn has_reliable_skip(&self) -> bool {
        self.intro.as_ref().map(|s| s.reliable).unwrap_or(false)
            || self.outro.as_ref().map(|s| s.reliable).unwrap_or(false)
    }

    pub fn parse(
        item_id: &str,
        item_json: Option<&Value>,
        trickplay_json: Option<&Value>,
        intro_json: Option<&Value>,
        segments_json: Option<&Value>,
    ) -> Self {
        let mut issues: Vec<String> = Vec::new();
        let item = item_json.filter(|v| v.is_object());
        let duration_ms = item
            .and_then(|v| v.get("RunTimeTicks"))
            .and_then(|x| x.as_i64())
            .filter(|&t| t > 0)
            .map(|t| t / 10_000)
            .unwrap_or(0);

        let mut chapters: Vec<MediaServerChapterInfo> = Vec::new();
        if let Some(raw_list) = item.and_then(|v| v.get("Chapters")).and_then(|x| x.as_array()) {
            for raw in raw_list {
                let Some(map) = raw.as_object() else {
                    issues.push("章节条目类型异常，已忽略".into());
                    continue;
                };
                let start = ticks_to_ms(map.get("StartPositionTicks"));
                let end = ticks_to_ms(map.get("EndPositionTicks"));
                match (start, end) {
                    (Some(s), Some(e)) if e > s && s >= 0 => chapters.push(MediaServerChapterInfo {
                        name: map.get("Name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        start_ms: s,
                        end_ms: e,
                        image_tag: map
                            .get("ImageTag")
                            .or_else(|| map.get("PrimaryImageTag"))
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string(),
                    }),
                    _ => issues.push("章节区间无效，已忽略".into()),
                }
            }
        }
        chapters.sort_by_key(|c| c.start_ms);
        for pair in chapters.windows(2) {
            if pair[1].start_ms < pair[0].end_ms {
                issues.push("章节时间重叠，仅按开始时间排序展示".into());
                break;
            }
        }

        let trickplay = parse_trickplay(trickplay_json, item, &mut issues);
        let mut intro = parse_intro(intro_json, &mut issues)
            .or_else(|| parse_first_segment(intro_json, &["intro"])
                .map(|(s, e)| make_segment("intro", s, e, &mut issues)));
        let mut outro = parse_first_segment(intro_json, &["outro"])
            .or_else(|| parse_first_segment(segments_json, &["outro"]))
            .map(|(s, e)| make_segment("outro", s, e, &mut issues));

        if let (Some(i), Some(o)) = (intro.as_ref(), outro.as_ref()) {
            if i.start_ms >= o.start_ms {
                issues.push("片头与片尾区间乱序，取消自动跳过".into());
                intro = intro.map(|s| s.with_state(false, "区间乱序"));
                outro = outro.map(|s| s.with_state(false, "区间乱序"));
            } else if i.end_ms > o.start_ms {
                issues.push("片头与片尾区间重叠，取消自动跳过".into());
                intro = intro.map(|s| s.with_state(false, "区间重叠"));
                outro = outro.map(|s| s.with_state(false, "区间重叠"));
            }
        }

        let mut out = Self {
            item_id: item_id.to_string(),
            duration_ms,
            chapters,
            trickplay,
            intro,
            outro,
            issues: Vec::new(),
        };
        if let Some(seg) = out.intro.as_mut() {
            *seg = validate_against_duration(seg.clone(), duration_ms, &mut issues);
        }
        if let Some(seg) = out.outro.as_mut() {
            *seg = validate_against_duration(seg.clone(), duration_ms, &mut issues);
        }
        out.issues = issues;
        out
    }

    /// 可靠且当前位置落在区间内时才返回目标跳转毫秒（片头跳到末尾，片尾跳到末尾）。
    pub fn auto_skip_target_at(&self, time_ms: i64) -> Option<i64> {
        for seg in [self.intro.as_ref(), self.outro.as_ref()].iter().copied().flatten() {
            if seg.reliable && time_ms >= seg.start_ms && time_ms < seg.end_ms {
                return Some(seg.end_ms);
            }
        }
        None
    }
}

fn ticks_to_ms(v: Option<&Value>) -> Option<i64> {
    let ticks = v?.as_i64()?;
    if ticks < 0 {
        None
    } else {
        Some(ticks / 10_000)
    }
}

fn str_of(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string()
}

fn parse_trickplay(
    trickplay_json: Option<&Value>,
    item: Option<&Value>,
    issues: &mut Vec<String>,
) -> Option<MediaServerTrickplayInfo> {
    let mut raw = trickplay_json;
    if raw.is_none() {
        raw = item.and_then(|v| v.get("Trickplay"));
    }
    let raw = raw?;
    let candidate = if let Some(map) = raw.as_object() {
        map.values()
            .find(|v| v.get("TileWidth").is_some())
            .unwrap_or(raw)
    } else {
        issues.push("Trickplay 数据损坏，已降级".into());
        return None;
    };
    let Some(map) = candidate.as_object() else {
        issues.push("Trickplay 数据损坏，已降级".into());
        return None;
    };
    let num = |k: &str| map.get(k).and_then(|x| x.as_i64()).unwrap_or(0);
    let tile_width = num("TileWidth");
    let tile_height = num("TileHeight");
    let columns = num("Columns");
    let rows = num("Rows");
    let mut interval = num("Interval");
    if interval > 0 && interval < 1000 {
        interval *= 1000;
    }
    let mut tile_count = num("TileCount");
    if tile_count <= 0 && interval > 0 {
        if let Some(ticks) = item.and_then(|v| v.get("RunTimeTicks")).and_then(|x| x.as_i64()) {
            if ticks > 0 {
                tile_count = (ticks / 10_000 / interval).max(1);
            }
        }
    }
    let info = MediaServerTrickplayInfo {
        tile_width,
        tile_height,
        columns,
        rows,
        interval_ms: interval,
        tile_count,
    };
    if !info.valid() {
        issues.push("Trickplay 元数据不完整，已降级".into());
        return None;
    }
    Some(info)
}

fn parse_first_segment(json: Option<&Value>, kinds: &[&str]) -> Option<(i64, i64)> {
    let json = json?;
    for key in ["IntroSegments", "Segments", "Items"] {
        if let Some(list) = json.get(key).and_then(|x| x.as_array()) {
            for item in list {
                let Some(map) = item.as_object() else { continue };
                let kind = map
                    .get("Type")
                    .or_else(|| map.get("type"))
                    .and_then(|x| x.as_str())
                    .unwrap_or("intro")
                    .to_ascii_lowercase();
                if !kinds.contains(&kind.as_str()) {
                    continue;
                }
                let start = ticks_to_ms(
                    map.get("StartTicks").or_else(|| map.get("StartPositionTicks")),
                );
                let end = ticks_to_ms(map.get("EndTicks").or_else(|| map.get("EndPositionTicks")));
                if let (Some(s), Some(e)) = (start, end) {
                    if e > s {
                        return Some((s, e));
                    }
                }
            }
        }
    }
    let start = ticks_to_ms(json.get("StartTicks").or_else(|| json.get("StartPositionTicks")));
    let end = ticks_to_ms(json.get("EndTicks").or_else(|| json.get("EndPositionTicks")));
    match (start, end) {
        (Some(s), Some(e)) if e > s => Some((s, e)),
        _ => None,
    }
}

fn make_segment(kind: &str, start_ms: i64, end_ms: i64, issues: &mut Vec<String>) -> MediaServerSkipSegment {
    let length = end_ms - start_ms;
    let label = if kind == "intro" { "片头" } else { "片尾" };
    if length < 5_000 {
        issues.push(format!("{}区间过短，不自动跳过", label));
        return MediaServerSkipSegment {
            kind: kind.into(), start_ms, end_ms, reliable: false, reason: "区间过短".into(),
        };
    }
    if length > 10 * 60 * 1000 {
        issues.push(format!("{}区间过长，不自动跳过", label));
        return MediaServerSkipSegment {
            kind: kind.into(), start_ms, end_ms, reliable: false, reason: "区间过长".into(),
        };
    }
    MediaServerSkipSegment {
        kind: kind.into(), start_ms, end_ms, reliable: true, reason: String::new(),
    }
}

fn parse_intro(json: Option<&Value>, issues: &mut Vec<String>) -> Option<MediaServerSkipSegment> {
    let (s, e) = parse_first_segment(json, &["intro"])?;
    Some(make_segment("intro", s, e, issues))
}

fn validate_against_duration(
    segment: MediaServerSkipSegment,
    duration_ms: i64,
    issues: &mut Vec<String>,
) -> MediaServerSkipSegment {
    if !segment.reliable {
        return segment;
    }
    let label = segment.label();
    if duration_ms <= 0 {
        issues.push(format!("{}缺少时长，不自动跳过", label));
        return segment.with_state(false, "缺少时长");
    }
    if segment.start_ms >= duration_ms {
        issues.push(format!("{}起点越过结尾，不自动跳过", label));
        return segment.with_state(false, "起点越界");
    }
    if segment.end_ms > duration_ms + 1_000 {
        issues.push(format!("{}终点越过结尾，不自动跳过", label));
        return segment.with_state(false, "终点越界");
    }
    segment
}

/// Tauri 命令 JSON 入口：`{ itemId?, item?, trickplay?, intro?, segments? }`
pub fn parse_from_json(args: &Value) -> Value {
    let item_id = str_of(args, "itemId");
    let data = MediaServerTimelineData::parse(
        &item_id,
        args.get("item"),
        args.get("trickplay"),
        args.get("intro"),
        args.get("segments"),
    );
    serde_json::to_value(data).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapters_sorted_and_overlap_reported() {
        let item = serde_json::json!({
            "RunTimeTicks": 36000000000_i64,
            "Chapters": [
                {"Name": "B", "StartPositionTicks": 12000000000_i64, "EndPositionTicks": 20000000000_i64},
                {"Name": "A", "StartPositionTicks": 0, "EndPositionTicks": 10000000000_i64},
                {"Name": "Bad", "StartPositionTicks": -1, "EndPositionTicks": 10000000}
            ]
        });
        let d = MediaServerTimelineData::parse("it1", Some(&item), None, None, None);
        assert_eq!(d.duration_ms, 3_600_000);
        assert_eq!(d.chapters.len(), 2);
        assert_eq!(d.chapters[0].name, "A");
        assert!(d.issues.iter().any(|x| x.contains("章节区间无效")));
    }

    #[test]
    fn trickplay_tile_mapping_and_interval_seconds() {
        let tp = serde_json::json!({"TileWidth": 160, "TileHeight": 90, "Columns": 5, "Rows": 5, "Interval": 10, "TileCount": 30});
        let d = MediaServerTimelineData::parse("it", None, Some(&tp), None, None);
        let info = d.trickplay.unwrap();
        assert_eq!(info.interval_ms, 10_000);
        assert_eq!(info.sheet_count(), 2);
        assert_eq!(info.tile_at(0), Some((0, 0, 0, 0, 160, 90)));
        assert_eq!(info.tile_at(60_000), Some((6, 0, 160, 90, 160, 90)));
        assert_eq!(info.tile_at(300_000), None);
    }

    #[test]
    fn reliable_intro_and_outro_skip() {
        let item = serde_json::json!({"RunTimeTicks": 2_400_000_0000_i64});
        let intro = serde_json::json!({"IntroSegments": [{"Type": "intro", "StartTicks": 0, "EndTicks": 90_000_000}]});
        let segments = serde_json::json!({"Segments": [{"Type": "outro", "StartTicks": 2_250_000_0000_i64, "EndTicks": 2_390_000_0000_i64}]});
        let d = MediaServerTimelineData::parse("it", Some(&item), None, Some(&intro), Some(&segments));
        assert!(d.has_reliable_skip());
        assert_eq!(d.auto_skip_target_at(5_000), Some(9_000));
        assert_eq!(d.auto_skip_target_at(2_260_000), Some(2_390_000));
    }

    #[test]
    fn too_short_or_overlapping_segments_disable_auto_skip() {
        let short = MediaServerTimelineData::parse(
            "it",
            None,
            None,
            Some(&serde_json::json!({"StartTicks": 0, "EndTicks": 2_000_000})),
            None,
        );
        assert!(!short.has_reliable_skip());
        let overlap = MediaServerTimelineData::parse(
            "it",
            None,
            None,
            Some(&serde_json::json!({"IntroSegments": [{"Type": "intro", "StartTicks": 0, "EndTicks": 120_000_000}]})),
            Some(&serde_json::json!({"Segments": [{"Type": "outro", "StartTicks": 90_000_000, "EndTicks": 180_000_000}]})),
        );
        assert!(!overlap.has_reliable_skip());
        assert!(overlap.issues.iter().any(|x| x.contains("重叠")));
    }
}
