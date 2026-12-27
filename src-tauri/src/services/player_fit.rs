//! 播放器画面比例（对齐上游 `lib/models/player_fit.dart` 的 TVBox 6 档菜单）。
//!
//! 桌面端 mpv 用 `video-aspect-override` / `keepaspect-window` /
//! `video-unscaled` / `video-crop` 组合实现等价语义，替代原先「填充/拉伸/裁剪」
//! 都落到 `auto` 的粗粒度映射。

use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerFit {
    Contain,
    Fill,
    Cover,
    Ratio169,
    Ratio43,
    Original,
}

impl PlayerFit {
    pub const ALL: [Self; 6] = [
        Self::Contain,
        Self::Fill,
        Self::Cover,
        Self::Ratio169,
        Self::Ratio43,
        Self::Original,
    ];

    pub fn normalize(raw: Option<&str>) -> Self {
        let v = raw.unwrap_or("").trim().to_ascii_lowercase();
        match v.as_str() {
            "fill" | "拉伸" | "填充" => Self::Fill,
            "cover" | "裁剪" => Self::Cover,
            "ratio169" | "16:9" => Self::Ratio169,
            "ratio43" | "4:3" => Self::Ratio43,
            "original" | "原始尺寸" => Self::Original,
            _ => Self::Contain,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Contain => "contain",
            Self::Fill => "fill",
            Self::Cover => "cover",
            Self::Ratio169 => "ratio169",
            Self::Ratio43 => "ratio43",
            Self::Original => "original",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Contain => "适应（保持比例）",
            Self::Fill => "拉伸填满",
            Self::Cover => "裁剪填满",
            Self::Ratio169 => "强制 16:9",
            Self::Ratio43 => "强制 4:3",
            Self::Original => "原始尺寸",
        }
    }

    /// 生成可逐条下发给 mpv 的属性设置。
    pub fn mpv_props(self, window_w: i32, window_h: i32) -> Value {
        let mut props = serde_json::Map::new();
        match self {
            Self::Contain => {
                props.insert("video-aspect-override".into(), json!("no"));
                props.insert("keepaspect-window".into(), json!(true));
                props.insert("video-unscaled".into(), json!(false));
                props.insert("video-crop".into(), json!("0x0+0+0"));
                props.insert("video-zoom".into(), json!(0.0));
            }
            Self::Fill => {
                props.insert("video-aspect-override".into(), json!("no"));
                props.insert("keepaspect-window".into(), json!(false));
                props.insert("video-unscaled".into(), json!(false));
                props.insert("video-crop".into(), json!("0x0+0+0"));
                props.insert("video-zoom".into(), json!(0.0));
            }
            Self::Cover => {
                props.insert("video-aspect-override".into(), json!("no"));
                props.insert("keepaspect-window".into(), json!(true));
                props.insert("video-unscaled".into(), json!(false));
                // 按窗口尺寸裁出中心区域；窗口未知时不下发 crop（避免裁为 0）。
                if window_w > 0 && window_h > 0 {
                    let ox = (window_w / 2) & !1;
                    let oy = (window_h / 2) & !1;
                    props.insert("video-crop".into(), json!(format!("{ox}x{oy}+0+0")));
                }
                props.insert("video-zoom".into(), json!(0.0));
            }
            Self::Ratio169 => {
                props.insert("video-aspect-override".into(), json!("16:9"));
                props.insert("keepaspect-window".into(), json!(true));
                props.insert("video-unscaled".into(), json!(false));
                props.insert("video-crop".into(), json!("0x0+0+0"));
            }
            Self::Ratio43 => {
                props.insert("video-aspect-override".into(), json!("4:3"));
                props.insert("keepaspect-window".into(), json!(true));
                props.insert("video-unscaled".into(), json!(false));
                props.insert("video-crop".into(), json!("0x0+0+0"));
            }
            Self::Original => {
                props.insert("video-aspect-override".into(), json!("no"));
                props.insert("keepaspect-window".into(), json!(true));
                props.insert("video-unscaled".into(), json!(true));
                props.insert("video-crop".into(), json!("0x0+0+0"));
                props.insert("video-zoom".into(), json!(0.0));
            }
        }
        Value::Object(props)
    }
}

pub fn options() -> Value {
    json!(PlayerFit::ALL
        .into_iter()
        .map(|f| json!({ "id": f.as_str(), "label": f.label() }))
        .collect::<Vec<_>>())
}

/// 对齐 `lib/models/player_fit.dart::playerFitLabel`：按枚举名归一后取中文标签。
pub fn player_fit_label(raw: &str) -> &'static str {
    match raw.trim() {
        "contain" => PlayerFit::Contain.label(),
        "fill" => PlayerFit::Fill.label(),
        "cover" => PlayerFit::Cover.label(),
        "ratio169" => PlayerFit::Ratio169.label(),
        "ratio43" => PlayerFit::Ratio43.label(),
        "original" => PlayerFit::Original.label(),
        _ => PlayerFit::Contain.label(),
    }
}

/// 命令入口：`{ fit?, windowWidth?, windowHeight? }`。
pub fn decide(args: &Value) -> Value {
    let fit = PlayerFit::normalize(
        args.get("fit")
            .or_else(|| args.get("aspectRatio"))
            .and_then(Value::as_str),
    );
    let ww = args.get("windowWidth").and_then(Value::as_i64).unwrap_or(0) as i32;
    let wh = args.get("windowHeight").and_then(Value::as_i64).unwrap_or(0) as i32;
    json!({
        "fit": fit.as_str(),
        "label": fit.label(),
        "options": options(),
        "mpvProps": fit.mpv_props(ww, wh),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_all_six_fits() {
        assert_eq!(PlayerFit::normalize(Some("contain")), PlayerFit::Contain);
        assert_eq!(PlayerFit::normalize(Some("填充")), PlayerFit::Fill);
        assert_eq!(PlayerFit::normalize(Some("cover")), PlayerFit::Cover);
        assert_eq!(PlayerFit::normalize(Some("16:9")), PlayerFit::Ratio169);
        assert_eq!(PlayerFit::normalize(Some("4:3")), PlayerFit::Ratio43);
        assert_eq!(PlayerFit::normalize(Some("原始尺寸")), PlayerFit::Original);
        assert_eq!(PlayerFit::normalize(None), PlayerFit::Contain);
        assert_eq!(player_fit_label("ratio169"), "强制 16:9");
        assert_eq!(player_fit_label("ratio43"), "强制 4:3");
        assert_eq!(player_fit_label("unknown"), "适应（保持比例）");
    }

    #[test]
    fn mpv_props_distinguish_all_modes() {
        let fill = decide(&json!({ "fit": "fill" }));
        let contain = decide(&json!({ "fit": "contain" }));
        assert_eq!(fill["mpvProps"]["keepaspect-window"], json!(false));
        assert_eq!(contain["mpvProps"]["keepaspect-window"], json!(true));
        assert_eq!(decide(&json!({ "fit": "ratio43" }))["mpvProps"]["video-aspect-override"], json!("4:3"));
        assert_eq!(decide(&json!({ "fit": "original" }))["mpvProps"]["video-unscaled"], json!(true));
        assert_eq!(
            decide(&json!({ "fit": "cover", "windowWidth": 1280, "windowHeight": 720 }))["mpvProps"]["video-crop"],
            json!("640x360+0+0")
        );
    }
}
