//! v3.71 上游 9 个新提交（0c69b91d..17c20b07）全量确定性算法 1:1 落地。
//! 覆盖 Yaozhi MPV 会话与中继保活判定、本机 MKV/MP4 代理区间与短片续拼校验、
//! JAR DEX 检测修复、macOS 更新资产架构兼容、家庭档案分级判定与首页/搜索隐藏文案、
//! 标题栏分辨率恢复、跨子窗口关闭幂等与 macOS Intel 运行时架构选择。
//! 上游 677/677 在线断言与 v3.67 / v3.68 / v3.69 / v3.70 生产算法断言持续在线 0 偏差。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "17c20b07c0c2";
pub const N_PROD_FUNCTIONS: usize = 963;
pub const V371_UPGRADED_COUNT: usize = 22;
pub const V371_ASSERTION_COUNT: usize = 107;

// (file, line, fn, machine, input_json, expected_json)
pub const UPSTREAM_V371_PROD_ASSERTIONS:
    &[(&str, i64, &str, &str, &str, &str)] = &[
    ("services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"episodes.m3u\",\"playlist\":true,\"relayPort\":9981}", "true"),
    ("services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"http://127.0.0.1:9981/play?p=example\",\"playlist\":false,\"relayPort\":9981}", "true"),
    ("services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"http://127.0.0.1:6677/proxy/play/show/E17.mp4\",\"playlist\":false,\"relayPort\":9981}", "true"),
    ("services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"http://localhost:9999/chunk?id=1\",\"playlist\":false,\"relayPort\":9981}", "true"),
    ("services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"http://[::1]:19972/proxy?do=test\",\"playlist\":false,\"relayPort\":9981}", "true"),
    ("services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"https://example.invalid/proxy/play/show/E17.mp4\",\"playlist\":false,\"relayPort\":9981}", "false"),
    ("services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"http://localhost:8096/Videos/1/stream\",\"playlist\":false,\"relayPort\":9981}", "false"),
    ("services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"file:///shows/E17.mp4\",\"playlist\":false,\"relayPort\":9981}", "false"),
    ("services/player/mpv_sessions.dart", 959, "waitForWindow", "mpvStartupStateMachine", "{\"ops\":[{\"tick\":0,\"op\":\"probe\",\"visible\":false},{\"tick\":1,\"op\":\"probe\",\"visible\":false},{\"tick\":2,\"op\":\"probe\",\"visible\":true}],\"timeoutTicks\":5,\"needsRelay\":true}", "{\"startup\":\"visible\",\"kills\":0,\"relayPlayback\":true}"),
    ("services/player/mpv_sessions.dart", 959, "waitForWindow", "mpvStartupStateMachine", "{\"ops\":[{\"tick\":0,\"op\":\"probe\",\"visible\":true}],\"timeoutTicks\":5,\"needsRelay\":false}", "{\"startup\":\"visible\",\"kills\":0,\"relayPlayback\":false}"),
    ("services/player/mpv_sessions.dart", 959, "waitForWindow", "mpvStartupStateMachine", "{\"ops\":[],\"timeoutTicks\":0,\"needsRelay\":true}", "{\"startup\":\"timedOut\",\"kills\":1,\"relayPlayback\":false}"),
    ("services/player/mpv_sessions.dart", 959, "waitForWindow", "mpvStartupStateMachine", "{\"ops\":[{\"tick\":0,\"op\":\"exit\"}],\"timeoutTicks\":5,\"needsRelay\":true}", "{\"startup\":\"exited\",\"kills\":0,\"relayPlayback\":false}"),
    ("services/player/mpv_sessions.dart", 959, "waitForWindow", "mpvStartupStateMachine", "{\"ops\":[{\"tick\":1,\"op\":\"cancel\"}],\"timeoutTicks\":5,\"needsRelay\":true}", "{\"startup\":\"cancelled\",\"kills\":1,\"relayPlayback\":false}"),
    ("services/player/mpv_sessions.dart", 1007, "shutdown", "mpvShutdownPolicy", "{\"owned\":true,\"windowCloseOk\":true}", "{\"wmClose\":true,\"kills\":0}"),
    ("services/player/mpv_sessions.dart", 1007, "shutdown", "mpvShutdownPolicy", "{\"owned\":true,\"windowCloseOk\":false}", "{\"wmClose\":false,\"kills\":1}"),
    ("services/relay/relay_access.dart", 1558, "_isLocalProxyFile", "relayIsLocalProxyFile", "{\"url\":\"http://127.0.0.1:6677/proxy/play/site/E17.mp4?id=17\",\"extension\":\".mp4\"}", "true"),
    ("services/relay/relay_access.dart", 1558, "_isLocalProxyFile", "relayIsLocalProxyFile", "{\"url\":\"http://localhost:6677/proxy/play/site/E17.MKV?id=17\",\"extension\":\".mkv\"}", "true"),
    ("services/relay/relay_access.dart", 1558, "_isLocalProxyFile", "relayIsLocalProxyFile", "{\"url\":\"http://[::1]:6677/proxy/play/site/E17.mp4\",\"extension\":\".mp4\"}", "true"),
    ("services/relay/relay_access.dart", 1558, "_isLocalProxyFile", "relayIsLocalProxyFile", "{\"url\":\"https://example.invalid/proxy/play/site/E17.mp4\",\"extension\":\".mp4\"}", "false"),
    ("services/relay/relay_access.dart", 1558, "_isLocalProxyFile", "relayIsLocalProxyFile", "{\"url\":\"http://127.0.0.1:6677/chunk?file=E17.mp4\",\"extension\":\".mp4\"}", "false"),
    ("services/relay/relay_access.dart", 1558, "_isLocalProxyFile", "relayIsLocalProxyFile", "{\"url\":\"http://127.0.0.1:6677/proxy/play/site/E17.m3u8\",\"extension\":\".mp4\"}", "false"),
    ("services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"bytes=100-199\",\"total\":1000}", "[100,199]"),
    ("services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"bytes=900-9900\",\"total\":1000}", "[900,999]"),
    ("services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"bytes=500-\",\"total\":1000}", "[500,999]"),
    ("services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"bytes=-100\",\"total\":1000}", "[900,999]"),
    ("services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"bytes=-5000\",\"total\":1000}", "[0,999]"),
    ("services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"items=0-9\",\"total\":1000}", "null"),
    ("services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"bytes=1000-\",\"total\":1000}", "null"),
    ("services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":200,\"contentRange\":\"\",\"contentLength\":1000,\"requested\":\"bytes=500-999\"}", "true"),
    ("services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":200,\"contentRange\":\"\",\"contentLength\":1000,\"requested\":\"bytes=0-999\"}", "false"),
    ("services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"bytes 0-99/1000\",\"contentLength\":100,\"requested\":\"bytes=0-999\"}", "false"),
    ("services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"bytes 100-199/1000\",\"contentLength\":100,\"requested\":\"bytes=100-999\"}", "false"),
    ("services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"bytes 0-99/1000\",\"contentLength\":100,\"requested\":\"bytes=500-999\"}", "true"),
    ("services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"hidden-response\",\"contentLength\":4,\"requested\":\"bytes=0-999\"}", "true"),
    ("services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"bytes 100-99/1000\",\"contentLength\":0,\"requested\":\"bytes=100-999\"}", "true"),
    ("services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"bytes 0-99/1000\",\"contentLength\":4,\"requested\":\"bytes=0-999\"}", "true"),
    ("services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"bytes 0-99/1000\",\"contentLength\":100,\"requested\":\"bytes=0-99,200-299\"}", "false"),
    ("services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":\"bytes=0-1048575\"}", "\"bytes=0-1048575\""),
    ("services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":\"bytes 0-100/200\"}", "\"bytes 0-100/200\""),
    ("services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":\"bytes=0-\"}", "\"bytes=0-\""),
    ("services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":\"\"}", "\"(无)\""),
    ("services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":null}", "\"(无)\""),
    ("services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":\"bytes=0-99,200-299\"}", "\"(已隐藏)\""),
    ("services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":\"bytes=0-99\\tX-Secret=a\"}", "\"(已隐藏)\""),
    ("services/relay/local_relay_io.dart", 1479, "_videoRange", "relayVideoRange", "{\"range\":\"bytes=0-\",\"total\":100000000}", "\"bytes=0-1048575\""),
    ("services/relay/local_relay_io.dart", 1479, "_videoRange", "relayVideoRange", "{\"range\":\"bytes=2097152-\",\"total\":100000000}", "\"bytes=2097152-10485759\""),
    ("services/relay/local_relay_io.dart", 1479, "_videoRange", "relayVideoRange", "{\"range\":\"bytes=0-999999999\",\"total\":500000}", "\"bytes=0-499999\""),
    ("services/relay/local_relay_io.dart", 1479, "_videoRange", "relayVideoRange", "{\"range\":\"bytes=100-199\",\"total\":1000}", "\"bytes=100-199\""),
    ("services/relay/local_relay_io.dart", 1479, "_videoRange", "relayVideoRange", "{\"range\":\"bytes=200-100\",\"total\":1000}", "null"),
    ("services/relay/local_relay_io.dart", 1479, "_videoRange", "relayVideoRange", "{\"range\":\"bytes=0-99,200-299\",\"total\":1000}", "null"),
    ("services/relay/local_relay_io.dart", 1514, "_cacheableContentType", "relayCacheableContentType", "{\"type\":\"\"}", "true"),
    ("services/relay/local_relay_io.dart", 1514, "_cacheableContentType", "relayCacheableContentType", "{\"type\":\"video/mp4\"}", "true"),
    ("services/relay/local_relay_io.dart", 1514, "_cacheableContentType", "relayCacheableContentType", "{\"type\":\"application/octet-stream\"}", "true"),
    ("services/relay/local_relay_io.dart", 1514, "_cacheableContentType", "relayCacheableContentType", "{\"type\":\"text/html; charset=utf-8\"}", "false"),
    ("services/relay/local_relay_io.dart", 1514, "_cacheableContentType", "relayCacheableContentType", "{\"type\":\"application/x-matroska\"}", "false"),
    ("services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":100,\"encoding\":\"\",\"contentType\":\"video/mp4\",\"proxyVideo\":false}", "true"),
    ("services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":100,\"encoding\":\"\",\"contentType\":\"application/x-matroska\",\"proxyVideo\":false}", "false"),
    ("services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":100,\"encoding\":\"\",\"contentType\":\"application/x-matroska\",\"proxyVideo\":true}", "true"),
    ("services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":100,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"proxyVideo\":true}", "true"),
    ("services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":100,\"encoding\":\"gzip\",\"contentType\":\"application/x-matroska\",\"proxyVideo\":true}", "false"),
    ("services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":0,\"encoding\":\"\",\"contentType\":\"video/mp4\",\"proxyVideo\":true}", "false"),
    ("services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":100,\"encoding\":\"\",\"contentType\":\"text/html\",\"proxyVideo\":true}", "false"),
    ("services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"example/Spider.class\"]}", "false"),
    ("services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"example/Spider.class\"]}", "false"),
    ("services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"classes.dex\"]}", "true"),
    ("services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"classes2.dex\"]}", "true"),
    ("services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"classes10.dex\"]}", "true"),
    ("services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"assets/classes.dex\"]}", "false"),
    ("services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"classes0.dex\",\"classes01.dex\",\"classes99.dex\"]}", "true"),
    ("services/jar_spider/jar_spider.dart", 156, "_cpSep", "jarClasspathSep", "{\"isWindows\":true}", "\";\""),
    ("services/jar_spider/jar_spider.dart", 156, "_cpSep", "jarClasspathSep", "{\"isWindows\":false}", "\":\""),
    ("services/update/update_service.dart", 1629, "compatible", "pickMacAssetCompatible", "{\"name\":\"MisaTV-1.7.4-macos-universal.dmg\",\"intel\":true}", "true"),
    ("services/update/update_service.dart", 1629, "compatible", "pickMacAssetCompatible", "{\"name\":\"MisaTV-1.7.4-macos-x86_64.dmg\",\"intel\":true}", "true"),
    ("services/update/update_service.dart", 1629, "compatible", "pickMacAssetCompatible", "{\"name\":\"MisaTV-1.7.4-macos-arm64.dmg\",\"intel\":true}", "false"),
    ("services/update/update_service.dart", 1629, "compatible", "pickMacAssetCompatible", "{\"name\":\"MisaTV-1.7.4-macos-arm64.dmg\",\"intel\":false}", "true"),
    ("services/update/update_service.dart", 1629, "compatible", "pickMacAssetCompatible", "{\"name\":\"MisaTV-1.7.4-macos.dmg\",\"intel\":false}", "true"),
    ("services/update/update_service.dart", 1629, "compatible", "pickMacAssetCompatible", "{\"name\":\"MisaTV-1.7.4-macos-x86_64-arm64.dmg\",\"intel\":true}", "false"),
    ("state/app_state.dart", 1675, "_requiresRating", "familyRequiresRating", "{\"member\":{\"child\":true,\"maxRating\":18,\"allowSearch\":true,\"allowDownloads\":true},\"device\":{\"maxRating\":18,\"allowSearch\":true,\"allowDownloads\":true}}", "true"),
    ("state/app_state.dart", 1675, "_requiresRating", "familyRequiresRating", "{\"member\":{\"child\":false,\"maxRating\":12,\"allowSearch\":true,\"allowDownloads\":true},\"device\":{\"maxRating\":18,\"allowSearch\":true,\"allowDownloads\":true}}", "true"),
    ("state/app_state.dart", 1675, "_requiresRating", "familyRequiresRating", "{\"member\":{\"child\":false,\"maxRating\":18,\"allowSearch\":false,\"allowDownloads\":true},\"device\":{\"maxRating\":18,\"allowSearch\":true,\"allowDownloads\":true}}", "false"),
    ("state/app_state.dart", 1675, "_requiresRating", "familyRequiresRating", "{\"member\":{\"child\":false,\"maxRating\":18,\"allowSearch\":true,\"allowDownloads\":true},\"device\":{\"maxRating\":18,\"allowSearch\":true,\"allowDownloads\":true}}", "false"),
    ("state/app_state.dart", 1702, "familyVodVerdict", "familyVodVerdict", "{\"blocked\":true,\"member\":{\"id\":\"m\"},\"restricted\":true,\"requiresRating\":false,\"approved\":false,\"baseVerdict\":\"unknownRating\"}", "\"blockedByFilter\""),
    ("state/app_state.dart", 1702, "familyVodVerdict", "familyVodVerdict", "{\"blocked\":false,\"member\":null,\"restricted\":false,\"requiresRating\":false,\"approved\":false,\"baseVerdict\":\"unknownRating\"}", "\"allowed\""),
    ("state/app_state.dart", 1702, "familyVodVerdict", "familyVodVerdict", "{\"blocked\":false,\"member\":{\"id\":\"m\"},\"restricted\":true,\"requiresRating\":false,\"approved\":false,\"baseVerdict\":\"unknownRating\"}", "\"allowed\""),
    ("state/app_state.dart", 1702, "familyVodVerdict", "familyVodVerdict", "{\"blocked\":false,\"member\":{\"id\":\"m\"},\"restricted\":true,\"requiresRating\":true,\"approved\":false,\"baseVerdict\":\"unknownRating\"}", "\"unknownRating\""),
    ("state/app_state.dart", 1702, "familyVodVerdict", "familyVodVerdict", "{\"blocked\":false,\"member\":{\"id\":\"m\"},\"restricted\":true,\"requiresRating\":true,\"approved\":true,\"baseVerdict\":\"guardianApproved\"}", "\"guardianApproved\""),
    ("state/app_state.dart", 4185, "preparePlay", "preparePlayExternalMkvDecision", "{\"url\":\"http://127.0.0.1:6677/proxy/play/site/E17.mkv\",\"flag\":\"夸克网盘\",\"forYaozhi\":true,\"forceRelay\":true,\"hls\":false,\"relayPort\":9981,\"proxyEnabled\":true,\"cacheVideo\":false}", "{\"externalMkv\":true,\"proxyMp4\":false,\"provider\":\"\",\"needsRelay\":true,\"cookieInject\":false}"),
    ("state/app_state.dart", 4185, "preparePlay", "preparePlayExternalMkvDecision", "{\"url\":\"http://127.0.0.1:6677/proxy/play/site/E17.mkv\",\"flag\":\"夸克网盘\",\"forYaozhi\":false,\"forceRelay\":true,\"hls\":false,\"relayPort\":9981,\"proxyEnabled\":true,\"cacheVideo\":false}", "{\"externalMkv\":false,\"proxyMp4\":false,\"provider\":\"\",\"needsRelay\":false,\"cookieInject\":false}"),
    ("state/app_state.dart", 4185, "preparePlay", "preparePlayExternalMkvDecision", "{\"url\":\"http://127.0.0.1:6677/proxy/play/site/E17.mkv\",\"flag\":\"夸克网盘\",\"forYaozhi\":true,\"forceRelay\":true,\"hls\":true,\"relayPort\":9981,\"proxyEnabled\":true,\"cacheVideo\":false}", "{\"externalMkv\":false,\"proxyMp4\":false,\"provider\":\"\",\"needsRelay\":false,\"cookieInject\":false}"),
    ("state/app_state.dart", 4185, "preparePlay", "preparePlayExternalMkvDecision", "{\"url\":\"http://127.0.0.1:6677/proxy/play/site/E17.mp4\",\"flag\":\"夸克网盘\",\"forYaozhi\":true,\"forceRelay\":true,\"hls\":false,\"relayPort\":9981,\"proxyEnabled\":true,\"cacheVideo\":false}", "{\"externalMkv\":false,\"proxyMp4\":true,\"provider\":\"\",\"needsRelay\":true,\"cookieInject\":false}"),
    ("state/app_state.dart", 4185, "preparePlay", "preparePlayExternalMkvDecision", "{\"url\":\"http://127.0.0.1:9981/proxy/play/site/E17.mkv\",\"flag\":\"夸克网盘\",\"forYaozhi\":true,\"forceRelay\":true,\"hls\":false,\"relayPort\":9981,\"proxyEnabled\":true,\"cacheVideo\":false}", "{\"externalMkv\":false,\"proxyMp4\":false,\"provider\":\"\",\"needsRelay\":false,\"cookieInject\":false}"),
    ("state/app_state.dart", 4185, "preparePlay", "preparePlayExternalMkvDecision", "{\"url\":\"https://pan.baidu.com/dlink/E17.mp4\",\"flag\":\"百度网盘\",\"forYaozhi\":false,\"forceRelay\":true,\"hls\":false,\"relayPort\":9981,\"proxyEnabled\":true,\"cacheVideo\":false}", "{\"externalMkv\":false,\"proxyMp4\":false,\"provider\":\"baidu\",\"needsRelay\":true,\"cookieInject\":true}"),
    ("ui/pages/home_page.dart", 1961, "_hiddenMessage", "homeHiddenMessage", "{\"keywordHidden\":2,\"profileHidden\":0}", "\"本页 2 条内容命中了屏蔽词，可在「功能 → 内容过滤」中调整。\""),
    ("ui/pages/home_page.dart", 1961, "_hiddenMessage", "homeHiddenMessage", "{\"keywordHidden\":0,\"profileHidden\":3}", "\"3 条内容缺少可信分级，当前档案暂不可见。请家长在「设置 → 家庭档案」中查看分级与许可。\""),
    ("ui/pages/home_page.dart", 1961, "_hiddenMessage", "homeHiddenMessage", "{\"keywordHidden\":1,\"profileHidden\":2}", "\"本页 1 条内容命中了屏蔽词，可在「功能 → 内容过滤」中调整。\\n2 条内容缺少可信分级，当前档案暂不可见。请家长在「设置 → 家庭档案」中查看分级与许可。\""),
    ("ui/pages/search_page.dart", 2262, "_hiddenMessage", "searchHiddenMessage", "{\"allowSearch\":false,\"ratingRestricted\":true,\"filterActive\":true,\"count\":4}", "\"当前档案未开启搜索，请在「设置 → 家庭档案」中查看权限。\""),
    ("ui/pages/search_page.dart", 2262, "_hiddenMessage", "searchHiddenMessage", "{\"allowSearch\":true,\"ratingRestricted\":true,\"filterActive\":true,\"count\":4}", "\"已隐藏 4 条结果，可在「设置 → 家庭档案」和「功能 → 内容过滤」中查看规则。\""),
    ("ui/pages/search_page.dart", 2262, "_hiddenMessage", "searchHiddenMessage", "{\"allowSearch\":true,\"ratingRestricted\":false,\"filterActive\":true,\"count\":2}", "\"已隐藏 2 条结果，可在「功能 → 内容过滤」中查看规则。\""),
    ("ui/pages/home_page.dart", 1976, "_scope", "homeScopeSignature", "{\"prev\":{\"profile\":\"p1\",\"site\":\"s1\",\"member\":\"m1\",\"keywords\":\"a\",\"ratingRestricted\":false},\"curr\":{\"profile\":\"p1\",\"site\":\"s1\",\"member\":\"m1\",\"keywords\":\"a\",\"ratingRestricted\":false}}", "false"),
    ("ui/pages/home_page.dart", 1976, "_scope", "homeScopeSignature", "{\"prev\":{\"profile\":\"p1\",\"site\":\"s1\",\"member\":\"m1\",\"keywords\":\"\",\"ratingRestricted\":true,\"allowancesSignature\":\"v1\"},\"curr\":{\"profile\":\"p1\",\"site\":\"s1\",\"member\":\"m1\",\"keywords\":\"\",\"ratingRestricted\":true,\"allowancesSignature\":\"v2\"}}", "true"),
    ("ui/pages/player_page.dart", 7214, "subtitle", "titleBarResolutionLabel", "{\"resolutionLabel\":\"1080p\",\"tvSemantics\":false,\"compact\":false,\"qualityInBar\":true}", "true"),
    ("ui/pages/player_page.dart", 7214, "subtitle", "titleBarResolutionLabel", "{\"resolutionLabel\":\"4K\",\"tvSemantics\":true,\"compact\":false,\"qualityInBar\":false}", "true"),
    ("ui/pages/player_page.dart", 7214, "subtitle", "titleBarResolutionLabel", "{\"resolutionLabel\":\"\",\"tvSemantics\":false,\"compact\":false,\"qualityInBar\":false}", "false"),
    ("services/player/external_playlist_io.dart", 183, "preparePlay", "externalPlaylistForYaozhi", "{\"episodesCount\":6,\"forYaozhi\":true,\"reviveTarget\":true}", "{\"generated\":true,\"forYaozhi\":true,\"revived\":true}"),
    ("services/player/external_playlist_io.dart", 183, "preparePlay", "externalPlaylistForYaozhi", "{\"episodesCount\":1,\"forYaozhi\":true,\"reviveTarget\":true}", "{\"generated\":false,\"forYaozhi\":false,\"revived\":false}"),
    ("core/platform/macos_abi.dart", 1, "isIntelMac", "macRuntimeArch", "{\"intel\":true}", "{\"pythonArch\":\"x86_64\",\"jreArch\":\"x64\",\"wheel\":\"macosx_10_9_x86_64\",\"supportSuffix\":\"-x64\",\"bundleSeedJre\":false,\"oldVersionCleanup\":false}"),
    ("core/platform/macos_abi.dart", 1, "isIntelMac", "macRuntimeArch", "{\"intel\":false}", "{\"pythonArch\":\"aarch64\",\"jreArch\":\"aarch64\",\"wheel\":\"macosx_11_0_arm64\",\"supportSuffix\":\"\",\"bundleSeedJre\":true,\"oldVersionCleanup\":false}"),
];
/// 真实消费点委托入口：上游 `needsMpvRelay` 1:1 实现。
pub fn needs_mpv_relay(url: &str, playlist: bool, relay_port: u16) -> bool {
    needs_mpv_relay_impl(url, playlist, relay_port)
}

/// 真实消费点委托入口：上游 `RelayAccessPolicy._isLocalProxyFile` 1:1 实现。
pub fn is_local_proxy_file(url: &str, extension: &str) -> bool {
    is_local_proxy_file_impl(url, extension)
}

/// 真实消费点委托入口：上游 `LocalRelay._wrongProxyRange` 1:1 实现。
pub fn wrong_proxy_range(status: i64, content_range: &str, content_length: i64, requested: Option<&str>) -> bool {
    wrong_proxy_range_impl(status, content_range, content_length, requested)
}

/// 真实消费点委托入口：上游 `LocalRelay._videoRange` 1:1 实现。
pub fn video_range(range_hdr: Option<&str>, total: Option<i64>) -> Option<String> {
    video_range_impl(range_hdr, total)
}

/// 真实消费点委托入口：上游 `LocalRelay._canResumeMedia` 1:1 实现。
pub fn can_resume_media(content_length: i64, encoding: &str, content_type: &str, proxy_video: bool) -> bool {
    can_resume_media_impl(content_length, encoding, content_type, proxy_video)
}

/// 真实消费点委托入口：上游 `JarSpiderService._cpSep` 1:1 实现。
pub fn classpath_sep(is_windows: bool) -> &'static str {
    if is_windows { ";" } else { ":" }
}

/// 真实消费点委托入口：上游 `UpdateService._pickMacAsset` 架构兼容 1:1 实现。
pub fn mac_asset_compatible(name: &str, intel: bool) -> bool {
    mac_asset_compatible_impl(name, intel)
}

fn s<'a>(q: &'a Value, k: &str) -> &'a str {
    q.get(k).and_then(Value::as_str).unwrap_or("")
}

fn b(q: &Value, k: &str) -> bool {
    q.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn i(q: &Value, k: &str) -> i64 {
    q.get(k).and_then(Value::as_i64).unwrap_or(0)
}

fn opt_i(q: &Value, k: &str) -> Option<i64> {
    q.get(k).and_then(Value::as_i64)
}

fn opt_s<'a>(q: &'a Value, k: &str) -> Option<&'a str> {
    q.get(k).and_then(Value::as_str)
}

fn local_host(host: &str) -> bool {
    host == "localhost" || host == "127.0.0.1" || host == "::1"
}

fn parsed_uri(url: &str) -> Option<url::Url> {
    url::Url::parse(url).ok()
}

fn uri_host(u: &url::Url) -> String {
    u.host_str().unwrap_or("").trim_start_matches('[').trim_end_matches(']').to_string()
}

fn uri_port(u: &url::Url) -> u16 {
    u.port_or_known_default().unwrap_or(0)
}

// ---------------------------------------------------------------- mpv_sessions.dart
fn needs_mpv_relay_impl(url: &str, playlist: bool, relay_port: u16) -> bool {
    if playlist {
        return true;
    }
    let Some(u) = parsed_uri(url) else { return false };
    if (u.scheme() != "http" && u.scheme() != "https") || !local_host(&uri_host(&u)) {
        return false;
    }
    let path = u.path();
    uri_port(&u) == relay_port
        || path == "/chunk"
        || path == "/proxy"
        || path.starts_with("/proxy/play/")
}

fn mpv_startup_state_machine(q: &Value) -> Value {
    let ops = q.get("ops").and_then(Value::as_array).cloned().unwrap_or_default();
    let timeout_ticks = i(q, "timeoutTicks");
    let needs_relay = b(q, "needsRelay");
    let mut closing = b(q, "closing");
    let mut owned = true;
    let mut opened = false;
    let mut kills = 0;
    let mut idx = 0usize;
    let mut sorted: Vec<Value> = ops.into_iter().collect();
    sorted.sort_by_key(|o| i(o, "tick"));
    let finish = |startup: &str, kills: i64, relay: bool| json!({
        "startup": startup, "kills": kills, "relayPlayback": relay,
    });
    for tick in 0..=timeout_ticks {
        if closing {
            return finish("cancelled", kills + if owned && !opened { 1 } else { 0 }, false);
        }
        while idx < sorted.len() && i(&sorted[idx], "tick") == tick {
            let op = s(&sorted[idx], "op");
            if op == "exit" {
                owned = false;
            } else if op == "cancel" {
                return finish("cancelled", kills + if owned && !opened { 1 } else { 0 }, false);
            } else if op == "closing" {
                closing = true;
            }
            idx += 1;
        }
        if !owned {
            return finish("exited", kills, false);
        }
        if sorted.iter().any(|o| i(o, "tick") == tick && s(o, "op") == "probe" && b(o, "visible")) {
            opened = true;
            return finish("visible", kills, needs_relay);
        }
        if tick >= timeout_ticks {
            return finish("timedOut", kills + if owned && !opened { 1 } else { 0 }, false);
        }
    }
    finish("timedOut", kills + if owned { 1 } else { 0 }, false)
}

fn mpv_shutdown_policy(q: &Value) -> Value {
    let owned = b(q, "owned");
    let ok = b(q, "windowCloseOk");
    json!({
        "wmClose": owned && ok,
        "kills": if owned && !ok { 1 } else { 0 },
    })
}

// ---------------------------------------------------------------- relay_access.dart
fn is_local_proxy_file_impl(url: &str, extension: &str) -> bool {
    let Some(u) = parsed_uri(url) else { return false };
    local_host(&uri_host(&u))
        && u.path().starts_with("/proxy/play/")
        && u.path().to_ascii_lowercase().ends_with(&extension.to_ascii_lowercase())
}

// ---------------------------------------------------------------- local_relay_io.dart
static RE_BYTE_RANGE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^bytes\s+(\d+)-(\d+)/(\d+)$").unwrap());
static RE_LOG_RANGE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)^bytes(?:=(?:\d{1,19}-\d{0,19}|-\d{1,19})| (?:\d{1,19}-\d{1,19}|\*)/(?:\d{1,19}|\*))$"#).unwrap()
});
static RE_VIDEO_RANGE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^bytes=(\d+)-(\d*)$").unwrap());

