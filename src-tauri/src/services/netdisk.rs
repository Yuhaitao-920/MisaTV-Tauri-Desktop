use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use qrcode::render::svg;
use qrcode::QrCode;
use reqwest::header::{COOKIE, REFERER, SET_COOKIE, USER_AGENT};

/// 网盘扫码登录统一模型。
///
/// 与上游 MisaTV 对齐：内置服务商预设 + 阿里云盘应用内真扫码 + 其余网盘
/// Cookie 导入 + 夸克/UC 分享免转存取链。项目本身不内置任何网盘凭据。
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
(KHTML, like Gecko) Chrome/126.0.6478.61 Safari/537.36";
const QUARK_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
(KHTML, like Gecko) quark-cloud-drive/2.5.20 Chrome/100.0.4896.160 Electron/18.3.5.4-b478491100 \
Safari/537.36 Channel/pckk_other_ch";

fn http() -> Result<reqwest::Client, String> {
    crate::services::proxy::client_builder()
        .timeout(std::time::Duration::from_secs(25))
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// 公共数据结构
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QrSession {
    pub provider: String,
    #[serde(default)]
    pub qr_url: String,
    #[serde(default)]
    pub qr_data_url: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub expires_in: i64,
    /// 登录方式：aliyunQr（应用内真扫码）| custom（自定义接口）
    #[serde(default)]
    pub login_kind: String,
    #[serde(default)]
    pub tip: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetdiskConfig {
    pub provider: String,
    /// 自定义二维码接口（provider=custom 时使用）
    #[serde(default)]
    pub qr_endpoint: String,
    /// 自定义轮询接口（provider=custom 时使用）
    #[serde(default)]
    pub poll_endpoint: String,
    #[serde(default)]
    pub user_agent: String,
}

/// 内置服务商信息，对齐上游 drive_login_types.dart。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
    /// 网页登录地址（Cookie 导入方式用系统浏览器打开）
    pub login_url: String,
    /// 登录方式：qr=应用内扫码，cookie=浏览器登录后导入 Cookie，both=两者皆可
    pub login_kind: String,
    /// 是否支持分享免转存取链
    pub direct: bool,
    pub note: String,
}

/// 免转存解析出的文件（只做直链，绝不转存）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareFile {
    pub name: String,
    pub fid: String,
    pub size: u64,
    pub is_dir: bool,
    #[serde(default)]
    pub download_url: String,
    /// 直链防盗链请求头（如百度网盘 dlink 需带网盘客户端 UA/Referer）。
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
}

// ---------------------------------------------------------------------------
// 内置服务商预设（对齐上游 driveProviderNames / driveWebLoginProviders）
// ---------------------------------------------------------------------------

pub fn providers() -> Vec<ProviderInfo> {
    vec![
        ProviderInfo {
            id: "aliyun".into(),
            name: "阿里云盘".into(),
            login_url: "https://www.aliyundrive.com/".into(),
            login_kind: "qr".into(),
            direct: false,
            note: "应用内扫码，自动获取 token".into(),
        },
        ProviderInfo {
            id: "quark".into(),
            name: "夸克网盘".into(),
            login_url: "https://pan.quark.cn/".into(),
            login_kind: "both".into(),
            direct: true,
            note: "应用内扫码登录（CAS），也可导入 Cookie；支持分享直链".into(),
        },
        ProviderInfo {
            id: "uc".into(),
            name: "UC 网盘".into(),
            login_url: "https://drive.uc.cn/".into(),
            login_kind: "cookie".into(),
            direct: true,
            note: "内嵌官方网页扫码登录（UC App 扫码），也可导入 Cookie；支持分享直链".into(),
        },
        ProviderInfo {
            id: "baidu".into(),
            name: "百度网盘".into(),
            login_url: "https://pan.baidu.com/".into(),
            login_kind: "cookie".into(),
            direct: false,
            note: "浏览器登录后导入 Cookie".into(),
        },
        ProviderInfo {
            id: "115".into(),
            name: "115 网盘".into(),
            login_url: "https://115.com/".into(),
            login_kind: "cookie".into(),
            direct: false,
            note: "浏览器登录后导入 Cookie".into(),
        },
        ProviderInfo {
            id: "bili".into(),
            name: "哔哩哔哩".into(),
            login_url: "https://www.bilibili.com/".into(),
            login_kind: "cookie".into(),
            direct: false,
            note: "可选增强：导入 Cookie 以解锁高画质".into(),
        },
        ProviderInfo {
            id: "thunder".into(),
            name: "迅雷云盘".into(),
            login_url: "https://pan.xunlei.com/".into(),
            login_kind: "cookie".into(),
            direct: false,
            note: "浏览器登录后导入 Cookie".into(),
        },
        ProviderInfo {
            id: "guangya".into(),
            name: "光鸭云盘".into(),
            login_url: "https://www.guangyapan.com/home/".into(),
            login_kind: "cookie".into(),
            direct: true,
            note: "分享链接免登录游客解析；登录态可导入 Cookie".into(),
        },
        // 以下为 wex/PanConfig 配置中心支持的网盘（对齐上游 driveProviderNames），
        // 本机不内置扫码，只做 Cookie 导入；凭据经 sync_drive 写入壳的 preferences。
        ProviderInfo {
            id: "pan189".into(),
            name: "天翼云盘".into(),
            login_url: "https://cloud.189.cn/".into(),
            login_kind: "cookie".into(),
            direct: false,
            note: "浏览器登录后导入 Cookie".into(),
        },
        ProviderInfo {
            id: "pan123".into(),
            name: "123 云盘".into(),
            login_url: "https://www.123pan.com/".into(),
            login_kind: "cookie".into(),
            direct: false,
            note: "浏览器登录后导入 Cookie".into(),
        },
        ProviderInfo {
            id: "pan139".into(),
            name: "移动云盘".into(),
            login_url: "https://yun.139.com/".into(),
            login_kind: "cookie".into(),
            direct: false,
            note: "浏览器登录后导入 Cookie".into(),
        },
        ProviderInfo {
            id: "pan1me".into(),
            name: "一号盘".into(),
            login_url: "https://www.1me.com/".into(),
            login_kind: "cookie".into(),
            direct: false,
            note: "浏览器登录后导入 Cookie".into(),
        },
        ProviderInfo {
            id: "panlian".into(),
            name: "盘链".into(),
            login_url: "https://www.panlink.cn/".into(),
            login_kind: "cookie".into(),
            direct: false,
            note: "浏览器登录后导入 Cookie".into(),
        },
        ProviderInfo {
            id: "guanying".into(),
            name: "挂载直链".into(),
            login_url: "".into(),
            login_kind: "cookie".into(),
            direct: true,
            note: "直链挂载，无需登录或导入 Cookie".into(),
        },
        ProviderInfo {
            id: "woniu".into(),
            name: "蜗牛 4K".into(),
            login_url: "https://www.woniu4k.com/".into(),
            login_kind: "cookie".into(),
            direct: false,
            note: "浏览器登录后导入 Cookie".into(),
        },
    ]
}

