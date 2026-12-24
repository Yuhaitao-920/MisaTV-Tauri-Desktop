//! 宽容 JSON 修复（对齐上游 `core/utils/json_utils.dart`）。
//!
//! 组合顺序固定：`fixMisplacedQuotes → stripJsonComments → stripTrailingCommas
//! → quoteUnquotedKeys → repairJsonStrings`。
//! 先修错位引号，否则 `,style":{`、`"k":0"}` 会打乱后续扫描器的字符串配对，
//! 把 URL 里的 `//` 误当成注释删掉。

use serde_json::{json, Value};

fn is_ws(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

fn is_json_scalar_literal(text: &str) -> bool {
    matches!(text, "true" | "false" | "null") || text.trim().parse::<f64>().is_ok()
}

pub fn trim_json_object(content: &str) -> String {
    let t = content.trim();
    let start = t.find('{');
    let end = t.rfind('}');
    if let (Some(s), Some(e)) = (start, end) {
        if e > s {
            return t[s..=e].to_string();
        }
    }
    t.to_string()
}

pub fn strip_json_comments(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let mut in_string = false;
    let mut escape = false;
    let mut line_start = true;
    while i < n {
        let c = chars[i];
        let next = if i + 1 < n { chars[i + 1] } else { '\0' };
        if in_string {
            out.push(c);
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == '"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if c == '#' && line_start {
            while i < n && chars[i] != '\n' && chars[i] != '\r' {
                i += 1;
            }
            continue;
        }
        if c == '"' {
            in_string = true;
            line_start = false;
            out.push(c);
            i += 1;
            continue;
        }
        if c == '/' && next == '/' {
            while i < n && chars[i] != '\n' && chars[i] != '\r' {
                i += 1;
            }
            continue;
        }
        if c == '/' && next == '*' {
            i += 2;
            while i < n && !(chars[i] == '*' && i + 1 < n && chars[i + 1] == '/') {
                i += 1;
            }
            i += 2;
            continue;
        }
        out.push(c);
        if c == '\n' || c == '\r' {
            line_start = true;
        } else if c != ' ' && c != '\t' {
            line_start = false;
        }
        i += 1;
    }
    out
}

pub fn strip_trailing_commas(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_string = false;
    let mut escape = false;
    let mut pending = String::new();
    let mut has_pending = false;
    for c in input.chars() {
        if in_string {
            out.push(c);
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        if c == '"' {
            in_string = true;
            if has_pending {
                out.push_str(&pending);
                pending.clear();
                has_pending = false;
            }
            out.push(c);
            continue;
        }
        if c == ',' {
            if has_pending {
                out.push_str(&pending);
            }
            pending = ",".to_string();
            has_pending = true;
            continue;
        }
        if c == ']' || c == '}' {
            pending.clear();
            has_pending = false;
            out.push(c);
            continue;
        }
        if has_pending {
            if is_ws(c) {
                pending.push(c);
                continue;
            }
            out.push_str(&pending);
            pending.clear();
            has_pending = false;
        }
        out.push(c);
    }
    if has_pending {
        out.push_str(&pending);
    }
    out
}

fn is_id_start(c: char) -> bool {
    c.is_ascii_alphabetic() || matches!(c, '_' | '$') || ('\u{4e00}'..='\u{9fa5}').contains(&c)
}

fn is_id_part(c: char) -> bool {
    is_id_start(c) || c.is_ascii_digit() || c == '-'
}

pub fn quote_unquoted_keys(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let mut in_string = false;
    let mut escape = false;
    let mut expect_key = false;
    while i < n {
        let c = chars[i];
        if in_string {
            out.push(c);
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == '"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if c == '"' {
            in_string = true;
            expect_key = false;
            out.push(c);
            i += 1;
            continue;
        }
        if matches!(c, '{' | ',' | '}' | ']') {
            expect_key = true;
            out.push(c);
            i += 1;
            continue;
        }
        if is_ws(c) {
            out.push(c);
            i += 1;
            continue;
        }
        if expect_key && is_id_start(c) {
            let mut j = i;
            while j < n && is_id_part(chars[j]) {
                j += 1;
            }
            let mut k = j;
            while k < n && is_ws(chars[k]) {
                k += 1;
            }
            let mut end = k;
            let mut hit = false;
            if k < n && chars[k] == ':' {
                hit = true;
            } else if k < n && chars[k] == '"' {
                let mut m = k + 1;
                while m < n && is_ws(chars[m]) {
                    m += 1;
                }
                if m < n && chars[m] == ':' {
                    hit = true;
                    end = m;
                }
            }
            if hit {
                let key: String = chars[i..j].iter().collect();
                out.push('"');
                out.push_str(&key);
                out.push('"');
                i = end;
                expect_key = false;
                continue;
            }
        }
        expect_key = false;
        out.push(c);
        i += 1;
    }
    out
}

/// 修正字符串里未转义的控制字符与非法转义。
pub fn repair_json_strings(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(input.len());
    let mut in_string = false;
    let mut i = 0;
    while i < n {
        let c = chars[i];
        if !in_string {
            if c == '"' {
                in_string = true;
            }
            out.push(c);
            i += 1;
            continue;
        }
        if c == '"' {
            in_string = false;
            out.push(c);
            i += 1;
            continue;
        }
        if c == '\\' {
            let next = if i + 1 < n { chars[i + 1] } else { '\0' };
            if next == '\0' {
                out.push_str("\\\\");
                i += 1;
                continue;
            }
            if next == '\'' {
                out.push('\'');
                i += 2;
                continue;
            }
            if matches!(next, '"' | '\\' | '/' | 'b' | 'f' | 'n' | 'r' | 't' | 'u') {
                out.push(c);
                out.push(next);
                i += 2;
                continue;
            }
            out.push_str("\\\\");
            i += 1;
            continue;
        }
        if (c as u32) < 0x20 {
            match c {
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                other => out.push_str(&format!("\\u{:04x}", other as u32)),
            }
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn next_significant(chars: &[char], i: usize) -> char {
    let mut j = i + 1;
    while j < chars.len() && is_ws(chars[j]) {
        j += 1;
    }
    if j < chars.len() { chars[j] } else { '\0' }
}

/// 修正引号写错的位置与冒号后的裸标量。
pub fn fix_misplaced_quotes(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(input.len());
    let mut in_string = false;
    let mut escape = false;
    let mut token = "none";
    let mut scalar = String::new();
    let mut has_scalar = false;
    let mut scalar_quote = false;

    macro_rules! flush {
        () => {
            if has_scalar {
                let text = scalar.clone();
                if scalar_quote && !is_json_scalar_literal(&text) {
                    out.push('"');
                    out.push_str(&text);
                    out.push('"');
                    token = "value";
                } else {
                    out.push_str(&text);
                }
                scalar.clear();
                has_scalar = false;
                scalar_quote = false;
            }
        };
    }

    for i in 0..n {
        let c = chars[i];
        if in_string {
            out.push(c);
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == '"' {
                in_string = false;
                token = "value";
            }
            continue;
        }
        if c == '"' {
            let next = next_significant(&chars, i);
            if token == "ident" && next == ':' {
                out.push('"');
                out.push_str(&scalar);
                out.push('"');
                scalar.clear();
                has_scalar = false;
                token = "none";
                continue;
            }
            if matches!(token, "number" | "value" | "ident" | "close")
                && matches!(next, ',' | '}' | ']')
            {
                continue;
            }
            flush!();
            in_string = true;
            out.push(c);
            continue;
        }
        if is_ws(c) {
            flush!();
            out.push(c);
            continue;
        }
        if matches!(c, '{' | '[' | '}' | ']' | ':' | ',') {
            flush!();
            out.push(c);
            token = match c {
                '{' | '[' => "open",
                '}' | ']' => "close",
                ':' => "colon",
                _ => "comma",
            };
            continue;
        }
        let is_digit = c.is_ascii_digit() || c == '.' || c == '-';
        if token != "number" && token != "ident" {
            let after_colon = token == "colon";
            flush!();
            token = if is_digit { "number" } else { "ident" };
            scalar_quote = after_colon;
        }
        if !has_scalar {
            has_scalar = true;
        }
        scalar.push(c);
    }
    flush!();
    out
}

pub fn repair_json_full(input: &str) -> String {
    let fixed = fix_misplaced_quotes(input);
    let no_comments = strip_json_comments(&fixed);
    let no_commas = strip_trailing_commas(&no_comments);
    let keys = quote_unquoted_keys(&no_commas);
    repair_json_strings(&keys)
}

pub fn parse_json_lenient(text: &str) -> Result<Value, String> {
    let raw = trim_json_object(text);
    if raw.trim().is_empty() {
        return Err("空 JSON".to_string());
    }
    if let Ok(v) = serde_json::from_str::<Value>(&raw) {
        return Ok(v);
    }
    let candidates = [
        strip_json_comments(&raw),
        strip_trailing_commas(&strip_json_comments(&raw)),
        quote_unquoted_keys(&strip_trailing_commas(&strip_json_comments(&raw))),
        repair_json_full(&raw),
    ];
    for c in &candidates {
        if let Ok(v) = serde_json::from_str::<Value>(c) {
            return Ok(v);
        }
    }
    let preview: String = raw.chars().take(80).collect();
    Err(format!("不是合法 JSON 对象：{preview}"))
}

pub fn safe_string(o: &Value, key: &str, def: &str) -> String {
    match o.get(key) {
        None | Some(Value::Null) => def.to_string(),
        Some(v @ (Value::Object(_) | Value::Array(_))) => {
            serde_json::to_string(v).unwrap_or_else(|_| def.to_string()).trim().to_string()
        }
        Some(Value::String(s)) => s.trim().to_string(),
        Some(v) => v.to_string().trim().to_string(),
    }
}

pub fn safe_int(o: &Value, key: &str, def: i64) -> i64 {
    match o.get(key) {
        None => def,
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)).unwrap_or(def),
        Some(v) => v.as_str().and_then(|s| s.trim().parse::<i64>().ok()).unwrap_or(def),
    }
}

pub fn safe_string_list(o: &Value, key: &str) -> Vec<String> {
    match o.get(key).and_then(Value::as_array) {
        None => Vec::new(),
        Some(arr) => arr
            .iter()
            .filter(|v| !v.is_null())
            .map(|v| match v {
                Value::Object(_) | Value::Array(_) => serde_json::to_string(v).unwrap_or_default(),
                Value::String(s) => s.trim().to_string(),
                other => other.to_string().trim().to_string(),
            })
            .collect(),
    }
}

pub fn handle(q: &Value) -> Value {
    let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or("");
    let text = s("text");
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "trimJsonObject" => json!({ "text": trim_json_object(&text) }),
        "stripJsonComments" => json!({ "text": strip_json_comments(&text) }),
        "stripTrailingCommas" => json!({ "text": strip_trailing_commas(&text) }),
        "quoteUnquotedKeys" => json!({ "text": quote_unquoted_keys(&text) }),
        "repairJsonStrings" => json!({ "text": repair_json_strings(&text) }),
        "fixMisplacedQuotes" => json!({ "text": fix_misplaced_quotes(&text) }),
        "repairJsonFull" => json!({ "text": repair_json_full(&text) }),
        "parseJsonLenient" => match parse_json_lenient(&text) {
            Ok(v) => json!({ "ok": true, "value": v, "error": "" }),
            Err(e) => json!({ "ok": false, "value": Value::Null, "error": e }),
        },
        "safeFields" => {
            let obj = q.get("object").cloned().unwrap_or(json!({}));
            json!({
                "string": safe_string(&obj, s("key"), s("default")),
                "int": safe_int(&obj, s("key"), q.get("defaultInt").and_then(Value::as_i64).unwrap_or(0)),
                "list": safe_string_list(&obj, s("key")),
            })
        }
        _ => json!({ "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_comments_and_trailing_commas() {
        let s = "# header\n{ // line\n \"url\": \"https://a.com//x\", /* block */ \"a\": [1, 2,], }";
        let fixed = strip_trailing_commas(&strip_json_comments(s));
        let v: Value = serde_json::from_str(&fixed).unwrap();
        assert_eq!(v["url"], "https://a.com//x");
        assert_eq!(v["a"][1], 2);
    }

    #[test]
    fn quote_keys_and_repair_strings() {
        let s = "{name: \"a\\'b\", 年份: 2026, desc: \"line1\nline2\"}";
        let fixed = repair_json_strings(&quote_unquoted_keys(s));
        let v: Value = serde_json::from_str(&fixed).unwrap();
        assert_eq!(v["name"], "a'b");
        assert_eq!(v["年份"], 2026);
        assert_eq!(v["desc"], "line1\nline2");
    }

    #[test]
    fn misplaced_quotes_and_lenient_parse() {
        let s = "prefix {\"searchable\": 0\",style\":{\"k\":\"v\"}, \"name\":爱迪V2,} suffix";
        let v = parse_json_lenient(s).unwrap();
        assert_eq!(v["searchable"], 0);
        assert_eq!(v["style"]["k"], "v");
        assert_eq!(v["name"], "爱迪V2");
    }

    #[test]
    fn safe_fields() {
        let o = json!({ "a": "  hi  ", "n": "42", "list": [1, "x", null] });
        assert_eq!(safe_string(&o, "a", ""), "hi");
        assert_eq!(safe_int(&o, "n", 0), 42);
        assert_eq!(safe_string_list(&o, "list"), vec!["1", "x"]);
    }
}