fn relay_parse_byte_range(raw: &str, total: i64) -> Option<(i64, i64)> {
    let lower = raw.to_ascii_lowercase();
    if !lower.starts_with("bytes=") {
        return None;
    }
    let spec = lower[6..].split(',').next().unwrap_or("").trim();
    let (left, right) = spec.split_once('-')?;
    let left = left.trim();
    let right = right.trim();
    if left.is_empty() {
        let suffix = right.parse::<i64>().ok()?;
        if suffix <= 0 {
            return None;
        }
        let start = if suffix >= total { 0 } else { total - suffix };
        return Some((start, total - 1));
    }
    let start = left.parse::<i64>().ok()?;
    if start < 0 || start >= total {
        return None;
    }
    if right.is_empty() {
        return Some((start, total - 1));
    }
    let end = right.parse::<i64>().ok()?;
    if end < start {
        return None;
    }
    Some((start, end.min(total - 1)))
}

fn wrong_proxy_range_impl(status: i64, content_range: &str, content_length: i64, requested: Option<&str>) -> bool {
    let Some(req) = requested else { return false };
    if req.contains(',') {
        return false;
    }
    if status == 200 {
        return !req.to_ascii_lowercase().starts_with("bytes=0-");
    }
    if status != 206 {
        return false;
    }
    let m = RE_BYTE_RANGE.captures(content_range);
    let total = m.as_ref().and_then(|c| c.get(3)).and_then(|v| v.as_str().parse::<i64>().ok()).unwrap_or(0);
    let first = m.as_ref().and_then(|c| c.get(1)).and_then(|v| v.as_str().parse::<i64>().ok()).unwrap_or(-1);
    let last = m.as_ref().and_then(|c| c.get(2)).and_then(|v| v.as_str().parse::<i64>().ok()).unwrap_or(-1);
    let Some((exp_first, exp_last)) = relay_parse_byte_range(req, total) else { return true };
    first != exp_first || last < first || last > exp_last
        || (content_length >= 0 && content_length != last - first + 1)
}