pub fn provider_name(id: &str) -> String {
    providers()
        .into_iter()
        .find(|p| p.id == id)
        .map(|p| p.name)
        .unwrap_or_else(|| id.to_string())
}

// ---------------------------------------------------------------------------
// 真二维码：用 qrcode crate 生成可扫描的 SVG data URL
// ---------------------------------------------------------------------------

fn qr_data_url(content: &str) -> String {
    if content.is_empty() {
        return String::new();
    }
    let code = match QrCode::new(content.as_bytes()) {
        Ok(c) => c,
        Err(_) => return String::new(),
    };
    let rendered = code
        .render::<svg::Color>()
        .min_dimensions(240, 240)
        .dark_color(svg::Color("#111827"))
        .light_color(svg::Color("#ffffff"))
        .build();
    format!(
        "data:image/svg+xml;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(rendered.as_bytes())
    )
}

// ---------------------------------------------------------------------------
// 阿里云盘应用内扫码（passport.aliyundrive.com）
// ---------------------------------------------------------------------------

const ALI_GENERATE: &str = "https://passport.aliyundrive.com/newlogin/qrcode/generate.do?\
appName=aliyun_drive&fromSite=52&appEntrance=web&isMobile=false&lang=zh_CN&\
returnUrl=&bizParams=&_bx-v=2.0.31";
const ALI_QUERY: &str = "https://passport.aliyundrive.com/newlogin/qrcode/query.do?\
appName=aliyun_drive&fromSite=52&_bx-v=2.0.31";

async fn aliyun_session() -> Result<QrSession, String> {
    let resp = http()?
        .get(ALI_GENERATE)
        .header("User-Agent", UA)
        .send()
        .await
        .map_err(|e| format!("获取阿里云盘二维码失败: {e}"))?;
    let value: Value = resp
        .json()
        .await
        .map_err(|e| format!("二维码响应不是 JSON: {e}"))?;
    let data = &value["content"]["data"];
    let content = data["codeContent"].as_str().unwrap_or("").to_string();
    let ck = data["ck"].as_str().unwrap_or("").to_string();
    let t = data["t"].as_str().unwrap_or("").to_string();
    if content.is_empty() || ck.is_empty() || t.is_empty() {
        return Err(format!("阿里云盘二维码响应缺少字段: {value}"));
    }
    let expires_in = data["expiresIn"].as_i64().unwrap_or(180);
    Ok(QrSession {
        provider: "aliyun".into(),
        qr_url: content.clone(),
        qr_data_url: qr_data_url(&content),
        // state 同时携带 ck 与 t，供轮询使用
        state: format!("{ck}::{t}"),
        expires_in,
        login_kind: "aliyunQr".into(),
        tip: "请用阿里云盘 App 扫码".into(),
    })
}

async fn aliyun_token(refresh_token: &str) -> Result<String, String> {
    let resp = http()?
        .post("https://api.aliyundrive.com/v2/account/token")
        .header("User-Agent", UA)
        .json(&json!({
            "grant_type": "refresh_token",
            "refresh_token": refresh_token,
        }))
        .send()
        .await
        .map_err(|e| format!("换取 accessToken 失败: {e}"))?;
    let value: Value = resp.json().await.map_err(|e| e.to_string())?;
    value["access_token"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| format!("换取 accessToken 失败: {value}"))
}

fn ali_tip(status: &str) -> &'static str {
    match status {
        "NEW" => "请用阿里云盘 App 扫码",
        "SCANED" => "已扫描，请在手机上确认",
        "EXPIRED" => "二维码已过期",
        "CANCELED" => "已取消",
        "CONFIRMED" => "登录成功",
        _ => "等待扫码",
    }
}

