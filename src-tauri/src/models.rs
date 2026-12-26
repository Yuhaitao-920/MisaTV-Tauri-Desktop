use serde::{Deserialize, Serialize};

/// 记住的窗口尺寸（对齐上游 rememberWindowSize）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowSize {
    pub width: u32,
    pub height: u32,
}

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
    /// 订阅原文档案（对齐上游 ConfigProfile，供「合并导出配置」按档案勾选去重）。
    #[serde(default)]
    pub config_profiles: Vec<crate::services::config_profile::ConfigProfile>,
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
    /// 订阅的 rules[]：TVBox 代理规则（hosts 命中改走本机中继，对齐上游 ProxyRules）。
    #[serde(default)]
    pub rules: Vec<ProxyRuleEntry>,
    /// 媒体服务器（Emby / Jellyfin）配置。
    #[serde(default)]
    pub media_servers: Vec<MediaServer>,
    /// 本地视频扫描目录。
    #[serde(default)]
    pub local_media_dirs: Vec<String>,
    /// 本地媒体库已从同目录连播列表移出的文件（对齐 upstream excludedFromPlaylist）。
    #[serde(default)]
    pub local_media_excluded: Vec<String>,
    /// 上次成功扫描的本地媒体索引快照；部分失败时保留上一索引不覆盖
    /// （对齐上游 LocalDirectoryScanSource.partialFailure）。
    #[serde(default)]
    pub local_media_snapshot: Vec<crate::services::local_media::LocalMediaFile>,
    /// 下载记录（播放器下载的视频 / 边播缓存清单）。
    #[serde(default)]
    pub download_records: Vec<DownloadRecord>,
    /// 多端同步设置。
    #[serde(default)]
    pub sync_settings: SyncSettings,
    /// 历史同步墓碑：key → 删除时的版本号 `<16位毫秒>|<eventId>`（对齐上游 historyTombstones.deletedVersions）。
    #[serde(default)]
    pub history_deleted_versions: std::collections::HashMap<String, String>,
    /// 历史同步「清空」墓碑版本（对齐上游 historyTombstones.clearVersion）。
    #[serde(default)]
    pub history_clear_version: String,
    // ==== 对齐上游 1.7.0：8 大功能组 ====
    /// 家庭档案成员列表（对齐上游 ViewerProfile）。
    #[serde(default)]
    pub viewer_profiles: Vec<ViewerProfile>,
    /// 当前成员 ID（对齐上游 active member；空=默认成员）。
    #[serde(default)]
    pub active_viewer_id: String,
    /// 追剧中心：逐集已看/未看标记（对齐上游 follow center watched overrides）。
    #[serde(default)]
    pub follow_watched: std::collections::HashMap<String, bool>,
    /// 追剧中心：分组归属 workId -> groupName。
    #[serde(default)]
    pub follow_groups: std::collections::HashMap<String, String>,
    /// 追剧中心：更新提醒开关 workId -> bool。
    #[serde(default)]
    pub follow_reminders: std::collections::HashMap<String, bool>,
    /// 追剧中心：状态 workId -> wantToWatch|watching|completed；`workId:ended` -> "1" 表示已完结（对齐上游 FollowStatus/FollowWork.ended）。
    #[serde(default)]
    pub follow_status: std::collections::HashMap<String, String>,
    /// 线路偏好：按成员隔离，画质偏好/屏蔽源/屏蔽线路（对齐上游 SourceQualityPrefs）。
    #[serde(default)]
    pub source_quality: SourceQualityPrefs,
    /// 观看事件（对齐上游 ViewingEvent，用于年度报告/观看统计）。
    #[serde(default)]
    pub viewing_events: Vec<ViewingEvent>,
    /// 视频书签（对齐上游 playback bookmark）。
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    /// 按剧记住倍速 workKey -> rate（对齐上游 per-title speed）。
    #[serde(default)]
    pub per_title_rates: std::collections::HashMap<String, f64>,
    /// 字幕时间偏移秒数 workKey -> seconds（对齐上游 subtitle_shift）。
    #[serde(default)]
    pub subtitle_shifts: std::collections::HashMap<String, f64>,
    /// 直播频道上次线路记忆 channelId -> lineUrl（对齐上游 live channel line memory）。
    #[serde(default)]
    pub live_channel_lines: std::collections::HashMap<String, String>,
    /// 记住的窗口尺寸（设置页「记住当前窗口尺寸」写入，启动时恢复；null=未记住）。
    #[serde(default)]
    pub window_size: Option<WindowSize>,
    /// 片头片尾跳过设置（对齐上游 skip_segments.dart）：key = `resource|episode`，
    /// 但按资源级生效——同一资源所有剧集共用最近一次保存的 intro/outro 秒数。
    #[serde(default)]
    pub skip_segments: std::collections::HashMap<String, SkipSegment>,
    /// 直播频道收藏（对齐上游 app_state.liveFavorites）：key = `源名|分组|频道名`，
    /// 订阅地址变动后仍能命中。写入时排序，便于跨设备比对。
    #[serde(default)]
    pub live_favorites: Vec<String>,
    /// 迅雷云盘登录态（对齐上游 XunleiAccount）：只存令牌与设备指纹，不存账号密码。
    #[serde(default)]
    pub xunlei_account: XunleiAccount,
    /// 跨源关联账本（对齐上游 association_store.dart）：按成员 + 订阅隔离，含人工决定撤销栈。
    #[serde(default)]
    pub association_store: serde_json::Value,
}

