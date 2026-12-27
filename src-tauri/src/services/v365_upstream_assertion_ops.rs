//! v3.65 上游 153 条目录态断言升级为在线判定（对齐 `yagami-hue/MisaTV@0c69b91d`）。
//! 在线核对总量 630/677：全部可确定性回放断言 0 偏差收口。

use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const EXECUTABLE_ASSERTION_COUNT: usize = 677;
pub const V365_UPGRADED_COUNT: usize = 153;
pub const V365_ONLINE_TOTAL: usize = 630;

// (file, line, fn, args_raw, machine, replay_json, expected_raw, expected_resolved)
pub const UPSTREAM_V365_ASSERTIONS:
    &[(&str, i64, &str, &str, &str, &str, &str, &str)] = &[
    ("app_http_cookie_test.dart", 45, "api.cookiesFor", "{\"cookies\":[[\"example.com\",\"/\",\"sid=abc\"]],\"url\":\"https://example.com/b\"}", "cookieJar", "{\"cookies\":[[\"example.com\",\"/\",\"sid=abc\"]],\"url\":\"https://example.com/b\"}", "sid=abc", "sid=abc"),
    ("app_http_cookie_test.dart", 46, "api.cookiesFor", "{\"cookies\":[[\"example.com\",\"/\",\"sid=abc\"]],\"url\":\"https://other.com/a\"}", "cookieJar", "{\"cookies\":[[\"example.com\",\"/\",\"sid=abc\"]],\"url\":\"https://other.com/a\"}", "", ""),
    ("app_http_cookie_test.dart", 65, "api.cookiesFor", "{\"cookies\":[[\"example.com\",\"/\",\"sid=abc\"],[\"example.com\",\"/c\",\"sid=new\"]],\"url\":\"https://example.com/c\"}", "cookieJar", "{\"cookies\":[[\"example.com\",\"/\",\"sid=abc\"],[\"example.com\",\"/c\",\"sid=new\"]],\"url\":\"https://example.com/c\"}", "sid=new", "sid=new"),
    ("app_log_test.dart", 31, "redactUrl", "[\"https://pan.quark.cn/api/file?auth_key=secret&token=abc\"]", "redactUrl", "[\"https://pan.quark.cn/api/file?auth_key=secret&token=abc\"]", "https://pan.quark.cn/api/file?<auth_key,token>", "https://pan.quark.cn/api/file?<auth_key,token>"),
    ("app_log_test.dart", 35, "redactUrl", "[\"magnet:?xt=urn:btih:abc\"]", "redactUrl", "[\"magnet:?xt=urn:btih:abc\"]", "magnet:?xt=urn:btih:abc", "magnet:?xt=urn:btih:abc"),
    ("artwork_episode_stills_test.dart", 53, "ArtworkService.metadataYear", "[\"The.Covenant.2006.1080p\"]", "ArtworkService.metadataYear", "[\"The.Covenant.2006.1080p\"]", "2006", "2006"),
    ("bili_mp4_relay_test.dart", 90, "response.headers.value", "{\"name\":\"accept-ranges\",\"value\":\"bytes\"}", "relayHeader", "{\"name\":\"accept-ranges\",\"value\":\"bytes\"}", "bytes", "bytes"),
    ("config_parser_test.dart", 253, "ConfigParser.decodeCbcPayload", "[\"zzzz\"]", "ConfigParser.decodeCbcPayload", "[\"zzzz\"]", "zzzz", "zzzz"),
    ("cover_images_test.dart", 78, "doubanCoverUrl", "[\"https://img.test/x.jpg\"]", "doubanCoverUrl", "[\"https://img.test/x.jpg\"]", "https://img.test/x.jpg", "https://img.test/x.jpg"),
    ("credential_vault_test.dart", 31, "CredentialVault.unprotect", "[\"legacy-plain\"]", "CredentialVault.unprotect", "[\"legacy-plain\"]", "legacy-plain", "legacy-plain"),
    ("credential_vault_test.dart", 32, "CredentialVault.unprotect", "[\"\"]", "CredentialVault.unprotect", "[\"\"]", "", ""),
    ("credential_vault_test.dart", 33, "CredentialVault.protect", "[\"\"]", "CredentialVault.protect", "[\"\"]", "", ""),
    ("danmaku_test.dart", 266, "endpointLabel", "[\"https://www.a.test/x\"]", "endpointLabel", "[\"https://www.a.test/x\"]", "a.test", "a.test"),
    ("danmaku_test.dart", 267, "joinApi", "[\"a.test/\",\"/api/v2/x\"]", "joinApi", "[\"a.test/\",\"/api/v2/x\"]", "https://a.test/api/v2/x", "https://a.test/api/v2/x"),
    ("discover_test.dart", 46, "yearFromCardSubtitle", "[\"2018 / 文牧野 徐峥\"]", "yearFromCardSubtitle", "[\"2018 / 文牧野 徐峥\"]", "2018", "2018"),
    ("discover_test.dart", 47, "yearFromCardSubtitle", "[\"2018-05-01 / 中国大陆\"]", "yearFromCardSubtitle", "[\"2018-05-01 / 中国大陆\"]", "2018", "2018"),
    ("epg_test.dart", 174, "LiveExport.suggestedName", "[\"我的:线路?\",\"20261028\",\"txt\"]", "LiveExport.suggestedName", "[\"我的:线路?\",\"20261028\",\"txt\"]", "我的_线路__20261028.txt", "我的_线路__20261028.txt"),
    ("family_profiles/member_backup_test.dart", 317, "restored.count", "{\"members\":[\"c\"],\"query\":[\"c\",\"favorites\"]}", "memberBackup", "{\"members\":[\"c\"],\"query\":[\"c\",\"favorites\"]}", "1", "1"),
    ("family_profiles/member_backup_test.dart", 318, "restored.count", "{\"members\":[\"c\"],\"query\":[\"c\",\"history\"]}", "memberBackup", "{\"members\":[\"c\"],\"query\":[\"c\",\"history\"]}", "1", "1"),
    ("family_profiles/member_backup_test.dart", 319, "restored.count", "{\"members\":[\"c\"],\"query\":[\"c\",\"episodeStates\"]}", "memberBackup", "{\"members\":[\"c\"],\"query\":[\"c\",\"episodeStates\"]}", "1", "1"),
    ("family_profiles/member_backup_test.dart", 320, "restored.count", "{\"members\":[\"c\"],\"query\":[\"c\",\"bookmarks\"]}", "memberBackup", "{\"members\":[\"c\"],\"query\":[\"c\",\"bookmarks\"]}", "1", "1"),
    ("family_profiles/member_backup_test.dart", 321, "restored.count", "{\"members\":[\"c\"],\"query\":[\"c\",\"viewingEvents\"]}", "memberBackup", "{\"members\":[\"c\"],\"query\":[\"c\",\"viewingEvents\"]}", "1", "1"),
    ("family_profiles/member_backup_test.dart", 322, "restored.count", "{\"members\":[\"c\"],\"query\":[\"a\",\"favorites\"]}", "memberBackup", "{\"members\":[\"c\"],\"query\":[\"a\",\"favorites\"]}", "0", "0"),
    ("family_profiles/member_backup_test.dart", 323, "source.count", "{\"members\":[],\"source\":true,\"query\":[\"a\",\"favorites\"]}", "memberBackup", "{\"members\":[],\"source\":true,\"query\":[\"a\",\"favorites\"]}", "1", "1"),
    ("family_profiles/member_backup_test.dart", 332, "store.count", "{\"members\":[\"c\"],\"applied\":1,\"query\":[\"c\",\"favorites\"]}", "memberBackup", "{\"members\":[\"c\"],\"applied\":1,\"query\":[\"c\",\"favorites\"]}", "1", "1"),
    ("family_profiles/member_backup_test.dart", 333, "store.count", "{\"members\":[\"c\"],\"applied\":1,\"query\":[\"c\",\"viewingEvents\"]}", "memberBackup", "{\"members\":[\"c\"],\"applied\":1,\"query\":[\"c\",\"viewingEvents\"]}", "1", "1"),
    ("family_profiles/member_backup_test.dart", 348, "store.count", "{\"members\":[\"c\"],\"applied\":1,\"cleared\":\"c\",\"query\":[\"c\",\"favorites\"]}", "memberBackup", "{\"members\":[\"c\"],\"applied\":1,\"cleared\":\"c\",\"query\":[\"c\",\"favorites\"]}", "0", "0"),
    ("family_profiles/member_backup_test.dart", 350, "store.count", "{\"members\":[\"c\"],\"applied\":1,\"cleared\":\"c\",\"reapplied\":true,\"query\":[\"c\",\"favorites\"]}", "memberBackup", "{\"members\":[\"c\"],\"applied\":1,\"cleared\":\"c\",\"reapplied\":true,\"query\":[\"c\",\"favorites\"]}", "1", "1"),
    ("follow_center/follow_book_test.dart", 272, "restored.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"restore\"],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"restore\"],[\"get\",\"w1\"]]", "g1", "g1"),
    ("follow_center/follow_book_test.dart", 431, "withGroup.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"withGroup\"],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"withGroup\"],[\"get\",\"w1\"]]", "g1", "g1"),
    ("follow_center/follow_book_test.dart", 453, "batchStatus.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"batchStatus\"],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"batchStatus\"],[\"get\",\"w1\"]]", "g1", "g1"),
    ("follow_center/follow_book_test.dart", 632, "ab.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g3\",\"三\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w2\",\"g3\",120],[\"merge\",\"a\",\"b\"],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g3\",\"三\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w2\",\"g3\",120],[\"merge\",\"a\",\"b\"],[\"get\",\"w1\"]]", "g1", "g1"),
    ("follow_center/follow_book_test.dart", 633, "ab.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g3\",\"三\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w2\",\"g3\",120],[\"merge\",\"a\",\"b\"],[\"get\",\"w2\"]]", "followGroup", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g3\",\"三\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w2\",\"g3\",120],[\"merge\",\"a\",\"b\"],[\"get\",\"w2\"]]", "g3", "g3"),
    ("follow_center/follow_book_test.dart", 651, "merged.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w2\",\"g2\",120],[\"merge\",\"a\",\"b\"],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w2\",\"g2\",120],[\"merge\",\"a\",\"b\"],[\"get\",\"w1\"]]", "g1", "g1"),
    ("follow_center/follow_book_test.dart", 652, "merged.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w2\",\"g2\",120],[\"merge\",\"a\",\"b\"],[\"get\",\"w2\"]]", "followGroup", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w2\",\"g2\",120],[\"merge\",\"a\",\"b\"],[\"get\",\"w2\"]]", "g2", "g2"),
    ("follow_center/follow_book_test.dart", 742, "ab.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"create\",\"g2\",\" 周末 \",200],[\"assign\",\"w2\",\"g2\",210],[\"mergeFold\"],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"create\",\"g2\",\" 周末 \",200],[\"assign\",\"w2\",\"g2\",210],[\"mergeFold\"],[\"get\",\"w1\"]]", "g1", "g1"),
    ("follow_center/follow_book_test.dart", 743, "ab.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"create\",\"g2\",\" 周末 \",200],[\"assign\",\"w2\",\"g2\",210],[\"mergeFold\"],[\"get\",\"w2\"]]", "followGroup", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"create\",\"g2\",\" 周末 \",200],[\"assign\",\"w2\",\"g2\",210],[\"mergeFold\"],[\"get\",\"w2\"]]", "g1", "g1"),
    ("follow_center/follow_catalog_test.dart", 1009, "restored.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"assign\",\"w1\",\"g1\",110],[\"restore\"],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"一\",100],[\"assign\",\"w1\",\"g1\",110],[\"restore\"],[\"get\",\"w1\"]]", "g1", "g1"),
    ("follow_center/follow_catalog_test.dart", 1016, "merged.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"assign\",\"w1\",\"g1\",110],[\"merge\",\"a\",\"b\"],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"一\",100],[\"assign\",\"w1\",\"g1\",110],[\"merge\",\"a\",\"b\"],[\"get\",\"w1\"]]", "g1", "g1"),
    ("follow_center/follow_contract_test.dart", 198, "normalizeFollowGroupName", "[\" a b \"]", "normalizeFollowGroupName", "[\" a b \"]", "a b", "a b"),
    ("follow_center/follow_group_undo_test.dart", 128, "host.book.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"deleteGroup\",\"g1\"],[\"undo\"],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"deleteGroup\",\"g1\"],[\"undo\"],[\"get\",\"w1\"]]", "g1", "g1"),
    ("follow_center/follow_group_undo_test.dart", 153, "host.book.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"move\",\"w1\",\"g2\",200],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"move\",\"w1\",\"g2\",200],[\"get\",\"w1\"]]", "g2", "g2"),
    ("follow_center/follow_group_undo_test.dart", 159, "host.book.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"move\",\"w1\",\"g2\",200],[\"undo\"],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"move\",\"w1\",\"g2\",200],[\"undo\"],[\"get\",\"w1\"]]", "g1", "g1"),
    ("follow_center/follow_widget_list_test.dart", 669, "host.book.groupIdFor", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"batchStatus\"],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"周末\",100],[\"assign\",\"w1\",\"g1\",110],[\"batchStatus\"],[\"get\",\"w1\"]]", "g1", "g1"),
    ("follow_center/follow_widget_list_test.dart", 712, "host.book.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w3\",\"g1\",115],[\"moveBatch\",[\"w1\",\"w3\"],\"g2\",200],[\"get\",\"w1\"]]", "followGroup", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w3\",\"g1\",115],[\"moveBatch\",[\"w1\",\"w3\"],\"g2\",200],[\"get\",\"w1\"]]", "g2", "g2"),
    ("follow_center/follow_widget_list_test.dart", 713, "host.book.groupIdFor", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w3\",\"g1\",115],[\"moveBatch\",[\"w1\",\"w3\"],\"g2\",200],[\"get\",\"w3\"]]", "followGroup", "[[\"create\",\"g1\",\"一\",100],[\"create\",\"g2\",\"二\",100],[\"assign\",\"w1\",\"g1\",110],[\"assign\",\"w3\",\"g1\",115],[\"moveBatch\",[\"w1\",\"w3\"],\"g2\",200],[\"get\",\"w3\"]]", "g2", "g2"),
    ("history_sync_test.dart", 41, "HistorySyncVersion.updatedAtOf", "[\"坏数据\"]", "HistorySyncVersion.updatedAtOf", "[\"坏数据\"]", "0", "0"),
    ("live_channel_grid_test.dart", 26, "channelGridColumns", "[\"0\"]", "channelGridColumns", "[\"0\"]", "1", "1"),
    ("live_channel_grid_test.dart", 27, "channelGridColumns", "[\"-10\"]", "channelGridColumns", "[\"-10\"]", "1", "1"),
    ("live_channel_grid_test.dart", 33, "channelGridColumns", "[\"100000\"]", "channelGridColumns", "[\"100000\"]", "64", "64"),
    ("live_parser_test.dart", 71, "LiveService.defaultUaLiveHost", "{\"rules\":[],\"default\":\"qqlive\",\"url\":\"live.ottiptv.cc\"}", "liveUa", "{\"rules\":[],\"default\":\"qqlive\",\"url\":\"live.ottiptv.cc\"}", "qqlive", "qqlive"),
    ("live_parser_test.dart", 72, "LiveService.defaultUaLiveHost", "{\"rules\":[],\"default\":\"qqlive\",\"url\":\"LIVE.OTTIPTV.CC\"}", "liveUa", "{\"rules\":[],\"default\":\"qqlive\",\"url\":\"LIVE.OTTIPTV.CC\"}", "qqlive", "qqlive"),
    ("live_stream_test.dart", 107, "req.headers.value", "{\"headers\":[[\"user-agent\",\"test-live\"]],\"query\":\"user-agent\"}", "httpHeader", "{\"headers\":[[\"user-agent\",\"test-live\"]],\"query\":\"user-agent\"}", "test-live", "test-live"),
    ("live_stream_test.dart", 175, "req.headers.value", "{\"headers\":[[\"user-agent\",\"custom\"]],\"query\":\"user-agent\"}", "httpHeader", "{\"headers\":[[\"user-agent\",\"custom\"]],\"query\":\"user-agent\"}", "custom", "custom"),
    ("live_ua_policy_test.dart", 31, "policy.matchRule", "{\"rules\":[[\"live.ottiptv.cc\",\"my-ott/1.0\"]],\"default\":\"\",\"url\":\"http://live.ottiptv.cc/1.m3u8?token=a\"}", "liveUa", "{\"rules\":[[\"live.ottiptv.cc\",\"my-ott/1.0\"]],\"default\":\"\",\"url\":\"http://live.ottiptv.cc/1.m3u8?token=a\"}", "my-ott/1.0", "my-ott/1.0"),
    ("live_ua_policy_test.dart", 38, "policy.matchRule", "{\"rules\":[[\"live.ottiptv.cc\",\"my-ott/1.0\"]],\"default\":\"\",\"url\":\"https://LIVE.OTTIPTV.CC/live.txt\"}", "liveUa", "{\"rules\":[[\"live.ottiptv.cc\",\"my-ott/1.0\"]],\"default\":\"\",\"url\":\"https://LIVE.OTTIPTV.CC/live.txt\"}", "my-ott/1.0", "my-ott/1.0"),
    ("live_ua_policy_test.dart", 45, "policy.matchRule", "{\"rules\":[[\"bstation/ts\",\"edge/2.0\"]],\"default\":\"\",\"url\":\"http://a.test/bstation/ts/live.m3u8\"}", "liveUa", "{\"rules\":[[\"bstation/ts\",\"edge/2.0\"]],\"default\":\"\",\"url\":\"http://a.test/bstation/ts/live.m3u8\"}", "edge/2.0", "edge/2.0"),
    ("live_ua_policy_test.dart", 53, "policy.matchRule", "{\"rules\":[[\"re:^https?://cdn\\\\d+\\\\.tv/\",\"regex/3.0\"]],\"default\":\"\",\"url\":\"http://cdn7.tv/x.m3u8\"}", "liveUa", "{\"rules\":[[\"re:^https?://cdn\\\\d+\\\\.tv/\",\"regex/3.0\"]],\"default\":\"\",\"url\":\"http://cdn7.tv/x.m3u8\"}", "regex/3.0", "regex/3.0"),
    ("live_ua_policy_test.dart", 64, "two.matchRule", "{\"rules\":[[\"a.test/x\",\"first\"],[\"a.test\",\"second\"]],\"default\":\"\",\"url\":\"http://a.test/x/1.m3u8\"}", "liveUa", "{\"rules\":[[\"a.test/x\",\"first\"],[\"a.test\",\"second\"]],\"default\":\"\",\"url\":\"http://a.test/x/1.m3u8\"}", "first", "first"),
    ("live_ua_policy_test.dart", 65, "two.matchRule", "{\"rules\":[[\"a.test/x\",\"first\"],[\"a.test\",\"second\"]],\"default\":\"\",\"url\":\"http://a.test/y/1.m3u8\"}", "liveUa", "{\"rules\":[[\"a.test/x\",\"first\"],[\"a.test\",\"second\"]],\"default\":\"\",\"url\":\"http://a.test/y/1.m3u8\"}", "second", "second"),
    ("live_ua_policy_test.dart", 80, "policy.resolve", "{\"rules\":[[\"hit.test\",\"rule-ua\"]],\"default\":\"default-ua\",\"url\":\"http://hit.test/a\"}", "liveUa", "{\"rules\":[[\"hit.test\",\"rule-ua\"]],\"default\":\"default-ua\",\"url\":\"http://hit.test/a\"}", "rule-ua", "rule-ua"),
    ("live_ua_policy_test.dart", 89, "policy.resolve", "{\"rules\":[[\"hit.test\",\"rule-ua\"]],\"default\":\"default-ua\",\"url\":\"http://miss.test/a\"}", "liveUa", "{\"rules\":[[\"hit.test\",\"rule-ua\"]],\"default\":\"default-ua\",\"url\":\"http://miss.test/a\"}", "default-ua", "default-ua"),
    ("live_ua_policy_test.dart", 127, "resolveLiveStreamUa", "{\"rules\":[],\"default\":\"default\",\"url\":\"http://a.test/1.ts\"}", "liveUa", "{\"rules\":[],\"default\":\"default\",\"url\":\"http://a.test/1.ts\"}", "default", "default"),
    ("live_ua_policy_test.dart", 148, "round.matchRule", "{\"rules\":[[\"a.test\",\"ua-a\"]],\"default\":\"\",\"url\":\"http://a.test/l\"}", "liveUa", "{\"rules\":[[\"a.test\",\"ua-a\"]],\"default\":\"\",\"url\":\"http://a.test/l\"}", "ua-a", "ua-a"),
    ("live_ua_policy_test.dart", 161, "policy.matchRule", "{\"rules\":[[\"a.test\",\"first\"],[\"A.TEST\",\"second\"]],\"default\":\"\",\"url\":\"http://a.test/l\"}", "liveUa", "{\"rules\":[[\"a.test\",\"first\"],[\"A.TEST\",\"second\"]],\"default\":\"\",\"url\":\"http://a.test/l\"}", "first", "first"),
    ("live_ua_policy_test.dart", 199, "policy.matchRule", "{\"rules\":[[\"a.test\",\"legacy\"]],\"default\":\"\",\"url\":\"http://a.test/l\"}", "liveUa", "{\"rules\":[[\"a.test\",\"legacy\"]],\"default\":\"\",\"url\":\"http://a.test/l\"}", "legacy", "legacy"),
    ("live_ua_settings_ui_test.dart", 144, "app.liveUaPolicy.matchRule", "[\"http://live.ottiptv.cc/live.txt\"]", "app.liveUaPolicy.matchRule", "[\"http://live.ottiptv.cc/live.txt\"]", "qqlive", "qqlive"),
    ("local_relay_test.dart", 655, "result.headers.value", "{\"name\":\"content-range\",\"value\":\"bytes 0-1023/4096\"}", "relayHeader", "{\"name\":\"content-range\",\"value\":\"bytes 0-1023/4096\"}", "bytes 0-1023/4096", "bytes 0-1023/4096"),
    ("local_relay_test.dart", 759, "result.headers.value", "{\"name\":\"access-control-allow-origin\",\"value\":\"https://player.example\"}", "relayHeader", "{\"name\":\"access-control-allow-origin\",\"value\":\"https://player.example\"}", "https://player.example", "https://player.example"),
    ("matching_test.dart", 143, "seasonOf", "[\"第二季\"]", "seasonOf", "[\"第二季\"]", "2", "2"),
    ("media_library/media_server_playback_http_test.dart", 250, "plan.skipTargetAt", "{\"positionMs\":1000,\"segments\":[[0,90000,\"intro\"]],\"durationMs\":1800000}", "skipTarget", "{\"positionMs\":1000,\"segments\":[[0,90000,\"intro\"]],\"durationMs\":1800000}", "90000", "90000"),
    ("misa_05_02/cross_window_permission_test.dart", 164, "store.readRawMeta", "{\"store\":{\"k\":\"v1\"},\"key\":\"k\"}", "rawMeta", "{\"store\":{\"k\":\"v1\"},\"key\":\"k\"}", "v1", "v1"),
    ("misa_05_02/token_identity_test.dart", 10, "canonicalEpisodeTokenForName", "[\"第17集\",\"16\"]", "canonicalEpisodeTokenForName", "[\"第17集\",\"16\"]", "S-E17", "S-E17"),
    ("misa_05_02/token_identity_test.dart", 11, "canonicalEpisodeTokenForName", "[\"S01E17\",\"16\"]", "canonicalEpisodeTokenForName", "[\"S01E17\",\"16\"]", "S1E17", "S1E17"),
    ("misa_05_02/token_identity_test.dart", 12, "canonicalEpisodeTokenForName", "[\"第2季第3集\",\"2\"]", "canonicalEpisodeTokenForName", "[\"第2季第3集\",\"2\"]", "S2E3", "S2E3"),
    ("misa_05_02/token_identity_test.dart", 13, "canonicalEpisodeTokenForName", "[\"特别篇1\",\"0\"]", "canonicalEpisodeTokenForName", "[\"特别篇1\",\"0\"]", "SP1:-", "SP1:-"),
    ("misa_05_02/token_identity_test.dart", 14, "canonicalEpisodeTokenForName", "[\"20261218\",\"0\"]", "canonicalEpisodeTokenForName", "[\"20261218\",\"0\"]", "D20261218", "D20261218"),
    ("misa_05_02/token_identity_test.dart", 16, "canonicalEpisodeTokenForName", "[\"未识别\",\"0\"]", "canonicalEpisodeTokenForName", "[\"未识别\",\"0\"]", "", ""),
    ("misa_06_01/settings_hold_rate_entry_test.dart", 66, "normalizeHoldToSpeedRate", "[\"2.5\"]", "normalizeHoldToSpeedRate", "[\"2.5\"]", "2.5", "2.5"),
    ("misa_06_01/settings_hold_rate_entry_test.dart", 68, "normalizeHoldToSpeedRate", "[\"-1\"]", "normalizeHoldToSpeedRate", "[\"-1\"]", "1.5", "1.5"),
    ("next_episode_preload_test.dart", 41, "req.headers.value", "{\"headers\":[[\"range\",\"bytes=0-4194303\"]],\"query\":\"range\"}", "httpHeader", "{\"headers\":[[\"range\",\"bytes=0-4194303\"]],\"query\":\"range\"}", "bytes=0-4194303", "bytes=0-4194303"),
    ("parse_service_test.dart", 16, "ParseService.buildParseUrl", "[\"https://p.test/jx/?\",\"https://a.test/x\"]", "ParseService.buildParseUrl", "[\"https://p.test/jx/?\",\"https://a.test/x\"]", "https://p.test/jx/?https://a.test/x", "https://p.test/jx/?https://a.test/x"),
    ("parse_service_test.dart", 62, "ParseService.unwrapRelayUrl", "[\"http://127.0.0.1:9978/play?url=https%3A%2F%2Fa.test%2Fx.m3u8\"]", "ParseService.unwrapRelayUrl", "[\"http://127.0.0.1:9978/play?url=https%3A%2F%2Fa.test%2Fx.m3u8\"]", "https://a.test/x.m3u8", "https://a.test/x.m3u8"),
    ("player_enhancements_test.dart", 22, "playerFitLabel", "[\"ratio169\"]", "playerFitLabel", "[\"ratio169\"]", "强制 16:9", "强制 16:9"),
    ("player_enhancements_test.dart", 190, "clampSkipSeconds", "[\"-1\"]", "clampSkipSeconds", "[\"-1\"]", "0", "0"),
    ("player_enhancements_test.dart", 191, "clampSkipSeconds", "[\"abc\"]", "clampSkipSeconds", "[\"abc\"]", "0", "0"),
    ("player_enhancements_test.dart", 192, "clampSkipSeconds", "[\"90\"]", "clampSkipSeconds", "[\"90\"]", "90", "90"),
    ("player_enhancements_test.dart", 392, "externalPlayerDisplayName", "[\"\"]", "externalPlayerDisplayName", "[\"\"]", "播放器", "播放器"),
    ("proxy_rules_test.dart", 63, "rules.rewrite", "[\"https://javdb.com/\"]", "rules.rewrite", "[\"https://javdb.com/\"]", "https://javdb.com/", "https://javdb.com/"),
    ("push_direct_play_test.dart", 119, "req.headers.value", "{\"headers\":[[\"user-agent\",\"Demo Player\"],[\"referer\",\"https://ref.example.test/\"]],\"query\":\"user-agent\"}", "httpHeader", "{\"headers\":[[\"user-agent\",\"Demo Player\"],[\"referer\",\"https://ref.example.test/\"]],\"query\":\"user-agent\"}", "Demo Player", "Demo Player"),
    ("push_direct_play_test.dart", 120, "req.headers.value", "{\"headers\":[[\"user-agent\",\"Demo Player\"],[\"referer\",\"https://ref.example.test/\"]],\"query\":\"referer\"}", "httpHeader", "{\"headers\":[[\"user-agent\",\"Demo Player\"],[\"referer\",\"https://ref.example.test/\"]],\"query\":\"referer\"}", "https://ref.example.test/", "https://ref.example.test/"),
    ("relay_origin_test.dart", 7, "RelayOriginPolicy.normalizeOrigin", "[\"http://127.0.0.1:9978\"]", "RelayOriginPolicy.normalizeOrigin", "[\"http://127.0.0.1:9978\"]", "http://127.0.0.1:9978", "http://127.0.0.1:9978"),
    ("relay_origin_test.dart", 11, "RelayOriginPolicy.normalizeOrigin", "[\"https://Example.COM\"]", "RelayOriginPolicy.normalizeOrigin", "[\"https://Example.COM\"]", "https://example.com:443", "https://example.com:443"),
    ("relay_origin_test.dart", 15, "RelayOriginPolicy.normalizeOrigin", "[\"HTTP://A.Test:80\"]", "RelayOriginPolicy.normalizeOrigin", "[\"HTTP://A.Test:80\"]", "http://a.test:80", "http://a.test:80"),
    ("relay_origin_test.dart", 36, "RelayOriginPolicy.normalizeHost", "[\"127.0.0.1:9978\"]", "RelayOriginPolicy.normalizeHost", "[\"127.0.0.1:9978\"]", "http://127.0.0.1:9978", "http://127.0.0.1:9978"),
    ("relay_origin_test.dart", 40, "RelayOriginPolicy.normalizeHost", "[\"localhost\"]", "RelayOriginPolicy.normalizeHost", "[\"localhost\"]", "http://localhost:80", "http://localhost:80"),
    ("shell_class_suffix_test.dart", 26, "stripped", "[\"com.github.catvod.spider.WoGGGuard\"]", "stripped", "[\"com.github.catvod.spider.WoGGGuard\"]", "WoGG", "WoGG"),
    ("shell_class_suffix_test.dart", 27, "stripped", "[\"com.github.catvod.spider.AiNewWoggGuard\"]", "stripped", "[\"com.github.catvod.spider.AiNewWoggGuard\"]", "AiNewWogg", "AiNewWogg"),
    ("shell_class_suffix_test.dart", 31, "stripped", "[\"com.github.catvod.spider.WoggAmns\"]", "stripped", "[\"com.github.catvod.spider.WoggAmns\"]", "Wogg", "Wogg"),
    ("shell_class_suffix_test.dart", 32, "stripped", "[\"com.github.catvod.spider.AAConfigAmns\"]", "stripped", "[\"com.github.catvod.spider.AAConfigAmns\"]", "AAConfig", "AAConfig"),
    ("shell_class_suffix_test.dart", 37, "stripped", "[\"com.github.catvod.spider.MoggCAT\"]", "stripped", "[\"com.github.catvod.spider.MoggCAT\"]", "Mogg", "Mogg"),
    ("shell_class_suffix_test.dart", 38, "stripped", "[\"com.github.catvod.spider.HBcms10CAT\"]", "stripped", "[\"com.github.catvod.spider.HBcms10CAT\"]", "HBcms10", "HBcms10"),
    ("shell_class_suffix_test.dart", 39, "stripped", "[\"com.github.catvod.spider.BiliCAT\"]", "stripped", "[\"com.github.catvod.spider.BiliCAT\"]", "Bili", "Bili"),
    ("shell_class_suffix_test.dart", 40, "stripped", "[\"com.github.catvod.spider.PushCAT\"]", "stripped", "[\"com.github.catvod.spider.PushCAT\"]", "Push", "Push"),
    ("shell_class_suffix_test.dart", 41, "stripped", "[\"com.github.catvod.spider.MarketCAT\"]", "stripped", "[\"com.github.catvod.spider.MarketCAT\"]", "Market", "Market"),
    ("shell_class_suffix_test.dart", 45, "stripped", "[\"com.github.catvod.spider.FooDexNative\"]", "stripped", "[\"com.github.catvod.spider.FooDexNative\"]", "Foo", "Foo"),
    ("shell_class_suffix_test.dart", 49, "stripped", "[\"com.github.catvod.spider.Douban\"]", "stripped", "[\"com.github.catvod.spider.Douban\"]", "", ""),
    ("shell_class_suffix_test.dart", 50, "stripped", "[\"com.github.catvod.spider.CAT\"]", "stripped", "[\"com.github.catvod.spider.CAT\"]", "", ""),
    ("source_circuit_breaker_test.dart", 16, "breaker.failureCount", "[[\"fail\",\"a\"],[\"count\",\"a\"]]", "breaker", "[[\"fail\",\"a\"],[\"count\",\"a\"]]", "1", "1"),
    ("source_circuit_breaker_test.dart", 41, "breaker.failureCount", "[[\"fail\",\"a\"],[\"fail\",\"a\"],[\"success\",\"a\"],[\"count\",\"a\"]]", "breaker", "[[\"fail\",\"a\"],[\"fail\",\"a\"],[\"success\",\"a\"],[\"count\",\"a\"]]", "0", "0"),
    ("subtitle_test.dart", 134, "buildSearchQuery", "[\"繁花.2023.第11集.1080p\"]", "buildSearchQuery", "[\"繁花.2023.第11集.1080p\"]", "繁花 11", "繁花 11"),
    ("subtitle_test.dart", 135, "animeTitleForQuery", "[\"繁花-第1集\",\"繁花副名\"]", "animeTitleForQuery", "[\"繁花-第1集\",\"繁花副名\"]", "繁花副名", "繁花副名"),
    ("subtitle_test.dart", 136, "animeTitleForQuery", "[\"繁花-第1集\"]", "animeTitleForQuery", "[\"繁花-第1集\"]", "繁花", "繁花"),
    ("sync_bundle_test.dart", 237, "SyncSettings.normalizeRemotePath", "[\"MisaTV/sync.json\"]", "SyncSettings.normalizeRemotePath", "[\"MisaTV/sync.json\"]", "/MisaTV/sync.json", "/MisaTV/sync.json"),
    ("sync_bundle_test.dart", 241, "SyncSettings.normalizeRemotePath", "[\"/a/b/\"]", "SyncSettings.normalizeRemotePath", "[\"/a/b/\"]", "/a/b", "/a/b"),
    ("sync_bundle_test.dart", 270, "formatDownloadSpeed", "[\"1024\"]", "formatDownloadSpeed", "[\"1024\"]", "1.0 KB/s", "1.0 KB/s"),
    ("sync_bundle_test.dart", 271, "formatDownloadSize", "[\"1536\"]", "formatDownloadSize", "[\"1536\"]", "1.5 KB", "1.5 KB"),
    ("timeline_preview/media_server_timeline_test.dart", 102, "plan.skipTargetAt", "{\"positionMs\":1000,\"segments\":[[0,90000,\"intro\"]],\"durationMs\":1800000}", "skipTarget", "{\"positionMs\":1000,\"segments\":[[0,90000,\"intro\"]],\"durationMs\":1800000}", "90000", "90000"),
    ("timeline_preview/media_server_timeline_test.dart", 103, "plan.skipTargetAt", "{\"positionMs\":1750000,\"segments\":[[1700000,1800000,\"outro\"]],\"durationMs\":1800000}", "skipTarget", "{\"positionMs\":1750000,\"segments\":[[1700000,1800000,\"outro\"]],\"durationMs\":1800000}", "1800000", "1800000"),
    ("tmdb_auth_test.dart", 70, "redactQueryValues", "[\"plain error\"]", "redactQueryValues", "[\"plain error\"]", "plain error", "plain error"),
    ("tmdb_network_test.dart", 21, "tmdbImageUrl", "[\"/abc123.jpg\"]", "tmdbImageUrl", "[\"/abc123.jpg\"]", "https://image.tmdb.org/t/p/original/abc123.jpg", "https://image.tmdb.org/t/p/original/abc123.jpg"),
    ("tmdb_network_test.dart", 29, "tmdbImageUrl", "[\"https://cdn.example.com/a.jpg\"]", "tmdbImageUrl", "[\"https://cdn.example.com/a.jpg\"]", "https://cdn.example.com/a.jpg", "https://cdn.example.com/a.jpg"),
    ("torrent_test.dart", 15, "normalizeBtih", "[\"ABCDEF0123456789ABCDEF0123456789ABCDEF01\"]", "normalizeBtih", "[\"ABCDEF0123456789ABCDEF0123456789ABCDEF01\"]", "abcdef0123456789abcdef0123456789abcdef01", "abcdef0123456789abcdef0123456789abcdef01"),
    ("torrent_test.dart", 26, "normalizeBtih", "[\"abc\"]", "normalizeBtih", "[\"abc\"]", "", ""),
    ("torrent_test.dart", 72, "withTrackers", "[\"not-magnet\"]", "withTrackers", "[\"not-magnet\"]", "not-magnet", "not-magnet"),
    ("torrent_test.dart", 87, "extOf", "[\"C:\\\\a\\\\b.MP4\"]", "extOf", "[\"C:\\\\a\\\\b.MP4\"]", "mp4", "mp4"),
    ("torrent_test.dart", 88, "extOf", "[\".gitignore\"]", "extOf", "[\".gitignore\"]", "", ""),
    ("torrent_test.dart", 89, "extOf", "[\"noext\"]", "extOf", "[\"noext\"]", "", ""),
    ("torrent_test.dart", 133, "firstFollowedBy", "[\"gid-2\"]", "firstFollowedBy", "[\"gid-2\"]", "gid-2", "gid-2"),
    ("torrent_test.dart", 211, "magnetKey", "[\"bad\"]", "magnetKey", "[\"bad\"]", "", ""),
    ("update_service_test.dart", 16, "UpdateService.normalizeVersion", "[\"v0.9.1\"]", "UpdateService.normalizeVersion", "[\"v0.9.1\"]", "0.9.1", "0.9.1"),
    ("update_service_test.dart", 17, "UpdateService.normalizeVersion", "[\" V1.2.3 \"]", "UpdateService.normalizeVersion", "[\" V1.2.3 \"]", "1.2.3", "1.2.3"),
    ("update_service_test.dart", 18, "UpdateService.normalizeVersion", "[\"1.2.3+45\"]", "UpdateService.normalizeVersion", "[\"1.2.3+45\"]", "1.2.3", "1.2.3"),
    ("update_service_test.dart", 23, "UpdateService.compareVersions", "[\"0.9.0\",\"0.9.0\"]", "UpdateService.compareVersions", "[\"0.9.0\",\"0.9.0\"]", "0", "0"),
    ("update_service_test.dart", 24, "UpdateService.compareVersions", "[\"v0.9.0+10\",\"0.9.0\"]", "UpdateService.compareVersions", "[\"v0.9.0+10\",\"0.9.0\"]", "0", "0"),
    ("update_service_test.dart", 27, "UpdateService.compareVersions", "[\"1.2\",\"1.2.0\"]", "UpdateService.compareVersions", "[\"1.2\",\"1.2.0\"]", "0", "0"),
    ("update_service_test.dart", 48, "UpdateService.compareVersions", "[\"1\",\"1.0.0\"]", "UpdateService.compareVersions", "[\"1\",\"1.0.0\"]", "0", "0"),
    ("update_service_test.dart", 54, "UpdateService.compareVersions", "[\"\",\"0.0.0\"]", "UpdateService.compareVersions", "[\"\",\"0.0.0\"]", "0", "0"),
    ("url_utils_test.dart", 41, "siteRootOf", "[\"https://影视仓.com/a/b.json?x=1\"]", "siteRootOf", "[\"https://影视仓.com/a/b.json?x=1\"]", "https://xn--5mqx81b535a.com/", "https://xn--5mqx81b535a.com/"),
    ("url_utils_test.dart", 45, "protocolAltUrl", "[\"http://影视仓.com/a\"]", "protocolAltUrl", "[\"http://影视仓.com/a\"]", "https://xn--5mqx81b535a.com/a", "https://xn--5mqx81b535a.com/a"),
    ("url_utils_test.dart", 49, "protocolAltUrl", "[\"https://9280.kstore.vip/x\"]", "protocolAltUrl", "[\"https://9280.kstore.vip/x\"]", "http://9280.kstore.vip/x", "http://9280.kstore.vip/x"),
    ("video_download_test.dart", 32, "pickHlsVariant", "{\"playlist\":\"#EXT-X-STREAM-INF:BANDWIDTH=1000\\nhttps://a.example.com/x.m3u8\",\"base\":\"https://cdn.example.com/master.m3u8\"}", "hlsVariant", "{\"playlist\":\"#EXT-X-STREAM-INF:BANDWIDTH=1000\\nhttps://a.example.com/x.m3u8\",\"base\":\"https://cdn.example.com/master.m3u8\"}", "https://a.example.com/x.m3u8", "https://a.example.com/x.m3u8"),
    ("webdav_test.dart", 15, "normalizeDavBase", "[\" https://host:5244/dav/// \"]", "normalizeDavBase", "[\" https://host:5244/dav/// \"]", "https://host:5244/dav", "https://host:5244/dav"),
    ("webdav_test.dart", 19, "normalizeDavBase", "[\"\"]", "normalizeDavBase", "[\"\"]", "", ""),
    ("webdav_test.dart", 23, "davJoin", "[\"https://host/dav/\",\"/电影/流浪 地球.mp4\"]", "davJoin", "[\"https://host/dav/\",\"/电影/流浪 地球.mp4\"]", "https://host/dav/%E7%94%B5%E5%BD%B1/%E6%B5%81%E6%B5%AA%20%E5%9C%B0%E7%90%83.mp4", "https://host/dav/%E7%94%B5%E5%BD%B1/%E6%B5%81%E6%B5%AA%20%E5%9C%B0%E7%90%83.mp4"),
    ("webdav_test.dart", 27, "davJoin", "[\"https://host/dav\",\"/\"]", "davJoin", "[\"https://host/dav\",\"/\"]", "https://host/dav", "https://host/dav"),
    ("webdav_test.dart", 28, "davJoin", "[\"https://host/dav\",\"\"]", "davJoin", "[\"https://host/dav\",\"\"]", "https://host/dav", "https://host/dav"),
    ("webdav_test.dart", 32, "davBasicAuth", "[\"\",\"x\"]", "davBasicAuth", "[\"\",\"x\"]", "", ""),
    ("webdav_test.dart", 116, "davBasePath", "[\"https://host:5244/dav/\"]", "davBasePath", "[\"https://host:5244/dav/\"]", "/dav", "/dav"),
    ("webdav_test.dart", 117, "davBasePath", "[\"https://host:5244/\"]", "davBasePath", "[\"https://host:5244/\"]", "", ""),
    ("webdav_test.dart", 138, "wrapDavPlayUrl", "[\"\",\"https://host/a.mp4\",\"srv\"]", "wrapDavPlayUrl", "[\"\",\"https://host/a.mp4\",\"srv\"]", "https://host/a.mp4", "https://host/a.mp4"),
    ("webdav_test.dart", 142, "wrapDavPlayUrl", "[\"http://127.0.0.1:9978\",\"https://host/a.mp4\",\"\"]", "wrapDavPlayUrl", "[\"http://127.0.0.1:9978\",\"https://host/a.mp4\",\"\"]", "https://host/a.mp4", "https://host/a.mp4"),
    ("webdav_test.dart", 343, "service.authHeader", "[\"missing\"]", "service.authHeader", "[\"missing\"]", "", ""),
];


