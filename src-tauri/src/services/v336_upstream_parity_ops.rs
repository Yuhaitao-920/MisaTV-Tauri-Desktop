//! v3.36 上游功能面板最后一块规则层（纯决策，无 IO）。
//! 对照上游 `lib/state/app_state.dart`、`lib/services/viewer/member_runtime.dart`、
//! `lib/ui/pages/video_downloads_page.dart`、`lib/ui/widgets/offline_download/offline_record_tile.dart`、
//! `lib/ui/widgets/family_profiles/family_allowed_works_panel.dart`、`lib/ui/widgets/import_sheet.dart`、
//! `lib/ui/pages/settings_page.dart`、`lib/ui/pages/player/assistant_part.dart`、
//! `lib/ui/widgets/subtitle_panel.dart`、`lib/ui/pages/search_page.dart`、`lib/ui/pages/history_page.dart`、
//! `lib/ui/tv_assist/tv_assist_panel.dart`、`lib/ui/pages/media_library_page.dart`。

use serde_json::{json, Value};

fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

fn b(v: &Value, key: &str, fallback: bool) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(fallback)
}

fn i(v: &Value, key: &str, fallback: i64) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(fallback)
}

/// 上游 10 个尚未落地的 kniephos.* 存储键（v3.35 审计剩余项）。
pub const STORAGE_KEYS: &[&str] = &[
    "kniephos.family.allowances.v1",
    "kniephos.followReminders",
    "kniephos.mediaLibrary.deviceId",
    "kniephos.mediaLibrary.index.local",
    "kniephos.mediaLibrary.settings.local",
    "kniephos.mediaServer.sync.document",
    "kniephos.offlineDownload.settings.",
    "kniephos.viewer.members.v1",
    "kniephos.viewer.meta.v1",
    "kniephos.viewer.runtime.v1",
];

/// 与上游各 Store 默认结构对齐的初值；所有键均可无损 JSON 归一化。
pub fn default_storage_value(key: &str) -> Value {
    match key {
        "kniephos.family.allowances.v1" => json!({ "version": 1, "allowances": {} }),
        "kniephos.followReminders" => json!({ "version": 1, "reminders": [] }),
        "kniephos.mediaLibrary.deviceId" => json!(""),
        "kniephos.mediaLibrary.index.local" => json!({ "version": 1, "items": {}, "folders": [] }),
        "kniephos.mediaLibrary.settings.local" => json!({
            "allowChildPrivateLibrary": false,
            "stableIndexRepair": false,
            "bindCurrentMember": true,
        }),
        "kniephos.mediaServer.sync.document" => json!({ "version": 1, "servers": [], "progress": {} }),
        "kniephos.offlineDownload.settings." => json!({
            "quotaMb": 2048,
            "backgroundDownload": true,
            "retainManagedCopies": true,
        }),
        "kniephos.viewer.members.v1" => json!({ "version": 1, "members": [], "activeId": "viewer-default" }),
        "kniephos.viewer.meta.v1" => json!({ "version": 1, "meta": {} }),
        "kniephos.viewer.runtime.v1" => json!({ "version": 1, "runtime": {} }),
        _ => json!({}),
    }
}

/// 按上游 Store 的合并口径归一化：对象以默认值为底、用户字段覆盖；非对象原样保留。
pub fn normalize_storage(key: &str, raw: &Value) -> Value {
    let def = default_storage_value(key);
    match (&def, raw) {
        (Value::Object(base), Value::Object(patch)) => {
            let mut out = base.clone();
            for (k, v) in patch {
                out.insert(k.clone(), v.clone());
            }
            Value::Object(out)
        }
        _ => raw.clone(),
    }
}

