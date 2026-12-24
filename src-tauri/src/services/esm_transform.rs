//! 轻量 ESM→CJS 正则级转换器（对齐上游 `services/js_spider/esm_transform.dart`）。
//!
//! - 只覆盖 TVBox JS 蜘蛛脚本常见写法，不做完整词法分析；
//! - `export * from` 无法安全展开，返回错误由上层降级；
//! - 字符串/模板串/注释用等长空格掩膜保护行首锚定的 `export class`，
//!   避免把字符串里的同名文本误当作导出语句转换。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

const ID_SRC: &str = r"[A-Za-z_$\u{0080}-\u{FFFF}][A-Za-z0-9_$\u{0080}-\u{FFFF}]*";
const HAS_MODULE_SYNTAX: &str = r"(^|[\n;])\s*(import|export)\b";

static RE_IMPORT_DEFAULT_NAMED: Lazy<Regex> = Lazy::new(|| {
    Regex::new(&format!(
        r#"import\s+({ID_SRC})\s*,\s*\{{([\s\S]*?)\}}\s*from\s*['"]([^'"]+)['"]\s*;?"#
    ))
    .unwrap()
});
static RE_IMPORT_NS: Lazy<Regex> = Lazy::new(|| {
    Regex::new(&format!(
        r#"import\s*\*\s*as\s+({ID_SRC})\s+from\s*['"]([^'"]+)['"]\s*;?"#
    ))
    .unwrap()
});
static RE_IMPORT_NAMED: Lazy<Regex> = Lazy::new(|| {
    Regex::new(&format!(
        r#"import\s*\{{([\s\S]*?)\}}\s*from\s*['"]([^'"]+)['"]\s*;?"#
    ))
    .unwrap()
});
static RE_IMPORT_DEFAULT: Lazy<Regex> = Lazy::new(|| {
    Regex::new(&format!(
        r#"import\s+({ID_SRC})\s+from\s*['"]([^'"]+)['"]\s*;?"#
    ))
    .unwrap()
});
static RE_IMPORT_SIDE_EFFECT: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"import\s*['"]([^'"]+)['"]\s*;?"#).unwrap());
static RE_EXPORT_FUNC: Lazy<Regex> = Lazy::new(|| {
    Regex::new(&format!(r"export\s+(async\s+)?function\s+({ID_SRC})")).unwrap()
});
static RE_EXPORT_VAR: Lazy<Regex> = Lazy::new(|| {
    Regex::new(&format!(r"export\s+(const|let|var)\s+({ID_SRC})")).unwrap()
});
static RE_EXPORT_DEFAULT: Lazy<Regex> = Lazy::new(|| Regex::new(r"\bexport\s+default\b").unwrap());
static RE_EXPORT_CLASS_DECL: Lazy<Regex> = Lazy::new(|| {
    // 用捕获 (extends\b) 替代 Dart 的负向前瞻，避免 Rust regex 不支持 look-around。
    Regex::new(&format!(
        r"(?m)(^|[;}}])([ \t]*)export\s+(?:(default)\s+)?class\b(?:\s+(extends\b)?({ID_SRC}))?"
    ))
    .unwrap()
});
static RE_EXPORT_FROM: Lazy<Regex> = Lazy::new(|| {
    Regex::new(&format!(
        r#"export\s*\{{([\s\S]*?)\}}\s*from\s*['"]([^'"]+)['"]\s*;?"#
    ))
    .unwrap()
});
static RE_EXPORT_LOCAL: Lazy<Regex> = Lazy::new(|| Regex::new(r"export\s*\{([\s\S]*?)\}\s*;?").unwrap());
static RE_EXPORT_STAR: Lazy<Regex> = Lazy::new(|| Regex::new(r"export\s*\*\s*from").unwrap());
static RE_SPECIFIER: Lazy<Regex> = Lazy::new(|| {
    Regex::new(&format!(r"^({ID_SRC})(?:\s+as\s+({ID_SRC}))?$")).unwrap()
});
static RE_HAS_DEFAULT: Lazy<Regex> = Lazy::new(|| Regex::new(r"export\s+default").unwrap());

fn json_str(s: &str) -> String {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    format!("\"{escaped}\"")
}

fn split_specifiers(raw: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for piece in raw.split(',') {
        let s = piece.trim();
        if s.is_empty() {
            continue;
        }
        if let Some(m) = RE_SPECIFIER.captures(s) {
            let prop = m.get(1).map(|x| x.as_str()).unwrap_or("").to_string();
            let name = m.get(2).map(|x| x.as_str()).unwrap_or(&prop).to_string();
            out.push((prop, name));
        }
    }
    out
}

/// 把字符串 / 模板串 / 注释里的字符逐个替换为空格（保留换行与总长度）。
pub fn mask_non_code(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while i < n {
        let c = chars[i];
        let c2 = if i + 1 < n { chars[i + 1] } else { '\0' };
        if c == '/' && c2 == '/' {
            out.push(' ');
            out.push(' ');
            i += 2;
            while i < n && chars[i] != '\n' {
                out.push(' ');
                i += 1;
            }
        } else if c == '/' && c2 == '*' {
            out.push(' ');
            out.push(' ');
            i += 2;
            while i < n {
                if chars[i] == '*' && i + 1 < n && chars[i + 1] == '/' {
                    out.push(' ');
                    out.push(' ');
                    i += 2;
                    break;
                }
                out.push(if chars[i] == '\n' { '\n' } else { ' ' });
                i += 1;
            }
        } else if c == '\'' || c == '"' || c == '`' {
            out.push(' ');
            i += 1;
            while i < n {
                let ch = chars[i];
                if ch == '\\' {
                    out.push(' ');
                    i += 1;
                    if i < n {
                        out.push(if chars[i] == '\n' { '\n' } else { ' ' });
                        i += 1;
                    }
                    continue;
                }
                if ch == c {
                    out.push(' ');
                    i += 1;
                    break;
                }
                out.push(if ch == '\n' { '\n' } else { ' ' });
                i += 1;
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn apply_export_classes(code: &str, tail: &mut Vec<String>) -> String {
    let masked = mask_non_code(code);
    let matches: Vec<_> = RE_EXPORT_CLASS_DECL.captures_iter(&masked).collect();
    let mut out = code.to_string();
    for m in matches.iter().rev() {
        let is_default = m.get(3).is_some();
        let name = m.get(5).map(|x| x.as_str());
        // 起始点为 (^|[;}])([ \t]*) 之后，即 match 起点 + group1 + group2 长度。
        let start = m.get(1).map(|x| x.end()).unwrap_or(0)
            + m.get(2).map(|x| x.len()).unwrap_or(0);
        let end = m.get(0).unwrap().end();
        let replacement = match name {
            Some(n) => {
                tail.push(format!(
                    "module.exports[{}] = {n};",
                    json_str(if is_default { "default" } else { n })
                ));
                format!("class {n}")
            }
            None if is_default => "module.exports.default = class".to_string(),
            None => "class".to_string(),
        };
        out.replace_range(start..end, &replacement);
    }
    out
}

/// 把 ESM 源码转换为可在 `(function(module, exports, require, __filename){ ... })` 中执行的 CJS。
/// 不支持 `export * from`，返回 `Err(String)` 由上层降级。
pub fn transform_to_cjs(source: &str, module_name: &str) -> Result<String, String> {
    let has_module = Regex::new(HAS_MODULE_SYNTAX).map(|re| re.is_match(source)).unwrap_or(false)
        || source.contains("export default")
        || (source.contains("export") && RE_EXPORT_CLASS_DECL.is_match(&mask_non_code(source)));
    if !has_module {
        return Ok(source.to_string());
    }
    let mut code = source.to_string();
    let mut tail = Vec::new();
    let mut seq = 0usize;

    code = RE_EXPORT_FROM
        .replace_all(&code, |caps: &regex::Captures| {
            let names = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let spec = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            let tmp = format!("_m{}", { let v = seq; seq += 1; v });
            let mut lines = vec![format!("const {tmp} = require({});", json_str(spec))];
            for (prop, name) in split_specifiers(names) {
                lines.push(format!(
                    "module.exports[{}] = {tmp}[{}];",
                    json_str(&name),
                    json_str(&prop)
                ));
            }
            lines.join("\n")
        })
        .into_owned();

    if RE_EXPORT_STAR.is_match(&code) {
        return Err(format!("不支持的语法 export * from（{module_name}）"));
    }

    code = RE_IMPORT_DEFAULT_NAMED
        .replace_all(&code, |caps: &regex::Captures| {
            let def = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let names = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            let spec = caps.get(3).map(|m| m.as_str()).unwrap_or("");
            let tmp = format!("_m{}", { let v = seq; seq += 1; v });
            let mut lines = vec![
                format!("const {tmp} = require({});", json_str(spec)),
                format!(
                    "const {def} = {tmp} != null && {tmp}.default !== undefined ? {tmp}.default : {tmp};"
                ),
            ];
            for (prop, name) in split_specifiers(names) {
                lines.push(format!("const {name} = {tmp}[{}];", json_str(&prop)));
            }
            lines.join("\n")
        })
        .into_owned();

    code = RE_IMPORT_NS
        .replace_all(&code, |caps: &regex::Captures| {
            let ns = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let spec = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            format!("const {ns} = require({});", json_str(spec))
        })
        .into_owned();

    code = RE_IMPORT_NAMED
        .replace_all(&code, |caps: &regex::Captures| {
            let names = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let spec = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            let tmp = format!("_m{}", { let v = seq; seq += 1; v });
            let mut lines = vec![format!("const {tmp} = require({});", json_str(spec))];
            for (prop, name) in split_specifiers(names) {
                lines.push(format!("const {name} = {tmp}[{}];", json_str(&prop)));
            }
            lines.join("\n")
        })
        .into_owned();

    code = RE_IMPORT_DEFAULT
        .replace_all(&code, |caps: &regex::Captures| {
            let def = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let spec = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            let tmp = format!("_m{}", { let v = seq; seq += 1; v });
            format!(
                "const {tmp} = require({});\nconst {def} = {tmp} != null && {tmp}.default !== undefined ? {tmp}.default : {tmp};",
                json_str(spec)
            )
        })
        .into_owned();

    code = RE_IMPORT_SIDE_EFFECT
        .replace_all(&code, |caps: &regex::Captures| {
            let spec = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            format!("require({});", json_str(spec))
        })
        .into_owned();

    // export class 必须先于通用 export default，避免具名 default class 丢失类名。
    code = apply_export_classes(&code, &mut tail);

    if code.contains("default") {
        let masked = mask_non_code(&code);
        let ranges: Vec<_> = RE_EXPORT_DEFAULT.find_iter(&masked).collect();
        for m in ranges.into_iter().rev() {
            code.replace_range(m.start()..m.end(), "module.exports.default =");
        }
    }

    code = RE_EXPORT_FUNC
        .replace_all(&code, |caps: &regex::Captures| {
            let aw = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let name = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            tail.push(format!("module.exports[{}] = {name};", json_str(name)));
            format!("{aw}function {name}")
        })
        .into_owned();

    code = RE_EXPORT_VAR
        .replace_all(&code, |caps: &regex::Captures| {
            let kw = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let name = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            tail.push(format!("module.exports[{}] = {name};", json_str(name)));
            format!("{kw} {name}")
        })
        .into_owned();

    code = RE_EXPORT_LOCAL
        .replace_all(&code, |caps: &regex::Captures| {
            let names = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            for (prop, name) in split_specifiers(names) {
                tail.push(format!("module.exports[{}] = {prop};", json_str(&name)));
            }
            String::new()
        })
        .into_owned();

    if tail.is_empty() {
        Ok(code)
    } else {
        Ok(format!("{code}\n{}", tail.join("\n")))
    }
}

pub fn handle(q: &Value) -> Value {
    match q.get("action").and_then(Value::as_str).unwrap_or("") {
        "maskNonCode" => json!({ "masked": mask_non_code(q.get("source").and_then(Value::as_str).unwrap_or("")) }),
        "transformToCjs" => {
            let source = q.get("source").and_then(Value::as_str).unwrap_or("");
            let module = q.get("moduleName").and_then(Value::as_str).unwrap_or("");
            match transform_to_cjs(source, module) {
                Ok(code) => json!({ "ok": true, "code": code, "error": "" }),
                Err(e) => json!({ "ok": false, "code": "", "error": e }),
            }
        }
        _ => json!({ "ok": false, "error": "unknown action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_preserves_length_and_newlines() {
        let src = "const s = 'export class Fake';\n/* export default */\nexport class Real {}";
        let m = mask_non_code(src);
        assert_eq!(m.chars().count(), src.chars().count());
        assert!(m.contains("export class Real"));
        assert!(!m.contains("export class Fake"));
        assert_eq!(m.matches('\n').count(), src.matches('\n').count());
    }

    #[test]
    fn transform_imports_and_exports() {
        let src = "import def, { a as b } from 'm1';\nimport * as ns from 'm2';\nexport const x = 1;\nexport default 2;";
        let out = transform_to_cjs(src, "t.js").unwrap();
        assert!(out.contains("const _m0 = require(\"m1\");"));
        assert!(out.contains("const b = _m0[\"a\"];"));
        assert!(out.contains("const ns = require(\"m2\");"));
        assert!(out.contains("module.exports[\"x\"] = x;"));
        assert!(out.contains("module.exports.default = 2;"));
    }

    #[test]
    fn export_class_named_and_anonymous_default() {
        let named = transform_to_cjs("export class Spider {}", "s.js").unwrap();
        assert!(named.contains("class Spider"));
        assert!(named.contains("module.exports[\"Spider\"] = Spider;"));
        let anon = transform_to_cjs("export default class { run() {} }", "s.js").unwrap();
        assert!(anon.contains("module.exports.default = class"));
        let in_string = transform_to_cjs("const tip = 'export class Fake';\nexport class Real {}", "s.js").unwrap();
        assert!(in_string.contains("module.exports[\"Real\"] = Real;"));
        assert!(!in_string.contains("Fake\"] = Fake"));
    }

    #[test]
    fn reject_export_star_and_passthrough_plain() {
        assert!(transform_to_cjs("export * from 'm'", "s.js").is_err());
        assert_eq!(transform_to_cjs("const a = 1;", "s.js").unwrap(), "const a = 1;");
    }
}