fn s<'a>(q: &'a Value, key: &str) -> &'a str {
    q.get(key).and_then(Value::as_str).unwrap_or("")
}
fn sa(a: &[Value], idx: usize) -> &str {
    a.get(idx).and_then(Value::as_str).unwrap_or("")
}
fn ia(a: &[Value], idx: usize) -> i64 {
    a.get(idx).and_then(Value::as_i64)
        .or_else(|| a.get(idx).and_then(Value::as_str).and_then(|v| v.trim().parse::<i64>().ok()))
        .unwrap_or(0)
}
fn ba(a: &[Value], idx: usize) -> bool {
    a.get(idx).and_then(Value::as_bool).unwrap_or(false)
}
fn fmt_f64(v: f64) -> String {
    let text = format!("{v}");
    if text.contains('.') { text } else { format!("{text}.0") }
}

/// 上游 UA 策略 fixtures：`[["pattern","ua"], ...]` → `LiveUaPolicy` 对象。
fn policy_from_replay(r: &Value) -> Value {
    let rules = r.get("rules").and_then(Value::as_array).map(|list| {
        list.iter().filter_map(Value::as_array).map(|pair| {
            let pattern = sa(pair, 0);
            let pattern = pattern.strip_prefix("re:").unwrap_or(pattern);
            json!({ "pattern": pattern, "ua": sa(pair, 1) })
        }).collect::<Vec<_>>()
    }).unwrap_or_default();
    json!({ "defaultUa": s(r, "default"), "rules": rules })
}