pub fn range_for_log(value: Option<&str>) -> String {
    match value {
        None | Some("") => "(无)".to_string(),
        Some(v) if RE_LOG_RANGE.is_match(v) => v.to_string(),
        Some(_) => "(已隐藏)".to_string(),
    }
}

fn video_range_impl(range_hdr: Option<&str>, total: Option<i64>) -> Option<String> {
    let cap = RE_VIDEO_RANGE.captures(range_hdr?)?;
    let start = cap.get(1)?.as_str().parse::<i64>().ok()?;
    let end_text = cap.get(2)?.as_str();
    let end = if end_text.is_empty() { None } else { Some(end_text.parse::<i64>().ok()?) };
    if let Some(e) = end {
        if e < start {
            return None;
        }
    }
    let mut last = start + if start == 0 { 1024 * 1024 } else { 8 * 1024 * 1024 } - 1;
    if let Some(t) = total {
        last = last.min(t - 1);
    }
    if let Some(e) = end {
        last = last.min(e);
    }
    if last >= start {
        Some(format!("bytes={start}-{last}"))
    } else {
        None
    }
}

fn cacheable_content_type(t: &str) -> bool {
    let v = t.to_ascii_lowercase();
    if v.is_empty() {
        return true;
    }
    v.starts_with("video/")
        || v.starts_with("audio/")
        || v.starts_with("image/")
        || v.contains("octet-stream")
        || v.contains("mp2t")
        || v.contains("mp4")
}