/// 迅雷云盘登录态（对齐上游 `models/xunlei_account.dart`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XunleiAccount {
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default = "default_bearer")]
    pub token_type: String,
    #[serde(default)]
    pub expires_at: i64,
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub nick_name: String,
    #[serde(default)]
    pub device_id: String,
    #[serde(default)]
    pub peer_id: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for XunleiAccount {
    fn default() -> Self {
        Self {
            access_token: String::new(),
            refresh_token: String::new(),
            token_type: "Bearer".into(),
            expires_at: 0,
            user_id: String::new(),
            nick_name: String::new(),
            device_id: String::new(),
            peer_id: String::new(),
            enabled: true,
        }
    }
}

impl XunleiAccount {
    pub fn logged_in(&self) -> bool {
        !self.refresh_token.trim().is_empty()
    }
}

fn default_bearer() -> String {
    "Bearer".into()
}

/// 片头片尾跳过记录（对齐上游 skip_segments.dart 的 SkipRecord）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkipSegment {
    /// 片头跳过秒数（起播直接跳到该位置）。
    pub intro: i64,
    /// 片尾跳过秒数（距结尾还剩这么多秒时跳下一集）。
    pub outro: i64,
    /// 写入时间（毫秒），用于「本资源最近一次设置」排序。
    #[serde(default)]
    pub at: i64,
    /// 写入时的集展示名（如「第12集」），用于「沿用 X 的设置」提示。
    #[serde(default)]
    pub from: String,
}

/// 家庭档案成员（对齐上游 family_profile_models.FamilyMember / viewer_identity.ViewerProfile）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerProfile {
    pub id: String,
    pub name: String,
    /// 内置头像键：avatar_builtin_default/star/cat/leaf/moon/bolt。
    #[serde(default)]
    pub avatar_key: String,
    /// 儿童档案（对齐上游 ViewerKind.child）。
    #[serde(default)]
    pub child: bool,
    /// 是否默认成员（不可删除，对齐上游 isDefaultMember）。
    #[serde(default)]
    pub is_default: bool,
    /// 内容分级上限 0/6/12/16/18（18=不限）。
    #[serde(default = "default_rating_18")]
    pub max_rating: i32,
    #[serde(default = "default_true")]
    pub allow_search: bool,
    #[serde(default = "default_true")]
    pub allow_downloads: bool,
}

/// 线路偏好（对齐上游 source_ranking.SourceQualityPrefs），按成员隔离的键存在 map 中。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceQualityPrefs {
    /// auto / high1080 / uhd4k（对齐上游 QualityPreference）。
    #[serde(default = "default_auto")]
    pub prefer_quality: String,
    #[serde(default)]
    pub strict_quality_filter: bool,
    /// 屏蔽的源 siteKey 列表。
    #[serde(default)]
    pub blocked_sources: Vec<String>,
    /// 屏蔽的线路标识列表（profileId|siteKey|flag）。
    #[serde(default)]
    pub blocked_lines: Vec<String>,
}

impl Default for SourceQualityPrefs {
    fn default() -> Self {
        Self {
            prefer_quality: "auto".into(),
            strict_quality_filter: false,
            blocked_sources: Vec::new(),
            blocked_lines: Vec::new(),
        }
    }
}

/// 一条观看事件（对齐上游 ViewingEvent，用于年度报告/观看统计）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewingEvent {
    pub id: String,
    /// 成员 ID。
    #[serde(default)]
    pub member_id: String,
    /// 订阅/档案 ID（对齐上游 ViewingEvent.profileId）。
    #[serde(default)]
    pub profile_id: String,
    /// 作品 ID（跨线路稳定）。
    pub work_id: String,
    #[serde(default)]
    pub work_title: String,
    #[serde(default)]
    pub episode_id: String,
    /// 会话 ID（对齐上游 ViewingEvent.sessionId）。
    #[serde(default)]
    pub session_id: String,
    /// 有效观看毫秒数。
    pub active_ms: i64,
    /// 起始时间戳（毫秒）。
    pub started_at_ms: i64,
    /// 结束时间戳（毫秒，对齐上游 ViewingEvent.endedAtMs；旧存档回退 startedAtMs + activeMs）。
    #[serde(default)]
    pub ended_at_ms: i64,
    /// 本地时区偏移分钟。
    #[serde(default)]
    pub utc_offset_minutes: i32,
    /// 事件来源（对齐上游 ViewingEvent.source）。
    #[serde(default = "default_player_source")]
    pub source: String,
    /// 无痕事件不计入统计。
    #[serde(default)]
    pub incognito: bool,
}

fn default_player_source() -> String {
    "player".into()
}

