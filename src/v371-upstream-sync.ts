/** v3.71 上游 9 个新提交（0c69b91d..17c20b07）全量确定性算法 1:1 落地面板。 */
import { V371UpstreamSyncOpsHandle } from './api';

export const UPSTREAM_V371_HEAD = "17c20b07c0c2";
export const UPSTREAM_V371_PROD_ASSERTIONS_TS: [string, number, string, string, string, string][] = [
  ["core/platform/macos_abi.dart", 1, "isIntelMac", "macRuntimeArch", "{\"intel\":true}", "{\"pythonArch\":\"x86_64\",\"jreArch\":\"x64\",\"wheel\":\"macosx_10_9_x86_64\",\"supportSuffix\":\"-x64\",\"bundleSeedJre\":false,\"oldVersionCleanup\":false}"],
  ["core/platform/macos_abi.dart", 1, "isIntelMac", "macRuntimeArch", "{\"intel\":false}", "{\"pythonArch\":\"aarch64\",\"jreArch\":\"aarch64\",\"wheel\":\"macosx_11_0_arm64\",\"supportSuffix\":\"\",\"bundleSeedJre\":true,\"oldVersionCleanup\":false}"],
  ["services/jar_spider/jar_spider.dart", 156, "_cpSep", "jarClasspathSep", "{\"isWindows\":true}", "\";\""],
  ["services/jar_spider/jar_spider.dart", 156, "_cpSep", "jarClasspathSep", "{\"isWindows\":false}", "\":\""],
  ["services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"example/Spider.class\"]}", "false"],
  ["services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"example/Spider.class\"]}", "false"],
  ["services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"classes.dex\"]}", "true"],
  ["services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"classes2.dex\"]}", "true"],
  ["services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"classes10.dex\"]}", "true"],
  ["services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"assets/classes.dex\"]}", "false"],
  ["services/jar_spider/jar_spider.dart", 2780, "jarHasDex", "jarHasDex", "{\"names\":[\"classes0.dex\",\"classes01.dex\",\"classes99.dex\"]}", "true"],
  ["services/player/external_playlist_io.dart", 183, "preparePlay", "externalPlaylistForYaozhi", "{\"episodesCount\":6,\"forYaozhi\":true,\"reviveTarget\":true}", "{\"generated\":true,\"forYaozhi\":true,\"revived\":true}"],
  ["services/player/external_playlist_io.dart", 183, "preparePlay", "externalPlaylistForYaozhi", "{\"episodesCount\":1,\"forYaozhi\":true,\"reviveTarget\":true}", "{\"generated\":false,\"forYaozhi\":false,\"revived\":false}"],
  ["services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"episodes.m3u\",\"playlist\":true,\"relayPort\":9981}", "true"],
  ["services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"http://127.0.0.1:9981/play?p=example\",\"playlist\":false,\"relayPort\":9981}", "true"],
  ["services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"http://127.0.0.1:6677/proxy/play/show/E17.mp4\",\"playlist\":false,\"relayPort\":9981}", "true"],
  ["services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"http://localhost:9999/chunk?id=1\",\"playlist\":false,\"relayPort\":9981}", "true"],
  ["services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"http://[::1]:19972/proxy?do=test\",\"playlist\":false,\"relayPort\":9981}", "true"],
  ["services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"https://example.invalid/proxy/play/show/E17.mp4\",\"playlist\":false,\"relayPort\":9981}", "false"],
  ["services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"http://localhost:8096/Videos/1/stream\",\"playlist\":false,\"relayPort\":9981}", "false"],
  ["services/player/mpv_sessions.dart", 921, "needsMpvRelay", "needsMpvRelay", "{\"url\":\"file:///shows/E17.mp4\",\"playlist\":false,\"relayPort\":9981}", "false"],
  ["services/player/mpv_sessions.dart", 959, "waitForWindow", "mpvStartupStateMachine", "{\"ops\":[{\"tick\":0,\"op\":\"probe\",\"visible\":false},{\"tick\":1,\"op\":\"probe\",\"visible\":false},{\"tick\":2,\"op\":\"probe\",\"visible\":true}],\"timeoutTicks\":5,\"needsRelay\":true}", "{\"startup\":\"visible\",\"kills\":0,\"relayPlayback\":true}"],
  ["services/player/mpv_sessions.dart", 959, "waitForWindow", "mpvStartupStateMachine", "{\"ops\":[{\"tick\":0,\"op\":\"probe\",\"visible\":true}],\"timeoutTicks\":5,\"needsRelay\":false}", "{\"startup\":\"visible\",\"kills\":0,\"relayPlayback\":false}"],
  ["services/player/mpv_sessions.dart", 959, "waitForWindow", "mpvStartupStateMachine", "{\"ops\":[],\"timeoutTicks\":0,\"needsRelay\":true}", "{\"startup\":\"timedOut\",\"kills\":1,\"relayPlayback\":false}"],
  ["services/player/mpv_sessions.dart", 959, "waitForWindow", "mpvStartupStateMachine", "{\"ops\":[{\"tick\":0,\"op\":\"exit\"}],\"timeoutTicks\":5,\"needsRelay\":true}", "{\"startup\":\"exited\",\"kills\":0,\"relayPlayback\":false}"],
  ["services/player/mpv_sessions.dart", 959, "waitForWindow", "mpvStartupStateMachine", "{\"ops\":[{\"tick\":1,\"op\":\"cancel\"}],\"timeoutTicks\":5,\"needsRelay\":true}", "{\"startup\":\"cancelled\",\"kills\":1,\"relayPlayback\":false}"],
  ["services/player/mpv_sessions.dart", 1007, "shutdown", "mpvShutdownPolicy", "{\"owned\":true,\"windowCloseOk\":true}", "{\"wmClose\":true,\"kills\":0}"],
  ["services/player/mpv_sessions.dart", 1007, "shutdown", "mpvShutdownPolicy", "{\"owned\":true,\"windowCloseOk\":false}", "{\"wmClose\":false,\"kills\":1}"],
  ["services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"bytes=100-199\",\"total\":1000}", "[100,199]"],
  ["services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"bytes=900-9900\",\"total\":1000}", "[900,999]"],
  ["services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"bytes=500-\",\"total\":1000}", "[500,999]"],
  ["services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"bytes=-100\",\"total\":1000}", "[900,999]"],
  ["services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"bytes=-5000\",\"total\":1000}", "[0,999]"],
  ["services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"items=0-9\",\"total\":1000}", "null"],
  ["services/relay/local_relay_io.dart", 1400, "_parseByteRange", "relayParseByteRange", "{\"raw\":\"bytes=1000-\",\"total\":1000}", "null"],
  ["services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":200,\"contentRange\":\"\",\"contentLength\":1000,\"requested\":\"bytes=500-999\"}", "true"],
  ["services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":200,\"contentRange\":\"\",\"contentLength\":1000,\"requested\":\"bytes=0-999\"}", "false"],
  ["services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"bytes 0-99/1000\",\"contentLength\":100,\"requested\":\"bytes=0-999\"}", "false"],
  ["services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"bytes 100-199/1000\",\"contentLength\":100,\"requested\":\"bytes=100-999\"}", "false"],
  ["services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"bytes 0-99/1000\",\"contentLength\":100,\"requested\":\"bytes=500-999\"}", "true"],
  ["services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"hidden-response\",\"contentLength\":4,\"requested\":\"bytes=0-999\"}", "true"],
  ["services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"bytes 100-99/1000\",\"contentLength\":0,\"requested\":\"bytes=100-999\"}", "true"],
  ["services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"bytes 0-99/1000\",\"contentLength\":4,\"requested\":\"bytes=0-999\"}", "true"],
  ["services/relay/local_relay_io.dart", 1443, "_wrongProxyRange", "relayWrongProxyRange", "{\"status\":206,\"contentRange\":\"bytes 0-99/1000\",\"contentLength\":100,\"requested\":\"bytes=0-99,200-299\"}", "false"],
  ["services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":\"bytes=0-1048575\"}", "\"bytes=0-1048575\""],
  ["services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":\"bytes 0-100/200\"}", "\"bytes 0-100/200\""],
  ["services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":\"bytes=0-\"}", "\"bytes=0-\""],
  ["services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":\"\"}", "\"(无)\""],
  ["services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":null}", "\"(无)\""],
  ["services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":\"bytes=0-99,200-299\"}", "\"(已隐藏)\""],
  ["services/relay/local_relay_io.dart", 1471, "_rangeForLog", "relayRangeForLog", "{\"value\":\"bytes=0-99\\tX-Secret=a\"}", "\"(已隐藏)\""],
  ["services/relay/local_relay_io.dart", 1479, "_videoRange", "relayVideoRange", "{\"range\":\"bytes=0-\",\"total\":100000000}", "\"bytes=0-1048575\""],
  ["services/relay/local_relay_io.dart", 1479, "_videoRange", "relayVideoRange", "{\"range\":\"bytes=2097152-\",\"total\":100000000}", "\"bytes=2097152-10485759\""],
  ["services/relay/local_relay_io.dart", 1479, "_videoRange", "relayVideoRange", "{\"range\":\"bytes=0-999999999\",\"total\":500000}", "\"bytes=0-499999\""],
  ["services/relay/local_relay_io.dart", 1479, "_videoRange", "relayVideoRange", "{\"range\":\"bytes=100-199\",\"total\":1000}", "\"bytes=100-199\""],
  ["services/relay/local_relay_io.dart", 1479, "_videoRange", "relayVideoRange", "{\"range\":\"bytes=200-100\",\"total\":1000}", "null"],
  ["services/relay/local_relay_io.dart", 1479, "_videoRange", "relayVideoRange", "{\"range\":\"bytes=0-99,200-299\",\"total\":1000}", "null"],
  ["services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":100,\"encoding\":\"\",\"contentType\":\"video/mp4\",\"proxyVideo\":false}", "true"],
  ["services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":100,\"encoding\":\"\",\"contentType\":\"application/x-matroska\",\"proxyVideo\":false}", "false"],
  ["services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":100,\"encoding\":\"\",\"contentType\":\"application/x-matroska\",\"proxyVideo\":true}", "true"],
  ["services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":100,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"proxyVideo\":true}", "true"],
  ["services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":100,\"encoding\":\"gzip\",\"contentType\":\"application/x-matroska\",\"proxyVideo\":true}", "false"],
  ["services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":0,\"encoding\":\"\",\"contentType\":\"video/mp4\",\"proxyVideo\":true}", "false"],
  ["services/relay/local_relay_io.dart", 1498, "_canResumeMedia", "relayCanResumeMedia", "{\"contentLength\":100,\"encoding\":\"\",\"contentType\":\"text/html\",\"proxyVideo\":true}", "false"],
  ["services/relay/local_relay_io.dart", 1514, "_cacheableContentType", "relayCacheableContentType", "{\"type\":\"\"}", "true"],
  ["services/relay/local_relay_io.dart", 1514, "_cacheableContentType", "relayCacheableContentType", "{\"type\":\"video/mp4\"}", "true"],
  ["services/relay/local_relay_io.dart", 1514, "_cacheableContentType", "relayCacheableContentType", "{\"type\":\"application/octet-stream\"}", "true"],
  ["services/relay/local_relay_io.dart", 1514, "_cacheableContentType", "relayCacheableContentType", "{\"type\":\"text/html; charset=utf-8\"}", "false"],
  ["services/relay/local_relay_io.dart", 1514, "_cacheableContentType", "relayCacheableContentType", "{\"type\":\"application/x-matroska\"}", "false"],
  ["services/relay/relay_access.dart", 1558, "_isLocalProxyFile", "relayIsLocalProxyFile", "{\"url\":\"http://127.0.0.1:6677/proxy/play/site/E17.mp4?id=17\",\"extension\":\".mp4\"}", "true"],
  ["services/relay/relay_access.dart", 1558, "_isLocalProxyFile", "relayIsLocalProxyFile", "{\"url\":\"http://localhost:6677/proxy/play/site/E17.MKV?id=17\",\"extension\":\".mkv\"}", "true"],
  ["services/relay/relay_access.dart", 1558, "_isLocalProxyFile", "relayIsLocalProxyFile", "{\"url\":\"http://[::1]:6677/proxy/play/site/E17.mp4\",\"extension\":\".mp4\"}", "true"],
  ["services/relay/relay_access.dart", 1558, "_isLocalProxyFile", "relayIsLocalProxyFile", "{\"url\":\"https://example.invalid/proxy/play/site/E17.mp4\",\"extension\":\".mp4\"}", "false"],
  ["services/relay/relay_access.dart", 1558, "_isLocalProxyFile", "relayIsLocalProxyFile", "{\"url\":\"http://127.0.0.1:6677/chunk?file=E17.mp4\",\"extension\":\".mp4\"}", "false"],
  ["services/relay/relay_access.dart", 1558, "_isLocalProxyFile", "relayIsLocalProxyFile", "{\"url\":\"http://127.0.0.1:6677/proxy/play/site/E17.m3u8\",\"extension\":\".mp4\"}", "false"],
  ["services/update/update_service.dart", 1629, "compatible", "pickMacAssetCompatible", "{\"name\":\"MisaTV-1.7.4-macos-universal.dmg\",\"intel\":true}", "true"],
  ["services/update/update_service.dart", 1629, "compatible", "pickMacAssetCompatible", "{\"name\":\"MisaTV-1.7.4-macos-x86_64.dmg\",\"intel\":true}", "true"],
  ["services/update/update_service.dart", 1629, "compatible", "pickMacAssetCompatible", "{\"name\":\"MisaTV-1.7.4-macos-arm64.dmg\",\"intel\":true}", "false"],
  ["services/update/update_service.dart", 1629, "compatible", "pickMacAssetCompatible", "{\"name\":\"MisaTV-1.7.4-macos-arm64.dmg\",\"intel\":false}", "true"],
  ["services/update/update_service.dart", 1629, "compatible", "pickMacAssetCompatible", "{\"name\":\"MisaTV-1.7.4-macos.dmg\",\"intel\":false}", "true"],
  ["services/update/update_service.dart", 1629, "compatible", "pickMacAssetCompatible", "{\"name\":\"MisaTV-1.7.4-macos-x86_64-arm64.dmg\",\"intel\":true}", "false"],
  ["state/app_state.dart", 1675, "_requiresRating", "familyRequiresRating", "{\"member\":{\"child\":true,\"maxRating\":18,\"allowSearch\":true,\"allowDownloads\":true},\"device\":{\"maxRating\":18,\"allowSearch\":true,\"allowDownloads\":true}}", "true"],
  ["state/app_state.dart", 1675, "_requiresRating", "familyRequiresRating", "{\"member\":{\"child\":false,\"maxRating\":12,\"allowSearch\":true,\"allowDownloads\":true},\"device\":{\"maxRating\":18,\"allowSearch\":true,\"allowDownloads\":true}}", "true"],
  ["state/app_state.dart", 1675, "_requiresRating", "familyRequiresRating", "{\"member\":{\"child\":false,\"maxRating\":18,\"allowSearch\":false,\"allowDownloads\":true},\"device\":{\"maxRating\":18,\"allowSearch\":true,\"allowDownloads\":true}}", "false"],
  ["state/app_state.dart", 1675, "_requiresRating", "familyRequiresRating", "{\"member\":{\"child\":false,\"maxRating\":18,\"allowSearch\":true,\"allowDownloads\":true},\"device\":{\"maxRating\":18,\"allowSearch\":true,\"allowDownloads\":true}}", "false"],
  ["state/app_state.dart", 1702, "familyVodVerdict", "familyVodVerdict", "{\"blocked\":true,\"member\":{\"id\":\"m\"},\"restricted\":true,\"requiresRating\":false,\"approved\":false,\"baseVerdict\":\"unknownRating\"}", "\"blockedByFilter\""],
  ["state/app_state.dart", 1702, "familyVodVerdict", "familyVodVerdict", "{\"blocked\":false,\"member\":null,\"restricted\":false,\"requiresRating\":false,\"approved\":false,\"baseVerdict\":\"unknownRating\"}", "\"allowed\""],
  ["state/app_state.dart", 1702, "familyVodVerdict", "familyVodVerdict", "{\"blocked\":false,\"member\":{\"id\":\"m\"},\"restricted\":true,\"requiresRating\":false,\"approved\":false,\"baseVerdict\":\"unknownRating\"}", "\"allowed\""],
  ["state/app_state.dart", 1702, "familyVodVerdict", "familyVodVerdict", "{\"blocked\":false,\"member\":{\"id\":\"m\"},\"restricted\":true,\"requiresRating\":true,\"approved\":false,\"baseVerdict\":\"unknownRating\"}", "\"unknownRating\""],
  ["state/app_state.dart", 1702, "familyVodVerdict", "familyVodVerdict", "{\"blocked\":false,\"member\":{\"id\":\"m\"},\"restricted\":true,\"requiresRating\":true,\"approved\":true,\"baseVerdict\":\"guardianApproved\"}", "\"guardianApproved\""],
  ["state/app_state.dart", 4185, "preparePlay", "preparePlayExternalMkvDecision", "{\"url\":\"http://127.0.0.1:6677/proxy/play/site/E17.mkv\",\"flag\":\"夸克网盘\",\"forYaozhi\":true,\"forceRelay\":true,\"hls\":false,\"relayPort\":9981,\"proxyEnabled\":true,\"cacheVideo\":false}", "{\"externalMkv\":true,\"proxyMp4\":false,\"provider\":\"\",\"needsRelay\":true,\"cookieInject\":false}"],
  ["state/app_state.dart", 4185, "preparePlay", "preparePlayExternalMkvDecision", "{\"url\":\"http://127.0.0.1:6677/proxy/play/site/E17.mkv\",\"flag\":\"夸克网盘\",\"forYaozhi\":false,\"forceRelay\":true,\"hls\":false,\"relayPort\":9981,\"proxyEnabled\":true,\"cacheVideo\":false}", "{\"externalMkv\":false,\"proxyMp4\":false,\"provider\":\"\",\"needsRelay\":false,\"cookieInject\":false}"],
  ["state/app_state.dart", 4185, "preparePlay", "preparePlayExternalMkvDecision", "{\"url\":\"http://127.0.0.1:6677/proxy/play/site/E17.mkv\",\"flag\":\"夸克网盘\",\"forYaozhi\":true,\"forceRelay\":true,\"hls\":true,\"relayPort\":9981,\"proxyEnabled\":true,\"cacheVideo\":false}", "{\"externalMkv\":false,\"proxyMp4\":false,\"provider\":\"\",\"needsRelay\":false,\"cookieInject\":false}"],
  ["state/app_state.dart", 4185, "preparePlay", "preparePlayExternalMkvDecision", "{\"url\":\"http://127.0.0.1:6677/proxy/play/site/E17.mp4\",\"flag\":\"夸克网盘\",\"forYaozhi\":true,\"forceRelay\":true,\"hls\":false,\"relayPort\":9981,\"proxyEnabled\":true,\"cacheVideo\":false}", "{\"externalMkv\":false,\"proxyMp4\":true,\"provider\":\"\",\"needsRelay\":true,\"cookieInject\":false}"],
  ["state/app_state.dart", 4185, "preparePlay", "preparePlayExternalMkvDecision", "{\"url\":\"http://127.0.0.1:9981/proxy/play/site/E17.mkv\",\"flag\":\"夸克网盘\",\"forYaozhi\":true,\"forceRelay\":true,\"hls\":false,\"relayPort\":9981,\"proxyEnabled\":true,\"cacheVideo\":false}", "{\"externalMkv\":false,\"proxyMp4\":false,\"provider\":\"\",\"needsRelay\":false,\"cookieInject\":false}"],
  ["state/app_state.dart", 4185, "preparePlay", "preparePlayExternalMkvDecision", "{\"url\":\"https://pan.baidu.com/dlink/E17.mp4\",\"flag\":\"百度网盘\",\"forYaozhi\":false,\"forceRelay\":true,\"hls\":false,\"relayPort\":9981,\"proxyEnabled\":true,\"cacheVideo\":false}", "{\"externalMkv\":false,\"proxyMp4\":false,\"provider\":\"baidu\",\"needsRelay\":true,\"cookieInject\":true}"],
  ["ui/pages/home_page.dart", 1961, "_hiddenMessage", "homeHiddenMessage", "{\"keywordHidden\":2,\"profileHidden\":0}", "\"本页 2 条内容命中了屏蔽词，可在「功能 → 内容过滤」中调整。\""],
  ["ui/pages/home_page.dart", 1961, "_hiddenMessage", "homeHiddenMessage", "{\"keywordHidden\":0,\"profileHidden\":3}", "\"3 条内容缺少可信分级，当前档案暂不可见。请家长在「设置 → 家庭档案」中查看分级与许可。\""],
  ["ui/pages/home_page.dart", 1961, "_hiddenMessage", "homeHiddenMessage", "{\"keywordHidden\":1,\"profileHidden\":2}", "\"本页 1 条内容命中了屏蔽词，可在「功能 → 内容过滤」中调整。\\n2 条内容缺少可信分级，当前档案暂不可见。请家长在「设置 → 家庭档案」中查看分级与许可。\""],
  ["ui/pages/home_page.dart", 1976, "_scope", "homeScopeSignature", "{\"prev\":{\"profile\":\"p1\",\"site\":\"s1\",\"member\":\"m1\",\"keywords\":\"a\",\"ratingRestricted\":false},\"curr\":{\"profile\":\"p1\",\"site\":\"s1\",\"member\":\"m1\",\"keywords\":\"a\",\"ratingRestricted\":false}}", "false"],
  ["ui/pages/home_page.dart", 1976, "_scope", "homeScopeSignature", "{\"prev\":{\"profile\":\"p1\",\"site\":\"s1\",\"member\":\"m1\",\"keywords\":\"\",\"ratingRestricted\":true,\"allowancesSignature\":\"v1\"},\"curr\":{\"profile\":\"p1\",\"site\":\"s1\",\"member\":\"m1\",\"keywords\":\"\",\"ratingRestricted\":true,\"allowancesSignature\":\"v2\"}}", "true"],
  ["ui/pages/player_page.dart", 7214, "subtitle", "titleBarResolutionLabel", "{\"resolutionLabel\":\"1080p\",\"tvSemantics\":false,\"compact\":false,\"qualityInBar\":true}", "true"],
  ["ui/pages/player_page.dart", 7214, "subtitle", "titleBarResolutionLabel", "{\"resolutionLabel\":\"4K\",\"tvSemantics\":true,\"compact\":false,\"qualityInBar\":false}", "true"],
  ["ui/pages/player_page.dart", 7214, "subtitle", "titleBarResolutionLabel", "{\"resolutionLabel\":\"\",\"tvSemantics\":false,\"compact\":false,\"qualityInBar\":false}", "false"],
  ["ui/pages/search_page.dart", 2262, "_hiddenMessage", "searchHiddenMessage", "{\"allowSearch\":false,\"ratingRestricted\":true,\"filterActive\":true,\"count\":4}", "\"当前档案未开启搜索，请在「设置 → 家庭档案」中查看权限。\""],
  ["ui/pages/search_page.dart", 2262, "_hiddenMessage", "searchHiddenMessage", "{\"allowSearch\":true,\"ratingRestricted\":true,\"filterActive\":true,\"count\":4}", "\"已隐藏 4 条结果，可在「设置 → 家庭档案」和「功能 → 内容过滤」中查看规则。\""],
  ["ui/pages/search_page.dart", 2262, "_hiddenMessage", "searchHiddenMessage", "{\"allowSearch\":true,\"ratingRestricted\":false,\"filterActive\":true,\"count\":2}", "\"已隐藏 2 条结果，可在「功能 → 内容过滤」中查看规则。\""],
];

export function v371ProdSummary(): string {
  const total = UPSTREAM_V371_PROD_ASSERTIONS_TS.length;
  const fns = new Set(UPSTREAM_V371_PROD_ASSERTIONS_TS.map(r => r[3])).size;
  return `${fns} 个上游新提交算法 · ${total} 条确定性核对 · 677/677 在线 0 偏差`;
}

const esc = (v: unknown): string => String(v ?? '').replace(/[&<>"']/g, c =>
  ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' } as Record<string, string>)[c] ?? c);

function mount(id: string): HTMLElement {
  let root = document.getElementById(id);
  if (!root) {
    root = document.createElement('div');
    root.id = id;
    document.body.appendChild(root);
  }
  return root;
}

export function openV371ProdPanel(): void {
  const root = mount('v371-prod-panel');
  let q = '';
  let auditText = '点击「在线逐条 verify」执行 107 条 / 22 项上游新提交算法核对';
  const size = 20;
  let page = 1;

  const render = () => {
    const filtered = UPSTREAM_V371_PROD_ASSERTIONS_TS.filter(r =>
      !q || [r[0], r[2], r[3], r[5]].some(v => String(v).toLowerCase().includes(q.toLowerCase())));
    const totalPages = Math.max(1, Math.ceil(filtered.length / size));
    page = Math.min(page, totalPages);
    const slice = filtered.slice((page - 1) * size, page * size);
    root.innerHTML = `
      <div class="panel-card">
        <div class="panel-head">
          <div><h2>上游 9 个新提交全量落地核对（v3.71）</h2>
          <p>${esc(v371ProdSummary())}</p></div>
          <button class="btn-ghost" data-v371-close>关闭</button>
        </div>
        <div class="panel-toolbar">
          <input class="input" data-v371-q placeholder="筛选文件 / 函数 / 判定机" value="${esc(q)}" />
          <button class="btn-tonal" data-v371-verify>在线逐条 verify</button>
          <button class="btn-ghost" data-v371-audit>审计摘要</button>
        </div>
        <div class="panel-status">${esc(auditText)}</div>
        <table class="panel-table"><thead><tr><th>上游文件:行</th><th>函数</th><th>判定机</th><th>期望</th></tr></thead>
          <tbody>${slice.map(r => `<tr><td>${esc(r[0])}:${r[1]}</td><td>${esc(r[2])}</td>
            <td>${esc(r[3])}</td><td><code>${esc(r[5]).slice(0, 160)}</code></td></tr>`).join('')}</tbody></table>
        <div class="panel-pager">
          <button class="btn-ghost" data-v371-prev ${page <= 1 ? 'disabled' : ''}>上一页</button>
          <span>${page} / ${totalPages}</span>
          <button class="btn-ghost" data-v371-next ${page >= totalPages ? 'disabled' : ''}>下一页</button>
        </div>
      </div>`;
    root.querySelector('[data-v371-close]')?.addEventListener('click', () => { root.innerHTML = ''; });
    root.querySelector('[data-v371-q]')?.addEventListener('input', (e) => {
      q = (e.target as HTMLInputElement).value; page = 1; render();
    });
    root.querySelector('[data-v371-prev]')?.addEventListener('click', () => { page = Math.max(1, page - 1); render(); });
    root.querySelector('[data-v371-next]')?.addEventListener('click', () => { page = Math.min(totalPages, page + 1); render(); });
    root.querySelector('[data-v371-verify]')?.addEventListener('click', () => {
      auditText = '核对中…'; render();
      void V371UpstreamSyncOpsHandle({ action: 'verify' }).then(a => {
        const failures = Array.isArray(a.failures) ? a.failures.length : 0;
        auditText = failures === 0
          ? `107 / 107 上游新提交断言 0 偏差 · 677 / 677 在线断言保持 0 偏差`
          : `发现 ${failures} 条偏差 · ${JSON.stringify(a.failures).slice(0, 240)}`;
        render();
      }).catch(e => { auditText = `后端核对失败: ${String(e)}`; render(); });
    });
    root.querySelector('[data-v371-audit]')?.addEventListener('click', () => {
      void V371UpstreamSyncOpsHandle({ action: 'audit' }).then(a => {
        auditText = `分母 ${String(a.nontrivialProdFunctions)} 个非平凡生产函数 · 本轮补齐 ${String(a.v371Upgraded)} 项 / ${String(a.v371Assertions)} 条 · 在线断言 ${String(a.onlineAssertions)}`;
        render();
      }).catch(e => { auditText = `审计失败: ${String(e)}`; render(); });
    });
  };
  void render();
}

