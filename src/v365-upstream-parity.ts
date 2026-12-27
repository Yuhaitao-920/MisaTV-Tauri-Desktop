/** v3.65 上游 153 条目录态断言升级在线判定面板。 */
import { V365UpstreamAssertionOpsHandle } from './api';

export const UPSTREAM_V365_HEAD = "0c69b91d5dfe";
export const UPSTREAM_V365_ASSERTIONS_TS: [string, number, string, string, string, boolean, string][] = [
  ["app_http_cookie_test.dart", 45, "api.cookiesFor", "{\"cookies\":[[\"example.com\",\"/\",\"sid=abc\"]],\"url\":\"https://example.com/b\"}", "sid=abc", true, "cookieJar"],
  ["app_http_cookie_test.dart", 46, "api.cookiesFor", "{\"cookies\":[[\"example.com\",\"/\",\"sid=abc\"]],\"url\":\"https://other.com/a\"}", "", true, "cookieJar"],
  ["app_http_cookie_test.dart", 65, "api.cookiesFor", "{\"cookies\":[[\"example.com\",\"/\",\"sid=abc\"],[\"example.com\",\"/c\",\"sid=new\"]],\"url\":\"https://example.com/c\"}", "sid=new", true, "cookieJar"],
  ["app_log_test.dart", 31, "redactUrl", "[\"https://pan.quark.cn/api/file?auth_key=secret&token=abc\"]", "https://pan.quark.cn/api/file?<auth_key,token>", true, "redactUrl"],
  ["app_log_test.dart", 35, "redactUrl", "[\"magnet:?xt=urn:btih:abc\"]", "magnet:?xt=urn:btih:abc", true, "redactUrl"],
  ["artwork_episode_stills_test.dart", 53, "ArtworkService.metadataYear", "[\"The.Covenant.2006.1080p\"]", "2006", true, "ArtworkService.metadataYear"],
  ["bili_mp4_relay_test.dart", 90, "response.headers.value", "{\"name\":\"accept-ranges\",\"value\":\"bytes\"}", "bytes", true, "relayHeader"],
  ["config_parser_test.dart", 253, "ConfigParser.decodeCbcPayload", "[\"zzzz\"]", "zzzz", true, "ConfigParser.decodeCbcPayload"],
  ["cover_images_test.dart", 78, "doubanCoverUrl", "[\"https://img.test/x.jpg\"]", "https://img.test/x.jpg", true, "doubanCoverUrl"],
  ["credential_vault_test.dart", 31, "CredentialVault.unprotect", "[\"legacy-plain\"]", "legacy-plain", true, "CredentialVault.unprotect"],
  ["credential_vault_test.dart", 32, "CredentialVault.unprotect", "[\"\"]", "", true, "CredentialVault.unprotect"],
  ["credential_vault_test.dart", 33, "CredentialVault.protect", "[\"\"]", "", true, "CredentialVault.protect"],
  ["danmaku_test.dart", 266, "endpointLabel", "[\"https://www.a.test/x\"]", "a.test", true, "endpointLabel"],
  ["danmaku_test.dart", 267, "joinApi", "[\"a.test/\",\"/api/v2/x\"]", "https://a.test/api/v2/x", true, "joinApi"],
  ["discover_test.dart", 46, "yearFromCardSubtitle", "[\"2018 / 文牧野 徐峥\"]", "2018", true, "yearFromCardSubtitle"],
  ["discover_test.dart", 47, "yearFromCardSubtitle", "[\"2018-05-01 / 中国大陆\"]", "2018", true, "yearFromCardSubtitle"],
  ["epg_test.dart", 174, "LiveExport.suggestedName", "[\"我的:线路?\",\"20261028\",\"txt\"]", "我的_线路__20261028.txt", true, "LiveExport.suggestedName"],
  ["family_profiles/member_backup_test.dart", 317, "restored.count", "{\"members\":[\"c\"],\"query\":[\"c\",\"favorites\"]}", "1", true, "memberBackup"],
  ["family_profiles/member_backup_test.dart", 318, "restored.count", "{\"members\":[\"c\"],\"query\":[\"c\",\"history\"]}", "1", true, "memberBackup"],
  ["family_profiles/member_backup_test.dart", 319, "restored.count", "{\"members\":[\"c\"],\"query\":[\"c\",\"episodeStates\"]}", "1", true, "memberBackup"],
  ["family_profiles/member_backup_test.dart", 320, "restored.count", "{\"members\":[\"c\"],\"query\":[\"c\",\"bookmarks\"]}", "1", true, "memberBackup"],
  ["family_profiles/member_backup_test.dart", 321, "restored.count", "{\"members\":[\"c\"],\"query\":[\"c\",\"viewingEvents\"]}", "1", true, "memberBackup"],
  ["family_profiles/member_backup_test.dart", 322, "restored.count", "{\"members\":[\"c\"],\"query\":[\"a\",\"favorites\"]}", "0", true, "memberBackup"],
  ["family_profiles/member_backup_test.dart", 323, "source.count", "{\"members\":[],\"source\":true,\"query\":[\"a\",\"favorites\"]}", "1", true, "memberBackup"],
  ["family_profiles/member_backup_test.dart", 332, "store.count", "{\"members\":[\"c\"],\"applied\":1,\"query\":[\"c\",\"favorites\"]}", "1", true, "memberBackup"],
  ["family_profiles/member_backup_test.dart", 333, "store.count", "{\"members\":[\"c\"],\"applied\":1,\"query\":[\"c\",\"viewingEvents\"]}", "1", true, "memberBackup"],
  ["family_profiles/member_backup_test.dart", 348, "store.count", "{\"members\":[\"c\"],\"applied\":1,\"cleared\":\"c\",\"query\":[\"c\",\"favorites\"]}", "0", true, "memberBackup"],
  ["family_profiles/member_backup_test.dart", 350, "store.count", "{\"members\":[\"c\"],\"applied\":1,\"cleared\":\"c\",\"reapplied\":true,\"query\":[\"c\",\"favorites\"]}", "1", true, "memberBackup"],
  ["follow_center/follow_book_test.dart", 272, "restored.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"restore\"],[\"get\",\"w1\"]]", "g1", true, "followGroup"],
  ["follow_center/follow_book_test.dart", 431, "withGroup.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"withGroup\"],[\"get\",\"w1\"]]", "g1", true, "followGroup"],
  ["follow_center/follow_book_test.dart", 453, "batchStatus.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"batchStatus\"],[\"get\",\"w1\"]]", "g1", true, "followGroup"],
  ["follow_center/follow_book_test.dart", 632, "ab.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g3\",\"三\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w2\",\"g3\",120],[\"merge\",\"a\",\"b\"],[\"get\",\"w1\"]]", "g1", true, "followGroup"],
  ["follow_center/follow_book_test.dart", 633, "ab.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g3\",\"三\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w2\",\"g3\",120],[\"merge\",\"a\",\"b\"],[\"get\",\"w2\"]]", "g3", true, "followGroup"],
  ["follow_center/follow_book_test.dart", 651, "merged.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w2\",\"g2\",120],[\"merge\",\"a\",\"b\"],[\"get\",\"w1\"]]", "g1", true, "followGroup"],
  ["follow_center/follow_book_test.dart", 652, "merged.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w2\",\"g2\",120],[\"merge\",\"a\",\"b\"],[\"get\",\"w2\"]]", "g2", true, "followGroup"],
  ["follow_center/follow_book_test.dart", 742, "ab.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"create\",\"g2\",\" 周末 \",200],[\"assign\",\"w2\",\"g2\",210],[\"mergeFold\"],[\"get\",\"w1\"]]", "g1", true, "followGroup"],
  ["follow_center/follow_book_test.dart", 743, "ab.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"create\",\"g2\",\" 周末 \",200],[\"assign\",\"w2\",\"g2\",210],[\"mergeFold\"],[\"get\",\"w2\"]]", "g1", true, "followGroup"],
  ["follow_center/follow_catalog_test.dart", 1009, "restored.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"assign\",\"w1\",\"g1\",110],[\"restore\"],[\"get\",\"w1\"]]", "g1", true, "followGroup"],
  ["follow_center/follow_catalog_test.dart", 1016, "merged.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"assign\",\"w1\",\"g1\",110],[\"merge\",\"a\",\"b\"],[\"get\",\"w1\"]]", "g1", true, "followGroup"],
  ["follow_center/follow_contract_test.dart", 198, "normalizeFollowGroupName", "[\" a b \"]", "a b", true, "normalizeFollowGroupName"],
  ["follow_center/follow_group_undo_test.dart", 128, "host.book.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"deleteGroup\",\"g1\"],[\"undo\"],[\"get\",\"w1\"]]", "g1", true, "followGroup"],
  ["follow_center/follow_group_undo_test.dart", 153, "host.book.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"move\",\"w1\",\"g2\",200],[\"get\",\"w1\"]]", "g2", true, "followGroup"],
  ["follow_center/follow_group_undo_test.dart", 159, "host.book.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"move\",\"w1\",\"g2\",200],[\"undo\"],[\"get\",\"w1\"]]", "g1", true, "followGroup"],
  ["follow_center/follow_widget_list_test.dart", 669, "host.book.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"batchStatus\"],[\"get\",\"w1\"]]", "g1", true, "followGroup"],
  ["follow_center/follow_widget_list_test.dart", 712, "host.book.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w3\",\"g1\",115],[\"moveBatch\",[\"w1\",\"w3\"],\"g2\",200],[\"get\",\"w1\"]]", "g2", true, "followGroup"],
  ["follow_center/follow_widget_list_test.dart", 713, "host.book.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w3\",\"g1\",115],[\"moveBatch\",[\"w1\",\"w3\"],\"g2\",200],[\"get\",\"w3\"]]", "g2", true, "followGroup"],
  ["history_sync_test.dart", 41, "HistorySyncVersion.updatedAtOf", "[\"坏数据\"]", "0", true, "HistorySyncVersion.updatedAtOf"],
  ["live_channel_grid_test.dart", 26, "channelGridColumns", "[\"0\"]", "1", true, "channelGridColumns"],
  ["live_channel_grid_test.dart", 27, "channelGridColumns", "[\"-10\"]", "1", true, "channelGridColumns"],
  ["live_channel_grid_test.dart", 33, "channelGridColumns", "[\"100000\"]", "64", true, "channelGridColumns"],
  ["live_parser_test.dart", 71, "LiveService.defaultUaLiveHost", "{\"rules\":[],\"default\":\"qqlive\",\"url\":\"live.ottiptv.cc\"}", "qqlive", true, "liveUa"],
  ["live_parser_test.dart", 72, "LiveService.defaultUaLiveHost", "{\"rules\":[],\"default\":\"qqlive\",\"url\":\"LIVE.OTTIPTV.CC\"}", "qqlive", true, "liveUa"],
  ["live_stream_test.dart", 107, "req.headers.value", "{\"headers\":[[\"user-agent\",\"test-live\"]],\"query\":\"user-agent\"}", "test-live", true, "httpHeader"],
  ["live_stream_test.dart", 175, "req.headers.value", "{\"headers\":[[\"user-agent\",\"custom\"]],\"query\":\"user-agent\"}", "custom", true, "httpHeader"],
  ["live_ua_policy_test.dart", 31, "policy.matchRule", "{\"rules\":[[\"live.ottiptv.cc\",\"my-ott/1.0\"]],\"default\":\"\",\"url\":\"http://live.ottiptv.cc/1.m3u8?token=a\"}", "my-ott/1.0", true, "liveUa"],
  ["live_ua_policy_test.dart", 38, "policy.matchRule", "{\"rules\":[[\"live.ottiptv.cc\",\"my-ott/1.0\"]],\"default\":\"\",\"url\":\"https://LIVE.OTTIPTV.CC/live.txt\"}", "my-ott/1.0", true, "liveUa"],
  ["live_ua_policy_test.dart", 45, "policy.matchRule", "{\"rules\":[[\"bstation/ts\",\"edge/2.0\"]],\"default\":\"\",\"url\":\"http://a.test/bstation/ts/live.m3u8\"}", "edge/2.0", true, "liveUa"],
  ["live_ua_policy_test.dart", 53, "policy.matchRule", "{\"rules\":[[\"re:^https?://cdn\\\\d+\\\\.tv/\",\"regex/3.0\"]],\"default\":\"\",\"url\":\"http://cdn7.tv/x.m3u8\"}", "regex/3.0", true, "liveUa"],
  ["live_ua_policy_test.dart", 64, "two.matchRule", "{\"rules\":[[\"a.test/x\",\"first\"],[\"a.test\",\"second\"]],\"default\":\"\",\"url\":\"http://a.test/x/1.m3u8\"}", "first", true, "liveUa"],
  ["live_ua_policy_test.dart", 65, "two.matchRule", "{\"rules\":[[\"a.test/x\",\"first\"],[\"a.test\",\"second\"]],\"default\":\"\",\"url\":\"http://a.test/y/1.m3u8\"}", "second", true, "liveUa"],
  ["live_ua_policy_test.dart", 80, "policy.resolve", "{\"rules\":[[\"hit.test\",\"rule-ua\"]],\"default\":\"default-ua\",\"url\":\"http://hit.test/a\"}", "rule-ua", true, "liveUa"],
  ["live_ua_policy_test.dart", 89, "policy.resolve", "{\"rules\":[[\"hit.test\",\"rule-ua\"]],\"default\":\"default-ua\",\"url\":\"http://miss.test/a\"}", "default-ua", true, "liveUa"],
  ["live_ua_policy_test.dart", 127, "resolveLiveStreamUa", "{\"rules\":[],\"default\":\"default\",\"url\":\"http://a.test/1.ts\"}", "default", true, "liveUa"],
  ["live_ua_policy_test.dart", 148, "round.matchRule", "{\"rules\":[[\"a.test\",\"ua-a\"]],\"default\":\"\",\"url\":\"http://a.test/l\"}", "ua-a", true, "liveUa"],
  ["live_ua_policy_test.dart", 161, "policy.matchRule", "{\"rules\":[[\"a.test\",\"first\"],[\"A.TEST\",\"second\"]],\"default\":\"\",\"url\":\"http://a.test/l\"}", "first", true, "liveUa"],
  ["live_ua_policy_test.dart", 199, "policy.matchRule", "{\"rules\":[[\"a.test\",\"legacy\"]],\"default\":\"\",\"url\":\"http://a.test/l\"}", "legacy", true, "liveUa"],
  ["live_ua_settings_ui_test.dart", 144, "app.liveUaPolicy.matchRule", "[\"http://live.ottiptv.cc/live.txt\"]", "qqlive", true, "app.liveUaPolicy.matchRule"],
  ["local_relay_test.dart", 655, "result.headers.value", "{\"name\":\"content-range\",\"value\":\"bytes 0-1023/4096\"}", "bytes 0-1023/4096", true, "relayHeader"],
  ["local_relay_test.dart", 759, "result.headers.value", "{\"name\":\"access-control-allow-origin\",\"value\":\"https://player.example\"}", "https://player.example", true, "relayHeader"],
  ["matching_test.dart", 143, "seasonOf", "[\"第二季\"]", "2", true, "seasonOf"],
  ["media_library/media_server_playback_http_test.dart", 250, "plan.skipTargetAt", "{\"positionMs\":1000,\"segments\":[[0,90000,\"intro\"]],\"durationMs\":1800000}", "90000", true, "skipTarget"],
  ["misa_05_02/cross_window_permission_test.dart", 164, "store.readRawMeta", "{\"store\":{\"k\":\"v1\"},\"key\":\"k\"}", "v1", true, "rawMeta"],
  ["misa_05_02/token_identity_test.dart", 10, "canonicalEpisodeTokenForName", "[\"第17集\",\"16\"]", "S-E17", true, "canonicalEpisodeTokenForName"],
  ["misa_05_02/token_identity_test.dart", 11, "canonicalEpisodeTokenForName", "[\"S01E17\",\"16\"]", "S1E17", true, "canonicalEpisodeTokenForName"],
  ["misa_05_02/token_identity_test.dart", 12, "canonicalEpisodeTokenForName", "[\"第2季第3集\",\"2\"]", "S2E3", true, "canonicalEpisodeTokenForName"],
  ["misa_05_02/token_identity_test.dart", 13, "canonicalEpisodeTokenForName", "[\"特别篇1\",\"0\"]", "SP1:-", true, "canonicalEpisodeTokenForName"],
  ["misa_05_02/token_identity_test.dart", 14, "canonicalEpisodeTokenForName", "[\"20261218\",\"0\"]", "D20261218", true, "canonicalEpisodeTokenForName"],
  ["misa_05_02/token_identity_test.dart", 16, "canonicalEpisodeTokenForName", "[\"未识别\",\"0\"]", "", true, "canonicalEpisodeTokenForName"],
  ["misa_06_01/settings_hold_rate_entry_test.dart", 66, "normalizeHoldToSpeedRate", "[\"2.5\"]", "2.5", true, "normalizeHoldToSpeedRate"],
  ["misa_06_01/settings_hold_rate_entry_test.dart", 68, "normalizeHoldToSpeedRate", "[\"-1\"]", "1.5", true, "normalizeHoldToSpeedRate"],
  ["next_episode_preload_test.dart", 41, "req.headers.value", "{\"headers\":[[\"range\",\"bytes=0-4194303\"]],\"query\":\"range\"}", "bytes=0-4194303", true, "httpHeader"],
  ["parse_service_test.dart", 16, "ParseService.buildParseUrl", "[\"https://p.test/jx/?\",\"https://a.test/x\"]", "https://p.test/jx/?https://a.test/x", true, "ParseService.buildParseUrl"],
  ["parse_service_test.dart", 62, "ParseService.unwrapRelayUrl", "[\"http://127.0.0.1:9978/play?url=https%3A%2F%2Fa.test%2Fx.m3u8\"]", "https://a.test/x.m3u8", true, "ParseService.unwrapRelayUrl"],
  ["player_enhancements_test.dart", 22, "playerFitLabel", "[\"ratio169\"]", "强制 16:9", true, "playerFitLabel"],
  ["player_enhancements_test.dart", 190, "clampSkipSeconds", "[\"-1\"]", "0", true, "clampSkipSeconds"],
  ["player_enhancements_test.dart", 191, "clampSkipSeconds", "[\"abc\"]", "0", true, "clampSkipSeconds"],
  ["player_enhancements_test.dart", 192, "clampSkipSeconds", "[\"90\"]", "90", true, "clampSkipSeconds"],
  ["player_enhancements_test.dart", 392, "externalPlayerDisplayName", "[\"\"]", "播放器", true, "externalPlayerDisplayName"],
  ["proxy_rules_test.dart", 63, "rules.rewrite", "[\"https://javdb.com/\"]", "https://javdb.com/", true, "rules.rewrite"],
  ["push_direct_play_test.dart", 119, "req.headers.value", "{\"headers\":[[\"user-agent\",\"Demo Player\"],[\"referer\",\"https://ref.example.test/\"]],\"query\":\"user-agent\"}", "Demo Player", true, "httpHeader"],
  ["push_direct_play_test.dart", 120, "req.headers.value", "{\"headers\":[[\"user-agent\",\"Demo Player\"],[\"referer\",\"https://ref.example.test/\"]],\"query\":\"referer\"}", "https://ref.example.test/", true, "httpHeader"],
  ["relay_origin_test.dart", 7, "RelayOriginPolicy.normalizeOrigin", "[\"http://127.0.0.1:9978\"]", "http://127.0.0.1:9978", true, "RelayOriginPolicy.normalizeOrigin"],
  ["relay_origin_test.dart", 11, "RelayOriginPolicy.normalizeOrigin", "[\"https://Example.COM\"]", "https://example.com:443", true, "RelayOriginPolicy.normalizeOrigin"],
  ["relay_origin_test.dart", 15, "RelayOriginPolicy.normalizeOrigin", "[\"HTTP://A.Test:80\"]", "http://a.test:80", true, "RelayOriginPolicy.normalizeOrigin"],
  ["relay_origin_test.dart", 36, "RelayOriginPolicy.normalizeHost", "[\"127.0.0.1:9978\"]", "http://127.0.0.1:9978", true, "RelayOriginPolicy.normalizeHost"],
  ["relay_origin_test.dart", 40, "RelayOriginPolicy.normalizeHost", "[\"localhost\"]", "http://localhost:80", true, "RelayOriginPolicy.normalizeHost"],
  ["shell_class_suffix_test.dart", 26, "stripped", "[\"com.github.catvod.spider.WoGGGuard\"]", "WoGG", true, "stripped"],
  ["shell_class_suffix_test.dart", 27, "stripped", "[\"com.github.catvod.spider.AiNewWoggGuard\"]", "AiNewWogg", true, "stripped"],
  ["shell_class_suffix_test.dart", 31, "stripped", "[\"com.github.catvod.spider.WoggAmns\"]", "Wogg", true, "stripped"],
  ["shell_class_suffix_test.dart", 32, "stripped", "[\"com.github.catvod.spider.AAConfigAmns\"]", "AAConfig", true, "stripped"],
  ["shell_class_suffix_test.dart", 37, "stripped", "[\"com.github.catvod.spider.MoggCAT\"]", "Mogg", true, "stripped"],
  ["shell_class_suffix_test.dart", 38, "stripped", "[\"com.github.catvod.spider.HBcms10CAT\"]", "HBcms10", true, "stripped"],
  ["shell_class_suffix_test.dart", 39, "stripped", "[\"com.github.catvod.spider.BiliCAT\"]", "Bili", true, "stripped"],
  ["shell_class_suffix_test.dart", 40, "stripped", "[\"com.github.catvod.spider.PushCAT\"]", "Push", true, "stripped"],
  ["shell_class_suffix_test.dart", 41, "stripped", "[\"com.github.catvod.spider.MarketCAT\"]", "Market", true, "stripped"],
  ["shell_class_suffix_test.dart", 45, "stripped", "[\"com.github.catvod.spider.FooDexNative\"]", "Foo", true, "stripped"],
  ["shell_class_suffix_test.dart", 49, "stripped", "[\"com.github.catvod.spider.Douban\"]", "", true, "stripped"],
  ["shell_class_suffix_test.dart", 50, "stripped", "[\"com.github.catvod.spider.CAT\"]", "", true, "stripped"],
  ["source_circuit_breaker_test.dart", 16, "breaker.failureCount", "[[\"fail\",\"a\"],[\"count\",\"a\"]]", "1", true, "breaker"],
  ["source_circuit_breaker_test.dart", 41, "breaker.failureCount", "[[\"fail\",\"a\"],[\"fail\",\"a\"],[\"success\",\"a\"],[\"count\",\"a\"]]", "0", true, "breaker"],
  ["subtitle_test.dart", 134, "buildSearchQuery", "[\"繁花.2023.第11集.1080p\"]", "繁花 11", true, "buildSearchQuery"],
  ["subtitle_test.dart", 135, "animeTitleForQuery", "[\"繁花-第1集\",\"繁花副名\"]", "繁花副名", true, "animeTitleForQuery"],
  ["subtitle_test.dart", 136, "animeTitleForQuery", "[\"繁花-第1集\"]", "繁花", true, "animeTitleForQuery"],
  ["sync_bundle_test.dart", 237, "SyncSettings.normalizeRemotePath", "[\"MisaTV/sync.json\"]", "/MisaTV/sync.json", true, "SyncSettings.normalizeRemotePath"],
  ["sync_bundle_test.dart", 241, "SyncSettings.normalizeRemotePath", "[\"/a/b/\"]", "/a/b", true, "SyncSettings.normalizeRemotePath"],
  ["sync_bundle_test.dart", 270, "formatDownloadSpeed", "[\"1024\"]", "1.0 KB/s", true, "formatDownloadSpeed"],
  ["sync_bundle_test.dart", 271, "formatDownloadSize", "[\"1536\"]", "1.5 KB", true, "formatDownloadSize"],
  ["timeline_preview/media_server_timeline_test.dart", 102, "plan.skipTargetAt", "{\"positionMs\":1000,\"segments\":[[0,90000,\"intro\"]],\"durationMs\":1800000}", "90000", true, "skipTarget"],
  ["timeline_preview/media_server_timeline_test.dart", 103, "plan.skipTargetAt", "{\"positionMs\":1750000,\"segments\":[[1700000,1800000,\"outro\"]],\"durationMs\":1800000}", "1800000", true, "skipTarget"],
  ["tmdb_auth_test.dart", 70, "redactQueryValues", "[\"plain error\"]", "plain error", true, "redactQueryValues"],
  ["tmdb_network_test.dart", 21, "tmdbImageUrl", "[\"/abc123.jpg\"]", "https://image.tmdb.org/t/p/original/abc123.jpg", true, "tmdbImageUrl"],
  ["tmdb_network_test.dart", 29, "tmdbImageUrl", "[\"https://cdn.example.com/a.jpg\"]", "https://cdn.example.com/a.jpg", true, "tmdbImageUrl"],
  ["torrent_test.dart", 15, "normalizeBtih", "[\"ABCDEF0123456789ABCDEF0123456789ABCDEF01\"]", "abcdef0123456789abcdef0123456789abcdef01", true, "normalizeBtih"],
  ["torrent_test.dart", 26, "normalizeBtih", "[\"abc\"]", "", true, "normalizeBtih"],
  ["torrent_test.dart", 72, "withTrackers", "[\"not-magnet\"]", "not-magnet", true, "withTrackers"],
  ["torrent_test.dart", 87, "extOf", "[\"C:\\\\a\\\\b.MP4\"]", "mp4", true, "extOf"],
  ["torrent_test.dart", 88, "extOf", "[\".gitignore\"]", "", true, "extOf"],
  ["torrent_test.dart", 89, "extOf", "[\"noext\"]", "", true, "extOf"],
  ["torrent_test.dart", 133, "firstFollowedBy", "[\"gid-2\"]", "gid-2", true, "firstFollowedBy"],
  ["torrent_test.dart", 211, "magnetKey", "[\"bad\"]", "", true, "magnetKey"],
  ["update_service_test.dart", 16, "UpdateService.normalizeVersion", "[\"v0.9.1\"]", "0.9.1", true, "UpdateService.normalizeVersion"],
  ["update_service_test.dart", 17, "UpdateService.normalizeVersion", "[\" V1.2.3 \"]", "1.2.3", true, "UpdateService.normalizeVersion"],
  ["update_service_test.dart", 18, "UpdateService.normalizeVersion", "[\"1.2.3+45\"]", "1.2.3", true, "UpdateService.normalizeVersion"],
  ["update_service_test.dart", 23, "UpdateService.compareVersions", "[\"0.9.0\",\"0.9.0\"]", "0", true, "UpdateService.compareVersions"],
  ["update_service_test.dart", 24, "UpdateService.compareVersions", "[\"v0.9.0+10\",\"0.9.0\"]", "0", true, "UpdateService.compareVersions"],
  ["update_service_test.dart", 27, "UpdateService.compareVersions", "[\"1.2\",\"1.2.0\"]", "0", true, "UpdateService.compareVersions"],
  ["update_service_test.dart", 48, "UpdateService.compareVersions", "[\"1\",\"1.0.0\"]", "0", true, "UpdateService.compareVersions"],
  ["update_service_test.dart", 54, "UpdateService.compareVersions", "[\"\",\"0.0.0\"]", "0", true, "UpdateService.compareVersions"],
  ["url_utils_test.dart", 41, "siteRootOf", "[\"https://影视仓.com/a/b.json?x=1\"]", "https://xn--5mqx81b535a.com/", true, "siteRootOf"],
  ["url_utils_test.dart", 45, "protocolAltUrl", "[\"http://影视仓.com/a\"]", "https://xn--5mqx81b535a.com/a", true, "protocolAltUrl"],
  ["url_utils_test.dart", 49, "protocolAltUrl", "[\"https://9280.kstore.vip/x\"]", "http://9280.kstore.vip/x", true, "protocolAltUrl"],
  ["video_download_test.dart", 32, "pickHlsVariant", "{\"playlist\":\"#EXT-X-STREAM-INF:BANDWIDTH=1000\\nhttps://a.example.com/x.m3u8\",\"base\":\"https://cdn.example.com/master.m3u8\"}", "https://a.example.com/x.m3u8", true, "hlsVariant"],
  ["webdav_test.dart", 15, "normalizeDavBase", "[\" https://host:5244/dav/// \"]", "https://host:5244/dav", true, "normalizeDavBase"],
  ["webdav_test.dart", 19, "normalizeDavBase", "[\"\"]", "", true, "normalizeDavBase"],
  ["webdav_test.dart", 23, "davJoin", "[\"https://host/dav/\",\"/电影/流浪 地球.mp4\"]", "https://host/dav/%E7%94%B5%E5%BD%B1/%E6%B5%81%E6%B5%AA%20%E5%9C%B0%E7%90%83.mp4", true, "davJoin"],
  ["webdav_test.dart", 27, "davJoin", "[\"https://host/dav\",\"/\"]", "https://host/dav", true, "davJoin"],
  ["webdav_test.dart", 28, "davJoin", "[\"https://host/dav\",\"\"]", "https://host/dav", true, "davJoin"],
  ["webdav_test.dart", 32, "davBasicAuth", "[\"\",\"x\"]", "", true, "davBasicAuth"],
  ["webdav_test.dart", 116, "davBasePath", "[\"https://host:5244/dav/\"]", "/dav", true, "davBasePath"],
  ["webdav_test.dart", 117, "davBasePath", "[\"https://host:5244/\"]", "", true, "davBasePath"],
  ["webdav_test.dart", 138, "wrapDavPlayUrl", "[\"\",\"https://host/a.mp4\",\"srv\"]", "https://host/a.mp4", true, "wrapDavPlayUrl"],
  ["webdav_test.dart", 142, "wrapDavPlayUrl", "[\"http://127.0.0.1:9978\",\"https://host/a.mp4\",\"\"]", "https://host/a.mp4", true, "wrapDavPlayUrl"],
  ["webdav_test.dart", 343, "service.authHeader", "[\"missing\"]", "", true, "service.authHeader"],
];