/// 视频书签（对齐上游 playback bookmark：按剧+集+时间点）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bookmark {
    pub id: String,
    pub work_key: String,
    pub title: String,
    pub episode_name: String,
    pub position_ms: i64,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub created_at: i64,
}

fn default_rating_18() -> i32 {
    18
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
    /// 账号密码登录后的用户名（对齐上游 MediaServer.userName）。
    #[serde(default)]
    pub user_name: String,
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
    /// 局域网设备发现用的稳定 ID（对齐上游 SyncSettings.deviceId），重启后保持不变。
    #[serde(default)]
    pub device_id: String,
    #[serde(default)]
    pub lan_token: String,
    #[serde(default)]
    pub remote_path: String,
    #[serde(default)]
    pub last_sync_at: i64,
    /// 上次同步使用的 WebDAV 服务器 URL（对齐上游 davServerId，日志定位用）。
    #[serde(default)]
    pub dav_server_url: String,
    /// 显式设备成员配对 ID（对齐 upstream ViewerPairing.pairingId）；
    /// 非空时 WebDAV 同步写入 `members/<pairingId>/<viewerId>.json`，
    /// 与旧端可写的 `sync.json` 隔离。
    #[serde(default)]
    pub sync_pairing_id: String,
}

impl Default for SyncSettings {
    fn default() -> Self {
        Self {
            device_name: String::new(),
            device_id: String::new(),
            lan_token: String::new(),
            remote_path: "/MisaTV/sync.json".into(),
            last_sync_at: 0,
            dav_server_url: String::new(),
            sync_pairing_id: String::new(),
        }
    }
}