async fn aliyun_poll(state: &str) -> Result<Value, String> {
    let (ck, t) = state
        .split_once("::")
        .ok_or_else(|| "扫码会话无效".to_string())?;
    let body = format!(
        "t={t}&ck={ck}&appName=aliyun_drive&appEntrance=web&isMobile=false&lang=zh_CN&\
returnUrl=&fromSite=52&bizParams=&navlanguage=zh-CN&navPlatform=MacIntel"
    );
    let resp = http()?
        .post(ALI_QUERY)
        .header("User-Agent", UA)
        .header("Content-Type", "application/x-www-form-urlencoded; charset=UTF-8")
        .body(body)
        .send()
        .await
        .map_err(|e| format!("轮询扫码状态失败: {e}"))?;
    let value: Value = resp.json().await.map_err(|e| e.to_string())?;
    let data = value["content"]["data"].clone();
    let status = data["qrCodeStatus"].as_str().unwrap_or("").to_string();

    let mut result = json!({
        "status": status,
        "tip": ali_tip(&status),
    });

    if status == "CONFIRMED" {
        if let Some(biz_ext) = data["bizExt"].as_str() {
            let decoded = base64::engine::general_purpose::STANDARD
                .decode(biz_ext)
                .map_err(|e| format!("解析登录信息失败: {e}"))?;
            let biz: Value = serde_json::from_slice(&decoded)
                .map_err(|e| format!("登录信息不是 JSON: {e}"))?;
            let login = &biz["pds_login_result"];
            let refresh = login["refreshToken"].as_str().unwrap_or("").to_string();
            let nickname = login["nickName"].as_str().unwrap_or("").to_string();
            let avatar = login["avatar"].as_str().unwrap_or("").to_string();
            let access = aliyun_token(&refresh).await.unwrap_or_default();
            result["account"] = json!({
                "provider": "aliyun",
                "session": refresh,
                "token": access,
                "cookie": "",
                "nickname": nickname,
                "avatar": avatar,
            });
        }
    }
    Ok(result)
}

// ---------------------------------------------------------------------------
// 自定义接口（provider=custom，兼容旧版使用者自带接口）
// ---------------------------------------------------------------------------

async fn custom_session(config: &NetdiskConfig) -> Result<QrSession, String> {
    if config.qr_endpoint.is_empty() {
        return Err("未配置二维码接口".to_string());
    }
    let ua = if config.user_agent.is_empty() { UA } else { &config.user_agent };
    let resp = http()?
        .get(&config.qr_endpoint)
        .header("User-Agent", ua)
        .send()
        .await
        .map_err(|e| format!("获取二维码失败: {e}"))?;
    let value: Value = resp
        .json()
        .await
        .map_err(|e| format!("二维码响应不是 JSON: {e}"))?;
    let content = value
        .get("url")
        .and_then(|v| v.as_str())
        .or_else(|| value.get("qrUrl").and_then(|v| v.as_str()))
        .or_else(|| value.get("codeContent").and_then(|v| v.as_str()))
        .unwrap_or("");
    let state = value
        .get("state")
        .and_then(|v| v.as_str())
        .or_else(|| value.get("ck").and_then(|v| v.as_str()))
        .unwrap_or("")
        .to_string();
    let expires_in = value.get("expiresIn").and_then(|v| v.as_i64()).unwrap_or(180);

    // 服务端若直接返回图片 data URL / http 图片则优先使用，否则本地绘制真二维码
    let qr_data_url = value
        .get("qrDataUrl")
        .and_then(|v| v.as_str())
        .filter(|s| s.starts_with("data:image") || s.starts_with("http"))
        .map(|s| s.to_string())
        .unwrap_or_else(|| qr_data_url(content));

    Ok(QrSession {
        provider: config.provider.clone(),
        qr_url: content.to_string(),
        qr_data_url,
        state,
        expires_in,
        login_kind: "custom".into(),
        tip: "请扫描二维码".into(),
    })
}

