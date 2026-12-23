//! Kazumi 官方规则仓库（对齐上游 `services/kazumi/kazumi_source.dart` 与
//! `ui/pages/settings/dialogs.dart::_KazumiRulePickerDialog`）。
//!
//! 索引：`https://raw.githubusercontent.com/Predidit/KazumiRules/main/index.json`
//! 单条规则：`<repo>/<encodeComponent(name)>.json`

use serde_json::Value;

pub const KAZUMI_RULES_REPO: &str = "https://raw.githubusercontent.com/Predidit/KazumiRules/main";

/// 单条规则 JSON 地址（名称逐段 percent-encode）。
pub fn kazumi_rule_url(name: &str) -> String {
    format!(
        "{}/{}.json",
        KAZUMI_RULES_REPO,
        super::webdav::percent_encode_segment(name.trim())
    )
}

/// 解析 index.json：过滤空名称、按名称排序、version 统一字符串化。
pub fn parse_kazumi_index(raw: &str) -> Result<Vec<Value>, String> {
    let decoded: Value =
        serde_json::from_str(raw.trim()).map_err(|e| format!("规则仓库索引格式异常: {e}"))?;
    let arr = decoded
        .as_array()
        .ok_or_else(|| "规则仓库索引格式异常".to_string())?;
    let mut items: Vec<Value> = arr
        .iter()
        .filter_map(|v| {
            let obj = v.as_object()?;
            let name = obj
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if name.is_empty() {
                return None;
            }
            let version = obj
                .get("version")
                .map(|v| match v {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    _ => "?".to_string(),
                })
                .unwrap_or_else(|| "?".to_string());
            let mut out = obj.clone();
            out.insert("name".to_string(), Value::String(name));
            out.insert("version".to_string(), Value::String(version));
            Some(Value::Object(out))
        })
        .collect();
    items.sort_by(|a, b| {
        let na = a.get("name").and_then(Value::as_str).unwrap_or("");
        let nb = b.get("name").and_then(Value::as_str).unwrap_or("");
        na.cmp(nb)
    });
    Ok(items)
}

/// 合并已安装规则与新下载的规则：按 name 去重，勾选的覆盖更新，未勾选的原样保留。
pub fn merge_kazumi_rules(installed: &[Value], fetched: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = installed.to_vec();
    for rule in fetched {
        let Some(name) = rule.get("name").and_then(Value::as_str) else {
            continue;
        };
        if let Some(pos) = out
            .iter()
            .position(|r| r.get("name").and_then(Value::as_str) == Some(name))
        {
            out[pos] = rule.clone();
        } else {
            out.push(rule.clone());
        }
    }
    out
}

fn client() -> Result<reqwest::Client, String> {
    crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())
}

async fn get_text(url: &str) -> Result<String, String> {
    let resp = client()?
        .get(url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124.0.0.0 Safari/537.36",
        )
        .send()
        .await
        .map_err(|e| format!("获取 Kazumi 规则仓库失败: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("获取 Kazumi 规则仓库失败: HTTP {}", resp.status()));
    }
    resp.text().await.map_err(|e| e.to_string())
}

/// 拉取官方规则仓库索引。
pub async fn fetch_index() -> Result<Vec<Value>, String> {
    let text = get_text(&format!("{KAZUMI_RULES_REPO}/index.json")).await?;
    parse_kazumi_index(&text)
}

/// 拉取单条规则 JSON。
pub async fn fetch_rule(name: &str) -> Result<Value, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("规则名称为空".to_string());
    }
    let text = get_text(&kazumi_rule_url(name)).await?;
    let v: Value =
        serde_json::from_str(text.trim()).map_err(|e| format!("规则 {name} 格式异常: {e}"))?;
    if !v.is_object() {
        return Err(format!("规则 {name} 格式异常"));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_sorts_index() {
        let raw = r#"[{"name":"B站","version":3},{"name":"A站","version":"1.2"},{"name":"  "}]"#;
        let rows = parse_kazumi_index(raw).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["name"], "A站");
        assert_eq!(rows[0]["version"], "1.2");
        assert_eq!(rows[1]["version"], "3");
    }

    #[test]
    fn encodes_rule_name() {
        assert_eq!(
            kazumi_rule_url("动漫 花园"),
            "https://raw.githubusercontent.com/Predidit/KazumiRules/main/%E5%8A%A8%E6%BC%AB%20%E8%8A%B1%E5%9B%AD.json"
        );
    }

    #[test]
    fn merges_only_selected_rules() {
        let installed = vec![
            serde_json::json!({"name": "A", "version": "1"}),
            serde_json::json!({"name": "B", "version": "1"}),
        ];
        let fetched = vec![serde_json::json!({"name": "A", "version": "2"})];
        let out = merge_kazumi_rules(&installed, &fetched);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0]["version"], "2");
        assert_eq!(out[1]["version"], "1");
    }
}