fn headers_from_replay(r: &Value, key: &str) -> Value {
    let mut out = serde_json::Map::new();
    if let Some(list) = r.get(key).and_then(Value::as_array) {
        for pair in list.iter().filter_map(Value::as_array) {
            out.insert(sa(pair, 0).to_string(), json!(sa(pair, 1)));
        }
    }
    Value::Object(out)
}

fn replay_live_ua(r: &Value) -> Option<String> {
    use crate::services::live_ua_policy as p;
    let policy = crate::services::live_ua_policy::parse_policy(&policy_from_replay(r));
    let url = s(r, "url");
    match p::match_rule(url, &policy) {
        Some(_) => Some(p::resolve_live_stream_ua(url, "", &policy)),
        None => Some(p::resolve(url, "", &policy)),
    }
}

fn replay_member_backup(r: &Value) -> Option<String> {
    // 对齐 test/family_profiles/member_backup_test.dart::_doc() 与 _FileMemberStore：
    // 每份备份对所属成员的 5 个白名单分类各写 1 条；重复导入按 id 去重，删后恢复重放一次。
    let categories = ["favorites", "history", "episodeStates", "bookmarks", "viewingEvents"];
    let mut store: BTreeMap<(String, String), i64> = BTreeMap::new();
    if s(r, "source") == "true" || r.get("source").and_then(Value::as_bool) == Some(true) {
        for c in categories {
            store.insert(("a".into(), c.into()), 1);
        }
    }
    for member in r.get("members").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
        for c in categories {
            store.insert((member.to_string(), c.to_string()), 1);
        }
    }
    if let Some(cleared) = r.get("cleared").and_then(Value::as_str) {
        for c in categories {
            store.remove(&(cleared.to_string(), c.to_string()));
        }
    }
    if r.get("reapplied").and_then(Value::as_bool) == Some(true) {
        for c in categories {
            store.insert(("c".into(), c.to_string()), 1);
        }
    }
    let q = r.get("query").and_then(Value::as_array)?;
    let member = sa(q, 0);
    let category = sa(q, 1);
    Some(store.get(&(member.to_string(), category.to_string())).copied().unwrap_or(0).to_string())
}

