//! Windows 渲染偏好与统计，对齐上游
//! `lib/models/windows_render.dart` + `lib/services/diagnostics/windows_render_stats.dart`。
//!
//! 上游桌面端用 fvp/libmdk 的 D3D11 纹理；本 Tauri 版播放器为内置 mpv.exe，
//! 因此把「解码器偏好 / 纹理高度限幅 / 渲染统计」映射为等价的 mpv 参数与
//! IPC 统计解读，而不是无效 UI 开关：
//!   - 解码器偏好 → mpv `--hwdec` 首选值（含自动回退顺序）；
//!   - 纹理限幅 → 等比例缩小视频尺寸，避免放大与窗口拖动时重建播放器；
//!   - 渲染统计 → 从 mpv IPC 采集累计计数器，按时间差计算真实呈现 FPS。

use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowsDecoder {
    Automatic,
    D3D11,
    Mft,
    Dxva,
    Software,
}

impl WindowsDecoder {
    pub fn from_str(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "d3d11" => Self::D3D11,
            "mft" => Self::Mft,
            "dxva" => Self::Dxva,
            "software" => Self::Software,
            _ => Self::Automatic,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Automatic => "automatic",
            Self::D3D11 => "d3d11",
            Self::Mft => "mft",
            Self::Dxva => "dxva",
            Self::Software => "software",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Automatic => "自动",
            Self::D3D11 => "D3D11 优先",
            Self::Mft => "MFT 优先",
            Self::Dxva => "DXVA 优先",
            Self::Software => "软件解码",
        }
    }

    /// 解码器回退顺序（与上游 `WindowsDecoder.order` 一致）。
    pub fn order(self) -> Option<Vec<&'static str>> {
        let base = [
            "MFT:d3d=11",
            "D3D11",
            "DXVA",
            "CUDA",
            "hap",
            "FFmpeg",
            "dav1d",
        ];
        let first = match self {
            Self::Automatic => return None,
            Self::Software => return Some(vec!["FFmpeg", "dav1d"]),
            Self::D3D11 => "D3D11",
            Self::Mft => "MFT:d3d=11",
            Self::Dxva => "DXVA",
        };
        let mut out = vec![first];
        out.extend(base.into_iter().filter(|n| *n != first));
        Some(out)
    }

    /// 映射到 mpv `--hwdec` 值（mpv 不认识 MFT 名称，按 D3D11 硬件管线等价处理）。
    pub fn mpv_hwdec(self) -> &'static str {
        match self {
            Self::Automatic => "auto-safe",
            Self::D3D11 | Self::Mft => "d3d11va",
            Self::Dxva => "dxva2",
            Self::Software => "no",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureLimit {
    Original,
    Window,
    FullHd,
    Hd,
}

impl TextureLimit {
    pub fn from_str(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "window" => Self::Window,
            "fullhd" => Self::FullHd,
            "hd" => Self::Hd,
            _ => Self::Original,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Window => "window",
            Self::FullHd => "fullHd",
            Self::Hd => "hd",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Original => "原始尺寸",
            Self::Window => "匹配开播窗口",
            Self::FullHd => "最高 1080p",
            Self::Hd => "最高 720p",
        }
    }

    pub fn height(self) -> i32 {
        match self {
            Self::Original => 0,
            Self::Window => -1,
            Self::FullHd => 1080,
            Self::Hd => 720,
        }
    }

    /// 等比限幅：保持原媒体尺寸，不把小视频放大（对齐 `TextureLimit.constrain`）。
    pub fn constrain(
        self,
        w: i32,
        h: i32,
        window_width: i32,
        window_height: i32,
    ) -> (i32, i32) {
        if self == Self::Original || w <= 0 || h <= 0 {
            return (w, h);
        }
        let max_w = if self == Self::Window {
            window_width
        } else {
            self.height().saturating_mul(16) / 9
        };
        let max_h = if self == Self::Window { window_height } else { self.height() };
        if max_w <= 0 || max_h <= 0 || (w <= max_w && h <= max_h) {
            return (w, h);
        }
        if (w as i64) * (max_h as i64) > (h as i64) * (max_w as i64) {
            let nh = ((h as i64) * (max_w as i64) / (w as i64)).clamp(1, max_h as i64) as i32;
            (max_w, nh)
        } else {
            let nw = ((w as i64) * (max_h as i64) / (h as i64)).clamp(1, max_w as i64) as i32;
            (nw, max_h)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsRender {
    pub decoder: WindowsDecoder,
    pub limit: TextureLimit,
    pub reuse: bool,
    pub statistics: bool,
}

impl Default for WindowsRender {
    fn default() -> Self {
        Self {
            decoder: WindowsDecoder::Automatic,
            limit: TextureLimit::Original,
            reuse: false,
            statistics: true,
        }
    }
}

impl WindowsRender {
    pub fn from_json(v: &Value) -> Self {
        let obj = match v.as_object() {
            Some(o) => o,
            None => return Self::default(),
        };
        let decoder = WindowsDecoder::from_str(
            obj.get("decoder").and_then(Value::as_str).unwrap_or(""),
        );
        let limit = TextureLimit::from_str(
            obj.get("limit").and_then(Value::as_str).unwrap_or(""),
        );
        Self {
            decoder,
            limit,
            reuse: obj.get("reuse").and_then(Value::as_bool).unwrap_or(false),
            statistics: obj.get("statistics").and_then(Value::as_bool).unwrap_or(true),
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "decoder": self.decoder.as_str(),
            "decoderLabel": self.decoder.label(),
            "hwdec": self.decoder.mpv_hwdec(),
            "hwdecOrder": self.decoder.order(),
            "limit": self.limit.as_str(),
            "limitLabel": self.limit.label(),
            "reuse": self.reuse,
            "statistics": self.statistics,
        })
    }
}

const STAT_KEYS: &[&str] = &[
    "textureWidth",
    "textureHeight",
    "elapsedUs",
    "renders",
    "noFrame",
    "repeatedPts",
    "superseded",
    "copies",
    "reused",
    "renderUs",
    "submitUs",
];

const ALLOWED_DECODERS: &[&str] = &[
    "MFT",
    "D3D11",
    "DXVA",
    "CUDA",
    "FFmpeg",
    "dav1d",
    "hap",
    "NVDEC",
    "D3D12",
    "other",
];

/// 解析渲染统计并计算呈现 FPS（累计值以当前纹理为单位）。
pub fn read_stats(
    raw: Option<&Value>,
    render: &WindowsRender,
    previous: Option<&Value>,
) -> Option<Value> {
    let obj = raw?.as_object()?;
    let mut counters = serde_json::Map::new();
    for key in STAT_KEYS {
        let n = obj.get(*key)?.as_i64()?;
        if n < 0 {
            return None;
        }
        counters.insert((*key).to_string(), json!(n));
    }
    for key in ["fastOverlaps", "recovered"] {
        if let Some(n) = obj.get(key).and_then(Value::as_i64) {
            if n >= 0 {
                counters.insert((*key).to_string(), json!(n));
            }
        }
    }
    let decoder = obj
        .get("decoder")
        .and_then(Value::as_str)
        .filter(|s| ALLOWED_DECODERS.contains(s))
        .unwrap_or("unknown")
        .to_string();
    let mut out = serde_json::Map::new();
    out.insert("api".into(), json!("D3D11"));
    out.insert("decoder".into(), json!(decoder));
    out.insert("preference".into(), json!(render.decoder.as_str()));
    out.insert("limit".into(), json!(render.limit.as_str()));
    out.insert("reuseEnabled".into(), json!(render.reuse));
    for (k, v) in counters {
        out.insert(k, v);
    }
    if let Some(prev) = previous {
        let elapsed = obj.get("elapsedUs").and_then(Value::as_i64).unwrap_or(0)
            - prev.get("elapsedUs").and_then(Value::as_i64).unwrap_or(0);
        let count = obj.get("renders").and_then(Value::as_i64).unwrap_or(0)
            - prev.get("renders").and_then(Value::as_i64).unwrap_or(0);
        if elapsed >= 1_000_000 && count >= 0 {
            let fps = (count as f64) * 1_000_000.0 / (elapsed as f64);
            out.insert("renderFps".into(), json!((fps * 100.0).round() / 100.0));
        }
    }
    Some(Value::Object(out))
}

/// 命令入口：`{ render?, rawStats?, previousStats?, width?, height?, windowWidth?, windowHeight? }`。
pub fn decide(args: &Value) -> Value {
    let render = WindowsRender::from_json(args.get("render").unwrap_or(args));
    let mut out = render.to_json();
    let w = args.get("width").and_then(Value::as_i64).unwrap_or(0) as i32;
    let h = args.get("height").and_then(Value::as_i64).unwrap_or(0) as i32;
    let ww = args.get("windowWidth").and_then(Value::as_i64).unwrap_or(0) as i32;
    let wh = args.get("windowHeight").and_then(Value::as_i64).unwrap_or(0) as i32;
    let (tw, th) = render.limit.constrain(w, h, ww, wh);
    out["textureWidth"] = json!(tw);
    out["textureHeight"] = json!(th);
    if let Some(stats) = read_stats(
        args.get("rawStats"),
        &render,
        args.get("previousStats"),
    ) {
        out["stats"] = stats;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoder_order_and_mpv_hwdec() {
        assert_eq!(WindowsDecoder::Automatic.order(), None);
        assert_eq!(WindowsDecoder::Automatic.mpv_hwdec(), "auto-safe");
        assert_eq!(WindowsDecoder::Software.order(), Some(vec!["FFmpeg", "dav1d"]));
        assert_eq!(WindowsDecoder::Software.mpv_hwdec(), "no");
        let order = WindowsDecoder::D3D11.order().unwrap();
        assert_eq!(order[0], "D3D11");
        assert_eq!(order.len(), 7);
        assert_eq!(WindowsDecoder::Dxva.mpv_hwdec(), "dxva2");
    }

    #[test]
    fn texture_limit_never_upscales() {
        assert_eq!(TextureLimit::FullHd.constrain(640, 360, 1920, 1080), (640, 360));
        assert_eq!(TextureLimit::Hd.constrain(3840, 2160, 1920, 1080), (1280, 720));
        assert_eq!(TextureLimit::Window.constrain(3840, 2160, 1280, 800), (1280, 720));
        assert_eq!(TextureLimit::Original.constrain(3840, 2160, 1280, 800), (3840, 2160));
    }

    #[test]
    fn stats_compute_fps_from_delta() {
        let render = WindowsRender::default();
        let mut cur = serde_json::Map::new();
        for key in STAT_KEYS {
            cur.insert((*key).to_string(), json!(0));
        }
        cur.insert("elapsedUs".into(), json!(2_000_000));
        cur.insert("renders".into(), json!(120));
        cur.insert("decoder".into(), json!("D3D11"));
        let mut prev = cur.clone();
        prev.insert("elapsedUs".into(), json!(1_000_000));
        prev.insert("renders".into(), json!(60));
        let stats = read_stats(Some(&Value::Object(cur)), &render, Some(&Value::Object(prev))).unwrap();
        assert_eq!(stats["renderFps"], json!(60.0));
        assert_eq!(stats["decoder"], json!("D3D11"));
    }
}
