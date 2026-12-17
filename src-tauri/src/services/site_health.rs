//! 站点体检 / 源审计：对齐上游 source_health.dart 的判定口径。
//!
//! - ok-content：首页直接解析到条目；
//! - ok-classes：首页无条目但有分类可点；
//! - needs-ext：蜘蛛首页为空且 ext 未配置；
//! - empty：请求成功但既无条目也无分类；
//! - error：请求 / 蜘蛛执行失败。
//!
//! 对外导出的 message 一律先脱敏，避免把订阅 URL 里的 token/key 写进报告。

use std::time::{Duration, Instant};

use regex::Regex;
use serde::Serialize;
use tauri::{Manager, Runtime};

use crate::models::SiteConfig;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceHealth {
    pub key: String,
    pub name: String,
    pub status: String,
    pub message: String,
    pub items: usize,
    pub classes: usize,
    pub elapsed_ms: u128,
    pub ok: bool,
}

fn redact(raw: &str) -> String {
    let text = raw.replace('\n', " ").trim().to_string();
    // user:pass@host 形式凭据
    let userpass = Regex::new(r"(?i)(https?://)[^/@\s]+:[^/@\s]+@").ok();
    let text = match userpass {
        Some(re) => re.replace_all(&text, "$1***@").to_string(),
        None => text,
    };
    // ?token=xxx / &key=xxx 等查询参数
    let query =
        Regex::new(r"(?i)([?&](?:token|access_token|api_key|key|secret|password|pwd)=)[^&#\s]+")
            .ok();
    let text = match query {
        Some(re) => re.replace_all(&text, "$1***").to_string(),
        None => text,
    };
    if text.chars().count() > 300 {
        text.chars().take(300).collect()
    } else {
        text
    }
}

fn is_spider(site: &SiteConfig) -> bool {
    site.site_type == 3 || site.api.starts_with("csp_") || site.api.starts_with("com.github.catvod")
}

pub async fn probe<R: Runtime>(
    app: &impl Manager<R>,
    site: &SiteConfig,
    spider_url: &str,
) -> SourceHealth {
    let started = Instant::now();
    let result = if is_spider(site) {
        if spider_url.is_empty() {
            Err("未配置蜘蛛 JAR 地址".to_string())
        } else {
            tokio::time::timeout(
                Duration::from_secs(12),
                super::spider_runtime::fetch_home(app, site, spider_url, None, 1),
            )
            .await
            .unwrap_or_else(|_| Err("体检超时（12 秒）".to_string()))
        }
    } else {
        tokio::time::timeout(
            Duration::from_secs(12),
            super::cms::fetch_home(site, None, 1),
        )
        .await
        .unwrap_or_else(|_| Err("体检超时（12 秒）".to_string()))
    };

    let elapsed = started.elapsed().as_millis();
    match result {
        Err(e) => SourceHealth {
            key: site.key.clone(),
            name: site.name.clone(),
            status: "error".into(),
            message: redact(&e),
            items: 0,
            classes: 0,
            elapsed_ms: elapsed,
            ok: false,
        },
        Ok(list) => {
            let items = list.list.len();
            let classes = list.categories.len();
            if items > 0 {
                SourceHealth {
                    key: site.key.clone(),
                    name: site.name.clone(),
                    status: "ok-content".into(),
                    message: format!("首页解析到 {items} 条内容"),
                    items,
                    classes,
                    elapsed_ms: elapsed,
                    ok: true,
                }
            } else if classes > 0 {
                SourceHealth {
                    key: site.key.clone(),
                    name: site.name.clone(),
                    status: "ok-classes".into(),
                    message: format!("首页无推荐，但有 {classes} 个分类可浏览"),
                    items,
                    classes,
                    elapsed_ms: elapsed,
                    ok: true,
                }
            } else if is_spider(site) && site.ext.trim().is_empty() {
                SourceHealth {
                    key: site.key.clone(),
                    name: site.name.clone(),
                    status: "needs-ext".into(),
                    message: "蜘蛛首页为空且 ext 未配置：在站点编辑里补上 ext".into(),
                    items,
                    classes,
                    elapsed_ms: elapsed,
                    ok: false,
                }
            } else {
                SourceHealth {
                    key: site.key.clone(),
                    name: site.name.clone(),
                    status: "empty".into(),
                    message: "主页请求成功但没有内容（源站可能已失效）".into(),
                    items,
                    classes,
                    elapsed_ms: elapsed,
                    ok: false,
                }
            }
        }
    }
}
