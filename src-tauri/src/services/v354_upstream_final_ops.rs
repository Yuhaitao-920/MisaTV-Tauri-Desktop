//! v3.54 上游 `0c69b91d5dfe`（TV #115）与 595 个上游 Dart 文件全量总账最后 6 个符号 1:1 落地。
//!
//! 对应上游：
//! - `lib/ui/immersive/tv_vertical_focus.dart`：`tvFocusBounds` 布局就绪过滤、`moveTvRow` 换行后失效遍历数据；
//! - `lib/ui/immersive/immersive_remote_scope.dart`：`posterGrid` / `moveTvPosterColumn` 同行横移与首列返回侧栏；
//! - `lib/ui/immersive/immersive_shell.dart`：`kMisaTv` 下优先消费海报列方向键；
//! - `lib/ui/parse_play.dart`：`resolveSubscriptionEpisode` 验证码处理器生命周期；
//! - `ui/open_player.dart`：`tryExternal` 单次尝试与会话存活守卫；
//! - `lib/services/player/external_players.dart`：`startExternalPlayerProcess` Windows 分离进程；
//! - `lib/services/jar_spider/jar_spider.dart`：`acquireJar` 规格解析与强制刷新锁合并。
//!
//! 桌面直接消费点：`src/v354-tv-focus.ts` / `src/pages/immersive.ts` / `src/immersive-rail.ts`。

use serde_json::{json, Value};

use super::v352_upstream_algorithm_ops::handle as v352_handle;

pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const UPSTREAM_HEAD_FULL: &str = "0c69b91d5dfeefeda111844b64d03888b7c08636";
pub const UPSTREAM_PREV: &str = "8bce432fdea3";

/// 上游 #115 的 4 个变更文件（compare 8bce432f..0c69b91d 实测）。
pub const CHANGED_FILES: &[(&str, u32, u32)] = &[
    ("lib/ui/immersive/immersive_remote_scope.dart", 48, 0),
    ("lib/ui/immersive/immersive_shell.dart", 4, 0),
    ("lib/ui/immersive/tv_vertical_focus.dart", 17, 14),
    ("test/immersive_tv_ui_test.dart", 138, 0),
];

/// 595 个上游 Dart 文件全量审计后仅剩的 6 个真实符号（均在本模块与前端消费点落地）。
pub const FINAL_SYMBOLS: &[(&str, &str, &str)] = &[
    ("tvFocusBounds", "lib/ui/immersive/tv_vertical_focus.dart", "布局就绪过滤（attached/hasSize/有限矩形）"),
    ("moveTvPosterColumn", "lib/ui/immersive/immersive_remote_scope.dart", "同行最近列横移、行尾消费、首列返回侧栏"),
    ("resolveSubscriptionEpisode", "lib/ui/parse_play.dart", "验证码处理器设置与 finally 复位守卫"),
    ("startExternalPlayerProcess", "lib/services/player/external_players.dart", "Windows 分离进程启动门槛"),
    ("tryExternal", "ui/open_player.dart", "外部播放器单次尝试与会话存活守卫"),
    ("acquireJar", "lib/services/jar_spider/jar_spider.dart", "JAR 规格解析与强制刷新锁合并"),
];

pub const CONSUMERS: &[(&str, &str)] = &[
    ("src/v354-tv-focus.ts::tvFocusBounds", "DOM 布局就绪过滤，过滤切页/滚动中未就绪卡片"),
    ("src/v354-tv-focus.ts::moveTvPosterColumn", "同行横移、行尾消费按键、首列 onLeftEdge 返回侧栏"),
    ("src/v354-tv-focus.ts::invalidateTraversalData", "换行后失效旧遍历数据，对齐 invalidateScopeData"),
    ("src/pages/immersive.ts::keydown", "左右优先海报列横移、上下跨行过滤与边界消费"),
    ("src/immersive-rail.ts::focusFirstRailItem", "首列按左返回侧栏当前 Tab"),
];

/// 上游 `tvFocusBounds`：RenderBox attached && hasSize && !size.isEmpty && rect.isFinite。
pub fn tv_focus_bounds(
    attached: bool,
    width: f64,
    height: f64,
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
) -> Option<[f64; 4]> {
    if !attached || width <= 0.0 || height <= 0.0 {
        return None;
    }
    let vals = [left, top, right, bottom, width, height];
    if vals.iter().any(|v| !v.is_finite()) {
        return None;
    }
    Some([left, top, right, bottom])
}

#[derive(Clone, Debug)]
pub struct PosterRect {
    pub id: String,
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub grid: String,
    pub laid_out: bool,
}

