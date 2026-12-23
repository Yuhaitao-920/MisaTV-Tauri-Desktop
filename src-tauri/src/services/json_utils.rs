//! 宽容 JSON 多级修复与容错访问器（对齐上游 `core/utils/json_utils.dart`）。
//!
//! 订阅源与壳站点经常返回「非标但可用」的 JSON：注释、尾随逗号、裸键、
//! 裸换行、错位引号、值后多余引号。按上游的 5 级修复管线逐级尝试，
//! 既不误伤字符串里的 URL / 正则，也不把坏数据当成功。

use serde_json::{Map, Value};

fn is_json_ws(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\n' || c == '\r'
}

fn is_json_scalar_literal(text: &str) -> bool {
    matches!(text, "true" | "false" | "null") || text.parse::<f64>().is_ok()
}

/// 截取第一个 `{` 到最后一个 `}`；找不到完整对象时返回原文。
pub fn trim_json_object(content: &str) -> String {
    let t = content.trim();
    let chars: Vec<char> = t.chars().collect();
    let start = chars.iter().position(|&c| c == '{');
    let end = chars.iter().rposition(|&c| c == '}');
    if let (Some(s), Some(e)) = (start, end) {
        if e > s {
            return chars[s..=e].iter().collect();
        }
    }
    t.to_string()
}

/// 剥离 `//`、`/* */` 与行首 `#` 注释；字符串字面量内部原样保留。
pub fn strip_json_comments(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    let mut in_string = false;
    let mut escape = false;
    let mut line_start = true;
    while i < n {
        let c = chars[i];
        let next = chars.get(i + 1).copied().unwrap_or('\0');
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
            while i + 1 < n && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(n);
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

/// 删除 `]` / `}` 前的尾随逗号；逗号先扣住再决定是否写出。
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
                pending.clear();
            }
            pending.push(',');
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
            if is_json_ws(c) {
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

fn is_key_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$' || ('\u{4e00}'..='\u{9fa5}').contains(&c)
}

fn is_key_part(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || c == '_'
        || c == '$'
        || c == '-'
        || ('\u{4e00}'..='\u{9fa5}').contains(&c)
}

/// 给对象里未加引号的键补双引号（支持中文与 `-`）。
pub fn quote_unquoted_keys(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(input.len() + 16);
    let mut i = 0usize;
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
        if is_json_ws(c) {
            out.push(c);
            i += 1;
            continue;
        }
        if expect_key && is_key_start(c) {
            let mut j = i;
            while j < n && is_key_part(chars[j]) {
                j += 1;
            }
            let mut k = j;
            while k < n && is_json_ws(chars[k]) {
                k += 1;
            }
            let mut end = k;
            let mut hit = false;
            if k < n && chars[k] == ':' {
                hit = true;
            } else if k < n && chars[k] == '"' {
                let mut m = k + 1;
                while m < n && is_json_ws(chars[m]) {
                    m += 1;
                }
                if m < n && chars[m] == ':' {
                    hit = true;
                    end = m;
                }
            }
            if hit {
                out.push('"');
                for &ch in &chars[i..j] {
                    out.push(ch);
                }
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

/// 修正字符串里的裸控制字符与非法转义（`\'`、Windows 路径里的 `\U` 等）。
pub fn repair_json_strings(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut i = 0usize;
    let mut in_string = false;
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
            let next = chars.get(i + 1).copied();
            match next {
                None => out.push_str("\\\\"),
                Some('\'') => out.push('\''),
                Some(nc) if "\"\\/bfnrtu".contains(nc) => {
                    out.push('\\');
                    out.push(nc);
                }
                Some(_) => out.push_str("\\\\"),
            }
            i += if next.is_some() { 2 } else { 1 };
            continue;
        }
        let code = c as u32;
        if code < 0x20 {
            match c {
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                _ => out.push_str(&format!("\\u{:04x}", code)),
            }
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// 修正错位引号：`,style":{` → `,"style":{`；`"searchable": 0"}` → `"searchable": 0}`；
/// 冒号后的裸标量（`"spider":./jar/vip.jar`）补引号。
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

    let next_significant = |i: usize| -> char {
        let mut j = i + 1;
        while j < n && is_json_ws(chars[j]) {
            j += 1;
        }
        chars.get(j).copied().unwrap_or('\0')
    };
    let flush = |out: &mut String, scalar: &mut String, has_scalar: &mut bool,
                 scalar_quote: &mut bool, token: &mut &str| {
        if *has_scalar {
            let text = scalar.clone();
            if *scalar_quote && !is_json_scalar_literal(&text) {
                out.push('"');
                out.push_str(&text);
                out.push('"');
                *token = "value";
            } else {
                out.push_str(&text);
            }
            scalar.clear();
            *has_scalar = false;
            *scalar_quote = false;
        }
    };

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
            let next = next_significant(i);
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
            flush(&mut out, &mut scalar, &mut has_scalar, &mut scalar_quote, &mut token);
            in_string = true;
            out.push(c);
            continue;
        }
        if is_json_ws(c) {
            flush(&mut out, &mut scalar, &mut has_scalar, &mut scalar_quote, &mut token);
            out.push(c);
            continue;
        }
        if matches!(c, '{' | '[' | '}' | ']' | ':' | ',') {
            flush(&mut out, &mut scalar, &mut has_scalar, &mut scalar_quote, &mut token);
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
            flush(&mut out, &mut scalar, &mut has_scalar, &mut scalar_quote, &mut token);
            token = if is_digit { "number" } else { "ident" };
            scalar_quote = after_colon;
        }
        scalar.push(c);
        has_scalar = true;
    }
    flush(&mut out, &mut scalar, &mut has_scalar, &mut scalar_quote, &mut token);
    out
}

/// 组合修复：错位引号 → 注释 → 尾随逗号 → 裸键 → 字符串转义。
pub fn repair_json_full(input: &str) -> String {
    let fixed = fix_misplaced_quotes(input);
    let no_comments = strip_json_comments(&fixed);
    let no_commas = strip_trailing_commas(&no_comments);
    let keys = quote_unquoted_keys(&no_commas);
    repair_json_strings(&keys)
}

/// 逐级尝试解析宽松 JSON；失败时返回带原文前缀的错误。
pub fn parse_json_lenient(text: &str) -> Result<Value, String> {
    let raw = trim_json_object(text);
    if raw.is_empty() {
        return Err("空 JSON".to_string());
    }
    if let Ok(v) = serde_json::from_str::<Value>(&raw) {
        return Ok(v);
    }
    let no_comments = strip_json_comments(&raw);
    let candidates = [
        no_comments.clone(),
        strip_trailing_commas(&no_comments),
        quote_unquoted_keys(&strip_trailing_commas(&no_comments)),
        repair_json_full(&raw),
    ];
    for candidate in candidates {
        if let Ok(v) = serde_json::from_str::<Value>(&candidate) {
            return Ok(v);
        }
    }
    let preview: String = raw.chars().take(80).collect();
    Err(format!("不是合法 JSON 对象：{preview}"))
}

/// 与上游 `safeString` 对齐：对象/数组序列化成紧凑 JSON，其余 trim 后转字符串。
pub fn safe_string(o: Option<&Map<String, Value>>, key: &str, default: &str) -> String {
    let Some(map) = o else {
        return default.to_string();
    };
    let Some(v) = map.get(key) else {
        return default.to_string();
    };
    if v.is_null() {
        return default.to_string();
    }
    match v {
        Value::Object(_) | Value::Array(_) => {
            serde_json::to_string(v).unwrap_or_else(|_| default.to_string()).trim().to_string()
        }
        Value::String(s) => s.trim().to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Null => default.to_string(),
    }
}

pub fn safe_int(o: Option<&Map<String, Value>>, key: &str, default: i64) -> i64 {
    let Some(v) = o.and_then(|m| m.get(key)) else {
        return default;
    };
    match v {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)).unwrap_or(default),
        Value::String(s) => s.trim().parse::<i64>().unwrap_or(default),
        _ => default,
    }
}