/// TVBox `parses[]` 中的一条解析接口。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyRuleEntry {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub hosts: Vec<String>,
}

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
    #[serde(default)]
    pub id: String,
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
    /// 内容过滤屏蔽词（对齐上游 contentFilter.keywords）。None = 从未写过，沿用默认词；Some([]) = 显式清空、不过滤任何内容。
    #[serde(default)]
    pub content_filter_keywords: Option<Vec<String>>,
    /// 内容过滤关闭密码摘要 `salt:sha256`（对齐上游 contentFilter.passwordHash）；空串 = 未设置。
    #[serde(default)]
    pub content_filter_password_hash: String,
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
    /// 主题模式：system / light / dark（对齐上游 AppState.themeMode）
    #[serde(default = "default_theme_mode")]
    pub theme_mode: String,
    /// 底部横条：fixed / auto
    #[serde(default = "default_bottom_bar_mode")]
    pub bottom_bar_mode: String,
    /// 导航栏位置（对齐上游 NavBarPosition）：bottom / left / right
    #[serde(default = "default_bottom")]
    pub nav_bar_position: String,
    /// 横条大小：compact / standard / large / xlarge
    #[serde(default = "default_bar_size")]
    pub bar_size: String,
    /// 内置播放器独立窗口
    #[serde(default)]
    pub player_standalone: bool,
    /// 分类浏览：page / waterfall
    #[serde(default = "default_page")]
    pub category_browse: String,
    /// 首页每行封面：auto / 4 / 5 / 6 / 7 / 8
    #[serde(default = "default_auto")]
    pub home_cover_count: String,
    /// 直播页布局：grid / flat
    #[serde(default = "default_grid")]
    pub live_layout: String,
    /// 播放时自动横屏
    #[serde(default = "default_true")]
    pub auto_landscape: bool,
    /// 允许拖动小窗
    #[serde(default)]
    pub mini_window_drag: bool,
    /// 历史保留条数
    #[serde(default = "default_history_limit")]
    pub history_limit: i32,
    /// 鼠标移动唤出控制栏
    #[serde(default = "default_true")]
    pub hover_controls: bool,
    /// 缓存容量上限（MB）
    #[serde(default = "default_cache_limit")]
    pub cache_limit_mb: i32,
    /// 自定义第三方播放器
    #[serde(default)]
    pub third_party_player: String,
    /// 下载后端：aria2 / thunder
    #[serde(default = "default_aria2")]
    pub download_backend: String,
    /// 磁力优先使用迅雷云盘
    #[serde(default)]
    pub magnet_prefer_thunder: bool,
    /// 磁力下载位置
    #[serde(default)]
    pub magnet_dir: String,
    /// 网络代理（旧字段，仅作兼容迁移；真实配置见 proxy）
    #[serde(default = "default_direct")]
    pub network_proxy: String,
    /// 结构化网络代理配置（对齐上游 ProxyConfig）
    #[serde(default)]
    pub proxy: crate::services::proxy::ProxyConfig,
    /// 弹幕屏蔽词（对齐上游 DanmakuSettings.blockWords）
    #[serde(default)]
    pub danmaku_block_words: Vec<String>,
    /// asrt 字幕 token
    #[serde(default)]
    pub asrt_token: String,
    /// 自定义字幕 API
    #[serde(default)]
    pub custom_sub_api: String,
    /// XMLTV EPG 节目单地址（对齐上游 live/epg_service.dart）。
    #[serde(default)]
    pub epg_url: String,
    /// 弹幕字号
    #[serde(default = "default_danmaku_font_size")]
    pub danmaku_font_size: i32,
    /// 弹幕屏占比
    #[serde(default = "default_danmaku_area")]
    pub danmaku_area: i32,
    /// 弹幕速度
    #[serde(default = "default_danmaku_speed")]
    pub danmaku_speed: i32,
    /// 弹幕时间偏移
    #[serde(default)]
    pub danmaku_offset: f64,
    /// 已启用弹幕接口数
    #[serde(default = "default_one_i32")]
    pub danmaku_api_count: i32,
    /// Yaozhi MPV 扩展已安装
    #[serde(default)]
    pub mpv_ext_installed: bool,
    /// 长按画面快进倍率（对齐上游 PlayerSettings.holdToSpeedRate）：
    /// 档位 [0(关闭), 1.25, 1.5, 1.75, 2, 2.5, 3]，默认 1.5，坏值回退 1.5。
    #[serde(
        default = "default_hold_rate",
        deserialize_with = "deserialize_hold_rate"
    )]
    pub hold_to_speed_rate: f64,
    // ==== 对齐上游 1.7.0 播放工具 ====
    /// 音量标准化（对齐上游 audio_loudness_capability）。
    #[serde(default)]
    pub loudness_normalize: bool,
    /// 时间轴预览开关（对齐上游 timeline_preview）。
    #[serde(default)]
    pub timeline_preview: bool,
    /// 内嵌字幕优先（对齐上游 embedded subtitle）。
    #[serde(default)]
    pub embedded_subtitle: bool,
    /// 连播预取下一集（对齐上游 prefetch 连接预热：播放开始预热下一集连接）。
    #[serde(default = "default_true")]
    pub prefetch_next: bool,
    /// v3.07：下载中心 / 缓存配额 / 连播预取预算设置（对齐 download_settings.dart）。
    #[serde(default)]
    pub download_settings: crate::services::prefetch_settings::DownloadSettings,
    /// 预加载下一集首个分片（对齐上游 PlayerSettings.preloadNext，默认关）：
    /// 需开启自动连播 + 边播缓存，播放到 80% 后通过本地中继预取下一集首个 HLS 分片。
    #[serde(default)]
    pub preload_next: bool,
    /// 按剧记住倍速（对齐上游 per-title speed）。
    #[serde(default = "default_true")]
    pub remember_rate_per_title: bool,
    /// 追剧更新提醒总开关（对齐上游 follow reminder）。
    #[serde(default = "default_true")]
    pub follow_reminder_enabled: bool,
    /// 画质偏好（对齐上游 QualityPreference：auto/high1080/uhd4k）。
    #[serde(default = "default_auto")]
    pub prefer_quality: String,
    /// 跨源续播开关（对齐上游 episode_continuation）。
    #[serde(default = "default_true")]
    pub cross_source_resume: bool,
    /// 自定义直播 UA：留空时用订阅 #EXTINF 的 http-user-agent，再留空用内置默认 UA。
    #[serde(default)]
    pub live_user_agent: String,
    /// 沉浸标题字体（CSS font-family），留空使用系统默认字体。
    #[serde(default)]
    pub immersive_font: String,
    /// 播放器「详情」悬浮层要显示的指标 id 全集（对齐上游 overlayMetrics）。
    #[serde(default = "default_overlay_metrics")]
    pub overlay_metrics: Vec<String>,
    /// 直播播放器「详情」悬浮层指标（对齐上游 liveOverlayMetrics）。
    #[serde(default = "default_live_overlay_metrics")]
    pub live_overlay_metrics: Vec<String>,
    /// 「详情」悬浮层是否跨启动保持显示（对齐上游 overlayVisible，默认关）。
    #[serde(default)]
    pub overlay_visible: bool,
    /// 「详情」悬浮层字号（对齐上游 overlayFontSize，10~28，默认 14）。
    #[serde(default = "default_overlay_font_size")]
    pub overlay_font_size: f64,
    /// 双击画面暂停/继续（对齐上游 doubleTapPlayback，默认关=双击全屏）。
    /// 只对点播生效；直播双击仍固定全屏。
    #[serde(default)]
    pub double_tap_playback: bool,
    /// 沉浸观影模式字号倍率（对齐上游 immersiveFontScale）：1.0 标准 / 1.1 大 / 1.2 特大。
    /// 作用于整个沉浸 shell（上游 TextScaler.linear），坏值回退 1.0。
    #[serde(default = "default_one", deserialize_with = "deserialize_immersive_font_scale")]
    pub immersive_font_scale: f64,
    /// 自定义直播 UA 策略（对齐上游 LiveUaPolicy）：全局默认 UA + 按接口地址的例外规则。
    /// 优先级：命中的接口规则 > 订阅自带 ua > 全局默认 UA > 内置表/自动探测。
    #[serde(default)]
    pub live_ua_policy: LiveUaPolicy,
    /// 启动时自动检查更新（对齐上游 PlayerSettings.checkUpdatesOnStartup）：
    /// 默认开；关闭后仍可在「关于」里手动检查。
    #[serde(default = "default_true")]
    pub check_updates_on_startup: bool,
    /// DoH 防 DNS 污染解析（对齐上游 core/net/doh_client_io.dart）：
    /// 开启后取文本请求优先用 DoH 查真实 A 记录，代理生效时自动跳过。
    #[serde(default)]
    pub doh_enabled: bool,
    /// TMDB v3 API Key（对齐上游 PlayerSettings.tmdbApiKey）。
    #[serde(default)]
    pub tmdb_api_key: String,
    /// TMDB v4 Read Access Token（对齐上游 PlayerSettings.tmdbReadToken，优先于 v3 Key）。
    #[serde(default)]
    pub tmdb_read_token: String,
    /// 播放器音量（对齐上游 PlayerSettings.volume），0–100，起播时恢复。
    #[serde(default = "default_volume", deserialize_with = "deserialize_volume")]
    pub volume: f64,
    /// 常驻 JVM 保温（实验）：浏览/搜索结束后保留 JVM 取数进程 2 分钟，减少冷启动。
    #[serde(default)]
    pub jvm_warm_keepalive: bool,
    /// JS 蜘蛛并行（实验）：多 JS 源同时搜索，最多 3 个 QuickJS 执行器。
    #[serde(default)]
    pub js_spider_parallel: bool,
    /// 每个 JAR 源的常驻 JVM 上限（对齐上游 features_page.dart）。
    #[serde(default = "default_jvm_jar_limit")]
    pub jvm_jar_limit: i32,

    // ==== v3.51：上游 PlayerSettings 剩余 10 个真实设置字段（models/user_data.dart）====
    /// 自动连播下一集（上游默认 true）。
    #[serde(default = "default_true")]
    pub auto_play_next: bool,
    /// 使用 FFmpeg 解码（上游默认 true）。
    #[serde(default = "default_true")]
    pub use_ffmpeg: bool,
    /// TV 渲染高度档位：0 自动 / 720 / 1080（上游仅接受这三个值）。
    #[serde(default, deserialize_with = "deserialize_tv_render_height")]
    pub tv_render_height: i32,
    /// 记住播放进度（上游默认 true）。
    #[serde(default = "default_true")]
    pub remember_progress: bool,
    /// 弹出独立播放窗口（沉浸观影模式下不生效，上游默认 false）。
    #[serde(default)]
    pub pop_out_player: bool,
    /// 鼠标移动唤出控制栏（上游默认 true）。
    #[serde(default = "default_true")]
    pub chrome_on_mouse_move: bool,
    /// 小窗任意位置可拖动（上游默认 false）。
    #[serde(default)]
    pub mini_window_drag_anywhere: bool,
    /// 允许网盘访客分享链接（上游默认 false）。
    #[serde(default)]
    pub drive_guest_links: bool,
    /// 音频响度标准化（上游默认 false）。
    #[serde(default)]
    pub audio_normalize: bool,
    /// 用户是否手动调过播放缓冲（旧配置缺省 false，沿用历史缓冲口径）。
    #[serde(default)]
    pub buffer_tuned: bool,
}