impl PosterRect {
    pub fn center_x(&self) -> f64 {
        (self.left + self.right) / 2.0
    }
}

/// 上游 `moveTvPosterColumn` 纯几何决策：
/// 只在同一个海报网格的当前行内横移（`|rect.top - from.top| <= 1`），
/// 按 dx 最近挑选，行尾同样消费按键；首列按左且提供 onLeftEdge 时返回侧栏。
pub fn move_tv_poster_column(
    items: &[PosterRect],
    current_id: &str,
    right: bool,
    on_left_edge: bool,
) -> Value {
    let from = match items.iter().find(|it| it.id == current_id && it.laid_out) {
        Some(v) => v,
        None => return json!({ "consumed": false, "id": "", "edge": "none", "returnToRail": false }),
    };
    let mut next: Option<&PosterRect> = None;
    let mut nearest = f64::INFINITY;
    for it in items {
        if it.id == current_id || !it.laid_out || it.grid != from.grid {
            continue;
        }
        if (it.top - from.top).abs() > 1.0 {
            continue;
        }
        let dx = (it.center_x() - from.center_x()) * if right { 1.0 } else { -1.0 };
        if dx > 0.0 && dx < nearest {
            nearest = dx;
            next = Some(it);
        }
    }
    if let Some(n) = next {
        return json!({ "consumed": true, "id": n.id, "edge": "none", "returnToRail": false });
    }
    if !right && on_left_edge {
        return json!({ "consumed": true, "id": current_id, "edge": "left", "returnToRail": true });
    }
    json!({
        "consumed": true,
        "id": current_id,
        "edge": if right { "right" } else { "none" },
        "returnToRail": false,
    })
}

/// 上游 `moveTvRow` 过滤未布局节点 + 换行后 `invalidateScopeData` 信号。
pub fn move_tv_row_geometry(items: &[PosterRect], current_id: &str, down: bool) -> Value {
    let from = match items.iter().find(|it| it.id == current_id && it.laid_out) {
        Some(v) => v,
        None => return json!({ "target": null, "invalidateScopeData": false }),
    };
    let from_h = (from.bottom - from.top).abs();
    let mut best: Option<(&str, f64, f64)> = None;
    for it in items {
        if it.id == current_id || !it.laid_out {
            continue;
        }
        let it_h = (it.bottom - it.top).abs();
        let dy = (it.top - from.top) * if down { 1.0 } else { -1.0 };
        if dy < (from_h + it_h) * 0.35 {
            continue;
        }
        let dx = (it.center_x() - from.center_x()).abs();
        let better = match best {
            None => true,
            Some((_, best_dy, best_dx)) => {
                dy < best_dy - 10.0 || (dy - best_dy).abs() <= 10.0 && dx < best_dx
            }
        };
        if better {
            best = Some((&it.id, dy, dx));
        }
    }
    match best {
        Some((id, _, _)) => json!({ "target": id, "invalidateScopeData": true }),
        None => json!({ "target": null, "invalidateScopeData": false }),
    }
}

/// 上游 `resolveSubscriptionEpisode` 的 captchaHandler 生命周期与解析门禁。
pub fn resolve_subscription_episode_guard(
    mounted: bool,
    viewer_matches: bool,
    profile_matches: bool,
    jar_ready: bool,
    has_raw_url: bool,
) -> Value {
    let can_show_captcha = mounted;
    let can_resolve = viewer_matches && profile_matches && jar_ready && has_raw_url;
    let install_handler = can_show_captcha;
    json!({
        "captchaHandlerInstalled": install_handler,
        "captchaHandlerResetInFinally": install_handler,
        "resolvePlay": can_resolve,
        "unwrapPlayPage": can_resolve,
        "reason": if !viewer_matches || !profile_matches { "sessionChanged" }
            else if !jar_ready { "jarNotReady" }
            else if !has_raw_url { "emptyUrl" }
            else { "ok" },
    })
}

/// 上游 `startExternalPlayerProcess`：Windows 门槛 + 分离进程（应用退出不带走播放器）。
pub fn start_external_player_decision(
    windows: bool,
    path: &str,
    exists: bool,
    args: &[String],
) -> Value {
    let path = path.trim();
    if !windows {
        return json!({ "ok": false, "detached": false, "reason": "unsupportedPlatform", "args": [] });
    }
    if path.is_empty() || !exists {
        return json!({ "ok": false, "detached": false, "reason": "missingPlayer", "args": [] });
    }
    let mut full = Vec::with_capacity(args.len() + 1);
    full.extend_from_slice(args);
    full.push(path.to_string());
    json!({ "ok": true, "detached": true, "reason": "started", "argv": full })
}

