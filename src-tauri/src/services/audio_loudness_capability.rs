//! 播放内核响度能力事实表（对齐上游 `lib/services/player/audio_loudness_capability.dart`）。
//!
//! 只有真正支持响度归一与峰值保护的内核才展示标准化开关；
//! 不能以固定倍数增益冒充标准化，也不支持的内核不展示开关。

use serde_json::{json, Value};

pub const KERNEL_WINDOWS_FVP_LIBMDK: &str = "windowsFvpLibmdk";
pub const KERNEL_WINDOWS_MPV: &str = "windowsMpv";
pub const KERNEL_MACOS_FVP_LIBMDK: &str = "macosFvpLibmdk";
pub const KERNEL_ANDROID_OFFICIAL_EXO: &str = "androidOfficialExoPlayer";
pub const KERNEL_ANDROID_FVP_LIBMDK: &str = "androidFvpLibmdk";
pub const KERNEL_ANDROID_TV: &str = "androidTv";
pub const KERNEL_WEB: &str = "web";

pub fn capabilities() -> Vec<Value> {
    vec![
        audio_capability(
            KERNEL_WINDOWS_FVP_LIBMDK,
            "Windows 桌面（上游 fvp 0.39.1 / libmdk）",
            "PlayerPage → VideoPlayerController → fvp MdkVideoPlayerPlatform",
            true,
            true,
            "libmdk Player.h：audio.avfilter 支持 FFmpeg 音频滤镜图；内置 ffmpeg 含 loudnorm（含真峰值限幅）",
            "只处理播放输出；直播与原文件不变。开关默认关，需用户显式开启",
        ),
        audio_capability(
            KERNEL_WINDOWS_MPV,
            "本桌面版（mpv.exe + FFmpeg loudnorm）",
            "PlayerPage → mpv JSON IPC → af=loudnorm=I=-16:TP=-1.5:LRA=11",
            true,
            true,
            "内置 mpv 的 af 滤镜链接入 FFmpeg loudnorm，目标 -16 LUFS / -1.5 dBTP；不叠加 alimiter",
            "只处理播放输出；直播与原文件不变。开关默认关，需 mpv 支持 loudnorm",
        ),
        audio_capability(
            KERNEL_MACOS_FVP_LIBMDK,
            "macOS 桌面（fvp / libmdk，若启用该平台目标）",
            "同 fvp 桌面路径",
            false,
            false,
            "与 Windows 共用 fvp 0.39.1 Dart 接口；仓库含 macos 构建目标",
            "同 fvp 限制；未构建、未实播验证",
        ),
        audio_capability(
            KERNEL_ANDROID_OFFICIAL_EXO,
            "Android 官方内核（video_player / ExoPlayer）",
            "PlayerPage → VideoPlayerController → 官方 Android 实现",
            false,
            false,
            "video_player_platform_interface 仅暴露 setVolume 等基础控制；无响度/限幅接口",
            "仅线性音量；标准化需集成 ExoPlayer AudioProcessor（未接入）",
        ),
        audio_capability(
            KERNEL_ANDROID_FVP_LIBMDK,
            "Android 可选 fvp（libmdk）",
            "设置开启 FFmpeg 内核 → registerWith → fvp Android",
            false,
            false,
            "同 fvp 0.39.1 接口，仅音量控制",
            "同 fvp 限制；另使用 SurfaceView 输出，帧截图亦不可用",
        ),
        audio_capability(
            KERNEL_ANDROID_TV,
            "Android TV 精简版（MISA_TV）",
            "与 Android 相同播放内核，仅界面/遥控语义不同",
            false,
            false,
            "复用 Android 官方/可选 fvp 路径",
            "同 Android 内核限制",
        ),
        audio_capability(
            KERNEL_WEB,
            "Web 预览版",
            "video_player web / fvp dummy",
            false,
            false,
            "Web 仅浏览器媒体元素与 dummy 控制接口",
            "无响度处理/限幅接口；Web 仅界面预览",
        ),
    ]
}