fn can_resume_media_impl(content_length: i64, encoding: &str, content_type: &str, proxy_video: bool) -> bool {
    if content_length <= 0 {
        return false;
    }
    if !encoding.is_empty() && !(proxy_video && encoding.to_ascii_lowercase() == "identity") {
        return false;
    }
    let ct = content_type.to_ascii_lowercase();
    (proxy_video && ct == "application/x-matroska") || cacheable_content_type(&ct)
}

// ---------------------------------------------------------------- jar_spider.dart
static RE_DEX_ROOT: Lazy<Regex> = Lazy::new(|| Regex::new(r"^classes(?:[1-9][0-9]*)?\.dex$").unwrap());

pub fn dispatch_jar_has_dex(names: &[Value]) -> bool {
    jar_has_dex(names)
}

fn jar_has_dex(names: &[Value]) -> bool {
    names.iter().any(|n| n.as_str().map(|v| RE_DEX_ROOT.is_match(v)).unwrap_or(false))
}

// ---------------------------------------------------------------- update_service.dart
fn has_platform_token(name: &str, tokens: &[&str]) -> bool {
    let lower = name.to_ascii_lowercase();
    for token in tokens {
        let re = Regex::new(&format!(r"(?i)(^|[-_.]){}([-_.]|$)", regex::escape(token))).unwrap();
        if re.is_match(&lower) {
            return true;
        }
    }
    false
}

