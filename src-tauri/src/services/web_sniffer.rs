//! 网页嗅探注入脚本与候选解析（对齐上游 `ui/widgets/web_sniffer_scripts.dart`）。
//!
//! 只观察页面实际读取的请求与 DOM 元素，不复制视频、不额外下载，也不把
//! 仅在 WebView 内有效的 `blob:` 交给外部播放器。

use serde_json::{json, Value};

/// 页面启动时注入：记录 XHR / fetch 的媒体响应，识别无后缀 `#EXTM3U` 清单。
pub const WEB_SNIFF_HOOK_SCRIPT: &str = r#"
(function () {
  if (window.__misatvSniff) return;
  var hits = window.__misatvSniff = new Map();
  function record(url, mime, text) {
    if (!url || !/^https?:/i.test(url)) return;
    if (text instanceof ArrayBuffer && text.byteLength >= 7) {
      text = new TextDecoder().decode(new Uint8Array(text, 0, Math.min(64, text.byteLength)));
    }
    if (typeof text === 'string' && /^\s*#EXTM3U\b/.test(text.slice(0, 64))) {
      mime = 'application/vnd.apple.mpegurl';
    }
    if (!/mpegurl|dash\+xml|^video\/(mp4|webm|x-flv|quicktime|x-matroska)/i.test(mime) &&
        !/\.(m3u8|mpd|mp4|flv|m4v|mov|webm|mkv)([?#]|$)/i.test(url)) return;
    if (!hits.has(url) && hits.size >= 100) hits.delete(hits.keys().next().value);
    hits.set(url, mime || '');
  }
  try {
    var open = XMLHttpRequest.prototype.open;
    XMLHttpRequest.prototype.open = function (method) {
      var result = open.apply(this, arguments);
      if (String(method).toUpperCase() === 'GET') {
        this.addEventListener('load', function () {
          try {
            if (this.status < 200 || this.status >= 300) return;
            record(this.responseURL, this.getResponseHeader('Content-Type'), this.response);
          } catch (_) {}
        }, {once:true});
      }
      return result;
    };
  } catch (_) {}
  try {
    var fetch = window.fetch;
    if (fetch) {
      window.fetch = function (input, init) {
        var result = fetch.apply(this, arguments);
        var method = (init && init.method) || (input && input.method) || 'GET';
        if (String(method).toUpperCase() === 'GET') {
          result.then(function (r) {
            if (!r.ok) return;
            var mime = r.headers.get('Content-Type') || '';
            record(r.url, mime);
            ['text', 'arrayBuffer'].forEach(function (key) {
              var read = r[key];
              if (typeof read !== 'function') return;
              r[key] = function () {
                var body = read.apply(this, arguments);
                body.then(function (s) { record(r.url, mime, s); }).catch(function () {});
                return body;
              };
            });
          }).catch(function () {});
        }
        return result;
      };
    }
  } catch (_) {}
})();
"#;

/// 页面扫描：读取 video/audio/source/iframe/performance 资源与嗅探命中。
pub const WEB_SNIFF_SCAN_SCRIPT: &str = r#"
(function () {
  var media = [], frames = [], seen = new Set();
  function scan(w, depth) {
    var d = w.document, page = w.location.href;
    function add(raw, mime, loaded) {
      if (!raw || typeof raw !== 'string' || media.length >= 100) return;
      var u;
      try { u = new URL(raw, d.baseURI); } catch (_) { return; }
      if (!/^https?:$/.test(u.protocol) || seen.has(u.href)) return;
      if (!loaded && !mime && !/\.(m3u8|mpd|mp4|flv|m4v|mov|webm|mkv)$/i.test(u.pathname)) return;
      seen.add(u.href);
      media.push({url:u.href, mime:mime || '', loaded:!!loaded, page:page});
    }
    d.querySelectorAll('video,audio').forEach(function (v) {
      if (!v.error) add(v.currentSrc || v.src, '', v.tagName === 'VIDEO' && v.readyState >= 1);
      try {
        v.muted = true;
        if (v.paused) {
          var p = v.play();
          if (p && p.catch) p.catch(function () {});
        }
      } catch (_) {}
    });
    try {
      if (w.__misatvSniff) w.__misatvSniff.forEach(function (mime, url) {
        add(url, mime);
      });
      w.performance.getEntriesByType('resource').forEach(function (e) {
        if (e.responseStatus >= 400 || !/\.(m3u8|mpd|mp4|flv|m4v|mov|webm|mkv)([?#]|$)/i.test(e.name)) return;
        add(e.name);
      });
    } catch (_) {}
    d.querySelectorAll('video source,audio source,embed,object,meta[property="og:video"],meta[property="og:video:url"]').forEach(function (s) {
      add(s.src || s.getAttribute('data') || s.getAttribute('content'));
    });
    d.querySelectorAll('iframe').forEach(function (f) {
      var src = f.src || f.getAttribute('data-src');
      if (src && !depth) {
        var r = f.getBoundingClientRect();
        frames.push({src:src, w:Math.round(r.width), h:Math.round(r.height)});
      }
      try { if (depth < 2 && f.contentDocument) scan(f.contentWindow, depth+1); } catch (_) {}
    });
    if (!media.length && d.documentElement) {
      var html = d.documentElement.innerHTML;
      var urls = html.match(/https?:\/\/[^"'\s<>?]+\.(?:m3u8|mpd|mp4|flv|webm)(?:\?[^"'\s<>]*)?(?=["'\s<>]|$)/gi) || [];
      urls.slice(0, 30).forEach(function (url) { add(url.replace(/&amp;/g, '&')); });
    }
  }
  scan(window, 0);
  var text = document.body ? (document.body.innerText || '') : '';
  var failed = /视频加载失败|资源未同步|播放失败|无法播放|not found/i.test(text);
  return JSON.stringify({media:media, frames:frames, failed:failed});
})();
"#;

fn is_http_media(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

fn media_rank(item: &Value) -> u8 {
    let url = item.get("url").and_then(Value::as_str).unwrap_or("").to_lowercase();
    let mime = item.get("mime").and_then(Value::as_str).unwrap_or("").to_lowercase();
    let loaded = item.get("loaded").and_then(Value::as_bool).unwrap_or(false);
    if mime.contains("mpegurl") || url.contains(".m3u8") {
        0
    } else if mime.contains("dash+xml") || url.contains(".mpd") {
        1
    } else if loaded {
        2
    } else {
        3
    }
}

/// 解析扫描脚本返回的 JSON，规范化并按清单优先 / 已加载优先排序。
pub fn parse_sniff_result(raw: &str) -> Value {
    let Ok(parsed) = serde_json::from_str::<Value>(raw) else {
        return json!({"ok": false, "media": [], "frames": [], "failed": false, "candidates": []});
    };
    let media = parsed.get("media").and_then(Value::as_array).cloned().unwrap_or_default();
    let frames = parsed.get("frames").and_then(Value::as_array).cloned().unwrap_or_default();
    let failed = parsed.get("failed").and_then(Value::as_bool).unwrap_or(false);
    let mut seen = std::collections::BTreeSet::new();
    let mut clean = Vec::new();
    for item in media {
        let Some(url) = item.get("url").and_then(Value::as_str) else { continue };
        if !is_http_media(url) || !seen.insert(url.to_string()) {
            continue;
        }
        clean.push(json!({
            "url": url,
            "mime": item.get("mime").and_then(Value::as_str).unwrap_or(""),
            "loaded": item.get("loaded").and_then(Value::as_bool).unwrap_or(false),
            "page": item.get("page").and_then(Value::as_str).unwrap_or(""),
            "rank": media_rank(&item),
        }));
    }
    clean.sort_by(|a, b| {
        a["rank"].as_u64().cmp(&b["rank"].as_u64())
            .then_with(|| b["loaded"].as_bool().cmp(&a["loaded"].as_bool()))
            .then_with(|| a["url"].as_str().cmp(&b["url"].as_str()))
    });
    let candidates: Vec<Value> = clean
        .iter()
        .map(|m| json!({"url": m["url"].clone(), "mime": m["mime"].clone(), "loaded": m["loaded"].clone()}))
        .collect();
    json!({"ok": true, "media": clean, "frames": frames, "failed": failed, "candidates": candidates})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_follow_upstream_contract() {
        assert!(WEB_SNIFF_HOOK_SCRIPT.contains("#EXTM3U"));
        assert!(WEB_SNIFF_HOOK_SCRIPT.contains("__misatvSniff"));
        assert!(WEB_SNIFF_SCAN_SCRIPT.contains("og:video"));
        assert!(WEB_SNIFF_SCAN_SCRIPT.contains("responseStatus"));
        assert!(WEB_SNIFF_SCAN_SCRIPT.contains("视频加载失败"));
    }

    #[test]
    fn parses_and_ranks_manifest_first() {
        let raw = r#"{"media":[
            {"url":"https://x/v.mp4","mime":"video/mp4","loaded":true},
            {"url":"https://x/live.m3u8","mime":"text/plain","loaded":false},
            {"url":"blob:https://x/123","mime":"video/mp4","loaded":true},
            {"url":"https://x/v.mp4","mime":"video/mp4","loaded":true}
        ],"frames":[{"src":"https://x/embed","w":640,"h":360}],"failed":true}"#;
        let r = parse_sniff_result(raw);
        assert_eq!(r["ok"], true);
        assert_eq!(r["failed"], true);
        assert_eq!(r["media"].as_array().unwrap().len(), 2);
        assert_eq!(r["candidates"][0]["url"], "https://x/live.m3u8");
        assert_eq!(r["frames"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn invalid_json_is_safe() {
        let r = parse_sniff_result("not json");
        assert_eq!(r["ok"], false);
        assert_eq!(r["candidates"], json!([]));
    }
}