async fn custom_poll(config: &NetdiskConfig, state: &str) -> Result<Value, String> {
    if config.poll_endpoint.is_empty() {
        return Err("未配置轮询接口".to_string());
    }
    let ua = if config.user_agent.is_empty() { UA } else { &config.user_agent };
    let url = if config.poll_endpoint.contains('?') {
        format!("{}&state={}", config.poll_endpoint, state)
    } else {
        format!("{}?state={}", config.poll_endpoint, state)
    };
    let resp = http()?
        .get(&url)
        .header("User-Agent", ua)
        .send()
        .await
        .map_err(|e| format!("轮询失败: {e}"))?;
    resp.json::<Value>().await.map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// 夸克 / UC 应用内真扫码（1:1 移植上游 alist_quark_uc_qr_login.go + 其单测协议）
//
// 流程：打开夸克首页取 host-only CSRF(ctoken) → uop.quark.cn 申请 CAS token →
// 本地生成二维码；轮询票据，确认后用一次性 service_ticket 换 __pus/__puus Cookie。
// 关键契约（上游单测钉死）：
//   · 每个 CAS 请求带唯一 UUIDv4 request_id；
//   · ctoken 只发 pan 域，绝不泄漏到 uop 域；.quark.cn 域 session cookie 才共享；
//   · exchange 带 X-CSRF-Token: ctoken + session，换回 __puus；
//   · 补发 __puus 时只带 auth cookie（不含 ctoken）。
// 会话保存在内存表（state = session id），带过期与轮询节流，不向前端泄露 token。
// 夸克与 UC 同属阿里 CAS 体系，共用本流程。
// ---------------------------------------------------------------------------

const QUARK_CAS_HOME: &str = "https://pan.quark.cn/";
const QUARK_CAS_TOKEN_URL: &str = "https://uop.quark.cn/cas/ajax/getTokenForQrcodeLogin";
const QUARK_CAS_TICKET_URL: &str = "https://uop.quark.cn/cas/ajax/getServiceTicketByQrcodeToken";
const QUARK_CAS_EXCHANGE_URL: &str = "https://pan.quark.cn/account/info";
const QUARK_CAS_SCAN_URL: &str = "https://su.quark.cn/4_eMHBJ";
const QUARK_CAS_CONFIG_URL: &str = "https://drive.quark.cn/1/clouddrive/config";
const QUARK_CAS_LIST_URL: &str = "https://drive-pc.quark.cn/1/clouddrive/file/sort";
const QUARK_CAS_CLIENT_ID: &str = "532";
const QUARK_CAS_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 \
(KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const QUARK_LIST_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
(KHTML, like Gecko) Chrome/87.0.4280.88 Safari/537.36";
const QUARK_AUTH_COOKIES: [&str; 6] = ["__pus", "__puus", "__kp", "__kps", "__ktd", "__uid"];
const CAS_DURATION: Duration = Duration::from_secs(180);
const CAS_POLL_DELAY: Duration = Duration::from_secs(2);
const CAS_SAVE_WINDOW: Duration = Duration::from_secs(300);

#[derive(Clone)]
struct QuarkQrSession {
    /// `.quark.cn` 域共享 Cookie（session、换票下发的 __pus/__puus 等），会发到所有子域。
    shared: BTreeMap<String, String>,
    /// pan.quark.cn 的 host-only CSRF Cookie，只发 pan 域；不进 shared。
    ctoken: String,
    token: String,
    provider: String,
    expires_at: Instant,
    next_poll: Instant,
    cookie: String,
}

static CAS_SESSIONS: OnceLock<Mutex<HashMap<String, QuarkQrSession>>> = OnceLock::new();
static CAS_SEQ: AtomicU64 = AtomicU64::new(1);

fn cas_sessions() -> &'static Mutex<HashMap<String, QuarkQrSession>> {
    CAS_SESSIONS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 合法 UUIDv4（版本位=4，变体位=8/9/a/b），不依赖 uuid crate。
fn cas_uuid_v4() -> String {
    let n = CAS_SEQ.fetch_add(1, Ordering::Relaxed) as u128;
    let t = Instant::now().elapsed().as_nanos() as u128;
    let mut v = t ^ n.wrapping_mul(0x9E3779B97F4A7C15);
    v ^= v >> 33;
    v ^= v << 17;
    v ^= v >> 29;
    let mut b = v.to_le_bytes();
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
    )
}

fn cas_session_id() -> String {
    format!("q{}", cas_uuid_v4())
}

/// 不跟随重定向的隔离 client（对齐上游 CheckRedirect: ErrUseLastResponse）。
fn cas_client(keep_alive: bool) -> Result<reqwest::blocking::Client, String> {
    let mut b = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(12))
        .danger_accept_invalid_certs(true)
        .redirect(reqwest::redirect::Policy::none());
    if !keep_alive {
        b = b.pool_max_idle_per_host(0);
    }
    b.build().map_err(|e| e.to_string())
}

fn cas_join(pairs: &BTreeMap<String, String>) -> String {
    pairs
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("; ")
}

/// 吸收 Set-Cookie：只收 `.quark.cn` 域 Cookie 进 shared；返回本次看到的 host-only ctoken。
fn cas_absorb(shared: &mut BTreeMap<String, String>, resp: &reqwest::blocking::Response) -> Option<String> {
    let mut ctoken = None;
    for v in resp.headers().get_all(SET_COOKIE).iter().filter_map(|v| v.to_str().ok()) {
        let pair = match v.split(';').next() {
            Some(p) => p.trim(),
            None => continue,
        };
        let (k, val) = match pair.split_once('=') {
            Some(kv) => kv,
            None => continue,
        };
        let (k, val) = (k.trim(), val.trim());
        let lower = v.to_ascii_lowercase();
        let deleted = val.is_empty() || lower.contains("max-age=0");
        let has_domain = lower.contains("domain=");
        if k == "ctoken" && !has_domain {
            // host-only CSRF：只单独保存，绝不进 shared（不发 uop 域）。
            ctoken = if deleted { None } else { Some(val.to_string()) };
        } else if QUARK_AUTH_COOKIES.contains(&k)
            || (has_domain && lower.contains("quark.cn"))
        {
            // 登录态 Cookie 无论有没有 Domain 都要吸收：上游补发 __puus 的探测接口
            // (drive-pc.quark.cn) 下发的 `__puus=…; Path=/` 就没有 Domain 属性。
            if deleted {
                shared.remove(k);
            } else {
                shared.insert(k.to_string(), val.to_string());
            }
        }
    }
    ctoken
}