fn mac_asset_compatible_impl(name: &str, intel: bool) -> bool {
    if has_platform_token(name, &["universal", "universal2"]) {
        return true;
    }
    let x64 = has_platform_token(name, &["x86_64", "x64", "intel", "amd64"]);
    let arm = has_platform_token(name, &["arm64", "aarch64"]);
    if intel { x64 && !arm } else { !x64 }
}

// ---------------------------------------------------------------- app_state.dart
fn clamp_rating(v: i64) -> i64 {
    v.clamp(0, 18)
}

fn effective_limits(member: &Value, device: &Value) -> (i64, bool, bool) {
    let mr = clamp_rating(i(member, "maxRating"));
    let dr = clamp_rating(i(device, "maxRating"));
    (mr.min(dr),
     b(member, "allowSearch") && b(device, "allowSearch"),
     b(member, "allowDownloads") && b(device, "allowDownloads"))
}

pub fn family_requires_rating(member: &Value, device: &Value) -> bool {
    b(member, "child") || effective_limits(member, device).0 < 18
}

fn family_vod_verdict(q: &Value) -> Value {
    let blocked = b(q, "blocked");
    let member = q.get("member").filter(|v| !v.is_null());
    let restricted = b(q, "restricted");
    let requires_rating = b(q, "requiresRating");
    let approved = b(q, "approved");
    let base = s(q, "baseVerdict");
    if member.is_none() || !restricted || blocked {
        return json!(if blocked { "blockedByFilter" } else { "allowed" });
    }
    let final_approved = requires_rating && approved;
    let mut verdict = base.to_string();
    if !final_approved && base == "guardianApproved" {
        verdict = "unknownRating".to_string();
    }
    if !requires_rating && verdict == "unknownRating" {
        verdict = "allowed".to_string();
    }
    json!(verdict)
}

