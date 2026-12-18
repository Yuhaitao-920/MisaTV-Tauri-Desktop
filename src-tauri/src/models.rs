use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    pub eula_accepted: bool,
    pub theme: String,
    pub seed: String,
    #[serde(default)]
    pub sites: Vec<String>,
    #[serde(default)]
    pub site_configs: Vec<SiteConfig>,
    #[serde(default)]
    pub live_channels: Vec<LiveChannel>,
    #[serde(default)]
    pub history: Vec<HistoryItem>,
    #[serde(default)]
    pub favorites: Vec<FavoriteItem>,
    #[serde(default)]
    pub search_history: Vec<String>,
    #[serde(default)]
    pub settings: AppSettings,
    #[serde(default)]
    pub netdisks: Vec<NetdiskAccount>,
    #[serde(default)]
    pub webdavs: Vec<WebDavAccount>,
    /// 订阅附带的蜘蛛加固壳地址（TVBox spider 字段），供使用者部署
    #[serde(default)]
    pub spider_url: String,
    /// 订阅的 parses[]：VIP / 网页解析接口，对齐上游 ParseService。
    #[serde(default)]
    pub parses: Vec<ParseConfig>,
    /// 订阅的 flags[]：需要 VIP 解析的线路标记。
    #[serde(default)]
    pub flags: Vec<String>,
    /// 媒体服务器（Emby / Jellyfin）配置。
    #[serde(default)]
    pub media_servers: Vec<MediaServer>,
    /// 本地视频扫描目录。
    #[serde(default)]
    pub local_media_dirs: Vec<String>,
    /// 下载记录（播放器下载的视频 / 边播缓存清单）。
    #[serde(default)]
    pub download_records: Vec<DownloadRecord>,
    /// 多端同步设置。
    #[serde(default)]
    pub sync_settings: SyncSettings,
}

/// 媒体服务器（Emby / Jellyfin）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaServer {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub base_url: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub user_id: String,
}

/// 一条下载记录。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadRecord {
    pub id: String,
    pub title: String,
    pub url: String,
    /// waiting / downloading / paused / completed / failed
    pub status: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub progress: f64,
    #[serde(default)]
    pub created_at: i64,
}

/// 多端同步设置。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncSettings {
    #[serde(default)]
    pub device_name: String,
    #[serde(default)]
    pub lan_token: String,
    #[serde(default)]
    pub remote_path: String,
    #[serde(default)]
    pub last_sync_at: i64,
}

impl Default for SyncSettings {
    fn default() -> Self {
        Self {
            device_name: String::new(),
            lan_token: String::new(),
            remote_path: "/MisaTV/sync.json".into(),
            last_sync_at: 0,
        }
    }
}

/// TVBox `parses[]` 中的一条解析接口。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseConfig {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub ext: String,
    /// 0=网页嗅探接口，1/2=JSON 接口，4=超级解析（跳过）。
    #[serde(rename = "type", default)]
    pub parse_type: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetdiskAccount {
    pub provider: String,
    #[serde(default)]
    pub session: String,
    #[serde(default)]
    pub cookie: String,
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub nickname: String,
    #[serde(default)]
    pub avatar: String,
    #[serde(default)]
    pub username: String,
    /// 对齐上游 DriveAccount.extra：UC TV 的 uctvToken / uctvDeviceId 等。
    #[serde(default)]
    pub extra: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebDavAccount {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
}

/// 设置项，对齐上游设置页分组。全部带默认值，兼容旧版 state.json。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_true")]
    pub progress_memory: bool,
    #[serde(default = "default_true")]
    pub auto_play: bool,
    #[serde(default)]
    pub immersive_mode: bool,
    #[serde(default = "default_true")]
    pub danmaku_enabled: bool,
    #[serde(default = "default_one")]
    pub danmaku_size: f64,
    #[serde(default = "default_one")]
    pub danmaku_opacity: f64,
    #[serde(default = "default_player")]
    pub player: String,
    #[serde(default = "default_aspect")]
    pub aspect_ratio: String,
    #[serde(default = "default_one")]
    pub default_rate: f64,
    #[serde(default = "default_columns")]
    pub home_columns: i32,
    /// 功能页：接收其他设备流转（对齐上游 flowReceiveEnabled）
    #[serde(default)]
    pub flow_receive_enabled: bool,
    /// 功能页：内容过滤开关（对齐上游 contentFilter.enabled）
    #[serde(default = "default_true")]
    pub content_filter_enabled: bool,
    /// 无痕模式：播放不写入观看历史/断点（对齐上游 playerSettings.incognito）
    #[serde(default)]
    pub incognito: bool,
    /// 老板键：暂停视频并隐藏到托盘 / 恢复；空串表示未设置，不占用全局热键。
    #[serde(default)]
    pub boss_key: String,
    /// 主题色索引（对齐上游 accentPalette）
    #[serde(default = "default_one_i32")]
    pub accent_index: i32,
    /// 台词轮换（沉浸观影）
    #[serde(default = "default_true")]
    pub immersive_subtitle_cycle: bool,
    /// 沉浸观影每行集数
    #[serde(default = "default_auto")]
    pub immersive_line_wrap: String,
    /// 自动换线
    #[serde(default)]
    pub auto_line_switch: bool,
    /// 去广告
    #[serde(default)]
    pub ad_skip: bool,
    /// 起播预缓冲秒数
    #[serde(default = "default_one")]
    pub buffer_min_sec: f64,
    /// 最大预缓冲秒数
    #[serde(default = "default_fifteen")]
    pub buffer_max_sec: f64,
    /// 边播缓存
    #[serde(default)]
    pub edge_cache: bool,
}