/// 构造 CAS 浏览器请求：ua/origin/referer 固定；pan 域附带 ctoken，其它域只带 shared。
fn cas_req(
    builder: reqwest::blocking::RequestBuilder,
    ua: &str,
    shared: &BTreeMap<String, String>,
    ctoken: &str,
    pan_domain: bool,
) -> reqwest::blocking::RequestBuilder {
    let builder = builder
        .header(USER_AGENT, ua)
        .header("Origin", "https://pan.quark.cn")
        .header(REFERER, QUARK_CAS_HOME)
        .header("Accept-Language", "zh-CN,zh;q=0.9")
        .header("Accept", "application/json, text/plain, */*");
    let mut pairs = shared.clone();
    if pan_domain && !ctoken.is_empty() {
        pairs.insert("ctoken".to_string(), ctoken.to_string());
    }
    let cookie = cas_join(&pairs);
    if cookie.is_empty() {
        builder
    } else {
        builder.header(COOKIE, cookie)
    }
}

/// 挑出登录态 Cookie，按协议顺序拼成 Cookie 头（对齐 quarkQRAuthHeader）。
fn cas_auth_header(shared: &BTreeMap<String, String>) -> String {
    // 只输出 6 个登录态 Cookie，不含 ctoken（对齐 quarkQRAuthHeader）。
    QUARK_AUTH_COOKIES
        .iter()
        .filter_map(|k| shared.get(*k).filter(|v| !v.is_empty()).map(|v| format!("{k}={v}")))
        .collect::<Vec<_>>()
        .join("; ")
}

/// 申请夸克/UC CAS 二维码。
fn quark_cas_start(provider: &str) -> Result<QrSession, String> {
    let client = cas_client(true)?;
    let mut shared: BTreeMap<String, String> = BTreeMap::new();

    // 1) 打开首页取 host-only ctoken（只发 pan 域）。
    let home = cas_req(client.get(QUARK_CAS_HOME), QUARK_CAS_UA, &shared, "", true)
        .send()
        .map_err(|e| format!("打开夸克首页失败: {e}"))?;
    let ctoken = cas_absorb(&mut shared, &home).unwrap_or_default();

    // 2) 申请 CAS token（uop 域：不带 ctoken）。
    let query = format!(
        "client_id={QUARK_CAS_CLIENT_ID}&v=1.2&request_id={}",
        cas_uuid_v4()
    );
    let resp = cas_req(
        client.get(format!("{QUARK_CAS_TOKEN_URL}?{query}")),
        QUARK_CAS_UA,
        &shared,
        &ctoken,
        false,
    )
    .send()
    .map_err(|e| format!("获取夸克二维码失败: {e}"))?;
    cas_absorb(&mut shared, &resp);
    let body: Value = resp.json().map_err(|e| format!("夸克二维码响应无效: {e}"))?;
    if body["status"].as_i64() != Some(2000000) {
        return Err(format!("夸克二维码申请失败（状态 {}）", body["status"]));
    }
    let token = body["data"]["members"]["token"]
        .as_str()
        .unwrap_or("")
        .to_string();
    if token.is_empty() {
        return Err("夸克二维码响应缺少 token".into());
    }

    // 3) 生成扫码 URL 与本地二维码图片。
    let scan_query = format!(
        "token={token}&client_id={QUARK_CAS_CLIENT_ID}&ssb=weblogin&uc_param_str=&uc_biz_str=S:custom%7COPT:SAREA@0%7COPT:IMMERSIVE@1%7COPT:BACK_BTN_STYLE@0"
    );
    let scan_url = format!("{QUARK_CAS_SCAN_URL}?{scan_query}");
    let now = Instant::now();
    let state = cas_session_id();
    let session = QuarkQrSession {
        shared,
        ctoken,
        token,
        provider: provider.to_string(),
        expires_at: now + CAS_DURATION,
        next_poll: now + CAS_POLL_DELAY,
        cookie: String::new(),
    };
    if let Ok(mut map) = cas_sessions().lock() {
        map.retain(|_, s| now < s.expires_at);
        map.insert(state.clone(), session);
    }
    Ok(QrSession {
        provider: provider.to_string(),
        qr_url: scan_url.clone(),
        qr_data_url: qr_data_url(&scan_url),
        state,
        expires_in: CAS_DURATION.as_secs() as i64,
        login_kind: "quarkCas".into(),
        tip: if provider == "uc" {
            "请用 UC 浏览器 App 扫码登录".into()
        } else {
            "请用夸克 App 扫码登录".into()
        },
    })
}