/// 上游 `PlayerSettings.kDefaultHoldToSpeedRate`：长按画面倍速默认值。
pub const K_DEFAULT_HOLD_TO_SPEED_RATE: f64 = 1.5;
/// 上游 `ParseBean.kLiveUaHelper`：直播源自定义 UA 的帮助文案。
pub const K_LIVE_UA_HELPER: &str = "只作用于当前这一条直播源。留空 = 自动：已知服务（如 live.ottiptv.cc）用其指定 UA，其余用 okhttp/3.12.0。列表与频道流都会带上它。";
/// 上游 `PlayerSettings.kUnsetBossKey`：未设置老板键（空串，不注册全局热键）。
pub const K_UNSET_BOSS_KEY: &str = "";
/// 上游 `PlayerSettings._legacyBossKeyOff`：旧版本「关闭」值，归一到 kUnsetBossKey。
pub const LEGACY_BOSS_KEY_OFF: &str = "off";

fn deserialize_tv_render_height<'de, D>(de: D) -> Result<i32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Option::<serde_json::Value>::deserialize(de)?;
    let n = v.and_then(|x| x.as_i64().or_else(|| x.as_u64().map(|u| u as i64))).unwrap_or(0);
    Ok(if n == 720 || n == 1080 { n as i32 } else { 0 })
}

/// 一条「接口 → UA」规则（对齐上游 LiveUaRule）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveUaRule {
    /// 匹配片段（host / 地址片段）或正则；带正则元字符时按正则匹配。
    pub pattern: String,
    /// 命中后使用的 User-Agent。
    pub ua: String,
}

/// 自定义直播 UA 策略（对齐上游 LiveUaPolicy）。
/// 留空（defaultUa 空且 rules 空）= 不参与，行为退回自动探测。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveUaPolicy {
    /// 全局默认 UA：只在订阅没写 ua、且没有规则命中时兜底。
    #[serde(default)]
    pub default_ua: String,
    /// 按接口的例外规则，靠前者优先。
    #[serde(default)]
    pub rules: Vec<LiveUaRule>,
}

