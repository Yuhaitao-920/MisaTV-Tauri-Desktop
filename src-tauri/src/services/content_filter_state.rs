//! 内容过滤门禁与序列化（对齐上游 `services/content_filter.dart`）。
//!
//! 关键约束：
//! - 未启用时所有匹配返回 false，不拦截任何条目；
//! - 除关键词包含匹配外，还处理「伦理片」→「伦理」这类词干变体，
//!   覆盖分类名、筛选组名、筛选选项显示名/值、点播条目与详情；
//! - 筛选组命中或过滤后无可见选项时整组隐藏（返回 null）；
//! - 配置序列化为稳定 JSON 字符串，供密码门禁与成员备份消费。

use std::collections::BTreeSet;

use serde_json::{json, Value};

const DEFAULT_GENRE_STEMS: &[&str] = &["伦理", "色情", "成人", "暴力", "赌博"];

#[derive(Clone, Debug)]
pub struct ContentFilterState {
    pub active: bool,
    pub keywords: BTreeSet<String>,
    pub genre_stems: BTreeSet<String>,
    pub password_hash: String,
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

impl Default for ContentFilterState {
    fn default() -> Self {
        Self {
            active: false,
            keywords: BTreeSet::new(),
            genre_stems: DEFAULT_GENRE_STEMS.iter().map(|s| s.to_string()).collect(),
            password_hash: String::new(),
        }
    }
}

impl ContentFilterState {
    pub fn from_json(v: &Value) -> Self {
        let mut st = Self::default();
        st.active = v.get("active").and_then(Value::as_bool).unwrap_or(false);
        if let Some(arr) = v.get("keywords").and_then(Value::as_array) {
            st.keywords = arr.iter().filter_map(Value::as_str)
                .map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect();
        }
        if let Some(arr) = v.get("genreStems").and_then(Value::as_array) {
            st.genre_stems = arr.iter().filter_map(Value::as_str)
                .map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect();
        }
        st.password_hash = s(v, "passwordHash").to_string();
        st
    }

    pub fn to_json(&self) -> Value {
        json!({
            "active": self.active,
            "keywords": self.keywords.iter().collect::<Vec<_>>(),
            "genreStems": self.genre_stems.iter().collect::<Vec<_>>(),
            "passwordHash": self.password_hash,
        })
    }

    pub fn to_json_string(&self) -> String {
        serde_json::to_string(&self.to_json()).unwrap_or_else(|_| "{}".into())
    }

    pub fn copy_with(&self, active: Option<bool>, keywords: Option<&[String]>) -> Self {
        let mut next = self.clone();
        if let Some(a) = active { next.active = a; }
        if let Some(k) = keywords {
            next.keywords = k.iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        }
        next
    }

    pub fn matches(&self, field: &str) -> bool {
        if !self.active || field.trim().is_empty() { return false; }
        let lower = field.to_lowercase();
        self.keywords.iter().any(|k| lower.contains(&k.to_lowercase()))
            || self.matches_genre_stem(&lower)
    }

    pub fn matches_genre_stem(&self, field: &str) -> bool {
        if !self.active { return false; }
        let lower = field.to_lowercase();
        self.genre_stems.iter().any(|stem| lower.contains(&stem.to_lowercase()))
    }

    pub fn matches_any(&self, fields: &[&str]) -> bool {
        if !self.active { return false; }
        fields.iter().any(|f| self.matches(f))
    }

    pub fn blocks_vod(&self, q: &Value) -> bool {
        self.matches_any(&[s(q, "name"), s(q, "remarks"), s(q, "type"), s(q, "area"), s(q, "tag"), s(q, "sourceName")])
    }

    pub fn blocks_class(&self, q: &Value) -> bool {
        self.matches_any(&[s(q, "name"), s(q, "id")])
    }

    pub fn blocks_filter_option(&self, q: &Value) -> bool {
        self.matches_any(&[s(q, "n"), s(q, "v"), s(q, "tab")])
    }