/// 用一次性票据换取登录 Cookie；必要时补发 __puus。
fn cas_exchange(
    client: &reqwest::blocking::Client,
    shared: &mut BTreeMap<String, String>,
    ctoken: &str,
    ticket: &str,
) -> Result<String, String> {
    let mut builder = cas_req(
        client.get(format!("{QUARK_CAS_EXCHANGE_URL}?st={ticket}&lw=scan")),
        QUARK_CAS_UA,
        shared,
        ctoken,
        true,
    );
    if !ctoken.is_empty() {
        builder = builder.header("X-CSRF-Token", ctoken);
    }
    let resp = builder.send().map_err(|e| format!("换取登录凭证失败: {e}"))?;
    cas_absorb(shared, &resp);
    let body: Value = resp.json().unwrap_or(Value::Null);
    if body["success"].as_bool() != Some(true) {
        return if body["code"].as_str() == Some("AUTH_ERROR:50051") {
            Err("夸克登录票据已失效，请刷新二维码".into())
        } else {
            Err("夸克拒绝签发登录凭证，请刷新二维码".into())
        };
    }
    let mut auth = cas_auth_header(shared);
    // Web 票据可能只发 __pus：调固定接口补发 __puus（对齐 completeQuarkQRCookies：
    // 只带 auth cookie，不带 ctoken，Referer=pan.quark.cn）。
    if !auth.contains("__puus") && auth.contains("__pus") {
        for (url, query, ua) in [
            (QUARK_CAS_CONFIG_URL, "pr=ucpro&fr=pc", QUARK_LIST_UA),
            (
                QUARK_CAS_LIST_URL,
                "pr=ucpro&fr=pc&uc_param_str=&pdir_fid=0&_page=1&_size=50&_fetch_total=1",
                QUARK_CAS_UA,
            ),
        ] {
            let rb = client
                .get(format!("{url}?{query}"))
                .header(USER_AGENT, ua)
                .header(REFERER, QUARK_CAS_HOME)
                .header(COOKIE, &auth);
            if let Ok(r) = rb.send() {
                cas_absorb(shared, &r);
                auth = cas_auth_header(shared);
            }
            if auth.contains("__puus") {
                break;
            }
        }
    }
    if auth.is_empty() {
        return Err("扫码已确认，但夸克接口未返回登录 Cookie，请重新扫码".into());
    }
    Ok(auth)
}

fn quark_account(provider: &str, cookie: &str) -> Value {
    json!({
        "provider": provider,
        "cookie": cookie,
        "nickname": if provider == "uc" { "UC 扫码登录" } else { "夸克扫码登录" }
    })
}

/// 轮询夸克/UC CAS 扫码状态（blocking，由 Tauri 命令线程池调用）。
fn quark_cas_poll(state: &str) -> Result<Value, String> {
    let snapshot = {
        let map = cas_sessions().lock().map_err(|_| "会话锁被占用".to_string())?;
        match map.get(state) {
            Some(s) => (
                s.shared.clone(), s.ctoken.clone(), s.token.clone(), s.provider.clone(),
                s.next_poll, s.expires_at, s.cookie.clone(),
            ),
            None => return Ok(json!({ "status": "EXPIRED", "tip": "二维码已失效，请刷新" })),
        }
    };
    let (shared, ctoken, token, provider, next_poll, expires_at, saved_cookie) = snapshot;
    let now = Instant::now();
    if !saved_cookie.is_empty() && now < expires_at {
        return Ok(json!({
            "status": "CONFIRMED", "tip": "登录成功",
            "account": quark_account(&provider, &saved_cookie),
        }));
    }
    if now >= expires_at {
        if let Ok(mut map) = cas_sessions().lock() {
            map.remove(state);
        }
        return Ok(json!({ "status": "EXPIRED", "tip": "二维码已过期，请刷新" }));
    }
    if now < next_poll {
        return Ok(json!({ "status": "SCANED", "tip": "等待扫码确认…" }));
    }

    let client = cas_client(true)?;
    let query = format!(
        "client_id={QUARK_CAS_CLIENT_ID}&v=1.2&request_id={}&token={token}",
        cas_uuid_v4()
    );
    // ticket 请求（uop 域）：带 shared session，不带 ctoken。
    let resp = cas_req(
        client.get(format!("{QUARK_CAS_TICKET_URL}?{query}")),
        QUARK_CAS_UA,
        &shared,
        &ctoken,
        false,
    )
    .send()
    .map_err(|e| format!("查询夸克登录状态失败: {e}"))?;
    let body: Value = resp.json().map_err(|e| format!("夸克登录查询响应无效: {e}"))?;
    match body["status"].as_i64().unwrap_or(0) {
        50004001 => {
            if let Ok(mut map) = cas_sessions().lock() {
                if let Some(s) = map.get_mut(state) {
                    s.next_poll = Instant::now() + CAS_POLL_DELAY;
                }
            }
            Ok(json!({ "status": "SCANED", "tip": "请用 App 扫码登录" }))
        }
        50004002 => {
            if let Ok(mut map) = cas_sessions().lock() {
                map.remove(state);
            }
            Ok(json!({ "status": "EXPIRED", "tip": "二维码已失效，请刷新" }))
        }
        2000000 => {
            let ticket = body["data"]["members"]["service_ticket"]
                .as_str()
                .unwrap_or("");
            if ticket.is_empty() {
                return Err("夸克登录查询未返回票据，请刷新二维码".into());
            }
            // 一次性票据：独立连接换取 Cookie，防连接复用重放。
            let exchange_client = cas_client(false)?;
            let cookie = cas_exchange(&exchange_client, &mut shared.clone(), &ctoken, ticket)?;
            if let Ok(mut map) = cas_sessions().lock() {
                if let Some(s) = map.get_mut(state) {
                    s.cookie = cookie.clone();
                    s.expires_at = Instant::now() + CAS_SAVE_WINDOW;
                }
            }
            Ok(json!({
                "status": "CONFIRMED", "tip": "登录成功",
                "account": quark_account(&provider, &cookie),
            }))
        }
        other => Err(format!("夸克登录查询失败（状态 {other}）")),
    }
}

