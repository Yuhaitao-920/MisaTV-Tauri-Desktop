//! 直播源导出（对齐上游 `lib/services/live/live_export.dart`）。
//!
//! 纯本地格式化，不发任何请求：
//!   · TXT：`分组,#genre#` + `名称,url`，能被 TxtSubscribe 再解析回来；
//!   · M3U：标准 `#EXTM3U` 播放列表，保留 tvg-name / tvg-logo / group-title 与 catchup。
//! 导出文件名按线路名 + 日期生成，去掉 Windows 不允许的字符。

use crate::models::LiveChannel;

const EOL: &str = "\r\n";

/// 按 group 名聚合并保持首次出现顺序（对齐上游 `LiveGroup` 列表）。
fn grouped<'a>(channels: &'a [LiveChannel]) -> Vec<(String, Vec<&'a LiveChannel>)> {
    let mut groups: Vec<(String, Vec<&'a LiveChannel>)> = Vec::new();
    for ch in channels {
        if ch.url.trim().is_empty() {
            continue;
        }
        let name = ch.group.clone().unwrap_or_default();
        if let Some(entry) = groups.iter_mut().find(|(key, _)| *key == name) {
            entry.1.push(ch);
        } else {
            groups.push((name, vec![ch]));
        }
    }
    groups
}

/// 渲染 TXT 订阅格式（对齐上游 `LiveExport.renderTxt`）。
pub fn render_txt(channels: &[LiveChannel]) -> String {
    let lines: Vec<String> = grouped(channels)
        .into_iter()
        .filter(|(_, items)| !items.is_empty())
        .flat_map(|(group, items)| {
            let mut out = vec![format!("{group},#genre#")];
            for ch in items {
                out.push(format!("{},{}", ch.name, ch.url));
            }
            out
        })
        .collect();
    if lines.is_empty() {
        String::new()
    } else {
        format!("{}{}", lines.join(EOL), EOL)
    }
}

fn escape_attribute(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// 渲染标准 M3U 播放列表（对齐上游 `LiveExport.renderM3u`，额外保留回看模板）。
pub fn render_m3u(channels: &[LiveChannel]) -> String {
    let mut lines = vec!["#EXTM3U".to_string()];
    for (group, items) in grouped(channels) {
        for ch in items {
            let mut attrs = vec![
                format!("tvg-name=\"{}\"", escape_attribute(&ch.name)),
                format!("tvg-logo=\"{}\"", escape_attribute(&ch.logo)),
                format!("group-title=\"{}\"", escape_attribute(&group)),
            ];
            if !ch.catchup_source.trim().is_empty() {
                attrs.push(format!(
                    "catchup-source=\"{}\"",
                    escape_attribute(&ch.catchup_source)
                ));
            }
            if !ch.catchup_type.trim().is_empty() {
                attrs.push(format!(
                    "catchup=\"{}\"",
                    escape_attribute(&ch.catchup_type)
                ));
            }
            lines.push(format!("#EXTINF:-1 {},{}", attrs.join(" "), ch.name));
            lines.push(ch.url.clone());
        }
    }
    if lines.len() <= 1 {
        String::new()
    } else {
        format!("{}{}", lines.join(EOL), EOL)
    }
}

/// 导出文件名：线路名 + 日期，去掉 Windows 不允许的字符（对齐上游 `suggestedName`）。
pub fn suggested_name(live_name: &str, date: &str, ext: &str) -> String {
    let base_name = if live_name.trim().is_empty() { "live" } else { live_name };
    let raw = format!("{base_name}_{date}");
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect::<String>()
        .trim()
        .to_string();
    let base = if cleaned.is_empty() {
        "live".to_string()
    } else {
        cleaned
    };
    let safe_ext = if ext.eq_ignore_ascii_case("txt") {
        "txt"
    } else {
        "m3u"
    };
    format!("{base}.{safe_ext}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<LiveChannel> {
        vec![
            LiveChannel {
                name: "CCTV1".into(),
                url: "https://a.example/1.m3u8".into(),
                group: Some("央视".into()),
                logo: String::new(),
                tvg_id: String::new(),
                tvg_name: String::new(),
                epg: String::new(),
                ua: String::new(),
                referer: String::new(),
                origin: String::new(),
                catchup_source: String::new(),
                catchup_type: String::new(),
                epg_time_zone: String::new(),
            },
            LiveChannel {
                name: "湖南卫视".into(),
                url: "https://a.example/hn.m3u8".into(),
                group: Some("卫视".into()),
                logo: String::new(),
                tvg_id: String::new(),
                tvg_name: String::new(),
                epg: String::new(),
                ua: String::new(),
                referer: String::new(),
                origin: String::new(),
                catchup_source: "https://a.example/catchup?start={start}".into(),
                catchup_type: "append".into(),
                epg_time_zone: String::new(),
            },
            LiveChannel {
                name: "空链接".into(),
                url: String::new(),
                group: Some("央视".into()),
                logo: String::new(),
                tvg_id: String::new(),
                tvg_name: String::new(),
                epg: String::new(),
                ua: String::new(),
                referer: String::new(),
                origin: String::new(),
                catchup_source: String::new(),
                catchup_type: String::new(),
                epg_time_zone: String::new(),
            },
        ]
    }

    #[test]
    fn renders_txt_grouped_and_skips_empty_urls() {
        let txt = render_txt(&sample());
        assert_eq!(
            txt,
            "央视,#genre#\r\nCCTV1,https://a.example/1.m3u8\r\n卫视,#genre#\r\n湖南卫视,https://a.example/hn.m3u8\r\n"
        );
    }

    #[test]
    fn renders_m3u_with_attributes_and_catchup() {
        let m3u = render_m3u(&sample());
        assert!(m3u.starts_with("#EXTM3U\r\n"));
        assert!(m3u.contains("tvg-name=\"CCTV1\""));
        assert!(m3u.contains("group-title=\"央视\""));
        assert!(m3u.contains("catchup-source=\"https://a.example/catchup?start={start}\""));
        assert!(m3u.contains("catchup=\"append\""));
        assert!(!m3u.contains("空链接"));
    }

    #[test]
    fn cleans_windows_filename() {
        assert_eq!(suggested_name("央视/高清:1?", "2026-12-22", "m3u"), "央视_高清_1__2026-12-22.m3u");
        assert_eq!(suggested_name(" ", "2026-12-22", "txt"), "live_2026-12-22.txt");
    }

    #[test]
    fn empty_input_returns_empty() {
        assert_eq!(render_txt(&[]), "");
        assert_eq!(render_m3u(&[]), "");
    }
}