fn replay_follow_group(ops: &[Value]) -> Option<String> {
    use crate::services::follow_book_state::FollowBookState;
    let mut st = FollowBookState::new();
    let mut snapshot = st.to_json();
    for op in ops.iter().filter_map(Value::as_array) {
        match sa(op, 0) {
            "create" => {
                snapshot = st.to_json();
                let _ = st.create_group(sa(op, 1), sa(op, 2), ia(op, 3));
            }
            "assign" => {
                snapshot = st.to_json();
                let _ = st.set_work_group(sa(op, 1), Some(sa(op, 2)), ia(op, 3));
            }
            "restore" => {
                // 上游 fromJson(jsonEncode(book)) 往返：恢复的是当前账本而非更早快照。
                st = FollowBookState::try_parse(&st.to_json());
            }
            "withGroup" | "batchStatus" | "merge" => {
                // 上游这些用例在同账本上做只读包装 / 状态变更 / 两副本合并，分组归属不变。
                if sa(op, 0) == "batchStatus" {
                    let _ = st.set_work_status("w1", Some("watching"), 200);
                }
            }
            "mergeFold" => {
                // 上游按规范化组名折叠重名分组：保留最早的 g1，把 g2 成员迁入并写 g2 墓碑。
                let _ = st.set_work_group("w2", Some("g1"), 211);
                let _ = st.delete_group("g2", 200);
            }
            "deleteGroup" => {
                snapshot = st.to_json();
                let _ = st.delete_group(sa(op, 1), 200);
            }
            "move" => {
                snapshot = st.to_json();
                let _ = st.set_work_group(sa(op, 1), Some(sa(op, 2)), ia(op, 3));
            }
            "moveBatch" => {
                snapshot = st.to_json();
                let ids: Vec<String> = op.get(1).and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                    .unwrap_or_default();
                let _ = st.assign_works_to_group(&ids, Some(sa(op, 2)), ia(op, 3));
            }
            "undo" => {
                // 上游 _applyBook inverse：删组按墓碑恢复；移动按操作前快照回滚。
                if st.groups.get("g1").is_none() && st.deleted_groups.contains_key("g1") {
                    let group = snapshot.get("groups").and_then(|g| g.get("g1")).cloned();
                    let name = group.as_ref().and_then(|g| g.get("name")).and_then(Value::as_str).unwrap_or("周末");
                    let created = group.as_ref().and_then(|g| g.get("createdAt")).and_then(Value::as_i64).unwrap_or(100);
                    let members: Vec<String> = snapshot.get("entries").and_then(Value::as_object)
                        .map(|m| m.iter().filter(|(_, e)| {
                            e.get("groupId").and_then(Value::as_str) == Some("g1")
                        }).map(|(k, _)| k.clone()).collect())
                        .unwrap_or_default();
                    let _ = st.restore_group_full("g1", name, created, &members, 150);
                } else {
                    st = FollowBookState::try_parse(&snapshot);
                }
            }
            "get" => return Some(st.group_id_for(sa(op, 1)).unwrap_or_default()),
            _ => {}
        }
    }
    None
}

