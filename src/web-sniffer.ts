/**
 * 网页嗅探注入脚本与候选解析（对齐上游 `ui/widgets/web_sniffer_scripts.dart`）。
 *
 * 只观察页面实际读取的请求与 DOM 元素，不复制视频、不额外下载，也不把
 * 仅在 WebView 内有效的 `blob:` 交给外部播放器。
 */

export const WEB_SNIFF_HOOK_SCRIPT = String.raw`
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
`;

export const WEB_SNIFF_SCAN_SCRIPT = String.raw`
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
`;

export interface SniffMediaItem {
  url: string;
  mime: string;
  loaded: boolean;
  page: string;
  rank: number;
}

export interface SniffResult {
  ok: boolean;
  media: SniffMediaItem[];
  frames: Array<{ src: string; w: number; h: number }>;
  failed: boolean;
  candidates: Array<{ url: string; mime: string; loaded: boolean }>;
}

function mediaRank(item: { url?: unknown; mime?: unknown; loaded?: unknown }): number {
  const url = String(item.url ?? '').toLowerCase();
  const mime = String(item.mime ?? '').toLowerCase();
  const loaded = item.loaded === true;
  if (mime.includes('mpegurl') || url.includes('.m3u8')) return 0;
  if (mime.includes('dash+xml') || url.includes('.mpd')) return 1;
  return loaded ? 2 : 3;
}

/** 解析扫描脚本返回的 JSON，按清单优先 / 已加载优先排序，过滤 blob: 与重复项。 */
export function parseWebSniffResult(raw: string): SniffResult {
  const empty: SniffResult = { ok: false, media: [], frames: [], failed: false, candidates: [] };
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return empty;
  }
  if (!parsed || typeof parsed !== 'object') return empty;
  const obj = parsed as Record<string, unknown>;
  const media = Array.isArray(obj.media) ? obj.media : [];
  const frames = Array.isArray(obj.frames) ? obj.frames : [];
  const seen = new Set<string>();
  const clean: SniffMediaItem[] = [];
  for (const item of media) {
    if (!item || typeof item !== 'object') continue;
    const m = item as Record<string, unknown>;
    const url = typeof m.url === 'string' ? m.url : '';
    if (!/^https?:\/\//i.test(url) || seen.has(url)) continue;
    seen.add(url);
    clean.push({
      url,
      mime: typeof m.mime === 'string' ? m.mime : '',
      loaded: m.loaded === true,
      page: typeof m.page === 'string' ? m.page : '',
      rank: mediaRank(m),
    });
  }
  clean.sort(
    (a, b) =>
      a.rank - b.rank ||
      Number(b.loaded) - Number(a.loaded) ||
      a.url.localeCompare(b.url),
  );
  return {
    ok: true,
    media: clean,
    frames: frames.filter((f): f is { src: string; w: number; h: number } =>
      !!f && typeof f === 'object' && typeof (f as Record<string, unknown>).src === 'string'),
    failed: obj.failed === true,
    candidates: clean.map((m) => ({ url: m.url, mime: m.mime, loaded: m.loaded })),
  };
}