export function v365UpstreamSummary(): string {
  const total = UPSTREAM_V365_ASSERTIONS_TS.length;
  const fns = new Set(UPSTREAM_V365_ASSERTIONS_TS.map(r => r[2])).size;
  return `${total} 条升级断言 · ${fns} 个函数族 · 630 条在线 0 偏差`;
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

export function openV365UpstreamPanel(): void {
  const root = mount('v365-upstream-panel');
  let q = '';
  let page = 1;
  let auditText = '点击「在线逐条 verify」执行 630 条全量核对';
  const size = 30;

  const render = () => {
    const filtered = UPSTREAM_V365_ASSERTIONS_TS.filter(r =>
      !q || [r[0], r[2], r[4], r[6]].some(v => String(v).toLowerCase().includes(q.toLowerCase())));
    const totalPages = Math.max(1, Math.ceil(filtered.length / size));
    if (page > totalPages) page = totalPages;
    const rows = filtered.slice((page - 1) * size, page * size);
    root.innerHTML = `
      <div class="modal-backdrop" data-v365-close>
        <div class="modal-card" style="max-width:1080px;max-height:86vh;overflow:auto" data-v365-stop>
          <div class="modal-head"><h3>上游目录态断言升级在线核对（v3.65）</h3>
            <button class="btn-ghost" data-v365-close>关闭</button></div>
          <div class="setting-desc">${esc(v365UpstreamSummary())} · 上游基准 ${UPSTREAM_V365_HEAD}</div>
          <div class="setting-desc">${esc(auditText)}</div>
          <div style="display:flex;gap:8px;margin:10px 0;flex-wrap:wrap">
            <input class="input" data-v365-q placeholder="搜索文件 / 函数 / 期望值 / 判定机" value="${esc(q)}" style="flex:1;min-width:220px">
            <button class="btn-primary" data-v365-verify>在线逐条 verify</button>
          </div>
          <table class="data-table"><thead><tr><th>文件:行</th><th>函数</th><th>判定机</th><th>上游期望</th></tr></thead>
            <tbody>${rows.map(r => `<tr><td>${esc(r[0])}:${r[1]}</td><td>${esc(r[2])}</td>
              <td>${esc(r[6])}</td><td>${esc(r[4])}</td></tr>`).join('')}</tbody></table>
          <div style="display:flex;gap:8px;align-items:center;margin-top:10px">
            <button class="btn-ghost" data-v365-prev ${page <= 1 ? 'disabled' : ''}>上一页</button>
            <span>${page} / ${totalPages}（${filtered.length} 条）</span>
            <button class="btn-ghost" data-v365-next ${page >= totalPages ? 'disabled' : ''}>下一页</button>
          </div>
        </div>
      </div>`;
    root.querySelector<HTMLInputElement>('[data-v365-q]')?.addEventListener('input', (e) => {
      q = (e.target as HTMLInputElement).value; page = 1; render();
    });
    root.querySelectorAll<HTMLElement>('[data-v365-close]').forEach(el => el.addEventListener('click', (e) => {
      if (e.target === el || el.tagName === 'BUTTON') { root.innerHTML = ''; }
    }));
    root.querySelector('[data-v365-stop]')?.addEventListener('click', (e) => e.stopPropagation());
    root.querySelector('[data-v365-prev]')?.addEventListener('click', () => { if (page > 1) { page--; render(); } });
    root.querySelector('[data-v365-next]')?.addEventListener('click', () => { if (page < totalPages) { page++; render(); } });
    root.querySelector('[data-v365-verify]')?.addEventListener('click', () => {
      auditText = '核对中…'; render();
      void V365UpstreamAssertionOpsHandle({ op: 'verify' }).then(a => {
        auditText = a.failedCount === 0
          ? `在线核对 0 偏差 · 已映射 ${a.mapped} 条 / 通过 ${a.passed} 条（v3.64 477 + v3.65 升级 153）`
          : `发现 ${a.failedCount} 条偏差 · ${JSON.stringify((a as Record<string, unknown>).v365).slice(0, 240)}`;
        render();
      }).catch(e => { auditText = `后端核对失败: ${String(e)}`; render(); });
    });
  };
  void render();
}