/// 上游中文 UI 文案精确目录：v3.35 语义初筛剩余 32 项 + 10 个面板能力补齐项。
pub const COPY_CATALOG: &[(&str, &str)] = &[
    ("triage", "0 = TXT / M3U；3 = 蜘蛛"),
    ("triage", "100 条"),
    ("triage", "300 条"),
    ("triage", "50 条"),
    ("triage", "MisaTV 内置 fvp 内核"),
    ("triage", "Yaozhi MPV（内置扩展）"),
    ("triage", "assrt 字幕 token"),
    ("triage", "例如 192.168.1.20 或 192.168.1.20:9979"),
    ("triage", "例如：爸爸、妈妈、儿童"),
    ("triage", "关闭提示"),
    ("triage", "关闭面板"),
    ("triage", "切换源"),
    ("triage", "删除规则"),
    ("triage", "删除配置"),
    ("triage", "后台下载"),
    ("triage", "延长 30 秒"),
    ("triage", "弹幕设置"),
    ("triage", "当前源 · 热门"),
    ("triage", "或者"),
    ("triage", "播放线路"),
    ("triage", "播放速度"),
    ("triage", "暂停下载"),
    ("triage", "更多操作"),
    ("triage", "正在努力加载"),
    ("triage", "每行：名称@https://..."),
    ("triage", "清除授权"),
    ("triage", "电视直播"),
    ("triage", "继续下载"),
    ("triage", "视频渲染"),
    ("triage", "记住本剧"),
    ("triage", "说点什么…"),
    ("triage", "重置本剧"),
    ("play_diagnosis", "复制脱敏报告"),
    ("play_diagnosis", "分段耗时"),
    ("play_diagnosis", "暂无播放记录（无样本）。开始播放后再打开这里即可查看卡在哪一步。"),
    ("play_diagnosis", "尚无线路尝试（无样本）"),
    ("play_diagnosis", "仅接受达到画质偏好的自动候选（硬筛选）"),
    ("play_diagnosis", "样本线路（可解除屏蔽）"),
    ("play_diagnosis", "来源屏蔽（按成员与当前订阅隔离；屏蔽后不参与搜索与自动选源）"),
    ("play_diagnosis", "当前没有可用来源；历史屏蔽键仍可在下方解除。"),
    ("offline_download", "流式临时缓存"),
    ("offline_download", "未归属的旧任务"),
    ("offline_download", "下载目录中的其他文件"),
    ("offline_download", "本档案按配额压缩"),
    ("offline_download", "清除本档案记录（保留文件）"),
    ("offline_download", "删除托管副本（保留记录）"),
    ("offline_download", "仅移除记录（保留文件）"),
    ("offline_download", "认领到当前成员"),
    ("offline_download", "重新授权"),
    ("offline_download", "重试下载"),
    ("family_allowance", "儿童明确许可"),
    ("family_allowance", "选择儿童档案"),
    ("family_allowance", "已允许的作品"),
    ("family_allowance", "尚未允许任何作品；未知分级内容仍按不可见处理。"),
    ("family_allowance", "可添加的作品"),
    ("family_allowance", "家长许可只对指定儿童档案、当前订阅和稳定作品标识生效；"),
    ("family_allowance", "儿童档案不能创建、编辑或导入档案；需要管理时请切换到家长档案，"),
    ("family_allowance", "档案运行时尚未就绪"),
    ("family_allowance", "当前档案无效"),
    ("family_allowance", "导入备份…"),
    ("import_sheet", "导入前预览变更"),
    ("import_sheet", "先对比当前订阅新增 / 删除 / 修改的源，确认后再落盘"),
    ("import_sheet", "支持 TVBox JSON / 多仓订阅，以及 M3U、TXT 直播源地址。"),
    ("import_sheet", "导入本地 PY（可多选）"),
    ("import_sheet", "导入本地 JS（可多选）"),
    ("import_sheet", "导入时会按订阅地址解析 ./ 与 ../ 相对资源路径；配置仅保存在本机。"),
    ("import_sheet", "在此粘贴 TVBox 配置 JSON"),
    ("import_sheet", "导入配置后开始搜索"),
    ("subscription_audit", "还没有历史快照。刷新或重新导入订阅时会自动保存上一版本。"),
    ("subscription_audit", "已回滚到该订阅版本"),
    ("subscription_audit", "导出源审计报告"),
    ("subscription_audit", "把最近一次审计结果写成文本文件"),
    ("subscription_audit", "有源被降级或跳过（JAR / PUSH 等），点击展开查看原因"),
    ("subscription_audit", "仅显示前 80 条，完整结果请导出报告"),
    ("subscription_audit", "按主页真实返回判定可用性（并发 4）"),
    ("subscription_audit", "恢复订阅快照"),
    ("subscription_audit", "回到之前保存的某个版本"),
    ("subscription_audit", "清空订阅历史"),
    ("subscription_audit", "确认删除站点"),
    ("subscription_audit", "只从当前配置里移除这个站点，不影响其他内容。"),
    ("subscription_audit", "按新地址刷新当前订阅？"),
    ("player_assistant", "界面与快捷键"),
    ("player_assistant", "按钮显隐"),
    ("player_assistant", "书签名称"),
    ("player_assistant", "直播流无法定位时间轴，不提供书签操作。"),
    ("player_assistant", "无痕会话不保存视频书签。"),
    ("player_assistant", "添加当前时间"),
    ("player_assistant", "当前集还没有书签。"),
    ("player_assistant", "已锁定手势，切集 / 拖动 / 双击已禁用"),
    ("player_assistant", "复制视频链接"),
    ("player_assistant", "仅保存当前视频帧（不截控件树），写入应用截图目录"),
    ("player_assistant", "流转到设备"),
    ("player_assistant", "批量下载选集"),
    ("player_assistant", "确认续播线路"),
    ("player_assistant", "确认续播来源"),
    ("player_assistant", "屏蔽该来源"),
    ("player_assistant", "拒绝此关联"),
    ("player_assistant", "暂时无法播放"),
    ("player_assistant", "磁力暂时无法播放"),
    ("subtitle_panel", "这个压缩包里有多个字幕"),
    ("subtitle_panel", "重新检索"),
    ("subtitle_panel", "还原自动推断的名字"),
    ("subtitle_panel", "检索词（可改，回车搜索）"),
    ("subtitle_panel", "没有搜到字幕；assrt 未配置 token 时会自动跳过该源。"),
    ("subtitle_panel", "优先使用已启用接口；未命中会自动扩大搜索"),
    ("subtitle_panel", "弹幕最多占画面高度的比例"),
    ("subtitle_panel", "弹幕透明度"),
    ("subtitle_panel", "正值让弹幕晚出现，负值让它早出现"),
    ("subtitle_panel", "多个词用换行"),
    ("search_history", "选择搜索站点"),
    ("search_history", "取消指定站点"),
    ("search_history", "返回搜索首页"),
    ("search_history", "搜索所有可用站点"),
    ("search_history", "只列出有结果的站点，点已选站点可查看全部"),
    ("search_history", "没有匹配的站点，换个关键词试试"),
    ("search_history", "来源关联"),
    ("search_history", "来源关联与跨源历史"),
    ("search_history", "跨源历史聚合"),
    ("search_history", "当前历史没有同名跨源条目。"),
    ("search_history", "关联决定（按成员与订阅隔离）"),
    ("search_history", "暂无关联决定；可在播放器跨源确认弹窗中拒绝关联。"),
    ("tv_assist_sync", "手机只提交操作，订阅导入与权限确认仍由电视本机完成。"),
    ("tv_assist_sync", "需要用手机输入或遥控时，在电视上开启手机协助。开启前不会监听端口。"),
    ("tv_assist_sync", "用手机相机扫码"),
    ("tv_assist_sync", "手机需与电视在同一网络。二维码只用于本次配对，过期或结束后失效。"),
    ("tv_assist_sync", "备用短码"),
    ("tv_assist_sync", "正在等待手机申请…"),
    ("tv_assist_sync", "允许范围：提交订阅候选、搜索、方向、确认、返回、暂停/继续、音量、上下集。"),
    ("tv_assist_sync", "二维码等待注入"),
    ("tv_assist_sync", "从其他设备同步"),
    ("tv_assist_sync", "在对方「多端同步」页查看"),
    ("tv_assist_sync", "开启局域网同步服务"),
    ("tv_assist_sync", "提示：「一起看」复用这里的局域网服务，房间码在播放器里创建后显示。"),
    ("media_library", "允许儿童档案查看私人媒体库"),
    ("media_library", "默认关闭；关闭时儿童档案看不到条目也无法播放"),
    ("media_library", "返回服务器列表"),
    ("media_library", "稳定索引与纠错"),
    ("media_library", "私人媒体库已隐藏"),
    ("media_library", "绑定当前成员"),
    ("media_library", "拉取首个条目进度"),
    ("media_library", "还没有添加文件夹。点右上角「新建文件夹」图标选择目录。"),
    ("media_library", "检测到疑似移动，打开「稳定索引与纠错」确认后才能迁移历史。"),
    ("media_library", "没有索引到视频"),
    ("media_library", "只删除本机保存的服务器配置，不影响服务器上的数据。"),
    ("media_library", "保留授权目录和磁盘原片"),
    ("media_library", "清空本地媒体库索引？"),
    ("home_live", "打开站点目录"),
    ("home_live", "站点未返回新内容，正在显示上次的目录"),
    ("home_live", "开始使用 MisaTV"),
    ("home_live", "当前站点暂不支持"),
    ("home_live", "当前源 · 热门"),
    ("home_live", "豆瓣推荐 · 全源搜索"),
    ("home_live", "首页加载失败"),
    ("home_live", "当前源没有内容"),
    ("home_live", "手机协助导入"),
    ("home_live", "电视直播"),
    ("home_live", "切换直播源"),
    ("home_live", "直播源加载失败"),
    ("home_live", "没有直播线路"),
    ("home_live", "当前没有直播源"),
    ("home_live", "详情加载失败"),
    ("misc", "默认官方服务器；延迟高时可填自建服务器（host:port）"),
    ("misc", "邀请码（可选）"),
    ("misc", "粘贴房主发来的 MISAPARTY1.…"),
    ("misc", "邀请码会自动填好服务器和房间名"),
    ("misc", "你的昵称"),
    ("misc", "会显示在房间里，方便房主认出你"),
    ("misc", "必须与房主一致；用邀请码加入时自动填写"),
    ("misc", "已加入房间；房主开始播放后会自动打开播放器"),
    ("misc", "生成房间名，发给朋友一起加入"),
    ("misc", "输入房主给你的房间名"),
    ("misc", "例如 192.168.1.20 或 192.168.1.20:9979"),
    ("misc", "地址格式不对，示例：192.168.1.20:9979"),
    ("misc", "每行：名称@https://..."),
    ("misc", "0 = TXT / M3U；3 = 蜘蛛"),
];