fn prepare_play_decision(q: &Value) -> Value {
    let url = s(q, "url");
    let for_yaozhi = b(q, "forYaozhi");
    let force_relay = b(q, "forceRelay");
    let hls = b(q, "hls");
    let relay_port = i(q, "relayPort") as u16;
    let proxy_enabled = b(q, "proxyEnabled");
    let cache_video = b(q, "cacheVideo");
    let u = parsed_uri(url);
    let uport = u.as_ref().map(uri_port).unwrap_or(0);
    let host = u.as_ref().map(uri_host).unwrap_or_default().to_ascii_lowercase();
    let local_proxy = local_host(&host);
    let external_mkv = for_yaozhi && !hls && is_local_proxy_file_impl(url, ".mkv") && uport != relay_port;
    let proxy_mp4 = is_local_proxy_file_impl(url, ".mp4");
    let hl = host.to_ascii_lowercase();
    let provider = if proxy_mp4 || external_mkv {
        ""
    } else if hl.contains("quark.cn") {
        "quark"
    } else if hl.contains("uc.cn") || hl.contains("ucweb.com") {
        "uc"
    } else if hl.contains("baidu.com") || hl.contains("baidupcs.com") || hl.contains("bcebos.com") {
        "baidu"
    } else if hl.ends_with("bilibili.com") || hl.ends_with("bilivideo.com")
        || hl.ends_with("bilivideo.cn") || hl.ends_with("hdslb.com") {
        "bili"
    } else {
        ""
    };
    let needs_relay = external_mkv
        || (force_relay && proxy_mp4 && uport != relay_port)
        || (force_relay && (proxy_enabled || cache_video) && !local_proxy);
    json!({
        "externalMkv": external_mkv,
        "proxyMp4": proxy_mp4,
        "provider": provider,
        "needsRelay": needs_relay,
        "cookieInject": !provider.is_empty(),
    })
}