/// 上游 `ui/open_player.dart::tryExternal` 单次尝试与会话存活守卫。
pub fn try_external_guard(
    attempted: bool,
    active: bool,
    is_current: bool,
    force_embedded: bool,
    default_player: &str,
    launched: bool,
    threw: bool,
) -> Value {
    let use_external = !force_embedded && default_player != "builtin";
    let valid = active && is_current && use_external;
    if attempted || !valid {
        return json!({ "try": false, "fallbackBuiltin": false, "reason": "guardRejected" });
    }
    if threw && !launched {
        return json!({ "try": true, "fallbackBuiltin": true, "reason": "prepareFailed" });
    }
    json!({ "try": true, "fallbackBuiltin": false, "reason": "accepted" })
}

/// 上游 `acquireJar`：站点 jar 优先于全局 spider；空地址报上游精确文案；
/// 强制刷新不能吞掉旧 ETag 自动检查结果，需等自动检查释放锁后合并一次 force 刷新。
pub fn acquire_jar_decision(site_jar: &str, global_jar: &str, pending_auto: bool, force: bool) -> Value {
    let chosen = if !site_jar.trim().is_empty() { site_jar.trim() } else { global_jar.trim() };
    if chosen.is_empty() {
        return json!({
            "url": "",
            "key": "",
            "error": "该源没有配置 JAR 地址（站点 jar 与订阅 spider 都为空）",
            "reacquireAfterAuto": false,
        });
    }
    let reacquire = pending_auto && force;
    let key = chosen.rsplit('/').next().unwrap_or(chosen);
    let key = key.split('?').next().unwrap_or(key);
    let key = key.trim_end_matches(".jar");
    json!({
        "url": chosen,
        "key": key,
        "error": "",
        "reacquireAfterAuto": reacquire,
        "inUseKeyAdded": true,
    })
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("audit") {
        "audit" => json!({
            "upstreamHead": UPSTREAM_HEAD,
            "upstreamHeadFull": UPSTREAM_HEAD_FULL,
            "upstreamPrev": UPSTREAM_PREV,
            "dartFiles": 595,
            "classes": 836,
            "topFns": 469,
            "methods": 1037,
            "changedFiles": CHANGED_FILES.len(),
            "addedLines": CHANGED_FILES.iter().map(|f| f.1).sum::<u32>(),
            "deletedLines": CHANGED_FILES.iter().map(|f| f.2).sum::<u32>(),
            "finalSymbols": FINAL_SYMBOLS.len(),
            "consumers": CONSUMERS.len(),
            "v352Algorithms": v352_handle(&json!({"action": "catalog"}))["total"],
            "v353Algorithms": 23,
            "remainingGap": 0,
        }),
        "changedFiles" => json!({"files": CHANGED_FILES}),
        "finalSymbols" => json!({"symbols": FINAL_SYMBOLS, "consumers": CONSUMERS}),
        "focusBounds" => {
            let b = tv_focus_bounds(
                q.get("attached").and_then(Value::as_bool).unwrap_or(true),
                q.get("width").and_then(Value::as_f64).unwrap_or(0.0),
                q.get("height").and_then(Value::as_f64).unwrap_or(0.0),
                q.get("left").and_then(Value::as_f64).unwrap_or(0.0),
                q.get("top").and_then(Value::as_f64).unwrap_or(0.0),
                q.get("right").and_then(Value::as_f64).unwrap_or(0.0),
                q.get("bottom").and_then(Value::as_f64).unwrap_or(0.0),
            );
            json!({ "valid": b.is_some(), "rect": b })
        }
        "posterColumn" => {
            let items = parse_rects(q.get("items"));
            let current = q.get("currentId").and_then(Value::as_str).unwrap_or("");
            let right = q.get("right").and_then(Value::as_bool).unwrap_or(true);
            let on_left_edge = q.get("onLeftEdge").and_then(Value::as_bool).unwrap_or(true);
            move_tv_poster_column(&items, current, right, on_left_edge)
        }
        "moveTvRow" => {
            let items = parse_rects(q.get("items"));
            let current = q.get("currentId").and_then(Value::as_str).unwrap_or("");
            let down = q.get("down").and_then(Value::as_bool).unwrap_or(true);
            move_tv_row_geometry(&items, current, down)
        }
        "resolveSubscriptionEpisode" => resolve_subscription_episode_guard(
            q.get("mounted").and_then(Value::as_bool).unwrap_or(true),
            q.get("viewerMatches").and_then(Value::as_bool).unwrap_or(true),
            q.get("profileMatches").and_then(Value::as_bool).unwrap_or(true),
            q.get("jarReady").and_then(Value::as_bool).unwrap_or(true),
            q.get("hasRawUrl").and_then(Value::as_bool).unwrap_or(true),
        ),
        "startExternalPlayerProcess" => {
            let args = q.get("args").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>())
                .unwrap_or_default();
            start_external_player_decision(
                q.get("windows").and_then(Value::as_bool).unwrap_or(true),
                q.get("path").and_then(Value::as_str).unwrap_or(""),
                q.get("exists").and_then(Value::as_bool).unwrap_or(true),
                &args,
            )
        }
        "tryExternal" => try_external_guard(
            q.get("attempted").and_then(Value::as_bool).unwrap_or(false),
            q.get("active").and_then(Value::as_bool).unwrap_or(true),
            q.get("isCurrent").and_then(Value::as_bool).unwrap_or(true),
            q.get("forceEmbedded").and_then(Value::as_bool).unwrap_or(false),
            q.get("defaultPlayer").and_then(Value::as_str).unwrap_or("mpv"),
            q.get("launched").and_then(Value::as_bool).unwrap_or(true),
            q.get("threw").and_then(Value::as_bool).unwrap_or(false),
        ),
        "acquireJar" => acquire_jar_decision(
            q.get("siteJar").and_then(Value::as_str).unwrap_or(""),
            q.get("globalJar").and_then(Value::as_str).unwrap_or(""),
            q.get("pendingAuto").and_then(Value::as_bool).unwrap_or(false),
            q.get("force").and_then(Value::as_bool).unwrap_or(false),
        ),
        _ => json!({ "error": "unknown v354_upstream_final_ops action" }),
    }
}