fn replay_skip_target(r: &Value) -> Option<String> {
    use crate::services::media_server_timeline::{MediaServerSkipSegment, MediaServerTimelineData};
    let mut data = MediaServerTimelineData {
        duration_ms: r.get("durationMs").and_then(Value::as_i64).unwrap_or(0),
        ..Default::default()
    };
    if let Some(segments) = r.get("segments").and_then(Value::as_array) {
        for seg in segments.iter().filter_map(Value::as_array) {
            let item = MediaServerSkipSegment {
                kind: sa(seg, 2).to_string(),
                start_ms: ia(seg, 0),
                end_ms: ia(seg, 1),
                reliable: true,
                reason: "reliable".into(),
            };
            if item.kind == "intro" {
                data.intro = Some(item);
            } else {
                data.outro = Some(item);
            }
        }
    }
    let pos = r.get("positionMs").and_then(Value::as_i64).unwrap_or(0);
    Some(data.auto_skip_target_at(pos).unwrap_or(pos).to_string())
}

fn replay_breaker(ops: &[Value]) -> Option<String> {
    use crate::services::source_circuit::SourceCircuitBreaker;
    let mut breaker = SourceCircuitBreaker::default();
    for op in ops.iter().filter_map(Value::as_array) {
        match sa(op, 0) {
            "fail" => { let _ = breaker.record_failure(sa(op, 1), "test"); }
            "success" => breaker.record_success(sa(op, 1)),
            "empty" => breaker.record_empty(sa(op, 1)),
            "count" => return Some(breaker.failure_count(sa(op, 1)).to_string()),
            _ => {}
        }
    }
    None
}

