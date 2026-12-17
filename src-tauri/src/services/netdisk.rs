use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use qrcode::render::svg;
use qrcode::QrCode;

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
    reqwest::Client::builder()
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
            login_kind: "cookie".into(),
            direct: true,
            note: "浏览器登录后导入 Cookie，支持分享直链".into(),
        },
        ProviderInfo {
            id: "uc".into(),
            name: "UC 网盘".into(),
            login_url: "https://drive.uc.cn/".into(),
            login_kind: "cookie".into(),
            direct: true,
            note: "浏览器登录后导入 Cookie，支持分享直链".into(),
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
            login_url: "https://www.guangya.cn/".into(),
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
// 对外入口
// ---------------------------------------------------------------------------

/// 创建一个扫码会话。阿里云盘走内置真实接口，其余走自定义接口。
pub async fn create_session(config: &NetdiskConfig) -> Result<QrSession, String> {
    match config.provider.as_str() {
        "aliyun" | "ali" | "aliyun_drive" => aliyun_session().await,
        _ => custom_session(config).await,
    }
}

/// 轮询扫码状态。CONFIRMED 时返回 account 字段供前端保存。
pub async fn poll(config: &NetdiskConfig, state: &str) -> Result<Value, String> {
    match config.provider.as_str() {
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
        });
    }
    Ok(files)
}
