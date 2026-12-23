//! 窗口几何纯规则，对齐上游 `lib/core/platform/window_service_io.dart`
//! 与 `lib/core/platform/video_window_fit.dart`。

pub const MIN_WINDOW_WIDTH: u32 = 360;
pub const MIN_WINDOW_HEIGHT: u32 = 380;

/// 启动尺寸按当前显示器工作区收一收，避免换到小屏后窗口比屏幕还大。
/// 对齐上游 `_startupWindowSize`。
pub fn clamp_to_work_area(
    width: u32,
    height: u32,
    work_width: u32,
    work_height: u32,
) -> (u32, u32) {
    let max_w = work_width.saturating_sub(16).max(MIN_WINDOW_WIDTH);
    let max_h = work_height.saturating_sub(16).max(MIN_WINDOW_HEIGHT);
    (
        width.clamp(MIN_WINDOW_WIDTH, max_w),
        height.clamp(MIN_WINDOW_HEIGHT, max_h),
    )
}

/// 视频宽高比（宽 / 高）；分辨率未知时返回 0。
pub fn video_aspect(width: u32, height: u32) -> f64 {
    if width == 0 || height == 0 {
        0.0
    } else {
        width as f64 / height as f64
    }
}

/// 按视频比例算独立播放器窗口目标尺寸（对齐上游 `windowSizeForVideo`）：
/// 竖版取工作区高度的 85%，横版按工作区宽度的 92%，两边都不超出工作区。
pub fn window_size_for_video(
    video_width: u32,
    video_height: u32,
    work_width: u32,
    work_height: u32,
) -> (u32, u32) {
    let aspect = video_aspect(video_width, video_height);
    if aspect <= 0.0 || work_width == 0 || work_height == 0 {
        return (1280, 720);
    }
    let max_width = work_width as f64 * 0.92;
    let max_height = work_height as f64 * 0.85;
    let (mut w, mut h) = if aspect < 1.0 {
        let mut h = max_height;
        let mut w = h * aspect;
        if w > max_width {
            w = max_width;
            h = w / aspect;
        }
        (w, h)
    } else {
        let mut w = max_width;
        let mut h = w / aspect;
        if h > max_height {
            h = max_height;
            w = h * aspect;
        }
        (w, h)
    };
    if w < 320.0 {
        w = 320.0;
        h = w / aspect;
    }
    if h < 240.0 {
        h = 240.0;
        w = h * aspect;
    }
    (w.round() as u32, h.round() as u32)
}

/// 竖版窗口的最小尺寸：短边 320，长边按视频比例（上限 1280）。
/// 不降下限的话窗口会被主播放器下限卡住，压不出竖版。
pub fn portrait_window_minimum(video_width: u32, video_height: u32) -> (u32, u32) {
    let aspect = video_aspect(video_width, video_height);
    if aspect <= 0.0 {
        return (320, 480);
    }
    let long = (320.0 / aspect).clamp(320.0, 1280.0).round() as u32;
    if aspect < 1.0 {
        (320, long)
    } else {
        (long, 320)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_shrinks_on_small_work_area() {
        assert_eq!(clamp_to_work_area(1280, 800, 960, 540), (944, 524));
        assert_eq!(clamp_to_work_area(1280, 800, 1920, 1080), (1280, 800));
    }

    #[test]
    fn clamp_keeps_usable_minimum() {
        assert_eq!(clamp_to_work_area(100, 100, 500, 400), (360, 380));
    }

    #[test]
    fn video_aspect_handles_unknown() {
        assert_eq!(video_aspect(0, 720), 0.0);
        assert_eq!(video_aspect(1920, 1080), 16.0 / 9.0);
    }

    #[test]
    fn landscape_video_fits_work_area() {
        let (w, h) = window_size_for_video(1920, 1080, 1920, 1080);
        assert!((w as f64 - h as f64 * 16.0 / 9.0).abs() <= 2.0);
        assert!(w as f64 <= (1920.0_f64 * 0.92).ceil());
        assert!(h as f64 <= (1080.0_f64 * 0.85).ceil());
    }

    #[test]
    fn portrait_video_is_taller_than_wide() {
        let (w, h) = window_size_for_video(720, 1280, 1920, 1080);
        assert!(h > w);
        assert!((h as f64 / w as f64 - 1280.0 / 720.0).abs() < 0.02);
    }

    #[test]
    fn portrait_minimum_allows_narrow_window() {
        assert_eq!(portrait_window_minimum(720, 1280), (320, 569));
        assert_eq!(portrait_window_minimum(0, 0), (320, 480));
    }
}