fn audio_capability(
    kernel: &str,
    display_name: &str,
    platform_path: &str,
    supports_loudness_normalization: bool,
    supports_peak_limiter: bool,
    evidence: &str,
    limitation: &str,
) -> Value {
    json!({
        "kernel": kernel,
        "displayName": display_name,
        "platformPath": platform_path,
        "supportsLoudnessNormalization": supports_loudness_normalization,
        "supportsPeakLimiter": supports_peak_limiter,
        "canOfferNormalizationToggle": supports_loudness_normalization && supports_peak_limiter,
        "evidence": evidence,
        "limitation": limitation,
    })
}

pub fn capability_for(kernel: &str) -> Option<Value> {
    capabilities().into_iter().find(|c| c["kernel"] == kernel)
}

pub fn remaining_work() -> Vec<&'static str> {
    vec![
        "为 fvp/libmdk 暴露可开关的音频滤波链路（例如 FFmpeg loudnorm 或双阶段响度测量 + 限幅器），保持播放/切轨/seek 稳定",
        "Android 官方内核通过 ExoPlayer AudioProcessor 接入响度归一与 limiter，并处理与系统音量/静音的叠加语义",
        "准备已知高低响度的合成测试音频（-24 LUFS 与 -10 LUFS 正弦/语音），在相同输出路径对比启用前后积分响度差、峰值与削波计数",
        "验收通过后再在播放设置展示可关闭开关，并在持久化偏好中记录开关但保留用户音量/静音值",
    ]
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "capabilities" => json!({ "capabilities": capabilities() }),
        "capabilityFor" => {
            let kernel = q.get("kernel").and_then(Value::as_str).unwrap_or(KERNEL_WINDOWS_MPV);
            match capability_for(kernel) {
                Some(c) => json!({ "ok": true, "capability": c }),
                None => json!({ "ok": false, "error": "unknown kernel" }),
            }
        }
        "toggleDecision" => {
            let kernel = q.get("kernel").and_then(Value::as_str).unwrap_or(KERNEL_WINDOWS_MPV);
            let cap = capability_for(kernel);
            let can_offer = cap.as_ref()
                .and_then(|c| c["canOfferNormalizationToggle"].as_bool())
                .unwrap_or(false);
            let enabled = q.get("enabled").and_then(Value::as_bool).unwrap_or(false);
            json!({
                "canOffer": can_offer,
                "effectiveEnabled": can_offer && enabled,
                "message": if !can_offer {
                    "当前播放内核不支持响度归一与峰值保护，不展示开关"
                } else if enabled {
                    "已启用音量标准化（-16 LUFS · -1.5 dBTP）"
                } else {
                    "已关闭音量标准化"
                },
            })
        }
        "plan" => json!({ "remainingWork": remaining_work() }),
        _ => json!({ "error": "unknown audio_loudness_capability action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_true_capabilities_offer_toggle() {
        assert_eq!(capability_for(KERNEL_WINDOWS_MPV).unwrap()["canOfferNormalizationToggle"], true);
        assert_eq!(capability_for(KERNEL_ANDROID_OFFICIAL_EXO).unwrap()["canOfferNormalizationToggle"], false);
        assert_eq!(capability_for(KERNEL_WEB).unwrap()["canOfferNormalizationToggle"], false);
        assert_eq!(capabilities().len(), 7);
    }

    #[test]
    fn toggle_never_fakes_unsupported() {
        let v = handle(&json!({"action": "toggleDecision", "kernel": KERNEL_WEB, "enabled": true}));
        assert_eq!(v["effectiveEnabled"], false);
        assert_eq!(v["canOffer"], false);
        let v2 = handle(&json!({"action": "toggleDecision", "kernel": KERNEL_WINDOWS_MPV, "enabled": true}));
        assert_eq!(v2["effectiveEnabled"], true);
    }
}