pub fn safe_string_list(o: Option<&Map<String, Value>>, key: &str) -> Vec<String> {
    let Some(Value::Array(arr)) = o.and_then(|m| m.get(key)) else {
        return Vec::new();
    };
    arr.iter()
        .filter(|e| !e.is_null())
        .map(|e| match e {
            Value::Object(_) | Value::Array(_) => {
                serde_json::to_string(e).unwrap_or_default().trim().to_string()
            }
            Value::String(s) => s.trim().to_string(),
            _ => e.to_string().trim().to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs_unquoted_keys_comments_and_commas() {
        let raw = "{\n# 订阅\nkey: 'a', // 注释\nname: 测试, }";
        let v = parse_json_lenient(raw).expect("应宽容解析");
        assert_eq!(safe_string(v.as_object(), "key", ""), "'a'");
        assert_eq!(safe_string(v.as_object(), "name", ""), "测试");
    }

    #[test]
    fn repairs_misplaced_quotes_and_bare_scalars() {
        let raw = r#"{"api":"x",style":{},"spider":./jar/vip.jar,"searchable": 0"}"#;
        let v = parse_json_lenient(raw).expect("应宽容解析");
        assert_eq!(safe_string(v.as_object(), "spider", ""), "./jar/vip.jar");
        assert_eq!(safe_int(v.as_object(), "searchable", -1), 0);
    }

    #[test]
    fn preserves_urls_inside_strings() {
        let raw = r#"{"api":"https://example.com/a//b","name":"http://x"}"#;
        let v = parse_json_lenient(raw).unwrap();
        assert_eq!(safe_string(v.as_object(), "api", ""), "https://example.com/a//b");
    }

    #[test]
    fn safe_accessors_are_tolerant() {
        let v = parse_json_lenient(r#"{"n":"42","s":7,"arr":["a",null,{"k":1}]}"#).unwrap();
        let o = v.as_object();
        assert_eq!(safe_int(o, "n", 0), 42);
        assert_eq!(safe_string(o, "s", ""), "7");
        assert_eq!(safe_string_list(o, "arr"), vec!["a", r#"{"k":1}"#]);
        assert_eq!(safe_string(o, "missing", "d"), "d");
    }
}