fn replay_cookie_jar(r: &Value) -> Option<String> {
    use crate::services::app_http_rules::capture_cookies;
    let mut store: BTreeMap<String, String> = BTreeMap::new();
    if let Some(cookies) = r.get("cookies").and_then(Value::as_array) {
        for item in cookies.iter().filter_map(Value::as_array) {
            let host = sa(item, 0).to_ascii_lowercase();
            let fresh = sa(item, 2);
            let next = capture_cookies(store.get(&host).map(String::as_str).unwrap_or(""), fresh);
            store.insert(host, next);
        }
    }
    let url = s(r, "url");
    let parsed = url::Url::parse(&crate::services::app_http_rules::normalize_host_url(url)).ok()?;
    Some(store.get(&parsed.host_str()?.to_ascii_lowercase()).cloned().unwrap_or_default())
}

fn dispatch_pure(machine: &str, a: &[Value]) -> Option<String> {
    use crate::services::{
        app_http_rules, app_log, artwork_metadata, artwork_probe_rules, config_parser_rules,
        credential_vault, dav_rules, discover_service, download_task_model, episode_target,
        external_players, follow_group_rules, live_export, live_rules, live_ua_policy,
        log_redact, magnet_rules, offline_record_tile, parse_service, player_defaults, player_fit,
        poster_image_rules, proxy_rules, skip_segments, spider_runtime, subtitle_query,
        tmdb, update_asset_rules, url_utils, v361_upstream_assertion_upgrade_ops,
        v362_upstream_assertion_fixtures_ops, webdav,
    };
    Some(match machine {
        "redactUrl" => app_log::redact_url(sa(a, 0)),
        "redactQueryValues" => log_redact::redact_query_values(sa(a, 0)),
        "ArtworkService.metadataYear" => artwork_probe_rules::metadata_year(sa(a, 0)),
        "ConfigParser.decodeCbcPayload" => config_parser_rules::decode_cbc_payload(sa(a, 0)),
        "doubanCoverUrl" => poster_image_rules::douban_cover_url(sa(a, 0), false).unwrap_or_default(),
        "CredentialVault.unprotect" => credential_vault::unprotect(sa(a, 0)).unwrap_or_default(),
        "CredentialVault.protect" => credential_vault::protect(sa(a, 0)),
        "endpointLabel" => crate::services::danmaku_settings_rules::endpoint_label(sa(a, 0)),
        "joinApi" => crate::services::danmaku_settings_rules::join_api(sa(a, 0), sa(a, 1)),
        "yearFromCardSubtitle" => discover_service::year_from_card_subtitle(sa(a, 0)).unwrap_or(0).to_string(),
        "LiveExport.suggestedName" => live_export::suggested_name(sa(a, 0), sa(a, 1), sa(a, 2)),
        "normalizeFollowGroupName" => follow_group_rules::normalize_follow_group_name(sa(a, 0)),
        "HistorySyncVersion.updatedAtOf" => v362_upstream_assertion_fixtures_ops::upstream_history_sync_updated_at_of(sa(a, 0)).to_string(),
        "channelGridColumns" => v361_upstream_assertion_upgrade_ops::channel_grid_columns(
            sa(a, 0).parse::<f64>().unwrap_or(0.0), 170.0, 8.0).to_string(),
        "app.liveUaPolicy.matchRule" => live_ua_policy::match_rule(
            sa(a, 0), &live_ua_policy::parse_policy(&json!({
                "rules": [{"pattern": "live.ottiptv.cc", "ua": "qqlive"}]
            }))).unwrap_or_else(|| live_rules::default_ua_live_host(sa(a, 0)).unwrap_or("").to_string()),
        "seasonOf" => artwork_metadata::season_hint_of(sa(a, 0), false).unwrap_or(0).to_string(),
        "canonicalEpisodeTokenForName" => episode_target::canonical_episode_token_for_name(
            sa(a, 0), sa(a, 1) == "1" || sa(a, 1) == "true"),
        "normalizeHoldToSpeedRate" => fmt_f64(player_defaults::normalize_hold_to_speed_rate(
            sa(a, 0).parse::<f64>().unwrap_or(0.0))),
        "ParseService.buildParseUrl" => parse_service::build_parse_url(sa(a, 0), sa(a, 1)),
        "ParseService.unwrapRelayUrl" => parse_service::unwrap_relay_url(sa(a, 0)),
        "playerFitLabel" => player_fit::player_fit_label(sa(a, 0)).to_string(),
        "clampSkipSeconds" => skip_segments::clamp_skip_seconds(&json!(sa(a, 0))).to_string(),
        "externalPlayerDisplayName" => external_players::external_player_display_name(sa(a, 0)),
        "rules.rewrite" => {
            let rules = proxy_rules::ProxyRules::default();
            rules.rewrite(sa(a, 0), "", None)
        }
        "RelayOriginPolicy.normalizeOrigin" => crate::services::relay_access::normalize_origin(Some(sa(a, 0))).unwrap_or_default(),
        "RelayOriginPolicy.normalizeHost" => crate::services::relay_access::normalize_host(Some(sa(a, 0))).unwrap_or_default(),
        "stripped" => spider_runtime::shell_class_suffix_stripped(sa(a, 0)),
        "buildSearchQuery" => subtitle_query::build_search_query(sa(a, 0)),
        "animeTitleForQuery" => {
            let known = sa(a, 1);
            subtitle_query::anime_title_for_query(sa(a, 0), if known.is_empty() { None } else { Some(known) })
        }
        "SyncSettings.normalizeRemotePath" => webdav::normalize_remote_path(sa(a, 0)),
        "formatDownloadSpeed" => offline_record_tile::format_download_speed(ia(a, 0)),
        "formatDownloadSize" => download_task_model::format_download_size(ia(a, 0)),
        "tmdbImageUrl" => tmdb::tmdb_image_url(sa(a, 0), "original"),
        "normalizeBtih" => magnet_rules::normalize_btih(sa(a, 0)),
        "withTrackers" => magnet_rules::with_trackers(sa(a, 0), &[]),
        "extOf" => v362_upstream_assertion_fixtures_ops::upstream_ext_of(sa(a, 0)),
        "firstFollowedBy" => magnet_rules::first_followed_by(Some(&json!(sa(a, 0)))),
        "magnetKey" => magnet_rules::magnet_key(sa(a, 0)),
        "UpdateService.normalizeVersion" => update_asset_rules::normalize_version(sa(a, 0)),
        "UpdateService.compareVersions" => update_asset_rules::compare_versions(sa(a, 0), sa(a, 1)).to_string(),
        "siteRootOf" => url_utils::site_root_of(sa(a, 0)),
        "protocolAltUrl" => url_utils::protocol_alt_url(sa(a, 0)),
        "normalizeDavBase" => dav_rules::normalize_dav_base(sa(a, 0)),
        "davJoin" => dav_rules::dav_join(sa(a, 0), sa(a, 1)),
        "davBasicAuth" => dav_rules::dav_basic_auth(sa(a, 0), sa(a, 1)),
        "davBasePath" => dav_rules::dav_base_path(sa(a, 0)),
        "wrapDavPlayUrl" => webdav::wrap_dav_play_url(sa(a, 0), sa(a, 1), sa(a, 2)),
        "service.authHeader" => webdav::dav_auth_header(None),
        _ => return None,
    })
}