impl Default for LiveUaPolicy {
    fn default() -> Self {
        Self { default_ua: String::new(), rules: Vec::new() }
    }
}

/// 对齐上游 kDefaultPlayerOverlayMetrics：标题/集数/分辨率/时钟/进度/网速。
fn default_overlay_metrics() -> Vec<String> {
    ["title", "episode", "resolution", "clock", "progress", "net"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

/// 对齐上游 kDefaultLivePlayerOverlayMetrics：频道/分组/分辨率/时钟/正在播/下一档/码率。
fn default_live_overlay_metrics() -> Vec<String> {
    ["title", "group", "resolution", "clock", "epg", "epg_next", "net"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

fn default_overlay_font_size() -> f64 {
    14.0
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
fn default_theme_mode() -> String {
    "system".into()
}
fn default_bottom_bar_mode() -> String {
    "fixed".into()
}
fn default_bottom() -> String {
    "bottom".into()
}
fn default_bar_size() -> String {
    "standard".into()
}
fn default_page() -> String {
    "page".into()
}
fn default_grid() -> String {
    "grid".into()
}
fn default_history_limit() -> i32 {
    200
}
fn default_cache_limit() -> i32 {
    1024
}
fn default_aria2() -> String {
    "aria2".into()
}
fn default_direct() -> String {
    "直连".into()
}
fn default_danmaku_font_size() -> i32 {
    24
}
fn default_danmaku_area() -> i32 {
    100
}
fn default_danmaku_speed() -> i32 {
    110
}
/// 长按快进倍率默认 1.5×（对齐上游 const PlayerSettings().holdToSpeedRate）。
fn default_hold_rate() -> f64 {
    1.5
}
/// 长按快进倍率档位归一：只在 [0, 1.25, 1.5, 1.75, 2, 2.5, 3] 内保留，
/// 其余（含负数、NaN、坏值）回退默认 1.5，避免界面出现内核不支持的倍率。
fn normalize_hold_rate(v: f64) -> f64 {
    const CHOICES: [f64; 7] = [0.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0];
    if v.is_finite() && CHOICES.iter().any(|c| (*c - v).abs() < 1e-6) {
        v
    } else {
        1.5
    }
}
fn deserialize_hold_rate<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = f64::deserialize(deserializer).unwrap_or(1.5);
    Ok(normalize_hold_rate(v))
}

/// 沉浸模式字号倍率档位归一：只在 [1.0, 1.1, 1.2]（对齐上游「标准/大/特大」）内保留，
/// 其余回退默认 1.0，避免坏值让沉浸界面缩放到不可用。
fn normalize_immersive_font_scale(v: f64) -> f64 {
    const CHOICES: [f64; 3] = [1.0, 1.1, 1.2];
    if v.is_finite() && CHOICES.iter().any(|c| (*c - v).abs() < 1e-6) {
        v
    } else {
        1.0
    }
}
fn deserialize_immersive_font_scale<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = f64::deserialize(deserializer).unwrap_or(1.0);
    Ok(normalize_immersive_font_scale(v))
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
            content_filter_keywords: None,
            content_filter_password_hash: String::new(),
            incognito: false,
            boss_key: String::new(),
            accent_index: 0,
            immersive_subtitle_cycle: true,
            immersive_line_wrap: "自动".into(),
            auto_line_switch: false,
            ad_skip: false,
            buffer_min_sec: 1.0,
            buffer_max_sec: 15.0,
            edge_cache: false,
            theme_mode: "system".into(),
            bottom_bar_mode: "fixed".into(),
            nav_bar_position: "bottom".into(),
            bar_size: "standard".into(),
            player_standalone: false,
            category_browse: "page".into(),
            home_cover_count: "auto".into(),
            live_layout: "grid".into(),
            auto_landscape: true,
            mini_window_drag: false,
            history_limit: 200,
            hover_controls: true,
            cache_limit_mb: 1024,
            third_party_player: String::new(),
            download_backend: "aria2".into(),
            magnet_prefer_thunder: false,
            magnet_dir: String::new(),
            network_proxy: "直连".into(),
            proxy: crate::services::proxy::ProxyConfig::default(),
            danmaku_block_words: Vec::new(),
            asrt_token: String::new(),
            custom_sub_api: String::new(),
            epg_url: String::new(),
            danmaku_font_size: 24,
            danmaku_area: 100,
            danmaku_speed: 110,
            danmaku_offset: 0.0,
            danmaku_api_count: 1,
            mpv_ext_installed: false,
            hold_to_speed_rate: 1.5,
            loudness_normalize: false,
            timeline_preview: false,
            embedded_subtitle: false,
            prefetch_next: true,
            download_settings: Default::default(),
            preload_next: false,
            remember_rate_per_title: true,
            follow_reminder_enabled: true,
            prefer_quality: "auto".into(),
            cross_source_resume: true,
            live_user_agent: String::new(),
            immersive_font: String::new(),
            overlay_metrics: default_overlay_metrics(),
            live_overlay_metrics: default_live_overlay_metrics(),
            overlay_visible: false,
            overlay_font_size: 14.0,
            double_tap_playback: false,
            immersive_font_scale: 1.0,
            live_ua_policy: LiveUaPolicy::default(),
            check_updates_on_startup: true,
            doh_enabled: false,
            tmdb_api_key: String::new(),
            tmdb_read_token: String::new(),
            volume: 100.0,
            jvm_warm_keepalive: false,
            js_spider_parallel: false,
            jvm_jar_limit: 2,
            auto_play_next: true,
            use_ffmpeg: true,
            tv_render_height: 0,
            remember_progress: true,
            pop_out_player: false,
            chrome_on_mouse_move: true,
            mini_window_drag_anywhere: false,
            drive_guest_links: false,
            audio_normalize: false,
            buffer_tuned: false,
        }
    }
}

fn default_volume() -> f64 { 100.0 }
fn default_jvm_jar_limit() -> i32 { 2 }

fn deserialize_volume<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Option::<f64>::deserialize(deserializer)?.unwrap_or(100.0);
    if !v.is_finite() { return Ok(100.0); }
    Ok(v.clamp(0.0, 100.0))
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
    /// 归属成员 ID（对齐上游按 viewerId 隔离历史）；空=默认成员 viewer-default。
    #[serde(default)]
    pub member_id: String,
    /// 最近一次更新（毫秒时间戳），对齐上游 HistoryItem.updatedAt，用于跨设备 LWW 同步。
    #[serde(default)]
    pub updated_at: i64,
    // ---- 单集续播元数据（对齐上游 HistoryItem，用于跨源精确回源与断点续播）----
    /// 来源站点 key（对齐上游 sourceKey）。
    #[serde(default)]
    pub source_key: String,
    /// 来源站点显示名（对齐上游 sourceName）。
    #[serde(default)]
    pub source_name: String,
    /// 影片 ID（对齐上游 vodId）。
    #[serde(default)]
    pub vod_id: String,
    /// 详情请求 ID（对齐上游 detailRequestId），蜘蛛回源时用。
    #[serde(default)]
    pub detail_request_id: String,
    /// 成员备份历史条目的详情回源 ID（对齐上游 member_backup_service.dart::detailLookupId）。
    #[serde(default)]
    pub detail_lookup_id: String,
    /// 线路标识（对齐上游 flag）。
    #[serde(default)]
    pub flag: String,
    /// 集展示名（对齐上游 episodeName，如「第12集」）。
    #[serde(default)]
    pub episode_name: String,
    /// 集序号（对齐上游 episodeIndex，0 起）。
    #[serde(default)]
    pub episode_index: i64,
    /// 实际播放地址（对齐上游 url）。
    #[serde(default)]
    pub url: String,
    /// 原始播放地址（对齐上游 rawUrl），网盘/临时地址回源用。
    #[serde(default)]
    pub raw_url: String,
    /// 播放请求头（对齐上游 headers，JSON 对象字符串）。
    #[serde(default)]
    pub headers: String,
    /// 总时长（毫秒，对齐上游 durationMs）。
    #[serde(default)]
    pub duration_ms: i64,
    /// 上次播放位置（毫秒，对齐上游 positionMs）。
    #[serde(default)]
    pub position_ms: i64,
    /// 备注（对齐上游 remarks）。
    #[serde(default)]
    pub remarks: String,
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
    /// 站点专属 JAR 地址（留空则用订阅顶层 spider，对齐上游 SourceBean.jar）。
    #[serde(default)]
    pub jar: String,
    /// 请求超时秒数（上游编辑弹窗限制 5..60）。
    #[serde(default)]
    pub timeout: i64,
    /// 源展示风格（对齐上游 SourceBean.style）。
    #[serde(default)]
    pub style: String,
    /// 用户显式命名订阅的时间戳（毫秒），用于跨端同步 last-write-wins。
    #[serde(default)]
    pub name_updated_at: Option<i64>,
    /// 上游 SourceBean.homePage：站点自定义首页地址（对齐 models/site_config.dart）。
    #[serde(default)]
    pub home_page: String,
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
    /// TVBox `vod_tag=1|folder`：分类文件夹，点击进分类列表而非详情页。
    #[serde(alias = "vod_tag", default)]
    pub tag: Option<String>,
    /// TVBox 原生配置中心操作项：点击调 `spider.action(action)`。
    #[serde(default)]
    pub action: Option<String>,
    /// 网盘型加固源 detailContent 返回的子目录（展示为可进入的分类项）。
    #[serde(default)]
    pub folders: Option<Vec<Vod>>,
    /// 搜索聚合时同一作品在其他源出现的次数。
    #[serde(default)]
    pub same_from_other_sources: Option<i32>,
}