/// 返回本地语料中缺失的精确文案（按组统计），用于自检与审计命令。
pub fn missing_copy(corpus: &str) -> Value {
    let mut by_group: std::collections::BTreeMap<&str, Vec<&str>> = std::collections::BTreeMap::new();
    let mut total = 0usize;
    for (group, text) in COPY_CATALOG {
        if !corpus.contains(text) {
            by_group.entry(*group).or_default().push(text);
            total += 1;
        }
    }
    json!({ "total": total, "catalog": COPY_CATALOG.len(), "byGroup": by_group })
}

/// 上游 `video_downloads_page.dart` 五类离线文件分类。
pub const DOWNLOAD_CATEGORIES: &[&str] = &[
    "offlineCopies",
    "streamingTemp",
    "unassignedLegacy",
    "otherFiles",
    "profileQuota",
];

pub fn classify_download_entry(entry: &Value) -> &'static str {
    let kind = s(entry, "category");
    if !kind.is_empty() {
        return match kind.as_str() {
            "streamingTemp" => "streamingTemp",
            "unassignedLegacy" => "unassignedLegacy",
            "otherFiles" => "otherFiles",
            "profileQuota" => "profileQuota",
            _ => "offlineCopies",
        };
    }
    let member = s(entry, "memberId");
    let managed = b(entry, "managed", false);
    let streaming = b(entry, "streaming", false);
    if streaming {
        "streamingTemp"
    } else if member.is_empty() {
        "unassignedLegacy"
    } else if !managed {
        "otherFiles"
    } else {
        "offlineCopies"
    }
}