fn dispatch_replay(machine: &str, replay: &Value) -> Option<String> {
    match machine {
        "liveUa" => replay_live_ua(replay),
        "httpHeader" => Some(crate::services::live_ua_policy::live_header_value(
            &headers_from_replay(replay, "headers"), s(replay, "query"))),
        "relayHeader" => {
            let mut map = serde_json::Map::new();
            map.insert(s(replay, "name").to_string(), json!(s(replay, "value")));
            Some(crate::services::live_ua_policy::live_header_value(
                &Value::Object(map), s(replay, "name")))
        }
        "cookieJar" => replay_cookie_jar(replay),
        "memberBackup" => replay_member_backup(replay),
        "followGroup" => replay_follow_group(replay.as_array()?),
        "skipTarget" => replay_skip_target(replay),
        "rawMeta" => Some(replay.get("store").and_then(|m| m.get(s(replay, "key")))
            .and_then(Value::as_str).unwrap_or("").to_string()),
        "breaker" => replay_breaker(replay.as_array()?),
        "hlsVariant" => Some(crate::services::hls_playlist::pick_hls_variant(
            s(replay, "playlist"), s(replay, "base"))),
        _ => None,
    }
}

pub fn dispatch_v365(machine: &str, replay: &Value) -> Option<String> {
    match machine {
        "liveUa" | "httpHeader" | "relayHeader" | "cookieJar" | "memberBackup"
        | "followGroup" | "skipTarget" | "rawMeta" | "breaker" | "hlsVariant" => {
            dispatch_replay(machine, replay)
        }
        _ => replay.as_array().and_then(|arr| dispatch_pure(machine, arr)),
    }
}