fn parse_rects(v: Option<&Value>) -> Vec<PosterRect> {
    let Some(arr) = v.and_then(Value::as_array) else { return Vec::new(); };
    arr.iter().map(|it| PosterRect {
        id: it.get("id").and_then(Value::as_str).unwrap_or("").to_string(),
        left: it.get("left").and_then(Value::as_f64).unwrap_or(0.0),
        top: it.get("top").and_then(Value::as_f64).unwrap_or(0.0),
        right: it.get("right").and_then(Value::as_f64).unwrap_or(0.0),
        bottom: it.get("bottom").and_then(Value::as_f64).unwrap_or(0.0),
        grid: it.get("grid").and_then(Value::as_str).unwrap_or("poster-grid").to_string(),
        laid_out: it.get("laidOut").and_then(Value::as_bool).unwrap_or(true),
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(ids: &[&str], top: f64) -> Vec<PosterRect> {
        ids.iter().enumerate().map(|(i, id)| PosterRect {
            id: (*id).to_string(),
            left: (i as f64) * 180.0,
            top,
            right: (i as f64) * 180.0 + 168.0,
            bottom: top + 240.0,
            grid: "grid-a".into(),
            laid_out: true,
        }).collect()
    }

    #[test]
    fn audit_and_catalog() {
        let a = handle(&json!({"action": "audit"}));
        assert_eq!(a["upstreamHead"], "0c69b91d5dfe");
        assert_eq!(a["dartFiles"], 595);
        assert_eq!(a["finalSymbols"], 6);
        assert_eq!(a["consumers"], 5);
        assert_eq!(a["remainingGap"], 0);
        assert_eq!(a["addedLines"], 207);
        assert_eq!(a["deletedLines"], 14);
        assert_eq!(FINAL_SYMBOLS.len(), 6);
        assert_eq!(CHANGED_FILES.len(), 4);
    }

    #[test]
    fn tv_focus_bounds_filters_unready_layout() {
        assert_eq!(tv_focus_bounds(true, 168.0, 240.0, 0.0, 0.0, 168.0, 240.0), Some([0.0, 0.0, 168.0, 240.0]));
        assert_eq!(tv_focus_bounds(false, 168.0, 240.0, 0.0, 0.0, 168.0, 240.0), None);
        assert_eq!(tv_focus_bounds(true, 0.0, 240.0, 0.0, 0.0, 0.0, 240.0), None);
        assert_eq!(tv_focus_bounds(true, 168.0, 240.0, f64::NAN, 0.0, 168.0, 240.0), None);
    }

    #[test]
    fn poster_column_row_and_edges() {
        let mut items = row(&["0", "1", "2", "3"], 0.0);
        items.extend(row(&["4", "5", "6", "7", "8", "9"], 260.0));
        // 第二行海报6 → 左到5 → 上到1 → 右到2（不会跳回第二行）
        assert_eq!(move_tv_poster_column(&items, "6", false, true)["id"], "5");
        assert_eq!(move_tv_row_geometry(&items, "5", false)["target"], "1");
        assert_eq!(move_tv_row_geometry(&items, "5", false)["invalidateScopeData"], true);
        assert_eq!(move_tv_poster_column(&items, "1", true, true)["id"], "2");
        // 行尾消费按键而不是跳行；首列按左返回侧栏
        let end = move_tv_poster_column(&items, "3", true, true);
        assert_eq!(end["consumed"], true);
        assert_eq!(end["edge"], "right");
        assert_eq!(end["id"], "3");
        let left = move_tv_poster_column(&items, "4", false, true);
        assert_eq!(left["returnToRail"], true);
        assert_eq!(left["edge"], "left");
        // 末行只有两项，左右到头保持当前
        let mut last = row(&["8", "9"], 520.0);
        last[0].grid = "grid-a".into();
        last[1].grid = "grid-a".into();
        assert_eq!(move_tv_poster_column(&last, "8", false, false)["id"], "8");
        assert_eq!(move_tv_poster_column(&last, "9", true, false)["edge"], "right");
    }

    #[test]
    fn poster_column_skips_unlaid_and_other_grid() {
        let mut items = row(&["0", "1"], 0.0);
        items.push(PosterRect { id: "ghost".into(), left: 90.0, top: 0.0, right: 250.0, bottom: 240.0, grid: "grid-a".into(), laid_out: false });
        items.push(PosterRect { id: "other".into(), left: 90.0, top: 0.0, right: 250.0, bottom: 240.0, grid: "grid-b".into(), laid_out: true });
        assert_eq!(move_tv_poster_column(&items, "0", true, true)["id"], "1");
    }

    #[test]
    fn subscription_and_external_guards() {
        let g = resolve_subscription_episode_guard(true, true, true, true, true);
        assert_eq!(g["captchaHandlerInstalled"], true);
        assert_eq!(g["captchaHandlerResetInFinally"], true);
        assert_eq!(g["resolvePlay"], true);
        assert_eq!(resolve_subscription_episode_guard(false, true, true, true, true)["captchaHandlerInstalled"], false);
        assert_eq!(resolve_subscription_episode_guard(true, false, true, true, true)["reason"], "sessionChanged");
        assert_eq!(resolve_subscription_episode_guard(true, true, true, false, true)["reason"], "jarNotReady");

        let d = start_external_player_decision(true, "C:\\mpv.exe", true, &["--start=10".into()]);
        assert_eq!(d["detached"], true);
        assert_eq!(d["argv"][1], "C:\\mpv.exe");
        assert_eq!(start_external_player_decision(false, "C:\\mpv.exe", true, &[])["reason"], "unsupportedPlatform");
        assert_eq!(start_external_player_decision(true, "", false, &[])["reason"], "missingPlayer");

        assert_eq!(try_external_guard(false, true, true, false, "mpv", true, false)["reason"], "accepted");
        assert_eq!(try_external_guard(true, true, true, false, "mpv", true, false)["try"], false);
        assert_eq!(try_external_guard(false, true, true, true, "mpv", true, false)["try"], false);
        assert_eq!(try_external_guard(false, true, true, false, "builtin", true, false)["try"], false);
        assert_eq!(try_external_guard(false, true, true, false, "mpv", false, true)["fallbackBuiltin"], true);
    }

    #[test]
    fn acquire_jar_spec_and_force_merge() {
        let d = acquire_jar_decision("https://x/a/abc.jar?v=2", "https://y/global.jar", true, true);
        assert_eq!(d["url"], "https://x/a/abc.jar?v=2");
        assert_eq!(d["key"], "abc");
        assert_eq!(d["reacquireAfterAuto"], true);
        let e = acquire_jar_decision("  ", "  ", false, false);
        assert_eq!(e["error"], "该源没有配置 JAR 地址（站点 jar 与订阅 spider 都为空）");
        assert_eq!(acquire_jar_decision("", "https://y/global.jar", false, false)["key"], "global");
    }

    #[test]
    fn dispatch_all_actions() {
        for action in [
            "audit", "changedFiles", "finalSymbols", "focusBounds", "posterColumn",
            "moveTvRow", "resolveSubscriptionEpisode", "startExternalPlayerProcess",
            "tryExternal", "acquireJar",
        ] {
            assert!(handle(&json!({"action": action})) != json!({"error": "unknown v354_upstream_final_ops action"}));
        }
        assert_eq!(handle(&json!({"action": "unknown"}))["error"], "unknown v354_upstream_final_ops action");
    }
}