// ---------------------------------------------------------------------------
// 对外入口
// ---------------------------------------------------------------------------

/// 创建一个扫码会话。夸克走内置 CAS，阿里云盘走内置真接口，其余走自定义接口。
/// UC 网盘没有应用内 CAS 扫码（对齐 alist quark_uc login_flow：UC has no QR sign-in；
/// 对齐上游 drive_web_login_dialog：UC 走内嵌 WebView 官方登录页 drive.uc.cn），
/// 这里返回明确错误，防止误用夸克 CAS 域（uop.quark.cn / su.quark.cn）弹出夸克二维码。
pub async fn create_session(config: &NetdiskConfig) -> Result<QrSession, String> {
    match config.provider.as_str() {
        "quark" => quark_cas_start("quark"),
        "uc" => Err("UC 网盘请使用官方网页扫码登录（内嵌登录页）或导入 Cookie，不支持应用内 CAS 扫码".into()),
        "aliyun" | "ali" | "aliyun_drive" => aliyun_session().await,
        _ => custom_session(config).await,
    }
}

/// 轮询扫码状态。CONFIRMED 时返回 account 字段供前端保存。
pub async fn poll(config: &NetdiskConfig, state: &str) -> Result<Value, String> {
    match config.provider.as_str() {
        "quark" => quark_cas_poll(state),
        "uc" => Err("UC 网盘请使用官方网页扫码登录（内嵌登录页）或导入 Cookie，不支持应用内 CAS 扫码".into()),
        "aliyun" | "ali" | "aliyun_drive" => aliyun_poll(state).await,
        _ => custom_poll(config, state).await,
    }
}


// ---------------------------------------------------------------------------
// 免转存取链：夸克 / UC（只做直链，不转存、不建任务）
// ---------------------------------------------------------------------------

fn share_id(input: &str) -> (String, String) {
    // 提取分享 id 与提取码：pan.quark.cn/s/<id>?pwd=<code>
    let mut id = String::new();
    if let Some(pos) = input.find("/s/") {
        let rest = &input[pos + 3..];
        id = rest
            .split(['?', '#', '/'])
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
    }
    let mut passcode = String::new();
    for key in ["pwd", "password", "passcode"] {
        let needle = format!("{key}=");
        if let Some(pos) = input.find(&needle) {
            passcode = input[pos + needle.len()..]
                .split(['&', '#'])
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            break;
        }
    }
    (id, passcode)
}