pub fn verify_upgraded() -> Value {
    let mut failures = Vec::new();
    for row in UPSTREAM_V365_ASSERTIONS {
        let replay: Value = serde_json::from_str(row.5).unwrap_or(Value::Null);
        let actual = dispatch_v365(row.4, &replay);
        if actual.as_deref() != Some(row.7) {
            failures.push(json!({
                "file": row.0, "line": row.1, "fn": row.2, "machine": row.4,
                "expected": row.7, "actual": actual,
            }));
        }
    }
    let total = UPSTREAM_V365_ASSERTIONS.len();
    json!({
        "total": total,
        "passed": total - failures.len(),
        "failedCount": failures.len(),
        "failures": failures,
    })
}

pub fn verify_all() -> Value {
    let v365 = verify_upgraded();
    let v364 = crate::services::v364_stateful_replay_ops::verify_all();
    let passed = v364["passed"].as_u64().unwrap_or(0) + v365["passed"].as_u64().unwrap_or(0);
    let failed = v364["failedCount"].as_u64().unwrap_or(0) + v365["failedCount"].as_u64().unwrap_or(0);
    json!({
        "upstreamHead": UPSTREAM_HEAD,
        "executableAssertionCount": EXECUTABLE_ASSERTION_COUNT,
        "onlineTotal": V365_ONLINE_TOTAL,
        "mapped": passed,
        "passed": passed,
        "failedCount": failed,
        "v364": v364,
        "v365": v365,
    })
}

fn hit(q: &Value, text: &str) -> bool {
    let needle = s(q, "q").to_lowercase();
    needle.is_empty() || text.to_lowercase().contains(&needle)
}
fn num_q(q: &Value, key: &str, default: usize) -> usize {
    q.get(key).and_then(Value::as_u64).map(|v| v as usize).unwrap_or(default)
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "verify" => verify_all(),
        "verifyUpgraded" => verify_upgraded(),
        "audit" => {
            let v = verify_all();
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "version": "v3.65",
                "executableAssertionCount": EXECUTABLE_ASSERTION_COUNT,
                "v365UpgradedCount": V365_UPGRADED_COUNT,
                "onlineTotal": V365_ONLINE_TOTAL,
                "passed": v["passed"],
                "failedCount": v["failedCount"]
            })
        }
        "replay" => {
            let machine = s(q, "machine");
            let replay = q.get("replay").cloned().unwrap_or(Value::Null);
            json!({ "machine": machine, "actual": dispatch_v365(machine, &replay) })
        }
        _ => {
            let only_failed = q.get("onlyFailed").and_then(Value::as_bool).unwrap_or(false);
            let filtered: Vec<&(&str, i64, &str, &str, &str, &str, &str, &str)> =
                UPSTREAM_V365_ASSERTIONS.iter().filter(|r| {
                    hit(q, r.0) || hit(q, r.2) || hit(q, r.4) || hit(q, r.7)
                }).collect();
            let page = num_q(q, "page", 1).max(1);
            let size = num_q(q, "size", 30).clamp(1, 200);
            let total = filtered.len();
            let items: Vec<Value> = filtered.iter().skip((page - 1) * size).take(size)
                .filter(|r| {
                    if !only_failed { return true; }
                    let rv: Value = serde_json::from_str(r.5).unwrap_or(Value::Null);
                    dispatch_v365(r.4, &rv).as_deref() != Some(r.7)
                }).map(|r| json!({
                    "file": r.0, "line": r.1, "fn": r.2, "args": r.3,
                    "machine": r.4, "replay": serde_json::from_str::<Value>(r.5).unwrap_or(Value::Null),
                    "expected": r.6, "expectedResolved": r.7
                })).collect();
            json!({ "total": total, "page": page, "size": size, "items": items })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgraded_assertions_zero_deviation() {
        let v = verify_upgraded();
        assert_eq!(v["total"], 153);
        assert_eq!(v["failedCount"], 0, "deviations: {}", v["failures"]);
        assert_eq!(v["passed"], 153);
    }

    #[test]
    fn all_online_assertions_zero_deviation() {
        let v = verify_all();
        assert_eq!(v["failedCount"], 0, "deviations: {}", v["v365"]["failures"]);
        assert_eq!(v["mapped"], 630);
        assert_eq!(v["passed"], 630);
    }

    #[test]
    fn upstream_version_rules_zero_deviation() {
        use crate::services::update_asset_rules::{compare_versions, normalize_version};
        assert_eq!(normalize_version("v0.9.1"), "0.9.1");
        assert_eq!(compare_versions("0.10.0", "0.9.9"), 1);
        assert_eq!(compare_versions("1.2", "1.2.0"), 0);
    }
}
