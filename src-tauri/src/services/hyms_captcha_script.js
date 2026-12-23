/* 海绵源阿里云滑块验证页注入脚本（对齐上游 lib/ui/widgets/hyms_captcha_dialog.dart::_installScript）。
 * 差异：上游通过原生 WebView JS 桥调 Dart；Tauri 版走自定义 HTTPS 协议
 * https://hyms.localhost/{session,verify}（在 Rust 侧 register_uri_scheme_protocol 实现），
 * 同一 HTTPS 源，无混合内容、无 CORS 拦截、无需 Tauri IPC 权限。
 */
(function () {
  var BRIDGE = 'https://hyms.localhost';

  function ensureButton() {
    try {
      if (document.getElementById('button')) return;
      var root = document.body || document.documentElement;
      if (!root) return;
      var button = document.createElement('button');
      button.id = 'button';
      button.type = 'button';
      button.style.display = 'none';
      root.appendChild(button);
      console.log('[MisaTV] injected #button');
    } catch (e) {
      console.error('[MisaTV] inject #button failed: ' + e);
    }
  }

  // 验证页把 <button id="button"> 注释掉了，阿里云 SDK 找不到按钮会立刻走
  // 空 certifyId 的 fallback；重写 querySelector 同步造一个隐藏按钮。
  function installButtonSelector() {
    try {
      if (window.__hymsButtonSelector) return;
      window.__hymsButtonSelector = true;
      var original = document.querySelector.bind(document);
      document.querySelector = function (selector) {
        if (selector === '#button') {
          var existing = document.getElementById('button');
          if (existing) return existing;
          try {
            var button = document.createElement('button');
            button.id = 'button';
            button.type = 'button';
            button.style.display = 'none';
            (document.body || document.documentElement).appendChild(button);
            return button;
          } catch (e) {
            return null;
          }
        }
        return original(selector);
      };
    } catch (e) {}
  }

  function logNet(url, status, body) {
    try {
      var u = String(url || '');
      if (!/captcha-open|aliyuncs|cloudauth|alicdn/i.test(u)) return;
      console.log('[MisaTV] net ' + status + ' ' + u.split('?')[0] +
        ' body=' + String(body || '').slice(0, 400));
    } catch (e) {}
  }

  function installNetLogger() {
    try {
      if (window.__hymsNetLogger) return;
      window.__hymsNetLogger = true;
      var origFetch = window.fetch;
      if (typeof origFetch === 'function') {
        window.fetch = function () {
          var url = typeof arguments[0] === 'string' ? arguments[0] :
            (arguments[0] && arguments[0].url) || '';
          return origFetch.apply(this, arguments).then(function (res) {
            try {
              res.clone().text().then(function (text) { logNet(url, res.status, text); });
            } catch (e) {}
            return res;
          });
        };
      }
      var origOpen = XMLHttpRequest.prototype.open;
      var origSend = XMLHttpRequest.prototype.send;
      XMLHttpRequest.prototype.open = function (method, url) {
        this.__hymsUrl = url;
        return origOpen.apply(this, arguments);
      };
      XMLHttpRequest.prototype.send = function (body) {
        var xhr = this;
        xhr.addEventListener('load', function () {
          logNet(xhr.__hymsUrl, xhr.status, xhr.responseText);
        });
        xhr.addEventListener('error', function () {
          logNet(xhr.__hymsUrl, 0, 'network error');
        });
        return origSend.apply(this, arguments);
      };
    } catch (e) {}
  }

  // 阿里云验证码默认约 10 秒自动走 fallback；延长超时并关闭自动刷新。
  function installInitConfigPatch() {
    try {
      if (window.__hymsInitPatched) return;
      window.__hymsInitPatched = true;
      var wrapped = null;
      Object.defineProperty(window, 'initAliyunCaptcha', {
        configurable: true,
        enumerable: true,
        get: function () { return wrapped; },
        set: function (fn) {
          if (typeof fn !== 'function') { wrapped = fn; return; }
          wrapped = function (config) {
            try {
              config = config || {};
              config.timeout = 60000;
              config.autoRefresh = true;
            } catch (e) {}
            return fn(config);
          };
        }
      });
    } catch (e) {}
  }

  var fallbackGuard = function (e) {
    if (e && e.preventDefault) e.preventDefault();
    console.log('[MisaTV] captcha fallback blocked');
  };

  function guardFallback() {
    try {
      var button = document.getElementById('button');
      if (button && button.onclick !== fallbackGuard) button.onclick = fallbackGuard;
    } catch (e) {}
  }

  function send(data) {
    var payload = Object.assign({}, data || {}, { cookie: document.cookie || '' });
    return fetch(BRIDGE + '/session', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload),
    }).catch(function (e) {
      console.error('[MisaTV] session bridge error: ' + e);
    });
  }

  function nativeVerify(data) {
    return fetch(BRIDGE + '/verify', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(data || {}),
    }).then(function (r) { return r.json(); })
      .then(function (j) { return !!(j && j.captchaVerifyResult); })
      .catch(function (e) {
        console.error('[MisaTV] native verify error: ' + e);
        return false;
      });
  }

  function deviceToken() {
    try {
      var um = window.z_um || window.um;
      if (!um || typeof um.getToken !== 'function') return '';
      var token = um.getToken();
      return typeof token === 'string' ? token : '';
    } catch (e) { return ''; }
  }

  function deviceState() {
    try {
      var um = window.z_um || window.um;
      if (!um) return 'none';
      if (typeof um.getToken !== 'function') return 'no-getToken';
      return 'len=' + String(um.getToken() || '').length;
    } catch (e) { return 'err'; }
  }

  // 阿里云设备指纹异步初始化；回调过早时 captchaVerifyParam 没有 deviceToken 必失败。
  function withDeviceToken(data) {
    if (data && data.deviceToken) return Promise.resolve(data);
    return new Promise(function (resolve) {
      var tries = 0;
      var timer = setInterval(function () {
        var token = deviceToken();
        if (token) {
          clearInterval(timer);
          data = data || {};
          data.deviceToken = token;
          resolve(data);
        } else if (++tries >= 20) {
          clearInterval(timer);
          resolve(data);
        }
      }, 500);
    });
  }

  function resultFor(ok) {
    var result = { captchaResult: ok, bizResult: true };
    return {
      captchaResult: ok,
      bizResult: true,
      then: function (resolve, reject) { return Promise.resolve(result).then(resolve, reject); },
      catch: function (reject) { return Promise.resolve(result).catch(reject); },
      finally: function (fn) { return Promise.resolve(result).finally(fn); }
    };
  }

  function isDoV2(opts) {
    return !!opts && typeof opts.url === 'string' &&
      opts.url.indexOf('/api/check/do_v2') >= 0;
  }

  function handleDoV2(opts) {
    var data = opts.data;
    if (typeof data === 'string') {
      try { data = JSON.parse(data); } catch (e) {}
    }
    var promise = withDeviceToken(data).then(function (payload) {
      return nativeVerify(payload);
    }).then(function (ok) {
      ok = !!ok;
      if (opts && typeof opts.success === 'function') {
        try { opts.success({ captchaVerifyResult: ok }); } catch (e) {}
      }
      if (opts && typeof opts.complete === 'function') {
        try { opts.complete(); } catch (e) {}
      }
      return ok;
    }).catch(function (e) {
      console.error('[MisaTV] native verify failed: ' + e);
      return false;
    });
    return {
      then: function (resolve, reject) {
        promise.then(function (ok) { resolve(resultFor(ok)); }, reject);
      },
      catch: function (reject) { promise.catch(reject); },
      finally: function (fn) { promise.finally(fn); }
    };
  }

  function stubElement() {
    return {
      hide: function () { return this; },
      show: function () { return this; },
      css: function () { return this; },
      html: function () { return this; },
      on: function () { return this; }
    };
  }

  function installStub() {
    if (window.$ && window.$.__hymsNativeStub) return;
    if (window.jQuery) return;
    var stub = function () { return stubElement(); };
    stub.__hymsNativeStub = true;
    stub.ajax = function (opts) {
      if (isDoV2(opts)) return handleDoV2(opts);
      return { status: 0, responseJSON: null };
    };
    window.$ = stub;
    window.jQuery = stub;
  }

  function patchJquery() {
    var jq = window.jQuery;
    if (!jq || typeof jq.ajax !== 'function' || jq.__hymsNativeStub) return;
    if (jq.ajax.__hymsPatched) return;
    var original = jq.ajax;
    function wrapped(opts) {
      if (isDoV2(opts)) return handleDoV2(opts);
      return original.apply(this, arguments);
    }
    wrapped.__hymsPatched = true;
    jq.ajax = wrapped;
  }

  var deviceLogged = false;
  function tick() {
    ensureButton();
    guardFallback();
    patchJquery();
    installStub();
    if (!deviceLogged && (window.z_um || window.um)) {
      deviceLogged = true;
      console.log('[MisaTV] device ready ' + deviceState());
    }
  }

  window.__hymsInstall = function () {
    if (window.__hymsBridgeInstalled) return;
    window.__hymsBridgeInstalled = true;
    window.SlideVerifyJsInterface = { getSlideVerifyData: send };
    installInitConfigPatch();
    installButtonSelector();
    installNetLogger();
    tick();
    if (window.__hymsTimer) return;
    var tries = 0;
    window.__hymsTimer = setInterval(function () {
      tick();
      if (++tries > 600) { clearInterval(window.__hymsTimer); window.__hymsTimer = 0; }
    }, 50);
  };
  window.__hymsInstall();
})();