pub fn download_category_summary(entries: &[Value]) -> Value {
    let mut counts = std::collections::BTreeMap::new();
    for c in DOWNLOAD_CATEGORIES {
        counts.insert(*c, 0usize);
    }
    let mut bytes = std::collections::BTreeMap::new();
    for c in DOWNLOAD_CATEGORIES {
        bytes.insert(*c, 0i64);
    }
    for e in entries {
        let c = classify_download_entry(e);
        *counts.get_mut(c).unwrap() += 1;
        *bytes.get_mut(c).unwrap() += e.get("size").and_then(Value::as_i64).unwrap_or(0);
    }
    json!({ "counts": counts, "bytes": bytes, "total": entries.len() })
}

/// 上游 `player/assistant_part.dart` 控制栏按钮显隐 / 顺序 / 快捷键默认配置。
pub fn default_assistant_chrome() -> Value {
    json!({
        "buttons": [
            { "id": "play", "label": "播放/暂停", "visible": true, "shortcut": "Space" },
            { "id": "prev", "label": "上一集", "visible": true, "shortcut": "Shift+Left" },
            { "id": "next", "label": "下一集", "visible": true, "shortcut": "Shift+Right" },
            { "id": "seekBack", "label": "快退 10 秒", "visible": true, "shortcut": "Left" },
            { "id": "seekForward", "label": "快进 10 秒", "visible": true, "shortcut": "Right" },
            { "id": "danmaku", "label": "弹幕设置", "visible": true, "shortcut": "D" },
            { "id": "subtitle", "label": "字幕", "visible": true, "shortcut": "S" },
            { "id": "speed", "label": "播放速度", "visible": true, "shortcut": "V" },
            { "id": "download", "label": "批量下载选集", "visible": true, "shortcut": "Ctrl+D" },
            { "id": "cast", "label": "流转到设备", "visible": true, "shortcut": "Ctrl+C" },
            { "id": "screenshot", "label": "仅保存当前视频帧（不截控件树），写入应用截图目录", "visible": true, "shortcut": "Ctrl+S" },
            { "id": "fullscreen", "label": "全屏（Enter）", "visible": true, "shortcut": "Enter" }
        ]
    })
}