impl Vod {
    pub fn is_folder(&self) -> bool {
        let tag = self.tag.as_deref().unwrap_or("").trim().to_ascii_lowercase();
        tag == "1" || tag == "folder"
    }

    pub fn is_action(&self) -> bool {
        self.action.as_deref().unwrap_or("").trim().len() > 0
    }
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
    /// 台标地址（来自 #EXTINF 的 tvg-logo，导出 M3U 时保留）。
    #[serde(default)]
    pub logo: String,
    /// XMLTV 频道 ID（来自 #EXTINF 的 tvg-id，对齐上游 EpgChannelRef）。
    #[serde(default)]
    pub tvg_id: String,
    /// XMLTV 频道显示名（来自 #EXTINF 的 tvg-name）。
    #[serde(default)]
    pub tvg_name: String,
    /// 频道专属 EPG 地址（来自 #EXTINF 的 epg / url-tvg）。
    #[serde(default)]
    pub epg: String,
    /// 频道专属 UA（来自 #EXTINF 的 http-user-agent，如 AptvPlayer-UA）。
    /// 直播聚合源 live.php 必须用此 UA 请求才会 302 到真实 m3u8。
    #[serde(default)]
    pub ua: String,
    /// 频道专属 Referer（来自 http-referer）。
    #[serde(default)]
    pub referer: String,
    /// 频道专属 Origin（来自 http-origin）。
    #[serde(default)]
    pub origin: String,
    /// 回看模板（来自 #EXTINF catchup-source / catchup，对齐上游 LiveChannel.catchupSource）。
    #[serde(default)]
    pub catchup_source: String,
    /// 回看类型（来自 #EXTINF catchup / catchup-type，对齐上游 LiveChannel.catchupType）。
    #[serde(default)]
    pub catchup_type: String,
    /// EPG 时区（对齐上游「EPG 时区（可选）」，留空 = 本机时区）。
    #[serde(default)]
    pub epg_time_zone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteItem {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub cover: Option<String>,
    /// 归属成员 ID（对齐上游按 viewerId 隔离收藏）；空=默认成员 viewer-default。
    #[serde(default)]
    pub member_id: String,
    /// 创建时间（毫秒），对齐上游 FavoriteItem.createdAt。
    #[serde(default)]
    pub created_at: i64,
    /// 最近一次更新（毫秒），对齐上游 FavoriteItem.updatedAt，用于跨设备 LWW 同步。
    #[serde(default)]
    pub updated_at: i64,
    /// 来源站点 key（对齐上游 FavoriteItem.sourceKey）。收藏更新检测据此回源拉详情。
    #[serde(default)]
    pub source_key: String,
    /// 站点内的影片 ID（对齐上游 FavoriteItem.vodId）。多数情况下等于 id，
    /// 但上游允许两者不同（跨档案/换源），单独存一份避免更新检测取错 ID。
    #[serde(default)]
    pub vod_id: String,
    /// 订阅原始备注（对齐上游 FavoriteItem.remarks）。无更新提示时收藏卡片显示它。
    #[serde(default)]
    pub remarks: String,
    /// 用户自定义显示标题（对齐上游 FavoriteItem.title）；空=用片名。
    #[serde(default)]
    pub display_title: String,
    /// 用户自定义备注/短评（对齐上游 FavoriteItem.note）。
    #[serde(default)]
    pub note: String,
    /// 上次检查到的「备注 + 各线路集数/末集名」指纹（对齐上游 updateSignature）。
    /// 空 = 还没完成首次基线检查，第一次只记基线不报更新。
    #[serde(default)]
    pub update_signature: String,
    /// 指纹变化后置 true（对齐上游 hasUpdate），收藏卡片显示「有更新」；打开详情后清除。
    #[serde(default)]
    pub has_update: bool,
    /// 更新提示文案（对齐上游 updateNote，如「更新至 28 集」）。
    #[serde(default)]
    pub update_note: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            eula_accepted: false,
            theme: "dark".into(),
            seed: "#a8d99b".into(),
            sites: Vec::new(),
            site_configs: Vec::new(),
            config_profiles: Vec::new(),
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
            local_media_excluded: Vec::new(),
            local_media_snapshot: Vec::new(),
            download_records: Vec::new(),
            sync_settings: SyncSettings::default(),
            history_deleted_versions: std::collections::HashMap::new(),
            history_clear_version: String::new(),
            viewer_profiles: vec![ViewerProfile {
                id: "viewer-default".into(),
                name: "默认成员".into(),
                avatar_key: "avatar_builtin_default".into(),
                child: false,
                is_default: true,
                max_rating: 18,
                allow_search: true,
                allow_downloads: true,
            }],
            active_viewer_id: String::new(),
            follow_watched: std::collections::HashMap::new(),
            follow_groups: std::collections::HashMap::new(),
            follow_reminders: std::collections::HashMap::new(),
            follow_status: std::collections::HashMap::new(),
            source_quality: SourceQualityPrefs::default(),
            viewing_events: Vec::new(),
            bookmarks: Vec::new(),
            per_title_rates: std::collections::HashMap::new(),
            subtitle_shifts: std::collections::HashMap::new(),
            live_channel_lines: std::collections::HashMap::new(),
            window_size: None,
            skip_segments: std::collections::HashMap::new(),
            live_favorites: Vec::new(),
            xunlei_account: XunleiAccount::default(),
            association_store: serde_json::json!({ "decisions": [], "undoStack": [] }),
            rules: Vec::new(),
        }
    }
}