fn default_true() -> bool {
    true
}
fn default_one() -> f64 {
    1.0
}
fn default_player() -> String {
    "libmpv".into()
}
fn default_aspect() -> String {
    "默认".into()
}
fn default_columns() -> i32 {
    3
}
fn default_one_i32() -> i32 {
    1
}
fn default_auto() -> String {
    "自动".into()
}
fn default_fifteen() -> f64 {
    15.0
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            progress_memory: true,
            auto_play: true,
            immersive_mode: false,
            danmaku_enabled: true,
            danmaku_size: 1.0,
            danmaku_opacity: 1.0,
            player: "libmpv".into(),
            aspect_ratio: "默认".into(),
            default_rate: 1.0,
            home_columns: 3,
            flow_receive_enabled: false,
            content_filter_enabled: true,
            incognito: false,
            boss_key: String::new(),
            accent_index: 1,
            immersive_subtitle_cycle: true,
            immersive_line_wrap: "自动".into(),
            auto_line_switch: false,
            ad_skip: false,
            buffer_min_sec: 1.0,
            buffer_max_sec: 15.0,
            edge_cache: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub progress: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteConfig {
    pub key: String,
    pub name: String,
    pub api: String,
    #[serde(default)]
    pub searchable: bool,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub filterable: bool,
    /// TVBox 站点类型：0=XML API, 1=JSON API, 3=蜘蛛（csp_ 类名）
    #[serde(default)]
    pub site_type: i32,
    /// 蜘蛛扩展配置（ext 字段，通常是配置地址）
    #[serde(default)]
    pub ext: String,
    /// 是否可首页展示（indexs）
    #[serde(default)]
    pub indexs: bool,
    /// 网页嗅探时用于点击确认按钮的选择器（`host;css selector`）。
    #[serde(default)]
    pub click: String,
    /// CMS 播放地址模板，含 `{playUrl}` 时用剧集 id 替换。
    #[serde(default, rename = "playUrl")]
    pub play_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vod {
    #[serde(alias = "vod_id")]
    pub id: String,
    #[serde(alias = "vod_name")]
    pub name: String,
    #[serde(alias = "vod_pic", default)]
    pub cover: Option<String>,
    #[serde(alias = "vod_remarks", default)]
    pub remarks: Option<String>,
    #[serde(alias = "vod_year", default)]
    pub year: Option<String>,
    #[serde(alias = "vod_area", default)]
    pub area: Option<String>,
    #[serde(alias = "vod_actor", default)]
    pub actor: Option<String>,
    #[serde(alias = "vod_director", default)]
    pub director: Option<String>,
    #[serde(alias = "vod_content", default)]
    pub content: Option<String>,
    #[serde(alias = "vod_play_from", default)]
    pub play_from: Option<String>,
    #[serde(alias = "vod_play_url", default)]
    pub play_url: Option<String>,
    #[serde(alias = "type_id", default)]
    pub type_id: Option<String>,
    #[serde(alias = "type_name", default)]
    pub type_name: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VodCategory {
    #[serde(alias = "type_id")]
    pub id: String,
    #[serde(alias = "type_name")]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VodList {
    pub list: Vec<Vod>,
    #[serde(default)]
    pub categories: Vec<VodCategory>,
    #[serde(default)]
    pub page: i32,
    #[serde(default)]
    pub page_count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveChannel {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub group: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteItem {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub cover: Option<String>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            eula_accepted: false,
            theme: "dark".into(),
            seed: "#a8d99b".into(),
            sites: Vec::new(),
            site_configs: Vec::new(),
            live_channels: Vec::new(),
            history: Vec::new(),
            favorites: Vec::new(),
            search_history: Vec::new(),
            settings: AppSettings::default(),
            netdisks: Vec::new(),
            webdavs: Vec::new(),
            spider_url: String::new(),
            parses: Vec::new(),
            flags: Vec::new(),
            media_servers: Vec::new(),
            local_media_dirs: Vec::new(),
            download_records: Vec::new(),
            sync_settings: SyncSettings::default(),
        }
    }
}