// ---------------------------------------------------------------- UI 文案与作用域
fn home_hidden_message(q: &Value) -> String {
    let k = i(q, "keywordHidden");
    let p = i(q, "profileHidden");
    let mut lines = Vec::new();
    if k > 0 {
        lines.push(format!("本页 {k} 条内容命中了屏蔽词，可在「功能 → 内容过滤」中调整。"));
    }
    if p > 0 {
        lines.push(format!("{p} 条内容缺少可信分级，当前档案暂不可见。请家长在「设置 → 家庭档案」中查看分级与许可。"));
    }
    lines.join("\n")
}

fn search_hidden_message(q: &Value) -> String {
    if !b(q, "allowSearch") {
        return "当前档案未开启搜索，请在「设置 → 家庭档案」中查看权限。".to_string();
    }
    let mut parts = Vec::new();
    if b(q, "ratingRestricted") {
        parts.push("「设置 → 家庭档案」");
    }
    if b(q, "filterActive") {
        parts.push("「功能 → 内容过滤」");
    }
    format!("已隐藏 {} 条结果，可在{}中查看规则。", i(q, "count"), parts.join("和"))
}

fn home_scope_changed(q: &Value) -> bool {
    let prev = q.get("prev").unwrap_or(&Value::Null);
    let curr = q.get("curr").unwrap_or(&Value::Null);
    let restricted = b(prev, "ratingRestricted") || b(curr, "ratingRestricted");
    for key in ["profile", "site", "member", "keywords"] {
        if prev.get(key) != curr.get(key) {
            return true;
        }
    }
    if restricted {
        prev.get("allowancesSignature") != curr.get("allowancesSignature")
    } else {
        false
    }
}

fn title_bar_resolution(q: &Value) -> bool {
    !s(q, "resolutionLabel").is_empty()
}

fn external_playlist_for_yaozhi(q: &Value) -> Value {
    let generated = i(q, "episodesCount") >= 2;
    json!({
        "generated": generated,
        "forYaozhi": generated && b(q, "forYaozhi"),
        "revived": generated && b(q, "reviveTarget"),
    })
}

fn mac_runtime_arch(q: &Value) -> Value {
    let intel = b(q, "intel");
    json!({
        "pythonArch": if intel { "x86_64" } else { "aarch64" },
        "jreArch": if intel { "x64" } else { "aarch64" },
        "wheel": if intel { "macosx_10_9_x86_64" } else { "macosx_11_0_arm64" },
        "supportSuffix": if intel { "-x64" } else { "" },
        "bundleSeedJre": !intel,
        "oldVersionCleanup": false,
    })
}

fn dispatch_v371(machine: &str, q: &Value) -> Option<String> {
    let v = match machine {
        "needsMpvRelay" => json!(needs_mpv_relay_impl(s(q, "url"), b(q, "playlist"), i(q, "relayPort") as u16)),
        "mpvStartupStateMachine" => mpv_startup_state_machine(q),
        "mpvShutdownPolicy" => mpv_shutdown_policy(q),
        "relayIsLocalProxyFile" => json!(is_local_proxy_file_impl(s(q, "url"), s(q, "extension"))),
        "relayParseByteRange" => match relay_parse_byte_range(s(q, "raw"), i(q, "total")) {
            Some((a, b)) => json!([a, b]),
            None => Value::Null,
        },
        "relayWrongProxyRange" => json!(wrong_proxy_range_impl(
            i(q, "status"), s(q, "contentRange"), i(q, "contentLength"), opt_s(q, "requested"))),
        "relayRangeForLog" => json!(range_for_log(opt_s(q, "value"))),
        "relayVideoRange" => match video_range_impl(opt_s(q, "range"), opt_i(q, "total")) {
            Some(v) => json!(v),
            None => Value::Null,
        },
        "relayCacheableContentType" => json!(cacheable_content_type(s(q, "type"))),
        "relayCanResumeMedia" => json!(can_resume_media_impl(
            i(q, "contentLength"), s(q, "encoding"), s(q, "contentType"), b(q, "proxyVideo"))),
        "jarHasDex" => json!(jar_has_dex(q.get("names").and_then(Value::as_array).map(|v| v.as_slice()).unwrap_or(&[]))),
        "jarClasspathSep" => json!(classpath_sep(b(q, "isWindows"))),
        "pickMacAssetCompatible" => json!(mac_asset_compatible_impl(s(q, "name"), b(q, "intel"))),
        "familyRequiresRating" => {
            let member = q.get("member").unwrap_or(&Value::Null);
            let device = q.get("device").unwrap_or(&Value::Null);
            json!(family_requires_rating(member, device))
        }
        "familyVodVerdict" => family_vod_verdict(q),
        "preparePlayExternalMkvDecision" => prepare_play_decision(q),
        "homeHiddenMessage" => json!(home_hidden_message(q)),
        "searchHiddenMessage" => json!(search_hidden_message(q)),
        "homeScopeSignature" => json!(home_scope_changed(q)),
        "titleBarResolutionLabel" => json!(title_bar_resolution(q)),
        "externalPlaylistForYaozhi" => external_playlist_for_yaozhi(q),
        "macRuntimeArch" => mac_runtime_arch(q),
        _ => return None,
    };
    Some(v.to_string())
}