    pub fn blocks_filter_group(&self, q: &Value) -> bool {
        self.matches_any(&[s(q, "name"), s(q, "key")])
    }

    pub fn visible_filter_group(&self, group: &Value) -> Value {
        if !self.active { return group.clone(); }
        if self.blocks_filter_group(group) { return Value::Null; }
        let values: Vec<Value> = group.get("values").and_then(Value::as_array)
            .map(|a| a.iter().filter(|v| !self.blocks_filter_option(v)).cloned().collect())
            .unwrap_or_default();
        let before = group.get("values").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
        if values.is_empty() { return Value::Null; }
        if values.len() == before { return group.clone(); }
        let mut next = group.clone();
        if let Some(obj) = next.as_object_mut() { obj.insert("values".into(), json!(values)); }
        next
    }

    pub fn blocks_detail(&self, q: &Value) -> bool {
        self.matches_any(&[s(q, "name"), s(q, "type"), s(q, "remarks"), s(q, "area"), s(q, "tag")])
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let st = ContentFilterState::from_json(q.get("config").unwrap_or(q));
    match action {
        "toJson" => st.to_json(),
        "toJsonString" => json!({ "json": st.to_json_string() }),
        "copyWith" => st.copy_with(
            q.get("active").and_then(Value::as_bool),
            q.get("keywords").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<String>>()).as_deref(),
        ).to_json(),
        "matches" => json!({ "matched": st.matches(s(q, "field")) }),
        "adPromotion" => json!({ "matched": ad_promotion_matches(Some(s(q, "field"))) }),
        "matchesAny" => {
            let fields: Vec<&str> = q.get("fields").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            json!({ "matched": st.matches_any(&fields) })
        }
        "blocksVod" => json!({ "blocked": st.blocks_vod(q.get("item").unwrap_or(q)) }),
        "blocksClass" => json!({ "blocked": st.blocks_class(q.get("item").unwrap_or(q)) }),
        "blocksFilterGroup" => json!({ "blocked": st.blocks_filter_group(q.get("group").unwrap_or(q)) }),
        "blocksFilterOption" => json!({ "blocked": st.blocks_filter_option(q.get("option").unwrap_or(q)) }),
        "visibleFilterGroup" => st.visible_filter_group(q.get("group").unwrap_or(&json!({}))),
        "blocksDetail" => json!({ "blocked": st.blocks_detail(q.get("detail").unwrap_or(q)) }),
        _ => json!({ "error": "unknown content_filter_state action" }),
    }
}

/// 对齐上游 Android `AdTextMatcher`：只识别明确推广语义，与用户自定义关键词过滤相互独立。
pub fn ad_promotion_matches(text: Option<&str>) -> bool {
    super::v355_platform_parity_ops::ad_text_matches(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ad_promotion_matches_upstream_android_semantics() {
        assert!(ad_promotion_matches(Some("一定要记得关注我的TG频道 https://t.me/example")));
        assert!(!ad_promotion_matches(Some("CCTV-1 新闻频道")));
        assert_eq!(handle(&json!({"action": "adPromotion", "field": "扫码关注微信群"}))["matched"], true);
    }

    #[test]
    fn inactive_is_passthrough_and_genre_stem_blocks() {
        let inactive = ContentFilterState::default();
        assert!(!inactive.blocks_vod(&json!({"name":"伦理片"})));
        let active = ContentFilterState::from_json(&json!({"active":true,"keywords":["测试"]}));
        assert!(active.blocks_vod(&json!({"type":"伦理片"})));
        assert!(active.blocks_vod(&json!({"name":"测试视频"})));
        let group = json!({"name":"类型","key":"type","values":[{"n":"动作","v":"动作"},{"n":"伦理片","v":"伦理片"}]});
        let filtered = active.visible_filter_group(&group);
        assert_eq!(filtered["values"].as_array().unwrap().len(), 1);
        assert_eq!(inactive.visible_filter_group(&group), group);
    }
}