fn cookie_header(cookie: &str) -> String {
    // 支持用户粘贴 "key: value" 逐行格式或标准 key=value; 格式
    if cookie.contains('=') && !cookie.contains('\n') {
        return cookie.trim().to_string();
    }
    cookie
        .lines()
        .filter_map(|line| {
            let line = line.trim().trim_end_matches(';');
            let (k, v) = line.split_once(':')?;
            Some(format!("{}={}", k.trim(), v.trim()))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// 解析网盘分享直链。
pub async fn resolve_share(provider: &str, share_url: &str, cookie: &str) -> Result<Vec<ShareFile>, String> {
    // 光鸭分享走免登录游客链路（对齐上游 guangya_share.dart），不需要账号 Cookie。
    if provider == "guangya" {
        return super::guangya_share::list_guangya_share(share_url).await;
    }
    // 百度支持 CAT `++` 描述符 / 自有 fsid 形态，不依赖统一 share_id 提取。
    if provider == "baidu" {
        let link = super::baidu_native_resolve::resolve_baidu_direct(share_url, &cookie, "").await;
        if !link.ok {
            return Err(link.message);
        }
        let name = super::baidu_native_resolve::extract_baidu_shared_file(share_url)
            .map(|f| f.name)
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| "百度网盘视频".to_string());
        return Ok(vec![ShareFile {
            name,
            fid: String::new(),
            size: 0,
            is_dir: false,
            download_url: link.url,
            headers: link.headers,
        }]);
    }
    let (pwd_id, passcode) = share_id(share_url);
    if pwd_id.is_empty() {
        return Err("无法从链接中解析分享 ID".to_string());
    }
    let cookie = cookie_header(cookie);
    match provider {
        "quark" => resolve_quark(&pwd_id, &passcode, &cookie).await,
        "uc" => resolve_uc(&pwd_id, &passcode, &cookie).await,
        other => Err(format!("{other} 暂不支持分享直链解析")),
    }
}

async fn resolve_quark(pwd_id: &str, passcode: &str, cookie: &str) -> Result<Vec<ShareFile>, String> {
    let api = "https://drive-pc.quark.cn/1/clouddrive";
    let ua = QUARK_UA;
    let client = http()?;

    let token_resp = client
        .post(format!("{api}/share/sharepage/token?pr=ucpro&fr=pc"))
        .header("User-Agent", ua)
        .header("Referer", "https://pan.quark.cn/")
        .header("Origin", "https://pan.quark.cn")
        .header("Cookie", cookie)
        .json(&json!({ "pwd_id": pwd_id, "passcode": passcode }))
        .send()
        .await
        .map_err(|e| format!("获取 stoken 失败: {e}"))?;
    let token_json: Value = token_resp.json().await.map_err(|e| e.to_string())?;
    let stoken = token_json["data"]["stoken"]
        .as_str()
        .ok_or_else(|| format!("获取 stoken 失败（Cookie 可能已失效）: {token_json}"))?
        .to_string();

    let detail_url = format!(
        "{api}/share/sharepage/detail?pr=ucpro&fr=pc&pwd_id={pwd_id}&stoken={stoken}&\
pdir_fid=0&_page=1&_size=100&_fetch_banner=0&_fetch_share=0&_fetch_total=1&_sort=file_type:asc"
    );
    let detail_resp = client
        .get(detail_url)
        .header("User-Agent", ua)
        .header("Referer", "https://pan.quark.cn/")
        .header("Cookie", cookie)
        .send()
        .await
        .map_err(|e| format!("读取分享文件失败: {e}"))?;
    let detail: Value = detail_resp.json().await.map_err(|e| e.to_string())?;
    let list = detail["data"]["list"]
        .as_array()
        .ok_or_else(|| format!("分享文件列表解析失败: {detail}"))?;

    let mut files = Vec::new();
    for item in list.iter().filter(|i| i["dir"].as_bool() != Some(true)) {
        let fid = item["fid"].as_str().unwrap_or("").to_string();
        if fid.is_empty() {
            continue;
        }
        let name = item["file_name"]
            .as_str()
            .or_else(|| item["name"].as_str())
            .unwrap_or("")
            .to_string();
        let size = item["size"].as_u64().unwrap_or(0);
        let dl_resp = client
            .post(format!("{api}/file/download?pr=ucpro&fr=pc"))
            .header("User-Agent", ua)
            .header("Referer", "https://pan.quark.cn/")
            .header("Origin", "https://pan.quark.cn")
            .header("Cookie", cookie)
            .json(&json!({
                "fids": [fid],
                "fid_token_list": [],
                "pwd_id": pwd_id,
                "stoken": stoken,
            }))
            .send()
            .await
            .map_err(|e| format!("获取直链失败: {e}"))?;
        let dl: Value = dl_resp.json().await.map_err(|e| e.to_string())?;
        let url = dl["data"][0]["download_url"]
            .as_str()
            .unwrap_or("")
            .to_string();
        files.push(ShareFile {
            name,
            fid,
            size,
            is_dir: false,
            download_url: url,
            headers: BTreeMap::new(),
        });
    }
    Ok(files)
}

async fn resolve_uc(pwd_id: &str, passcode: &str, cookie: &str) -> Result<Vec<ShareFile>, String> {
    let api = "https://pc-api.uc.cn/1/clouddrive";
    let ua = UA;
    let client = http()?;

    let token_resp = client
        .post(format!("{api}/share/sharepage/token?pr=UCBrowser&fr=pc"))
        .header("User-Agent", ua)
        .header("Referer", "https://drive.uc.cn/")
        .header("Origin", "https://drive.uc.cn")
        .header("Cookie", cookie)
        .json(&json!({ "pwd_id": pwd_id, "passcode": passcode }))
        .send()
        .await
        .map_err(|e| format!("获取 stoken 失败: {e}"))?;
    let token_json: Value = token_resp.json().await.map_err(|e| e.to_string())?;
    let stoken = token_json["data"]["stoken"]
        .as_str()
        .ok_or_else(|| format!("获取 stoken 失败（Cookie 可能已失效）: {token_json}"))?
        .to_string();

    let detail_url = format!(
        "{api}/share/sharepage/detail?pr=UCBrowser&fr=pc&pwd_id={pwd_id}&stoken={stoken}&\
pdir_fid=0&_page=1&_size=100&_fetch_banner=0&_fetch_share=0&_fetch_total=1&_sort=file_type:asc"
    );
    let detail_resp = client
        .get(detail_url)
        .header("User-Agent", ua)
        .header("Referer", "https://drive.uc.cn/")
        .header("Cookie", cookie)
        .send()
        .await
        .map_err(|e| format!("读取分享文件失败: {e}"))?;
    let detail: Value = detail_resp.json().await.map_err(|e| e.to_string())?;
    let list = detail["data"]["list"]
        .as_array()
        .ok_or_else(|| format!("分享文件列表解析失败: {detail}"))?;

    let mut files = Vec::new();
    for item in list.iter().filter(|i| i["dir"].as_bool() != Some(true)) {
        let fid = item["fid"].as_str().unwrap_or("").to_string();
        if fid.is_empty() {
            continue;
        }
        let name = item["file_name"]
            .as_str()
            .or_else(|| item["name"].as_str())
            .unwrap_or("")
            .to_string();
        let size = item["size"].as_u64().unwrap_or(0);
        let dl_resp = client
            .post(format!("{api}/file/download?pr=UCBrowser&fr=pc"))
            .header("User-Agent", ua)
            .header("Referer", "https://drive.uc.cn/")
            .header("Origin", "https://drive.uc.cn")
            .header("Cookie", cookie)
            .json(&json!({
                "fids": [fid],
                "fid_token_list": [],
                "pwd_id": pwd_id,
                "stoken": stoken,
            }))
            .send()
            .await
            .map_err(|e| format!("获取直链失败: {e}"))?;
        let dl: Value = dl_resp.json().await.map_err(|e| e.to_string())?;
        let url = dl["data"][0]["download_url"]
            .as_str()
            .unwrap_or("")
            .to_string();
        files.push(ShareFile {
            name,
            fid,
            size,
            is_dir: false,
            download_url: url,
            headers: BTreeMap::new(),
        });
    }
    Ok(files)
}