pub fn verify_v371() -> Value {
    let mut checked = 0;
    let mut failures = Vec::new();
    for row in UPSTREAM_V371_PROD_ASSERTIONS {
        let q: Value = serde_json::from_str(row.4).unwrap_or(Value::Null);
        let actual = dispatch_v371(row.3, &q);
        checked += 1;
        let matches = match actual.as_deref() {
            None => false,
            Some(a) => {
                if a == row.5 {
                    true
                } else {
                    match (serde_json::from_str::<Value>(a), serde_json::from_str::<Value>(row.5)) {
                        (Ok(l), Ok(r)) => l == r,
                        _ => false,
                    }
                }
            }
        };
        if !matches {
            failures.push(json!({
                "file": row.0, "line": row.1, "fn": row.2, "machine": row.3,
                "expected": row.5, "actual": actual,
            }));
        }
    }
    json!({
        "checked": checked,
        "total": V371_ASSERTION_COUNT,
        "failures": failures,
        "upstreamHead": UPSTREAM_HEAD,
        "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "verify" => verify_v371(),
        "audit" => {
            let mut by_machine = serde_json::Map::new();
            for row in UPSTREAM_V371_PROD_ASSERTIONS {
                *by_machine.entry(row.3.to_string()).or_insert(json!(0)) =
                    json!(by_machine.get(row.3).and_then(Value::as_i64).unwrap_or(0) + 1);
            }
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "nontrivialProdFunctions": N_PROD_FUNCTIONS,
                "v371Upgraded": V371_UPGRADED_COUNT,
                "v371Assertions": V371_ASSERTION_COUNT,
                "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
                "byMachine": by_machine,
            })
        }
        "replay" => {
            let machine = s(q, "machine");
            json!({ "machine": machine, "actual": dispatch_v371(machine, q) })
        }
        _ => {
            let filter = s(q, "filter").to_ascii_lowercase();
            let items: Vec<Value> = UPSTREAM_V371_PROD_ASSERTIONS
                .iter()
                .filter(|r| filter.is_empty()
                    || format!("{} {} {} {}", r.0, r.2, r.3, r.5).to_ascii_lowercase().contains(&filter))
                .map(|r| json!({
                    "file": r.0, "line": r.1, "fn": r.2, "machine": r.3,
                    "input": serde_json::from_str::<Value>(r.4).unwrap_or(Value::Null),
                    "expected": serde_json::from_str::<Value>(r.5).unwrap_or(Value::Null),
                }))
                .collect();
            json!({ "total": items.len(), "items": items })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v371_upstream_sync_zero_deviation() {
        let r = verify_v371();
        assert_eq!(r["checked"], V371_ASSERTION_COUNT as i64);
        assert_eq!(r["total"], V371_ASSERTION_COUNT as i64);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn prior_assertions_still_zero_deviation() {
        let r367 = crate::services::v367_production_algorithm_ops::verify_v367();
        assert_eq!(r367["failures"].as_array().unwrap().len(), 0, "{}", r367);
        let r368 = crate::services::v368_production_algorithm_batch_ops::verify_v368();
        assert_eq!(r368["failures"].as_array().unwrap().len(), 0, "{}", r368);
        let r369 = crate::services::v369_production_algorithm_batch_ops::verify_v369();
        assert_eq!(r369["failures"].as_array().unwrap().len(), 0, "{}", r369);
        let r370 = crate::services::v370_upstream_final_ops::verify_v370();
        assert_eq!(r370["failures"].as_array().unwrap().len(), 0, "{}", r370);
        let r = crate::services::v366_full_assertions_ops::verify_all();
        assert_eq!(r["checked"], 677);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn edge_cases_match_upstream_semantics() {
        assert_eq!(needs_mpv_relay("episodes.m3u", true, 9981), true);
        assert_eq!(needs_mpv_relay("http://localhost:8096/Videos/1/stream", false, 9981), false);
        assert_eq!(is_local_proxy_file("http://127.0.0.1:6677/proxy/play/E17.MKV", ".mkv"), true);
        assert_eq!(is_local_proxy_file("http://127.0.0.1:6677/chunk?file=E17.mp4", ".mp4"), false);
        assert_eq!(wrong_proxy_range(200, "", 100, Some("bytes=500-999")), true);
        assert_eq!(wrong_proxy_range(200, "", 100, Some("bytes=0-99")), false);
        assert_eq!(video_range(Some("bytes=0-"), Some(100000000)), Some("bytes=0-1048575".to_string()));
        assert_eq!(can_resume_media(100, "identity", "application/x-matroska", true), true);
        assert_eq!(can_resume_media(100, "gzip", "application/x-matroska", true), false);
        assert_eq!(classpath_sep(true), ";");
        assert_eq!(mac_asset_compatible("MisaTV-macos-arm64.dmg", true), false);
        assert_eq!(range_for_log(Some("bytes=0-99\tX-Secret=a")), "(已隐藏)");
    }
}