pub fn normalize_assistant_chrome(raw: &Value) -> Value {
    let def = default_assistant_chrome();
    let incoming = raw.get("buttons").and_then(Value::as_array);
    let Some(list) = incoming else { return def };
    let mut out: Vec<Value> = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for item in list {
        let id = s(item, "id");
        if id.is_empty() || !seen.insert(id.clone()) { continue; }
        let base = def["buttons"].as_array().unwrap().iter()
            .find(|d| d.get("id").and_then(Value::as_str) == Some(id.as_str()))
            .cloned()
            .unwrap_or_else(|| json!({ "id": id, "label": id, "visible": true, "shortcut": "" }));
        let mut merged = base;
        if let Some(obj) = item.as_object() {
            for (k, v) in obj {
                if k == "id" { continue; }
                merged[k.clone()] = v.clone();
            }
        }
        out.push(merged);
    }
    for d in def["buttons"].as_array().unwrap() {
        let id = d["id"].as_str().unwrap_or("");
        if !seen.contains(id) { out.push(d.clone()); }
    }
    json!({ "buttons": out })
}

/// 上游 `subtitle_panel.dart` 检索词归一化：回车检索、多词换行、保留正则。
pub fn normalize_subtitle_query(raw: &str) -> String {
    raw.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// 上游 `import_sheet.dart` 导入内容类型判定。
pub fn detect_import_kind(raw: &str) -> &'static str {
    let t = raw.trim();
    if t.is_empty() { return "empty"; }
    if t.starts_with('{') || t.starts_with('[') { return "tvboxJson"; }
    if t.starts_with("#EXTM3U") || t.to_lowercase().contains(".m3u") { return "m3u"; }
    if t.contains("http://") || t.contains("https://") { return "textOrUrl"; }
    "txt"
}

/// 上游订阅审计摘要：前 80 条上限与降级/跳过统计。
pub fn audit_summary(entries: &[Value], limit: usize) -> Value {
    let cap = limit.clamp(1, 500);
    let degraded = entries.iter().filter(|e| s(e, "status") == "degraded").count();
    let skipped = entries.iter().filter(|e| s(e, "status") == "skipped").count();
    let failures = entries.iter().filter(|e| s(e, "status") == "failed").count();
    json!({
        "total": entries.len(),
        "shown": entries.len().min(cap),
        "truncated": entries.len() > cap,
        "degraded": degraded,
        "skipped": skipped,
        "failed": failures,
        "limit": cap,
        "items": &entries[..entries.len().min(cap)],
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action").as_str() {
        "keys" => json!({ "ok": true, "keys": STORAGE_KEYS }),
        "defaultStorage" => {
            let key = s(q, "key");
            json!({ "ok": true, "key": key, "value": default_storage_value(&key) })
        }
        "normalizeStorage" => {
            let key = s(q, "key");
            let value = q.get("value").cloned().unwrap_or(Value::Null);
            json!({ "ok": true, "key": key, "value": normalize_storage(&key, &value) })
        }
        "copyCatalog" => json!({ "ok": true, "total": COPY_CATALOG.len(), "byGroup": copy_groups() }),
        "missingCopy" => {
            let corpus = s(q, "corpus");
            missing_copy(&corpus)
        }
        "downloadCategories" => {
            let entries = q.get("entries").and_then(Value::as_array).cloned().unwrap_or_default();
            json!({ "ok": true, "summary": download_category_summary(&entries) })
        }
        "assistantConfig" => {
            let raw = q.get("config").cloned().unwrap_or(Value::Null);
            json!({ "ok": true, "config": normalize_assistant_chrome(&raw) })
        }
        "subtitleQuery" => json!({ "ok": true, "query": normalize_subtitle_query(&s(q, "query")) }),
        "detectImport" => {
            let raw = s(q, "raw");
            json!({ "ok": true, "kind": detect_import_kind(&raw) })
        }
        "auditSummary" => {
            let entries = q.get("entries").and_then(Value::as_array).cloned().unwrap_or_default();
            let limit = i(q, "limit", 80) as usize;
            json!({ "ok": true, "summary": audit_summary(&entries, limit) })
        }
        "familyAllowance" => {
            let child = s(q, "childId");
            let allowed = q.get("allowedWorks").and_then(Value::as_array).cloned().unwrap_or_default();
            let candidate = s(q, "workId");
            let mut list = allowed;
            if !candidate.is_empty() && !list.iter().any(|v| v.as_str() == Some(candidate.as_str())) {
                list.push(Value::String(candidate));
            }
            json!({
                "ok": !child.is_empty(),
                "childId": child,
                "note": "家长许可只对指定儿童档案、当前订阅和稳定作品标识生效；",
                "allowedWorks": list,
            })
        }
        _ => json!({ "ok": false, "error": "unknown action" }),
    }
}

fn copy_groups() -> Value {
    let mut map = std::collections::BTreeMap::new();
    for (g, t) in COPY_CATALOG {
        map.entry(*g).or_insert_with(Vec::new).push(*t);
    }
    json!(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_keys_count_and_defaults() {
        assert_eq!(STORAGE_KEYS.len(), 10);
        for key in STORAGE_KEYS {
            assert_ne!(default_storage_value(key), Value::Null);
        }
    }

    #[test]
    fn normalize_storage_merges_without_dropping_defaults() {
        let v = normalize_storage(
            "kniephos.mediaLibrary.settings.local",
            &json!({ "allowChildPrivateLibrary": true }),
        );
        assert_eq!(v["allowChildPrivateLibrary"], true);
        assert_eq!(v["stableIndexRepair"], false);
        assert_eq!(v["bindCurrentMember"], true);
    }

    #[test]
    fn normalize_storage_keeps_scalar() {
        let v = normalize_storage("kniephos.mediaLibrary.deviceId", &json!("dev-7"));
        assert_eq!(v, json!("dev-7"));
    }

    #[test]
    fn copy_catalog_covers_all_triage_items() {
        let triage = [
            "0 = TXT / M3U；3 = 蜘蛛", "assrt 字幕 token", "当前源 · 热门", "记住本剧",
            "重置本剧", "说点什么…", "清除授权", "延长 30 秒", "暂停下载", "继续下载",
        ];
        let all: Vec<&str> = COPY_CATALOG.iter().map(|(_, t)| *t).collect();
        for item in triage {
            assert!(all.contains(&item), "missing {item}");
        }
        assert!(COPY_CATALOG.len() >= 150);
    }

    #[test]
    fn missing_copy_reports_only_absent() {
        let corpus = COPY_CATALOG.iter().map(|(_, t)| *t).collect::<Vec<_>>().join("\n");
        assert_eq!(missing_copy(&corpus)["total"], 0);
        assert!(missing_copy("")["total"].as_u64().unwrap() >= 150);
    }

    #[test]
    fn download_categories_classify_all_five() {
        let entries = vec![
            json!({ "memberId": "m1", "managed": true }),
            json!({ "streaming": true }),
            json!({ "memberId": "" }),
            json!({ "memberId": "m1", "managed": false }),
            json!({ "category": "profileQuota", "size": 1024 }),
        ];
        let sum = download_category_summary(&entries);
        assert_eq!(sum["counts"]["offlineCopies"], 1);
        assert_eq!(sum["counts"]["streamingTemp"], 1);
        assert_eq!(sum["counts"]["unassignedLegacy"], 1);
        assert_eq!(sum["counts"]["otherFiles"], 1);
        assert_eq!(sum["counts"]["profileQuota"], 1);
        assert_eq!(sum["bytes"]["profileQuota"], 1024);
    }

    #[test]
    fn assistant_chrome_roundtrip_and_reset() {
        let def = default_assistant_chrome();
        let n = def["buttons"].as_array().unwrap().len();
        let mut patched = def.clone();
        patched["buttons"][0]["visible"] = json!(false);
        let out = normalize_assistant_chrome(&patched);
        assert_eq!(out["buttons"].as_array().unwrap().len(), n);
        assert_eq!(out["buttons"][0]["visible"], false);
        assert_eq!(normalize_assistant_chrome(&json!({}))["buttons"].as_array().unwrap().len(), n);
    }

    #[test]
    fn subtitle_query_and_import_detection() {
        assert_eq!(normalize_subtitle_query("  A  \n\n B \n"), "A\nB");
        assert_eq!(detect_import_kind("{\"spider\":\"x\"}"), "tvboxJson");
        assert_eq!(detect_import_kind("#EXTM3U\n#EXTINF:1,a"), "m3u");
        assert_eq!(detect_import_kind("https://example.com/a.txt"), "textOrUrl");
        assert_eq!(detect_import_kind(""), "empty");
    }

    #[test]
    fn audit_summary_caps_at_80() {
        let entries: Vec<Value> = (0..120).map(|i| json!({ "id": i, "status": "degraded" })).collect();
        let sum = audit_summary(&entries, 80);
        assert_eq!(sum["total"], 120);
        assert_eq!(sum["shown"], 80);
        assert_eq!(sum["truncated"], true);
        assert_eq!(sum["degraded"], 120);
    }

    #[test]
    fn family_allowance_dedupes_and_gates() {
        let r = handle(&json!({
            "action": "familyAllowance", "childId": "child-1",
            "allowedWorks": ["w1"], "workId": "w2"
        }));
        assert_eq!(r["ok"], true);
        assert_eq!(r["allowedWorks"], json!(["w1", "w2"]));
        assert_eq!(handle(&json!({ "action": "familyAllowance", "childId": "" }))["ok"], false);
    }

    #[test]
    fn handle_dispatch_all_actions() {
        for action in [
            "keys", "defaultStorage", "normalizeStorage", "copyCatalog", "missingCopy",
            "downloadCategories", "assistantConfig", "subtitleQuery", "detectImport",
            "auditSummary", "familyAllowance",
        ] {
            let q = if action == "familyAllowance" {
                json!({ "action": action, "childId": "viewer-default" })
            } else {
                json!({ "action": action })
            };
            assert_eq!(handle(&q)["ok"] != false, true, "action {action}");
        }
    }
}
