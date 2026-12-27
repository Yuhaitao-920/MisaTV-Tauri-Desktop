
use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const EXECUTABLE_ASSERTION_COUNT: usize = 677;
pub const PURE_CALL_COUNT: usize = 752;

// 上游 0c69b91d test/ 全部可执行纯函数断言（file, line, fn, args_raw, parsed_args, expected）
pub const UPSTREAM_EXECUTABLE_ASSERTIONS: &[(&str, i64, &str, &str, &[&str], &str, bool)] = &[
    ("app_http_cookie_test.dart", 9, "parseSetCookieHeader", "'a=1; Path=/; HttpOnly'", &["a=1; Path=/; HttpOnly"], "a=1", true),
    ("app_http_cookie_test.dart", 10, "parseSetCookieHeader", "'cf_clearance=xyz; Secure; SameSite=None'", &["cf_clearance=xyz; Secure; SameSite=None"], "cf_clearance=xyz", true),
    ("app_http_cookie_test.dart", 17, "parseSetCookieHeader", "'a=1; Path=/, b=2; Expires=Wed, 21 Oct 2026 07:28:00 GMT',", &["a=1; Path=/, b=2; Expires=Wed, 21 Oct 2026 07:28:00 GMT"], "a=1; b=2", true),
    ("app_http_cookie_test.dart", 26, "parseSetCookieHeader", "''", &[""], "", true),
    ("app_http_cookie_test.dart", 27, "parseSetCookieHeader", "'nosemicolon'", &["nosemicolon"], "", true),
    ("app_http_cookie_test.dart", 45, "api.cookiesFor", "'https://example.com/b'", &["https://example.com/b"], "sid=abc", true),
    ("app_http_cookie_test.dart", 46, "api.cookiesFor", "'https://other.com/a'", &["https://other.com/a"], "", true),
    ("app_http_cookie_test.dart", 65, "api.cookiesFor", "'https://example.com/c'", &["https://example.com/c"], "sid=new", true),
    ("app_log_test.dart", 31, "redactUrl", "'https://pan.quark.cn/api/file?auth_key=secret&token=abc'", &["https://pan.quark.cn/api/file?auth_key=secret&token=abc"], "https://pan.quark.cn/api/file?<auth_key,token>", true),
    ("app_log_test.dart", 35, "redactUrl", "'magnet:?xt=urn:btih:abc'", &["magnet:?xt=urn:btih:abc"], "magnet:?xt=urn:btih:abc", true),
    ("artwork_episode_stills_test.dart", 16, "ArtworkService.seasonHintOf", "'进击的巨人 第二季'", &["进击的巨人 第二季"], "2", true),
    ("artwork_episode_stills_test.dart", 17, "ArtworkService.seasonHintOf", "'进击的巨人 第12季'", &["进击的巨人 第12季"], "12", true),
    ("artwork_episode_stills_test.dart", 18, "ArtworkService.seasonHintOf", "'Some Show Season 3'", &["Some Show Season 3"], "3", true),
    ("artwork_episode_stills_test.dart", 19, "ArtworkService.seasonHintOf", "'Show S02'", &["Show S02"], "2", true),
    ("artwork_episode_stills_test.dart", 24, "ArtworkService.episodeNumber", "'第3集'", &["第3集"], "3", true),
    ("artwork_episode_stills_test.dart", 25, "ArtworkService.episodeNumber", "'第12话'", &["第12话"], "12", true),
    ("artwork_episode_stills_test.dart", 26, "ArtworkService.episodeNumber", "'EP03'", &["EP03"], "3", true),
    ("artwork_episode_stills_test.dart", 27, "ArtworkService.episodeNumber", "'03'", &["03"], "3", true),
    ("artwork_episode_stills_test.dart", 28, "ArtworkService.episodeNumber", "'正片'", &["正片"], "-1", true),
    ("artwork_episode_stills_test.dart", 29, "ArtworkService.episodeNumber", "'The.Covenant.2006.1080p.x264'", &["The.Covenant.2006.1080p.x264"], "-1", true),
    ("artwork_episode_stills_test.dart", 30, "ArtworkService.episodeNumber", "'[2.04GB] The.Covenant.2006.108...'", &["[2.04GB] The.Covenant.2006.108..."], "-1", true),
    ("artwork_episode_stills_test.dart", 37, "ArtworkService.cleanMetadataTitle", "'[2.04GB] The.Covenant.2006.1080p.BluRay',", &["[2.04GB] The.Covenant.2006.1080p.BluRay"], "The Covenant", true),
    ("artwork_episode_stills_test.dart", 43, "ArtworkService.cleanMetadataTitle", "'犯罪都市(日本版)'", &["犯罪都市(日本版)"], "犯罪都市", true),
    ("artwork_episode_stills_test.dart", 47, "ArtworkService.cleanMetadataTitle", "'复仇者联盟4 加码臻享版'", &["复仇者联盟4 加码臻享版"], "复仇者联盟4", true),
    ("artwork_episode_stills_test.dart", 52, "ArtworkService.cleanMetadataTitle", "'某某剧 中字版'", &["某某剧 中字版"], "某某剧", true),
    ("artwork_episode_stills_test.dart", 53, "ArtworkService.metadataYear", "'The.Covenant.2006.1080p'", &["The.Covenant.2006.1080p"], "2006", true),
    ("artwork_episode_stills_test.dart", 57, "ArtworkService.dramaTitle", "'XXX【甄彩】'", &["XXX【甄彩】"], "XXX", true),
    ("artwork_episode_stills_test.dart", 58, "ArtworkService.dramaTitle", "'20261026【玉置秋】直播 丞磊徐若晗'", &["20261026【玉置秋】直播 丞磊徐若晗"], "玉置秋", true),
    ("artwork_episode_stills_test.dart", 59, "ArtworkService.dramaTitle", "'《玉置秋》尺度好大…'", &["《玉置秋》尺度好大…"], "玉置秋", true),
    ("artwork_episode_stills_test.dart", 60, "ArtworkService.dramaTitle", "'「丞磊」玉置秋/虞昶轩/天后之后'", &["「丞磊」玉置秋/虞昶轩/天后之后"], "玉置秋", true),
    ("artwork_episode_stills_test.dart", 61, "ArtworkService.dramaTitle", "'The.Covenant.2006.1080p'", &["The.Covenant.2006.1080p"], "The Covenant", true),
    ("artwork_episode_stills_test.dart", 68, "ArtworkService.seasonHintOf", "'赛博朋克：边缘行者 2', trailingSequel: true", &[], "2", false),
    ("artwork_episode_stills_test.dart", 78, "ArtworkService.seasonHintOf", "'Some Show 2nd Season'", &["Some Show 2nd Season"], "2", true),
    ("artwork_episode_stills_test.dart", 132, "ArtworkService.so360SeasonNo", "'侠探杰克第四季'", &["侠探杰克第四季"], "4", true),
    ("artwork_episode_stills_test.dart", 133, "ArtworkService.so360SeasonNo", "'无耻之徒 第二季'", &["无耻之徒 第二季"], "2", true),
    ("artwork_episode_stills_test.dart", 134, "ArtworkService.so360SeasonNo", "'庆余年第十二部'", &["庆余年第十二部"], "12", true),
    ("artwork_episode_stills_test.dart", 135, "ArtworkService.so360SeasonNo", "'狂飙'", &["狂飙"], "0", true),
    ("auto_line_switch_test.dart", 10, "episodeSignature", "'第16集'", &["第16集"], "n16", true),
    ("auto_line_switch_test.dart", 11, "episodeSignature", "'【16】'", &["【16】"], "n16", true),
    ("auto_line_switch_test.dart", 12, "episodeSignature", "'S01E16'", &["S01E16"], "n16", true),
    ("auto_line_switch_test.dart", 13, "episodeSignature", "'16'", &["16"], "n16", true),
    ("auto_line_switch_test.dart", 14, "episodeSignature", "'第 3 期'", &["第 3 期"], "n3", true),
    ("auto_line_switch_test.dart", 25, "episodeSignature", "'正片'", &["正片"], "正片", true),
    ("auto_line_switch_test.dart", 26, "episodeSignature", "'HD'", &["HD"], "hd", true),
    ("auto_line_switch_test.dart", 34, "matchEpisodeIndex", "episodes, '【16】', 0", &[], "2", false),
    ("auto_line_switch_test.dart", 35, "matchEpisodeIndex", "episodes, '第 2 集', 0", &[], "1", false),
    ("auto_line_switch_test.dart", 40, "matchEpisodeIndex", "short, '第16集', 0", &[], "-1", false),
    ("auto_line_switch_test.dart", 45, "matchEpisodeIndex", "movie, 'HD', 0", &[], "0", false),
    ("auto_line_switch_test.dart", 68, "titleSignature", "' 墨雨云间 '", &[" 墨雨云间 "], "墨雨云间", true),
    ("auto_line_switch_test.dart", 69, "titleSignature", "'墨雨云间(2024)'", &["墨雨云间(2024)"], "墨雨云间", true),
    ("auto_line_switch_test.dart", 70, "titleSignature", "'墨雨云间【2024】'", &["墨雨云间【2024】"], "墨雨云间", true),
    ("auto_line_switch_test.dart", 71, "titleSignature", "'墨雨云间·2024'", &["墨雨云间·2024"], "墨雨云间2024", true),
    ("bili_mp4_relay_test.dart", 86, "response.headers.value", "'content-range'", &["content-range"], "bytes 0-${size - 1}/$size", false),
    ("bili_mp4_relay_test.dart", 90, "response.headers.value", "'accept-ranges'", &["accept-ranges"], "bytes", true),
    ("bili_mp4_relay_test.dart", 97, "result.headers.value", "'content-range'", &["content-range"], "bytes ${size - 1024}-${size - 1}/$size", false),
    ("bili_mp4_relay_test.dart", 126, "response.headers.value", "'content-range'", &["content-range"], "bytes 0-$last/$size", true),
    ("boss_key_settings_test.dart", 33, "normalizeBossKey", "'ALT+Q'", &["ALT+Q"], "alt+q", true),
    ("boss_key_settings_test.dart", 34, "normalizeBossKey", "' alt + q '", &[" alt + q "], "alt+q", true),
    ("boss_key_settings_test.dart", 35, "normalizeBossKey", "'F12'", &["F12"], "f12", true),
    ("boss_key_settings_test.dart", 54, "bossKeyLabel", "kUnsetBossKey", &[], "未设置", false),
    ("boss_key_settings_test.dart", 55, "bossKeyLabel", "'off'", &["off"], "未设置", true),
    ("boss_key_settings_test.dart", 56, "bossKeyLabel", "'bogus'", &["bogus"], "未设置", true),
    ("boss_key_settings_test.dart", 60, "bossKeyLabel", "'ctrl+shift+b'", &["ctrl+shift+b"], "Ctrl + Shift + B", true),
    ("boss_key_settings_test.dart", 61, "bossKeyLabel", "'alt+q'", &["alt+q"], "Alt + Q", true),
    ("boss_key_settings_test.dart", 62, "bossKeyLabel", "'f12'", &["f12"], "F12", true),
    ("bundled_runtime_test.dart", 70, "File", "p.join(target.path, 'bin/java.exe')).readAsStringSync(", &[], "java", false),
    ("bundled_runtime_test.dart", 74, "File", "p.join(target.path, 'legal/java.base/LICENSE')).readAsStringSync(", &[], "GPL", false),
    ("bundled_runtime_test.dart", 104, "File", "p.join(target.path, 'bin', 'java.exe')).readAsStringSync(", &[], "existing-java", false),
    ("bundled_runtime_test.dart", 108, "File", "p.join(target.path, 'legal', 'java.base', 'LICENSE')) .readAsStringSync(", &[], "GPL", false),
    ("bundled_runtime_test.dart", 123, "File", "p.join(bundled.path, 'bin/java.exe')).readAsStringSync(", &[], "java", false),
    ("cat_js_md5_test.dart", 17, "AppState.catJsMd5TargetForTest", "'https://9280.kstore.vip/cat/index.js.md5',", &["https://9280.kstore.vip/cat/index.js.md5"], "https://9280.kstore.vip/cat/index.js", true),
    ("cat_js_md5_test.dart", 26, "AppState.catJsMd5TargetForTest", "'HTTPS://a.com/猫.JS.MD5?q=a.md5&k=%2B#b.md5',", &["HTTPS://a.com/猫.JS.MD5?q=a.md5&k=%2B#b.md5"], "HTTPS://a.com/猫.JS?q=a.md5&k=%2B#b.md5", true),
    ("cat_js_md5_test.dart", 36, "AppState.catJsMd5TargetForTest", "'https://xiaosage.361123.xyz/index.js.md5?v=2',", &["https://xiaosage.361123.xyz/index.js.md5?v=2"], "https://xiaosage.361123.xyz/index.js?v=2", true),
    ("cat_js_md5_test.dart", 45, "AppState.catJsMd5TargetForTest", "'https://a.com/Path/Spider.JS.MD5'", &["https://a.com/Path/Spider.JS.MD5"], "https://a.com/Path/Spider.JS", true),
    ("cat_js_md5_test.dart", 52, "AppState.catJsMd5TargetForTest", "'http://wexfnw/wexfnwdex.js.md5'", &["http://wexfnw/wexfnwdex.js.md5"], "http://wexfnw/wexfnwdex.js", true),
    ("config_parser_test.dart", 253, "ConfigParser.decodeCbcPayload", "'zzzz'", &["zzzz"], "zzzz", true),
    ("cover_images_test.dart", 78, "doubanCoverUrl", "'https://img.test/x.jpg'", &["https://img.test/x.jpg"], "https://img.test/x.jpg", true),
    ("credential_vault_test.dart", 31, "CredentialVault.unprotect", "'legacy-plain'", &["legacy-plain"], "legacy-plain", true),
    ("credential_vault_test.dart", 32, "CredentialVault.unprotect", "''", &[""], "", true),
    ("credential_vault_test.dart", 33, "CredentialVault.protect", "''", &[""], "", true),
    ("danmaku_schedule_test.dart", 19, "danmakuLaneCount", "height: 10, fontSize: 24, regionRatio: 0.25", &[], "1", false),
    ("danmaku_test.dart", 191, "epNumberOf", "c(epTitle: '第9集', epNum: '4')", &[], "4", false),
    ("danmaku_test.dart", 192, "epNumberOf", "c(epNum: '10')", &[], "10", false),
    ("danmaku_test.dart", 196, "epNumberOf", "c(epTitle: '第12集')", &[], "12", false),
    ("danmaku_test.dart", 197, "epNumberOf", "c(epTitle: '第3话')", &[], "3", false),
    ("danmaku_test.dart", 198, "epNumberOf", "c(epTitle: 'S02E07')", &[], "7", false),
    ("danmaku_test.dart", 199, "epNumberOf", "c(epTitle: '更新至5')", &[], "5", false),
    ("danmaku_test.dart", 200, "epNumberOf", "c(epTitle: '至8')", &[], "8", false),
    ("danmaku_test.dart", 201, "epNumberOf", "c(epTitle: '01')", &[], "1", false),
    ("danmaku_test.dart", 207, "epNumberOf", "c(epTitle: '第4集 4K')", &[], "4", false),
    ("danmaku_test.dart", 208, "epNumberOf", "c(epTitle: '第4集')", &[], "4", false),
    ("danmaku_test.dart", 257, "normalizeEndpointBase", "' https://a.test/x/// '", &[" https://a.test/x/// "], "https://a.test/x", true),
    ("danmaku_test.dart", 261, "normalizeEndpointBase", "'a.test'", &["a.test"], "https://a.test", true),
    ("danmaku_test.dart", 262, "normalizeEndpointBase", "'ftp://a.test'", &["ftp://a.test"], "", true),
    ("danmaku_test.dart", 263, "normalizeEndpointBase", "''", &[""], "", true),
    ("danmaku_test.dart", 264, "normalizeEndpointBase", "'不是地址'", &["不是地址"], "", true),
    ("danmaku_test.dart", 265, "normalizeEndpointBase", "'https://中文.test'", &["https://中文.test"], "", true),
    ("danmaku_test.dart", 266, "endpointLabel", "'https://www.a.test/x'", &["https://www.a.test/x"], "a.test", true),
    ("danmaku_test.dart", 267, "joinApi", "'a.test/', '/api/v2/x'", &["a.test/", "/api/v2/x"], "https://a.test/api/v2/x", true),
    ("danmaku_test.dart", 342, "episodeFieldFromName", "'斗罗大陆.S02E03.1080p'", &["斗罗大陆.S02E03.1080p"], "S2E03", true),
    ("danmaku_test.dart", 343, "episodeFieldFromName", "'某某 第10集'", &["某某 第10集"], "10", true),
    ("danmaku_test.dart", 344, "episodeFieldFromName", "'某某 12'", &["某某 12"], "12", true),
    ("danmaku_test.dart", 345, "episodeFieldFromName", "'无集号'", &["无集号"], "", true),
    ("danmaku_test.dart", 349, "formatCandidateLabel", "title: '斗破苍穹年番 第212话'", &[], "斗破苍穹年番 · 第212集", false),
    ("danmaku_test.dart", 350, "formatCandidateLabel", "title: '斗罗大陆系列小剧场(2026)【动漫】from tencent'", &[], "斗罗大陆系列小剧场（2026）", false),
    ("danmaku_test.dart", 354, "formatCandidateLabel", "title: '某剧 第二季 第3集'", &[], "某剧 · 第2季 · 第3集", false),
    ("danmaku_test.dart", 355, "formatCandidateLabel", "", &[], "", true),
    ("discover_test.dart", 46, "yearFromCardSubtitle", "'2018 / 文牧野 徐峥'", &["2018 / 文牧野 徐峥"], "2018", true),
    ("discover_test.dart", 47, "yearFromCardSubtitle", "'2018-05-01 / 中国大陆'", &["2018-05-01 / 中国大陆"], "2018", true),
    ("discover_test.dart", 433, "castNameFromToken", "'孟子义(饰暮晚摇)'", &["孟子义(饰暮晚摇)"], "孟子义", true),
    ("discover_test.dart", 434, "castNameFromToken", "'孟子义 饰 暮晚摇'", &["孟子义 饰 暮晚摇"], "孟子义", true),
    ("discover_test.dart", 435, "castNameFromToken", "'主演 李四'", &["主演 李四"], "李四", true),
    ("drive_cookie_input_test.dart", 7, "normalizeDriveCookieInput", "'__puus=abc; __pus=def'", &["__puus=abc; __pus=def"], "__puus=abc; __pus=def", true),
    ("drive_cookie_input_test.dart", 11, "normalizeDriveCookieInput", "'Cookie: __puus=abc; __pus=def'", &["Cookie: __puus=abc; __pus=def"], "__puus=abc; __pus=def", true),
    ("drive_cookie_input_test.dart", 22, "normalizeDriveCookieInput", "raw", &[], "__puus=abc; __pus=def", false),
    ("drive_cookie_input_test.dart", 26, "normalizeDriveCookieInput", "'__puus=abc\\\\n__pus=def\\\\n'", &["__puus=abc\n__pus=def\n"], "__puus=abc; __pus=def", true),
    ("drive_cookie_input_test.dart", 33, "normalizeDriveCookieInput", "'BDUSS=abc; Path=/; Domain=.baidu.com; ' 'Expires=Wed, 21 Oct 2015 07:28:00 GMT; Secure; HttpOnly',", &["BDUSS=abc; Path=/; Domain=.baidu.com; ", "Expires=Wed, 21 Oct 2015 07:28:00 GMT; Secure; HttpOnly"], "BDUSS=abc", true),
    ("drive_cookie_input_test.dart", 43, "normalizeDriveCookieInput", "'a=1; a=2'", &["a=1; a=2"], "a=2", true),
    ("drive_cookie_input_test.dart", 44, "normalizeDriveCookieInput", "'token=abc==; x=y'", &["token=abc==; x=y"], "token=abc==; x=y", true),
    ("drive_cookie_input_test.dart", 48, "normalizeDriveCookieInput", "'=no; bad name=1; ok=1'", &["=no; bad name=1; ok=1"], "ok=1", true),
    ("drive_ext_test.dart", 14, "alistLoginOrigin", "ext", &[], "https://alist.example", false),
    ("drive_ext_test.dart", 64, "enrichSpiderExt", "'not json', const {'115': 'x'}", &[], "not json", false),
    ("drive_ext_test.dart", 65, "enrichSpiderExt", "'', const {'115': 'x'}", &[], "", false),
    ("drive_native_test.dart", 20, "verifySurl", "ref.short", &[], "abcDEF_xyz", false),
    ("embedded_subtitle_test.dart", 40, "session.persistentEpisodeIndex", "session.episodes, 0", &[], "1", false),
    ("embedded_subtitle_test.dart", 41, "session.persistentEpisodeIndex", "[first, second], 1", &[], "1", false),
    ("embedded_subtitle_test.dart", 42, "session.persistentEpisodeIndex", "[first, second], 0", &[], "0", false),
    ("embedded_subtitle_test.dart", 43, "session.persistentEpisodeIndex", "[second], 0", &[], "0", false),
    ("embedded_subtitle_test.dart", 69, "tracks.last.displayName", "tracks", &[], "简体中文 (2)", false),
    ("epg_test.dart", 20, "parseTzOffset", "'Z'", &["Z"], "0", true),
    ("epg_test.dart", 21, "parseTzOffset", "'+0800'", &["+0800"], "480", true),
    ("epg_test.dart", 22, "parseTzOffset", "'-05:30'", &["-05:30"], "-330", true),
    ("epg_test.dart", 23, "parseTzOffset", "'+09'", &["+09"], "540", true),
    ("epg_test.dart", 152, "LiveExport.renderTxt", "groups", &[], "央视,#genre#\\\\r\\\\nCCTV1,http://a/1.m3u8\\\\r\\\\nCCTV2,http://a/2.m3u8\\\\r\\\\nCCTV2,http://a/2b.m3u8\\\\r\\\\n", false),
    ("epg_test.dart", 172, "LiveExport.renderTxt", "const []", &[], "", false),
    ("epg_test.dart", 173, "LiveExport.renderM3u", "const []", &[], "", false),
    ("epg_test.dart", 174, "LiveExport.suggestedName", "'我的:线路?', '20261028', 'txt'", &["我的:线路?", "20261028", "txt"], "我的_线路__20261028.txt", true),
    ("episode_continuation_test.dart", 157, "locateSameSiteEpisodeIndex", "detail: unique, sourceFlag: 'A', sourceIndex: 1, targetFlag: 'B', targetEpisodes: unique.episodeList('B'), profileId: 'main', siteKey: 'site-a',", &[], "1", false),
    ("episode_signature_boundary_test.dart", 9, "episodeSignature", "'S01E16'", &["S01E16"], "n16", true),
    ("episode_signature_boundary_test.dart", 10, "episodeSignature", "'S02E16'", &["S02E16"], "n16", true),
    ("episode_signature_boundary_test.dart", 13, "episodeSignature", "'第16集'", &["第16集"], "n16", true),
    ("family_profiles/member_backup_test.dart", 317, "restored.count", "'c', 'favorites'", &["c", "favorites"], "1", true),
    ("family_profiles/member_backup_test.dart", 318, "restored.count", "'c', 'history'", &["c", "history"], "1", true),
    ("family_profiles/member_backup_test.dart", 319, "restored.count", "'c', 'episodeStates'", &["c", "episodeStates"], "1", true),
    ("family_profiles/member_backup_test.dart", 320, "restored.count", "'c', 'bookmarks'", &["c", "bookmarks"], "1", true),
    ("family_profiles/member_backup_test.dart", 321, "restored.count", "'c', 'viewingEvents'", &["c", "viewingEvents"], "1", true),
    ("family_profiles/member_backup_test.dart", 322, "restored.count", "'a', 'favorites'", &["a", "favorites"], "0", true),
    ("family_profiles/member_backup_test.dart", 323, "source.count", "'a', 'favorites'", &["a", "favorites"], "1", true),
    ("family_profiles/member_backup_test.dart", 332, "store.count", "'c', 'favorites'", &["c", "favorites"], "1", true),
    ("family_profiles/member_backup_test.dart", 333, "store.count", "'c', 'viewingEvents'", &["c", "viewingEvents"], "1", true),
    ("family_profiles/member_backup_test.dart", 348, "store.count", "'c', 'favorites'", &["c", "favorites"], "0", true),
    ("family_profiles/member_backup_test.dart", 350, "store.count", "'c', 'favorites'", &["c", "favorites"], "1", true),
    ("focus_memory_test.dart", 10, "memory.restoreTarget", "", &[], "b", true),
    ("focus_memory_test.dart", 17, "memory.restoreTarget", "fallback: 'a'", &[], "a", false),
    ("focus_memory_test.dart", 52, "memory.restoreTarget", "", &[], "a", true),
    ("focus_memory_test.dart", 96, "nav.move", "0, FocusDirection.right", &[], "1", false),
    ("focus_memory_test.dart", 97, "nav.move", "1, FocusDirection.left", &[], "0", false),
    ("focus_memory_test.dart", 107, "nav.move", "0, FocusDirection.down", &[], "3", false),
    ("focus_memory_test.dart", 108, "nav.move", "4, FocusDirection.up", &[], "1", false),
    ("focus_memory_test.dart", 117, "nav.move", "4, FocusDirection.down", &[], "6", false),
    ("focus_memory_test.dart", 121, "nav.move", "5, FocusDirection.down", &[], "6", false),
    ("focus_memory_test.dart", 125, "nav.move", "-5, FocusDirection.right", &[], "1", false),
    ("focus_memory_test.dart", 126, "nav.move", "99, FocusDirection.down", &[], "3", false),
    ("focus_memory_test.dart", 139, "single.move", "0, FocusDirection.down", &[], "1", false),
    ("focus_memory_test.dart", 140, "single.move", "1, FocusDirection.up", &[], "0", false),
    ("focus_memory_test.dart", 147, "broken.move", "0, FocusDirection.down", &[], "1", false),
    ("follow_center/follow_book_test.dart", 272, "restored.groupIdFor", "'w1'", &["w1"], "g1", true),
    ("follow_center/follow_book_test.dart", 431, "withGroup.groupIdFor", "'w1'", &["w1"], "g1", true),
    ("follow_center/follow_book_test.dart", 453, "batchStatus.groupIdFor", "'w1'", &["w1"], "g1", true),
    ("follow_center/follow_book_test.dart", 632, "ab.groupIdFor", "'w1'", &["w1"], "g1", true),
    ("follow_center/follow_book_test.dart", 633, "ab.groupIdFor", "'w2'", &["w2"], "g3", true),
    ("follow_center/follow_book_test.dart", 651, "merged.groupIdFor", "'w1'", &["w1"], "g1", true),
    ("follow_center/follow_book_test.dart", 652, "merged.groupIdFor", "'w2'", &["w2"], "g2", true),
    ("follow_center/follow_book_test.dart", 742, "ab.groupIdFor", "'w1'", &["w1"], "g1", true),
    ("follow_center/follow_book_test.dart", 743, "ab.groupIdFor", "'w2'", &["w2"], "g1", true),
    ("follow_center/follow_calendar_test.dart", 459, "formatFollowWeekday", "DateTime(2026, 12, 18)", &[], "周五", false),
    ("follow_center/follow_calendar_test.dart", 491, "formatFollowDuration", "0", &["0"], "00:00", true),
    ("follow_center/follow_calendar_test.dart", 492, "formatFollowDuration", "65000", &["65000"], "01:05", true),
    ("follow_center/follow_calendar_test.dart", 493, "formatFollowDuration", "3723000", &["3723000"], "1:02:03", true),
    ("follow_center/follow_calendar_test.dart", 494, "followProgressPercent", "0, 100", &["0", "100"], "0", true),
    ("follow_center/follow_calendar_test.dart", 495, "followProgressPercent", "50, 200", &["50", "200"], "25", true),
    ("follow_center/follow_calendar_test.dart", 496, "followProgressPercent", "250, 200", &["250", "200"], "100", true),
    ("follow_center/follow_calendar_test.dart", 497, "followProgressPercent", "10, 0", &["10", "0"], "0", true),
    ("follow_center/follow_calendar_test.dart", 498, "formatFollowClock", "DateTime(2026, 12, 18, 9, 5)", &[], "09:05", false),
    ("follow_center/follow_catalog_test.dart", 101, "normalizeFollowEpisodeId", "_workId, '$_workId|S1E17|vunknown'", &[], "S1E17", false),
    ("follow_center/follow_catalog_test.dart", 120, "followWatchStateKeyFor", "workId: _workId, token: 'S1E17', versionId: ' ',", &[], "$_workId|S1E17|vunknown", false),
    ("follow_center/follow_catalog_test.dart", 129, "followEpisodeTokenFromStateKey", "_workId, '$_workId|S1E17|vunknown'", &[], "S1E17", false),
    ("follow_center/follow_catalog_test.dart", 140, "detectFollowVersionTag", "'第17集 导演剪辑版'", &["第17集 导演剪辑版"], "director", true),
    ("follow_center/follow_catalog_test.dart", 141, "detectFollowVersionTag", "'第17集 未删减'", &["第17集 未删减"], "uncut", true),
    ("follow_center/follow_catalog_test.dart", 142, "detectFollowVersionTag", "'第17集 加长版'", &["第17集 加长版"], "extended", true),
    ("follow_center/follow_catalog_test.dart", 143, "detectFollowVersionTag", "'电影版'", &["电影版"], "theatrical", true),
    ("follow_center/follow_catalog_test.dart", 144, "detectFollowVersionTag", "'预告'", &["预告"], "extra", true),
    ("follow_center/follow_catalog_test.dart", 1009, "restored.groupIdFor", "'w1'", &["w1"], "g1", true),
    ("follow_center/follow_catalog_test.dart", 1016, "merged.groupIdFor", "'w1'", &["w1"], "g1", true),
    ("follow_center/follow_contract_test.dart", 198, "normalizeFollowGroupName", "' a b '", &[" a b "], "a b", true),
    ("follow_center/follow_group_undo_test.dart", 128, "host.book.groupIdFor", "'w1'", &["w1"], "g1", true),
    ("follow_center/follow_group_undo_test.dart", 153, "host.book.groupIdFor", "'w1'", &["w1"], "g2", true),
    ("follow_center/follow_group_undo_test.dart", 159, "host.book.groupIdFor", "'w1'", &["w1"], "g1", true),
    ("follow_center/follow_host_store_test.dart", 35, "followScopeString", "const ViewerId('viewer-b'), null", &[], "viewer-b|", false),
    ("follow_center/follow_host_store_test.dart", 92, "store.readScopedStringForViewer", "LocalStore.kFollowBooks, _viewer", &[], "{broken", false),
    ("follow_center/follow_widget_list_test.dart", 669, "host.book.groupIdFor", "'w1'", &["w1"], "g1", true),
    ("follow_center/follow_widget_list_test.dart", 712, "host.book.groupIdFor", "'w1'", &["w1"], "g2", true),
    ("follow_center/follow_widget_list_test.dart", 713, "host.book.groupIdFor", "'w3'", &["w3"], "g2", true),
    ("follow_center_integration_test.dart", 328, "app.store.readScopedString", "LocalStore.kFollowBooks", &[], "{broken", false),
    ("github_proxy_test.dart", 7, "ghProxyUrl", "'https://github.com/a/b/releases/download/v1/x.zip'", &["https://github.com/a/b/releases/download/v1/x.zip"], "https://gh-proxy.com/https://github.com/a/b/releases/download/v1/x.zip", true),
    ("github_proxy_test.dart", 11, "ghProxyUrl", "'https://api.github.com/repos/a/b/releases/latest'", &["https://api.github.com/repos/a/b/releases/latest"], "https://gh-proxy.com/https://api.github.com/repos/a/b/releases/latest", true),
    ("github_proxy_test.dart", 15, "ghProxyUrl", "'https://raw.githubusercontent.com/a/b/main/x.js'", &["https://raw.githubusercontent.com/a/b/main/x.js"], "https://gh-proxy.com/https://raw.githubusercontent.com/a/b/main/x.js", true),
    ("github_proxy_test.dart", 22, "ghProxyUrl", "'https://example.com/x.zip'", &["https://example.com/x.zip"], "https://example.com/x.zip", true),
    ("github_proxy_test.dart", 26, "ghProxyUrl", "'https://mirrors.huaweicloud.com/openjdk/x.zip'", &["https://mirrors.huaweicloud.com/openjdk/x.zip"], "https://mirrors.huaweicloud.com/openjdk/x.zip", true),
    ("hero_title_style_test.dart", 215, "heroTagline", "genres: const ['剧情', '惊悚', '犯罪', '多出来的'], countries: const ['日本', '美国'], fallback: '豆瓣 · 电影',", &[], "剧情 / 惊悚 / 犯罪 · 日本", false),
    ("hero_title_style_test.dart", 223, "heroTagline", "genres: const [], countries: const [], fallback: 'douban'", &[], "DOUBAN", false),
    ("history_sync_test.dart", 40, "HistorySyncVersion.updatedAtOf", "v", &[], "1700000000123", false),
    ("history_sync_test.dart", 41, "HistorySyncVersion.updatedAtOf", "'坏数据'", &["坏数据"], "0", true),
    ("history_sync_test.dart", 207, "HistorySyncVersion.updatedAtOf", "second.clearVersion!", &[], "200", false),
    ("history_sync_test.dart", 249, "HistorySyncVersion.updatedAtOf", "events.single.version", &[], "300", false),
    ("js_asset_scheme_test.dart", 26, "bundleAssetKeyOf", "'assets://bhdc/宝盒/lib/drpy2.min.js'", &["assets://bhdc/宝盒/lib/drpy2.min.js"], "assets/bhdc/宝盒/lib/drpy2.min.js", true),
    ("js_asset_scheme_test.dart", 33, "bundleAssetKeyOf", "'clan://localhost/bhdc/lib/x.js'", &["clan://localhost/bhdc/lib/x.js"], "assets/bhdc/lib/x.js", true),
    ("js_asset_scheme_test.dart", 40, "bundleAssetKeyOf", "'assets://a/b.js?name=x'", &["assets://a/b.js?name=x"], "assets/a/b.js", true),
    ("js_asset_scheme_test.dart", 41, "bundleAssetKeyOf", "'assets://a/b.js;md5;abc'", &["assets://a/b.js;md5;abc"], "assets/a/b.js", true),
    ("js_asset_scheme_test.dart", 45, "bundleAssetKeyOf", "'assets:///a/b.js'", &["assets:///a/b.js"], "assets/a/b.js", true),
    ("js_curl_runner_test.dart", 345, "_opt", "a, '--connect-timeout'", &[], "10", false),
    ("js_curl_runner_test.dart", 346, "_opt", "a, '--max-time'", &[], "10", false),
    ("js_curl_runner_test.dart", 363, "_opt", "tiny, '--max-time'", &[], "3", false),
    ("js_curl_runner_test.dart", 364, "_opt", "tiny, '--connect-timeout'", &[], "3", false),
    ("js_curl_runner_test.dart", 367, "_opt", "huge, '--max-time'", &[], "120", false),
    ("js_curl_runner_test.dart", 368, "_opt", "huge, '--connect-timeout'", &[], "20", false),
    ("js_curl_runner_test.dart", 374, "_opt", "on, '--max-redirs'", &[], "8", false),
    ("js_curl_runner_test.dart", 386, "_opt", "secure, '--proto'", &[], "-all,https", false),
    ("js_curl_runner_test.dart", 387, "_opt", "secure, '--proto-redir'", &[], "-all,https", false),
    ("js_curl_runner_test.dart", 410, "_opt", "noRedirect, '--proto'", &[], "-all,https", false),
    ("js_curl_runner_test.dart", 411, "_opt", "noRedirect, '--proto-redir'", &[], "-all,https", false),
    ("js_curl_runner_test.dart", 419, "_opt", "a, '-X'", &[], "POST", false),
    ("js_curl_runner_test.dart", 482, "_opt", "second.arguments, '--data-binary'", &[], "@${second.payloadPath}", false),
    ("js_curl_runner_test.dart", 526, "utf8.decode", "res.bodyBytes", &[], "secure-ok", false),
    ("js_curl_runner_test.dart", 726, "_opt", "call.arguments, '-X'", &[], "POST", false),
    ("js_curl_runner_test.dart", 807, "utf8.decode", "a1.bodyBytes", &[], "h_instA_1.txt", false),
    ("js_curl_runner_test.dart", 808, "utf8.decode", "b1.bodyBytes", &[], "h_instB_1.txt", false),
    ("js_curl_runner_test.dart", 809, "utf8.decode", "a2.bodyBytes", &[], "h_instA_2.txt", false),
    ("js_curl_runner_test.dart", 810, "utf8.decode", "b2.bodyBytes", &[], "h_instB_2.txt", false),
    ("js_curl_runner_test.dart", 1118, "_opt", "runner.calls.single.arguments, '--url'", &[], "https://example.com/a.js", false),
    ("js_curl_runner_test.dart", 1129, "_opt", "runner.calls.last.arguments, '--url'", &[], "https://example.com/p.js", false),
    ("js_curl_runner_test.dart", 1149, "_opt", "modArgs, '--proto'", &[], "-all,https", false),
    ("js_curl_runner_test.dart", 1150, "_opt", "modArgs, '--proto-redir'", &[], "-all,https", false),
    ("js_curl_runner_test.dart", 1163, "_opt", "netArgs, '--url'", &[], "http://example.com/video.m3u8", false),
    ("js_curl_runner_test.dart", 1380, "_opt", "call.arguments, '-X'", &[], "POST", false),
    ("live_channel_grid_test.dart", 10, "channelGridColumns", "960, maxCrossAxisExtent: 170, crossAxisSpacing: 8", &[], "6", false),
    ("live_channel_grid_test.dart", 15, "channelGridColumns", "178, maxCrossAxisExtent: 170, crossAxisSpacing: 8", &[], "1", false),
    ("live_channel_grid_test.dart", 19, "channelGridColumns", "356, maxCrossAxisExtent: 170, crossAxisSpacing: 8", &[], "2", false),
    ("live_channel_grid_test.dart", 26, "channelGridColumns", "0", &["0"], "1", true),
    ("live_channel_grid_test.dart", 27, "channelGridColumns", "-10", &["-10"], "1", true),
    ("live_channel_grid_test.dart", 28, "channelGridColumns", "double.nan", &[], "1", false),
    ("live_channel_grid_test.dart", 29, "channelGridColumns", "double.infinity", &[], "1", false),
    ("live_channel_grid_test.dart", 33, "channelGridColumns", "100000", &["100000"], "64", true),
    ("live_channel_grid_test.dart", 39, "channelGridRow", "0, columns: 6", &[], "0", false),
    ("live_channel_grid_test.dart", 40, "channelGridRow", "5, columns: 6", &[], "0", false),
    ("live_channel_grid_test.dart", 41, "channelGridRow", "6, columns: 6", &[], "1", false),
    ("live_channel_grid_test.dart", 42, "channelGridRow", "12, columns: 6", &[], "2", false),
    ("live_channel_grid_test.dart", 46, "channelGridRow", "3, columns: 0", &[], "3", false),
    ("live_channel_grid_test.dart", 47, "channelGridRow", "-1, columns: 6", &[], "0", false),
    ("live_channel_grid_test.dart", 84, "channelGridOffsetFor", "index: 600, columns: 6, viewportExtent: 400, maxOffset: 500,", &[], "500", false),
    ("live_channel_grid_test.dart", 94, "channelGridOffsetFor", "index: 600, columns: 6, viewportExtent: 400, minOffset: 30, maxOffset: 10,", &[], "30", false),
    ("live_import_target_test.dart", 113, "AppState.mergeAddedLives", "'也不是 JSON', existing, existing.addedLiveKeys", &[], "也不是 JSON", false),
    ("live_line_memory_test.dart", 19, "pick", "source, channel", &[], "b", false),
    ("live_line_memory_test.dart", 20, "pick", "other, channel", &[], "a", false),
    ("live_line_memory_test.dart", 21, "pick", "source, const LiveChannel(name: 'B', urls: ['a', 'b'])", &[], "a", false),
    ("live_line_memory_test.dart", 22, "pick", "source, const LiveChannel(name: 'A', urls: ['c', 'a', 'b'])", &[], "b", false),
    ("live_line_memory_test.dart", 26, "pick", "source, const LiveChannel(name: 'A', urls: ['c', 'a'])", &[], "c", false),
    ("live_parser_test.dart", 71, "LiveService.defaultUaLiveHost", "'live.ottiptv.cc'", &["live.ottiptv.cc"], "qqlive", true),
    ("live_parser_test.dart", 72, "LiveService.defaultUaLiveHost", "'LIVE.OTTIPTV.CC'", &["LIVE.OTTIPTV.CC"], "qqlive", true),
    ("live_stream_test.dart", 107, "req.headers.value", "'user-agent'", &["user-agent"], "test-live", true),
    ("live_stream_test.dart", 175, "req.headers.value", "'user-agent'", &["user-agent"], "custom", true),
    ("live_ua_policy_test.dart", 31, "policy.matchRule", "'http://live.ottiptv.cc/1.m3u8?token=a'", &["http://live.ottiptv.cc/1.m3u8?token=a"], "my-ott/1.0", true),
    ("live_ua_policy_test.dart", 38, "policy.matchRule", "'https://LIVE.OTTIPTV.CC/live.txt'", &["https://LIVE.OTTIPTV.CC/live.txt"], "my-ott/1.0", true),
    ("live_ua_policy_test.dart", 45, "policy.matchRule", "'http://a.test/bstation/ts/live.m3u8'", &["http://a.test/bstation/ts/live.m3u8"], "edge/2.0", true),
    ("live_ua_policy_test.dart", 53, "policy.matchRule", "'http://cdn7.tv/x.m3u8'", &["http://cdn7.tv/x.m3u8"], "regex/3.0", true),
    ("live_ua_policy_test.dart", 64, "two.matchRule", "'http://a.test/x/1.m3u8'", &["http://a.test/x/1.m3u8"], "first", true),
    ("live_ua_policy_test.dart", 65, "two.matchRule", "'http://a.test/y/1.m3u8'", &["http://a.test/y/1.m3u8"], "second", true),
    ("live_ua_policy_test.dart", 80, "policy.resolve", "'http://hit.test/a'", &["http://hit.test/a"], "rule-ua", true),
    ("live_ua_policy_test.dart", 81, "policy.resolve", "'http://hit.test/a', subscriptionUa: 'sub-ua'", &[], "rule-ua", false),
    ("live_ua_policy_test.dart", 85, "policy.resolve", "'http://miss.test/a', subscriptionUa: 'sub-ua'", &[], "sub-ua", false),
    ("live_ua_policy_test.dart", 89, "policy.resolve", "'http://miss.test/a'", &["http://miss.test/a"], "default-ua", true),
    ("live_ua_policy_test.dart", 112, "resolveLiveStreamUa", "'http://cdn-edge.test/1.ts', currentUa: 'okhttp/3.12.0',", &[], "rule", false),
    ("live_ua_policy_test.dart", 123, "resolveLiveStreamUa", "'http://a.test/1.ts', currentUa: 'qqlive'", &[], "qqlive", false),
    ("live_ua_policy_test.dart", 127, "resolveLiveStreamUa", "'http://a.test/1.ts'", &["http://a.test/1.ts"], "default", true),
    ("live_ua_policy_test.dart", 131, "resolveLiveStreamUa", "'http://a.test/1.ts', currentUa: 'qqlive'", &[], "qqlive", false),
    ("live_ua_policy_test.dart", 148, "round.matchRule", "'http://a.test/l'", &["http://a.test/l"], "ua-a", true),
    ("live_ua_policy_test.dart", 161, "policy.matchRule", "'http://a.test/l'", &["http://a.test/l"], "first", true),
    ("live_ua_policy_test.dart", 199, "policy.matchRule", "'http://a.test/l'", &["http://a.test/l"], "legacy", true),
    ("live_ua_settings_ui_test.dart", 144, "app.liveUaPolicy.matchRule", "'http://live.ottiptv.cc/live.txt'", &["http://live.ottiptv.cc/live.txt"], "qqlive", true),
    ("local_import_test.dart", 426, "File", "rewritten).readAsStringSync(", &[], "jar", false),
    ("local_relay_test.dart", 434, "utf8.decode", "clamped.bytes", &[], "range:bytes=0-8388607", false),
    ("local_relay_test.dart", 440, "utf8.decode", "resumed.bytes", &[], "range:bytes=33554432-67108863", false),
    ("local_relay_test.dart", 445, "utf8.decode", "plain.bytes", &[], "range:bytes=0-", false),
    ("local_relay_test.dart", 454, "utf8.decode", "synthesized.bytes", &[], "range:bytes=0-8388607", false),
    ("local_relay_test.dart", 457, "utf8.decode", "plain.bytes", &[], "range:", false),
    ("local_relay_test.dart", 559, "utf8.decode", "result.bytes", &[], "jvm:$query|range=bytes=0-10", false),
    ("local_relay_test.dart", 638, "result.headers.value", "HttpHeaders.locationHeader", &[], "http://127.0.0.1:${upstream.port}/ua-only", false),
    ("local_relay_test.dart", 655, "result.headers.value", "'content-range'", &["content-range"], "bytes 0-1023/4096", true),
    ("local_relay_test.dart", 711, "utf8.decode", "ok.bytes", &[], "local-file-ok", false),
    ("local_relay_test.dart", 759, "result.headers.value", "'access-control-allow-origin'", &["access-control-allow-origin"], "https://player.example", true),
    ("local_relay_test.dart", 818, "utf8.decode", "result.bytes", &[], "ok", false),
    ("matching_test.dart", 12, "movieSearchTitle", "'[4K] 庆余年 第二季 更新至30集'", &["[4K] 庆余年 第二季 更新至30集"], "庆余年 第二季", true),
    ("matching_test.dart", 13, "movieSearchTitle", "'庆余年.S02E05.2024.HDR'", &["庆余年.S02E05.2024.HDR"], "庆余年.2024", true),
    ("matching_test.dart", 14, "movieSearchTitle", "'《庆余年》第05集'", &["《庆余年》第05集"], "庆余年", true),
    ("matching_test.dart", 18, "diceCoefficient", "'庆余年', '庆余年'", &["庆余年", "庆余年"], "1", true),
    ("matching_test.dart", 19, "diceCoefficient", "'', '庆余年'", &["", "庆余年"], "0", true),
    ("matching_test.dart", 21, "diceCoefficient", "'庆余年', '流浪地球'", &["庆余年", "流浪地球"], "0", true),
    ("matching_test.dart", 25, "searchTitleScore", "'庆余年', '庆余年'", &["庆余年", "庆余年"], "100", true),
    ("matching_test.dart", 27, "searchTitleScore", "'庆余年', '庆余年传奇'", &["庆余年", "庆余年传奇"], "75", true),
    ("matching_test.dart", 28, "searchTitleScore", "'庆余年', '年余庆'", &["庆余年", "年余庆"], "0", true),
    ("matching_test.dart", 32, "searchTitleScore", "'庆余年 第二季', '庆余年 第三季'", &["庆余年 第二季", "庆余年 第三季"], "0", true),
    ("matching_test.dart", 37, "searchTitleScore", "'流浪地球2', '流浪地球'", &["流浪地球2", "流浪地球"], "0", true),
    ("matching_test.dart", 42, "searchTitleScore", "'AI', 'BRAIN'", &["AI", "BRAIN"], "0", true),
    ("matching_test.dart", 72, "parseChineseNumber", "'十'", &["十"], "10", true),
    ("matching_test.dart", 73, "parseChineseNumber", "'十二'", &["十二"], "12", true),
    ("matching_test.dart", 74, "parseChineseNumber", "'二十'", &["二十"], "20", true),
    ("matching_test.dart", 75, "parseChineseNumber", "'二十三'", &["二十三"], "23", true),
    ("matching_test.dart", 76, "parseChineseNumber", "'一百零五'", &["一百零五"], "105", true),
    ("matching_test.dart", 136, "episodeFieldFromName", "'斗罗大陆.S02E03.1080p'", &["斗罗大陆.S02E03.1080p"], "S2E03", true),
    ("matching_test.dart", 137, "episodeFieldFromName", "'某剧 第十二集'", &["某剧 第十二集"], "12", true),
    ("matching_test.dart", 138, "episodeFieldFromName", "'2024-05-10期'", &["2024-05-10期"], "", true),
    ("matching_test.dart", 142, "formatCandidateLabel", "title: '某剧 第二季 第十二集'", &[], "某剧 · 第2季 · 第12集", false),
    ("matching_test.dart", 143, "seasonOf", "'第二季'", &["第二季"], "2", true),
    ("matching_test.dart", 148, "epNumberOf", "candidate", &[], "12", false),
    ("matching_test.dart", 150, "epNumberOf", "update", &[], "30", false),
    ("media_library/media_server_playback_http_test.dart", 226, "sync.pendingCount", "binding.bindingId", &[], "1", false),
    ("media_library/media_server_playback_http_test.dart", 233, "sync.pendingCount", "binding.bindingId", &[], "0", false),
    ("media_library/media_server_playback_http_test.dart", 250, "plan.skipTargetAt", "1000", &["1000"], "90000", true),
    ("media_library/media_server_sync_service_test.dart", 194, "sync.pendingCount", "binding.bindingId", &[], "0", false),
    ("media_library/media_server_sync_service_test.dart", 245, "sync.pendingCount", "binding.bindingId", &[], "1", false),
    ("media_library/media_server_sync_service_test.dart", 250, "sync.pendingCount", "binding.bindingId", &[], "0", false),
    ("media_library/media_server_sync_service_test.dart", 267, "sync.pendingCount", "binding.bindingId", &[], "1", false),
    ("media_library/media_server_sync_service_test.dart", 271, "sync.pendingCount", "binding.bindingId", &[], "0", false),
    ("media_library/media_server_sync_service_test.dart", 360, "sync.pendingCount", "binding.bindingId", &[], "0", false),
    ("media_library/media_server_sync_service_test.dart", 387, "sync.pendingCount", "binding.bindingId", &[], "1", false),
    ("media_library/media_server_sync_service_test.dart", 395, "sync.pendingCount", "switched.bindingId", &[], "0", false),
    ("media_library/media_server_sync_service_test.dart", 546, "sync.pendingCount", "binding.bindingId", &[], "1", false),
    ("media_library/media_server_sync_service_test.dart", 554, "sync.pendingCount", "binding.bindingId", &[], "0", false),
    ("media_library/media_server_sync_service_test.dart", 579, "sync.pendingCount", "binding.bindingId", &[], "1", false),
    ("media_library/media_server_sync_service_test.dart", 589, "sync.pendingCount", "binding.bindingId", &[], "0", false),
    ("media_library/media_server_sync_service_test.dart", 660, "sync.pendingCount", "binding.bindingId", &[], "1", false),
    ("media_library/media_server_sync_service_test.dart", 663, "restarted.pendingCount", "binding.bindingId", &[], "1", false),
    ("media_library/media_server_sync_service_test.dart", 671, "restarted.pendingCount", "binding.bindingId", &[], "0", false),
    ("media_library/media_source_resolution_test.dart", 110, "req.headers.value", "HttpHeaders.rangeHeader", &[], "bytes=2-5", false),
    ("media_library/media_source_resolution_test.dart", 197, "mediaServerItemIdFromUrl", "play.url", &[], "16", false),
    ("media_library/media_source_resolution_test.dart", 328, "mediaServerItemIdFromUrl", "'https://example.invalid/videos/emby/Videos/42/stream.mp4?MediaSourceId=other',", &["https://example.invalid/videos/emby/Videos/42/stream.mp4?MediaSourceId=other"], "42", true),
    ("misa_04_02/episode_target_test.dart", 18, "resolveEpisodeIndexForTarget", "episodes: episodes, name: '第2季 第3集'", &[], "3", false),
    ("misa_04_02/episode_target_test.dart", 25, "resolveEpisodeIndexForTarget", "episodes: episodes, name: '第17集'", &[], "4", false),
    ("misa_04_02/episode_target_test.dart", 29, "resolveEpisodeIndexForTarget", "episodes: episodes, number: 17", &[], "4", false),
    ("misa_04_02/episode_target_test.dart", 30, "resolveEpisodeIndexForTarget", "episodes: episodes, number: 3", &[], "3", false),
    ("misa_05_02/cross_window_permission_test.dart", 164, "store.readRawMeta", "'k'", &["k"], "v1", true),
    ("misa_05_02/token_identity_test.dart", 10, "canonicalEpisodeTokenForName", "'第17集', 16", &["第17集", "16"], "S-E17", true),
    ("misa_05_02/token_identity_test.dart", 11, "canonicalEpisodeTokenForName", "'S01E17', 16", &["S01E17", "16"], "S1E17", true),
    ("misa_05_02/token_identity_test.dart", 12, "canonicalEpisodeTokenForName", "'第2季第3集', 2", &["第2季第3集", "2"], "S2E3", true),
    ("misa_05_02/token_identity_test.dart", 13, "canonicalEpisodeTokenForName", "'特别篇1', 0", &["特别篇1", "0"], "SP1:-", true),
    ("misa_05_02/token_identity_test.dart", 14, "canonicalEpisodeTokenForName", "'20261218', 0", &["20261218", "0"], "D20261218", true),
    ("misa_05_02/token_identity_test.dart", 15, "canonicalEpisodeTokenForName", "'正片', 0, singleVideo: true", &[], "S-E1", false),
    ("misa_05_02/token_identity_test.dart", 16, "canonicalEpisodeTokenForName", "'未识别', 0", &["未识别", "0"], "", true),
    ("misa_05_02/token_identity_test.dart", 20, "canonicalEpisodeToken", "'S-E17'", &["S-E17"], "S-E17", true),
    ("misa_05_02/token_identity_test.dart", 21, "canonicalEpisodeToken", "'S01E17'", &["S01E17"], "S1E17", true),
    ("misa_05_02/token_identity_test.dart", 22, "canonicalEpisodeToken", "'SP1:2'", &["SP1:2"], "SP1:2", true),
    ("misa_05_02/token_identity_test.dart", 23, "canonicalEpisodeToken", "'D20261218'", &["D20261218"], "D20261218", true),
    ("misa_05_02/token_identity_test.dart", 24, "canonicalEpisodeToken", "'IDX3'", &["IDX3"], "", true),
    ("misa_05_02/token_identity_test.dart", 25, "canonicalEpisodeToken", "''", &[""], "", true),
    ("misa_06_01/player_hold_rate_test.dart", 721, "holdToSpeedRateLabel", "0", &["0"], "关闭", true),
    ("misa_06_01/player_hold_rate_test.dart", 722, "holdToSpeedRateLabel", "2", &["2"], "2×", true),
    ("misa_06_01/settings_hold_rate_entry_test.dart", 66, "normalizeHoldToSpeedRate", "2.5", &["2.5"], "2.5", true),
    ("misa_06_01/settings_hold_rate_entry_test.dart", 68, "normalizeHoldToSpeedRate", "-1", &["-1"], "1.5", true),
    ("misa_06_01/settings_hold_rate_entry_test.dart", 69, "holdToSpeedRateLabel", "0", &["0"], "关闭", true),
    ("misa_06_01/settings_hold_rate_entry_test.dart", 70, "holdToSpeedRateLabel", "1.5", &["1.5"], "1.5×", true),
    ("misa_06_02/media_server_identity_test.dart", 10, "mediaServerItemIdFromUrl", "'http://nas:8096/Videos/abc123/stream?static=true&api_key=x',", &["http://nas:8096/Videos/abc123/stream?static=true&api_key=x"], "abc123", true),
    ("misa_06_02/media_server_identity_test.dart", 19, "mediaServerItemIdFromUrl", "'https://emby.local/videos/Episode-17/stream'", &["https://emby.local/videos/Episode-17/stream"], "Episode-17", true),
    ("misa_06_02/media_server_identity_test.dart", 23, "mediaServerItemIdFromUrl", "'https://emby.local/Items/item-9/Download'", &["https://emby.local/Items/item-9/Download"], "item-9", true),
    ("misa_06_02/media_server_identity_test.dart", 30, "mediaServerItemIdFromUrl", "''", &[""], "", true),
    ("misa_06_02/media_server_identity_test.dart", 31, "mediaServerItemIdFromUrl", "'not a url'", &["not a url"], "", true),
    ("misa_06_02/media_server_identity_test.dart", 32, "mediaServerItemIdFromUrl", "'http://nas:8096/Videos/stream'", &["http://nas:8096/Videos/stream"], "", true),
    ("misa_06_02/media_server_identity_test.dart", 33, "mediaServerItemIdFromUrl", "'http://nas:8096/Videos//stream'", &["http://nas:8096/Videos//stream"], "", true),
    ("misa_06_02/media_server_identity_test.dart", 34, "mediaServerItemIdFromUrl", "'http://nas:8096/stream/abc'", &["http://nas:8096/stream/abc"], "", true),
    ("misa_06_02/media_server_identity_test.dart", 38, "mediaServerItemIdFromUrl", "'http://127.0.0.1:4567/proxy?url=http%3A%2F%2Fnas%2FVideos%2Fabc%2Fstream',", &["http://127.0.0.1:4567/proxy?url=http%3A%2F%2Fnas%2FVideos%2Fabc%2Fstream"], "", true),
    ("misa_06_02/media_server_identity_test.dart", 44, "mediaServerItemIdFromUrl", "'file:///D:/media/ep17.mp4'", &["file:///D:/media/ep17.mp4"], "", true),
    ("next_episode_preload_test.dart", 41, "req.headers.value", "'range'", &["range"], "bytes=0-4194303", true),
    ("offline_download/download_resume_test.dart", 337, "sha256Hex", "[1, 2, 3]", &[], "039058c6f2c0cb492c533b0a4d14ef77cc0f78abccced5287d84a1a2011cfb81", false),
    ("offline_download/offline_integrity_test.dart", 116, "canonicalEpisodeToken", "'S1E17'", &["S1E17"], "S1E17", true),
    ("offline_download/offline_integrity_test.dart", 117, "canonicalEpisodeToken", "'S-E17'", &["S-E17"], "S-E17", true),
    ("offline_download/offline_integrity_test.dart", 118, "canonicalEpisodeToken", "'S2-E1'", &["S2-E1"], "S2E1", true),
    ("offline_download/offline_integrity_test.dart", 119, "canonicalEpisodeToken", "'SP1:2'", &["SP1:2"], "SP1:2", true),
    ("offline_download/offline_integrity_test.dart", 120, "canonicalEpisodeToken", "'SP1:-'", &["SP1:-"], "SP1:-", true),
    ("offline_download/offline_integrity_test.dart", 121, "canonicalEpisodeToken", "'D20261218'", &["D20261218"], "D20261218", true),
    ("offline_download/prefetch_control_test.dart", 422, "stalledCtl.stats.requestsAfterCancel", "stalledCtl.requestCount", &[], "0", false),
    ("offline_download/prefetch_control_test.dart", 470, "controller.stats.requestsAfterCancel", "controller.requestCount", &[], "0", false),
    ("offline_download/prefetch_fixture_test.dart", 427, "inflight.stats.requestsAfterCancel", "inflight.requestCount", &[], "0", false),
    ("parse_service_test.dart", 16, "ParseService.buildParseUrl", "'https://p.test/jx/?', 'https://a.test/x'", &["https://p.test/jx/?", "https://a.test/x"], "https://p.test/jx/?https://a.test/x", true),
    ("parse_service_test.dart", 62, "ParseService.unwrapRelayUrl", "'http://127.0.0.1:9978/play?url=https%3A%2F%2Fa.test%2Fx.m3u8',", &["http://127.0.0.1:9978/play?url=https%3A%2F%2Fa.test%2Fx.m3u8"], "https://a.test/x.m3u8", true),
    ("party_syncplay_test.dart", 75, "normalizeLanBase", "' 192.168.1.5:9979/ '", &[" 192.168.1.5:9979/ "], "http://192.168.1.5:9979", true),
    ("party_syncplay_test.dart", 79, "normalizeLanBase", "'http://host:1///'", &["http://host:1///"], "http://host:1", true),
    ("party_syncplay_test.dart", 80, "normalizeLanBase", "''", &[""], "", true),
    ("party_syncplay_test.dart", 94, "ack.takeLatencyCalculation", "", &[], "123.5", true),
    ("play_page_unwrap_test.dart", 60, "PlayPageUnwrap.extractMediaUrl", "html, 'https://hn.bfvvs.com/play/dL9YVj4e',", &[], "https://hn.bfvvs.com/play/dL9YVj4e/index.m3u8", false),
    ("play_page_unwrap_test.dart", 72, "PlayPageUnwrap.extractMediaUrl", "html, 'https://vodcnd16.0jtv2.com/share/WgtdMnoieh',", &[], "https://vodcnd16.0jtv2.com/20260724/q6oju1DY/index.m3u8", false),
    ("play_page_unwrap_test.dart", 84, "PlayPageUnwrap.extractMediaUrl", "html, 'https://svip.ryiplay18.com/share/827cf4bc2f28f73e24c151cad3be7567',", &[], "https://svip.ryiplay18.com/20261021/13873_29bdda88/index.m3u8?sign=abc", false),
    ("play_page_unwrap_test.dart", 96, "PlayPageUnwrap.extractMediaUrl", "html, 'https://vodcnd17.ky32e.com/share/Ho2ezRYGZn',", &[], "https://vodcnd17.ky32e.com/20261008/q1QuUgw8/517kb/hls/index.m3u8", false),
    ("play_relay_resume_test.dart", 128, "relay.releasePlaySessions", "", &[], "1", true),
    ("player_03a_03b_interaction_test.dart", 897, "PerSeriesSpeedStore", "app.store).speedFor( playbackWorkKey( subscriptionKey: app.activeProfileId ?? '', sourceKey: 'siteA', vodId: 'X', ),", &[], "1.5", false),
    ("player_03a_03b_interaction_test.dart", 1151, "speed.speedFor", "x", &[], "1.5", false),
    ("player_03a_03b_interaction_test.dart", 1158, "PerSeriesSpeedStore", "store).speedFor(x", &[], "1.25", false),
    ("player_03a_03b_interaction_test.dart", 1160, "PerSeriesSpeedStore", "store).speedFor(x", &[], "1.5", false),
    ("player_03c_03b_tools_test.dart", 465, "s.offsetMsFor", "k1", &[], "500", false),
    ("player_03c_03b_tools_test.dart", 466, "s.offsetMsFor", "k2", &[], "0", false),
    ("player_03c_03b_tools_test.dart", 467, "s.offsetMsFor", "k3", &[], "0", false),
    ("player_03c_03b_tools_test.dart", 469, "s.offsetMsFor", "k1", &[], "0", false),
    ("player_03c_03b_tools_test.dart", 471, "s.offsetMsFor", "k2", &[], "0", false),
    ("player_03c_03b_tools_test.dart", 472, "SubtitleOffsetStore", "store, viewerId: const ViewerId('viewer-b'), ).offsetMsFor(k1", &[], "0", false),
    ("player_03c_03b_tools_test.dart", 799, "SubtitleOffsetStore", "app.store).offsetMsFor( SubtitleOffsetStore.keyFor( resource: '${app.activeProfileId ?? ''}|siteA|X', episode: '第1集@0', versionId: null, ),", &[], "0", false),
    ("player_03c_03b_tools_test.dart", 824, "SubtitleOffsetStore", "app.store).offsetMsFor(savedKey", &[], "500", false),
    ("player_03c_03b_tools_test.dart", 884, "SubtitleOffsetStore", "app2.store).offsetMsFor( SubtitleOffsetStore.keyFor( resource: '${app2.activeProfileId ?? ''}|siteA|X', episode: '第1集@0', versionId: null, ),", &[], "0", false),
    ("player_03c_f1_runtime_test.dart", 540, "speedNow.speedFor", "b", &[], "2.0", false),
    ("player_03c_f1_runtime_test.dart", 541, "speedNow.speedFor", "c", &[], "1.75", false),
    ("player_03c_f4_f5_f6_test.dart", 748, "SubtitleOffsetStore", "freshB, viewerId: const ViewerId('viewer-b'), ).offsetMsFor( SubtitleOffsetStore.keyFor( resource: 'siteA|X', episode: '2', versionId: 'standard', ),", &[], "0", false),
    ("player_03c_f7_drag_separation_test.dart", 249, "_positionLabel", "tester", &[], "10:00", false),
    ("player_03c_f7_drag_separation_test.dart", 257, "_positionLabel", "tester", &[], "20:00", false),
    ("player_03c_f7_drag_separation_test.dart", 264, "_positionLabel", "tester", &[], "20:00", false),
    ("player_03c_f7_drag_separation_test.dart", 297, "_positionLabel", "tester", &[], "15:00", false),
    ("player_03c_regression_test.dart", 195, "merged.speedFor", "b", &[], "2.0", false),
    ("player_03c_regression_test.dart", 196, "merged.speedFor", "c", &[], "1.75", false),
    ("player_enhancements_test.dart", 22, "playerFitLabel", "'ratio169'", &["ratio169"], "强制 16:9", true),
    ("player_enhancements_test.dart", 85, "bossKeyLabel", "'f12'", &["f12"], "F12", true),
    ("player_enhancements_test.dart", 86, "bossKeyLabel", "kUnsetBossKey", &[], "未设置", false),
    ("player_enhancements_test.dart", 190, "clampSkipSeconds", "-1", &["-1"], "0", true),
    ("player_enhancements_test.dart", 191, "clampSkipSeconds", "'abc'", &["abc"], "0", true),
    ("player_enhancements_test.dart", 192, "clampSkipSeconds", "90", &["90"], "90", true),
    ("player_enhancements_test.dart", 383, "externalPlayerKind", "r'D:\\\\Tools\\\\PotPlayer\\\\PotPlayerMini64.exe'", &[], "potplayer", false),
    ("player_enhancements_test.dart", 387, "externalPlayerKind", "r'D:\\\\Apps\\\\vlc.exe'", &[], "vlc", false),
    ("player_enhancements_test.dart", 388, "externalPlayerKind", "r'D:\\\\Apps\\\\mpvnet.exe'", &[], "mpv", false),
    ("player_enhancements_test.dart", 389, "externalPlayerKind", "r'D:\\\\Apps\\\\mpc-hc64.exe'", &[], "mpc-hc", false),
    ("player_enhancements_test.dart", 390, "externalPlayerKind", "r'D:\\\\Apps\\\\MyPlayer.exe'", &[], "custom", false),
    ("player_enhancements_test.dart", 391, "externalPlayerDisplayName", "r'D:\\\\Apps\\\\MyPlayer.exe'", &[], "MyPlayer", false),
    ("player_enhancements_test.dart", 392, "externalPlayerDisplayName", "''", &[""], "播放器", true),
    ("profile_name_sync_test.dart", 22, "normalizeProfileUrlKey", "'HTTPS://A.Example.COM:443/x.json#frag'", &["HTTPS://A.Example.COM:443/x.json#frag"], "https://a.example.com/x.json", true),
    ("profile_name_sync_test.dart", 26, "normalizeProfileUrlKey", "'http://a.example.com:80/x.json'", &["http://a.example.com:80/x.json"], "http://a.example.com/x.json", true),
    ("profile_name_sync_test.dart", 33, "normalizeProfileUrlKey", "'https://a.example/Sub/Config.json?token=AbC/'", &["https://a.example/Sub/Config.json?token=AbC/"], "https://a.example/Sub/Config.json?token=AbC/", true),
    ("profile_name_sync_test.dart", 37, "normalizeProfileUrlKey", "'https://u:p@a.example/x.json'", &["https://u:p@a.example/x.json"], "https://u:p@a.example/x.json", true),
    ("profile_name_sync_test.dart", 44, "normalizeProfileUrlKey", "'https://a.example:8443/x.json'", &["https://a.example:8443/x.json"], "https://a.example:8443/x.json", true),
    ("profile_name_sync_test.dart", 55, "normalizeProfileUrlKey", "'https://影视仓.com/x.json'", &["https://影视仓.com/x.json"], "https://xn--5mqx81b535a.com/x.json", true),
    ("profile_name_sync_test.dart", 59, "normalizeProfileUrlKey", "' '", &[" "], "", true),
    ("profile_name_sync_test.dart", 60, "normalizeProfileUrlKey", "'不是地址'", &["不是地址"], "不是地址", true),
    ("proxy_rules_test.dart", 63, "rules.rewrite", "'https://javdb.com/'", &["https://javdb.com/"], "https://javdb.com/", true),
    ("push_direct_play_test.dart", 119, "req.headers.value", "'user-agent'", &["user-agent"], "Demo Player", true),
    ("push_direct_play_test.dart", 120, "req.headers.value", "'referer'", &["referer"], "https://ref.example.test/", true),
    ("relay_origin_test.dart", 7, "RelayOriginPolicy.normalizeOrigin", "'http://127.0.0.1:9978'", &["http://127.0.0.1:9978"], "http://127.0.0.1:9978", true),
    ("relay_origin_test.dart", 11, "RelayOriginPolicy.normalizeOrigin", "'https://Example.COM'", &["https://Example.COM"], "https://example.com:443", true),
    ("relay_origin_test.dart", 15, "RelayOriginPolicy.normalizeOrigin", "'HTTP://A.Test:80'", &["HTTP://A.Test:80"], "http://a.test:80", true),
    ("relay_origin_test.dart", 36, "RelayOriginPolicy.normalizeHost", "'127.0.0.1:9978'", &["127.0.0.1:9978"], "http://127.0.0.1:9978", true),
    ("relay_origin_test.dart", 40, "RelayOriginPolicy.normalizeHost", "'localhost'", &["localhost"], "http://localhost:80", true),
    ("relay_range_clamp_test.dart", 34, "LocalRelay.clampRange", "'bytes=0-'", &["bytes=0-"], "bytes=0-${8 * mb - 1}", false),
    ("relay_range_clamp_test.dart", 38, "LocalRelay.clampRange", "'bytes=${100 * mb}-'", &["bytes=${100 * mb}-"], "bytes=${100 * mb}-${132 * mb - 1}", false),
    ("relay_range_clamp_test.dart", 45, "LocalRelay.clampRange", "'bytes=0-${2048 * mb - 1}'", &["bytes=0-${2048 * mb - 1}"], "bytes=0-${8 * mb - 1}", false),
    ("relay_range_clamp_test.dart", 49, "LocalRelay.clampRange", "'bytes=0-${64 * mb - 1}'", &["bytes=0-${64 * mb - 1}"], "bytes=0-${8 * mb - 1}", false),
    ("relay_range_clamp_test.dart", 53, "LocalRelay.clampRange", "'bytes=0-${32 * mb - 1}'", &["bytes=0-${32 * mb - 1}"], "bytes=0-${8 * mb - 1}", false),
    ("relay_range_clamp_test.dart", 60, "LocalRelay.clampRange", "'bytes=${100 * mb}-${2100 * mb - 1}'", &["bytes=${100 * mb}-${2100 * mb - 1}"], "bytes=${100 * mb}-${132 * mb - 1}", false),
    ("relay_range_clamp_test.dart", 67, "LocalRelay.clampRange", "'bytes=0-${7 * mb}'", &["bytes=0-${7 * mb}"], "bytes=0-${7 * mb}", false),
    ("relay_range_clamp_test.dart", 68, "LocalRelay.clampRange", "'bytes=0-${8 * mb - 1}'", &["bytes=0-${8 * mb - 1}"], "bytes=0-${8 * mb - 1}", false),
    ("relay_range_clamp_test.dart", 72, "LocalRelay.clampRange", "'bytes=0-1023'", &["bytes=0-1023"], "bytes=0-1023", true),
    ("relay_range_clamp_test.dart", 74, "LocalRelay.clampRange", "'bytes=0-1048575'", &["bytes=0-1048575"], "bytes=0-1048575", true),
    ("relay_range_clamp_test.dart", 86, "LocalRelay.clampRange", "''", &[""], "", true),
    ("relay_range_clamp_test.dart", 87, "LocalRelay.clampRange", "'   '", &["   "], "   ", true),
    ("relay_range_clamp_test.dart", 103, "LocalRelay.clampRange", "' BYTES=0- '", &[" BYTES=0- "], "bytes=0-${8 * mb - 1}", false),
    ("relay_range_clamp_test.dart", 104, "LocalRelay.clampRange", "' BYTES=${100 * mb}- '", &[" BYTES=${100 * mb}- "], "bytes=${100 * mb}-${132 * mb - 1}", false),
    ("relay_range_clamp_test.dart", 110, "LocalRelay.clampRange", "'bytes=990763446-', totalLength: 992037521", &[], "bytes=990763446-992037520", false),
    ("relay_range_clamp_test.dart", 114, "LocalRelay.clampRange", "'bytes=0-', totalLength: 1024", &[], "bytes=0-1023", false),
    ("relay_zombie_target_test.dart", 48, "LocalRelay.instance.releasePlaySessions", "", &[], "0", true),
    ("search_coverage_test.dart", 206, "service.breaker.failureCount", "key", &[], "1", false),
    ("search_service_test.dart", 183, "breaker.failureCount", "healthB", &[], "1", false),
    ("search_service_test.dart", 209, "breaker.failureCount", "healthB", &[], "0", false),
    ("search_service_test.dart", 286, "service.breaker.failureCount", "healthKey", &[], "0", false),
    ("shell_class_suffix_test.dart", 26, "stripped", "'com.github.catvod.spider.WoGGGuard'", &["com.github.catvod.spider.WoGGGuard"], "WoGG", true),
    ("shell_class_suffix_test.dart", 27, "stripped", "'com.github.catvod.spider.AiNewWoggGuard'", &["com.github.catvod.spider.AiNewWoggGuard"], "AiNewWogg", true),
    ("shell_class_suffix_test.dart", 31, "stripped", "'com.github.catvod.spider.WoggAmns'", &["com.github.catvod.spider.WoggAmns"], "Wogg", true),
    ("shell_class_suffix_test.dart", 32, "stripped", "'com.github.catvod.spider.AAConfigAmns'", &["com.github.catvod.spider.AAConfigAmns"], "AAConfig", true),
    ("shell_class_suffix_test.dart", 37, "stripped", "'com.github.catvod.spider.MoggCAT'", &["com.github.catvod.spider.MoggCAT"], "Mogg", true),
    ("shell_class_suffix_test.dart", 38, "stripped", "'com.github.catvod.spider.HBcms10CAT'", &["com.github.catvod.spider.HBcms10CAT"], "HBcms10", true),
    ("shell_class_suffix_test.dart", 39, "stripped", "'com.github.catvod.spider.BiliCAT'", &["com.github.catvod.spider.BiliCAT"], "Bili", true),
    ("shell_class_suffix_test.dart", 40, "stripped", "'com.github.catvod.spider.PushCAT'", &["com.github.catvod.spider.PushCAT"], "Push", true),
    ("shell_class_suffix_test.dart", 41, "stripped", "'com.github.catvod.spider.MarketCAT'", &["com.github.catvod.spider.MarketCAT"], "Market", true),
    ("shell_class_suffix_test.dart", 45, "stripped", "'com.github.catvod.spider.FooDexNative'", &["com.github.catvod.spider.FooDexNative"], "Foo", true),
    ("shell_class_suffix_test.dart", 49, "stripped", "'com.github.catvod.spider.Douban'", &["com.github.catvod.spider.Douban"], "", true),
    ("shell_class_suffix_test.dart", 50, "stripped", "'com.github.catvod.spider.CAT'", &["com.github.catvod.spider.CAT"], "", true),
    ("sleep_timer_test.dart", 152, "SleepTimer.formatDuration", "30 * 1000", &[], "00:30", false),
    ("sleep_timer_test.dart", 153, "SleepTimer.formatDuration", "90 * 1000", &[], "01:30", false),
    ("sleep_timer_test.dart", 154, "SleepTimer.formatDuration", "30 * 60 * 1000", &[], "30:00", false),
    ("sleep_timer_test.dart", 155, "SleepTimer.formatDuration", "65 * 60 * 1000", &[], "1:05:00", false),
    ("sleep_timer_test.dart", 159, "SleepTimer.formatDuration", "400", &["400"], "00:01", true),
    ("sleep_timer_test.dart", 160, "SleepTimer.formatDuration", "1", &["1"], "00:01", true),
    ("sleep_timer_test.dart", 164, "SleepTimer.formatDuration", "0", &["0"], "00:00", true),
    ("source_circuit_breaker_test.dart", 16, "breaker.failureCount", "'a'", &["a"], "1", true),
    ("source_circuit_breaker_test.dart", 41, "breaker.failureCount", "'a'", &["a"], "0", true),
    ("spider_env_test.dart", 155, "File", "p.join(root.path, 'TVBox', 'bili_cookie.txt')).readAsStringSync(", &[], "", false),
    ("spider_env_test.dart", 159, "File", "p.join(root.path, 'TVBox', '115.txt')).readAsStringSync(", &[], "", false),
    ("stream_cache_playback_test.dart", 105, "response.headers.value", "'content-range'", &["content-range"], "bytes $first-$last/$total", true),
    ("subtitle_health_test.dart", 80, "epOf", "'Show.S01E03.1080p.mkv'", &["Show.S01E03.1080p.mkv"], "3", true),
    ("subtitle_health_test.dart", 81, "epOf", "'Show.EP03.1080p.mkv'", &["Show.EP03.1080p.mkv"], "3", true),
    ("subtitle_health_test.dart", 82, "epOf", "'剧名.第03集.mp4'", &["剧名.第03集.mp4"], "3", true),
    ("subtitle_health_test.dart", 83, "epOf", "'Show.S02E12.2160p.mkv'", &["Show.S02E12.2160p.mkv"], "12", true),
    ("subtitle_health_test.dart", 87, "epOf", "'Unprotected Murder in Galicia 2026 1080p NF WEB-DL DDP5 1 H 264-SPWEB.chs.srt',", &["Unprotected Murder in Galicia 2026 1080p NF WEB-DL DDP5 1 H 264-SPWEB.chs.srt"], "", true),
    ("subtitle_health_test.dart", 93, "epOf", "'Some Movie 2026 1080p BluRay.srt'", &["Some Movie 2026 1080p BluRay.srt"], "", true),
    ("subtitle_keyword_quality_test.dart", 99, "extractEp", "'[1.9GB]S01E02.mkv'", &["[1.9GB]S01E02.mkv"], "2", true),
    ("subtitle_keyword_quality_test.dart", 108, "extractEp", "'Some.Show.S01E10.1080p'", &["Some.Show.S01E10.1080p"], "10", true),
    ("subtitle_keyword_quality_test.dart", 109, "extractEp", "'Show.第07集'", &["Show.第07集"], "7", true),
    ("subtitle_keyword_quality_test.dart", 110, "extractEp", "'Show.E12'", &["Show.E12"], "12", true),
    ("subtitle_test.dart", 113, "extractEp", "'Some.Show.S01E10.1080p'", &["Some.Show.S01E10.1080p"], "10", true),
    ("subtitle_test.dart", 114, "extractEp", "'Show.第01集'", &["Show.第01集"], "1", true),
    ("subtitle_test.dart", 115, "extractEp", "'Show.E07'", &["Show.E07"], "7", true),
    ("subtitle_test.dart", 116, "extractEp", "'no episode here'", &["no episode here"], "", true),
    ("subtitle_test.dart", 120, "normalizeTitle", "'繁花 - 第01集'", &["繁花 - 第01集"], "繁花", true),
    ("subtitle_test.dart", 121, "normalizeTitle", "'繁花 沪语版'", &["繁花 沪语版"], "繁花 沪语版", true),
    ("subtitle_test.dart", 134, "buildSearchQuery", "'繁花.2023.第11集.1080p'", &["繁花.2023.第11集.1080p"], "繁花 11", true),
    ("subtitle_test.dart", 135, "animeTitleForQuery", "'繁花-第1集', '繁花副名'", &["繁花-第1集", "繁花副名"], "繁花副名", true),
    ("subtitle_test.dart", 136, "animeTitleForQuery", "'繁花-第1集'", &["繁花-第1集"], "繁花", true),
    ("subtitle_test.dart", 143, "SubtitleText.decode", "bytes", &[], "字幕：你好", false),
    ("subtitle_test.dart", 148, "SubtitleText.decode", "bytes", &[], "你好", false),
    ("subtitle_test.dart", 170, "SubtitleText.decode", "bytes", &[], "中文字幕测试", false),
    ("subtitle_test.dart", 175, "SubtitleText.decode", "bytes", &[], "字幕", false),
    ("subtitle_test.dart", 263, "extOf", "picked.name", &[], "ass", false),
    ("subtitle_test.dart", 264, "epOf", "'Show.S01E12.mkv'", &["Show.S01E12.mkv"], "12", true),
    ("subtitle_test.dart", 265, "epOf", "'Show.EP07.mkv'", &["Show.EP07.mkv"], "7", true),
    ("subtitle_test.dart", 266, "epOf", "'Show.第03集.mkv'", &["Show.第03集.mkv"], "3", true),
    ("subtitle_test.dart", 506, "customSubtitleUrl", "apis.first.urlTemplate, const SubtitleQuery(title: '繁花', year: 2023, episode: 11),", &[], "https://sub.example.com/api?title=%E7%B9%81%E8%8A%B1&ep=11", false),
    ("subtitle_title_tag_test.dart", 10, "normalizeTitle", "'枕边杀局（臻彩）'", &["枕边杀局（臻彩）"], "枕边杀局", true),
    ("subtitle_title_tag_test.dart", 11, "normalizeTitle", "'枕边杀局(4K)'", &["枕边杀局(4K)"], "枕边杀局", true),
    ("subtitle_title_tag_test.dart", 12, "normalizeTitle", "'枕边杀局【HDR】'", &["枕边杀局【HDR】"], "枕边杀局", true),
    ("subtitle_title_tag_test.dart", 16, "normalizeTitle", "'枕边杀局 臻彩'", &["枕边杀局 臻彩"], "枕边杀局", true),
    ("subtitle_title_tag_test.dart", 17, "normalizeTitle", "'枕边杀局 原画'", &["枕边杀局 原画"], "枕边杀局", true),
    ("subtitle_title_tag_test.dart", 18, "normalizeTitle", "'枕边杀局 HDR10+'", &["枕边杀局 HDR10+"], "枕边杀局", true),
    ("subtitle_title_tag_test.dart", 22, "normalizeTitle", "'枕边杀局'", &["枕边杀局"], "枕边杀局", true),
    ("subtitle_title_tag_test.dart", 23, "normalizeTitle", "'繁花'", &["繁花"], "繁花", true),
    ("subtitle_title_tag_test.dart", 24, "normalizeTitle", "'走向共和'", &["走向共和"], "走向共和", true),
    ("subtitle_title_tag_test.dart", 28, "normalizeTitle", "'枕边杀局.2026.1080p.国语中字.mp4'", &["枕边杀局.2026.1080p.国语中字.mp4"], "枕边杀局", true),
    ("subtitle_title_tag_test.dart", 34, "normalizeTitle", "'Legal High (リーガルハイ)'", &["Legal High (リーガルハイ)"], "Legal High (リーガルハイ)", true),
    ("subtitle_title_tag_test.dart", 39, "normalizeTitle", "'三体（腾讯版）'", &["三体（腾讯版）"], "三体（腾讯版）", true),
    ("subtitle_title_tag_test.dart", 43, "normalizeTitle", "'长安十二时辰（48集全）'", &["长安十二时辰（48集全）"], "长安十二时辰", true),
    ("subtitle_title_tag_test.dart", 44, "normalizeTitle", "'剧名（全12集）'", &["剧名（全12集）"], "剧名", true),
    ("subtitle_title_tag_test.dart", 51, "normalizeTitle", "'请回答1988'", &["请回答1988"], "请回答1988", true),
    ("subtitle_title_tag_test.dart", 55, "normalizeTitle", "'枕边杀局 2026'", &["枕边杀局 2026"], "枕边杀局", true),
    ("subtitle_title_tag_test.dart", 56, "normalizeTitle", "'Show 2024 1080p'", &["Show 2024 1080p"], "Show", true),
    ("subtitle_title_tag_test.dart", 60, "normalizeTitle", "'流浪地球2'", &["流浪地球2"], "流浪地球2", true),
    ("subtitle_title_tag_test.dart", 61, "normalizeTitle", "'长安十二时辰'", &["长安十二时辰"], "长安十二时辰", true),
    ("sync_bundle_test.dart", 237, "SyncSettings.normalizeRemotePath", "'MisaTV/sync.json'", &["MisaTV/sync.json"], "/MisaTV/sync.json", true),
    ("sync_bundle_test.dart", 241, "SyncSettings.normalizeRemotePath", "'/a/b/'", &["/a/b/"], "/a/b", true),
    ("sync_bundle_test.dart", 270, "formatDownloadSpeed", "1024", &["1024"], "1.0 KB/s", true),
    ("sync_bundle_test.dart", 271, "formatDownloadSize", "1536", &["1536"], "1.5 KB", true),
    ("timeline_preview/layer_scheduling_test.dart", 154, "d.badge", "", &[], "0:19", true),
    ("timeline_preview/layer_scheduling_test.dart", 189, "d.badge", "", &[], "0:10", true),
    ("timeline_preview/layer_scheduling_test.dart", 214, "d.badge", "", &[], "0:20", true),
    ("timeline_preview/layer_scheduling_test.dart", 294, "d.badge", "", &[], "0:25", true),
    ("timeline_preview/layer_scheduling_test.dart", 324, "d.badge", "", &[], "0:30", true),
    ("timeline_preview/layer_scheduling_test.dart", 334, "d.badge", "", &[], "0:30", true),
    ("timeline_preview/layer_scheduling_test.dart", 349, "d.badge", "", &[], "0:30", true),
    ("timeline_preview/layer_scheduling_test.dart", 387, "d.badge", "", &[], "0:25", true),
    ("timeline_preview/layer_scheduling_test.dart", 455, "d.badge", "", &[], "<none>", true),
    ("timeline_preview/layer_scheduling_test.dart", 504, "d.badge", "", &[], "0:33", true),
    ("timeline_preview/layer_scheduling_test.dart", 546, "d.badge", "", &[], "0:02", true),
    ("timeline_preview/layer_scheduling_test.dart", 682, "d.badge", "", &[], "0:05", true),
    ("timeline_preview/layer_scheduling_test.dart", 689, "d.badge", "", &[], "0:15", true),
    ("timeline_preview/layer_scheduling_test.dart", 714, "d.badge", "", &[], "0:07", true),
    ("timeline_preview/layer_scheduling_test.dart", 745, "d2.badge", "", &[], "0:09", true),
    ("timeline_preview/layer_scheduling_test.dart", 766, "d.badge", "", &[], "0:04", true),
    ("timeline_preview/layer_stress_test.dart", 120, "rig.badge", "", &[], "1:19", true),
    ("timeline_preview/layer_stress_test.dart", 147, "rig.badge", "", &[], "0:00", true),
    ("timeline_preview/layer_stress_test.dart", 281, "rig.badge", "", &[], "<none>", true),
    ("timeline_preview/layer_stress_test.dart", 398, "rig.badge", "", &[], "2:17", true),
    ("timeline_preview/media_server_timeline_test.dart", 102, "plan.skipTargetAt", "1000", &["1000"], "90000", true),
    ("timeline_preview/media_server_timeline_test.dart", 103, "plan.skipTargetAt", "1750000", &["1750000"], "1800000", true),
    ("timeline_preview/services_local_vtt_test.dart", 18, "sanitizeVttImagePath", "'frame1.jpg'", &["frame1.jpg"], "frame1.jpg", true),
    ("timeline_preview/services_local_vtt_test.dart", 19, "sanitizeVttImagePath", "'sheet.PNG'", &["sheet.PNG"], "sheet.PNG", true),
    ("timeline_preview/services_local_vtt_test.dart", 20, "sanitizeVttImagePath", "'a.jpeg'", &["a.jpeg"], "a.jpeg", true),
    ("timeline_preview/services_local_vtt_test.dart", 21, "sanitizeVttImagePath", "'b.WebP'", &["b.WebP"], "b.WebP", true),
    ("timeline_preview/services_local_vtt_test.dart", 22, "sanitizeVttImagePath", "' padded.png '", &[" padded.png "], "padded.png", true),
    ("timeline_preview/services_local_vtt_test.dart", 23, "sanitizeVttImagePath", "'./frame.jpg'", &["./frame.jpg"], "frame.jpg", true),
    ("timeline_preview/services_local_vtt_test.dart", 280, "resolveContainedVttImage", "directoryRealPath: dir, relativePath: 'a.png', resolveRealPath: (p) => real[p], parentRealPath: parent, samePath: same, joinPath: join,", &[], "/video/dir/a.png", false),
    ("timeline_preview/services_local_vtt_test.dart", 842, "vttFileNameForVideo", "'movie.mp4'", &["movie.mp4"], "movie.vtt", true),
    ("timeline_preview/services_local_vtt_test.dart", 843, "vttFileNameForVideo", "'C:/videos/movie.mp4'", &["C:/videos/movie.mp4"], "movie.vtt", true),
    ("timeline_preview/services_local_vtt_test.dart", 844, "vttFileNameForVideo", "'C:\\\\\\\\videos\\\\\\\\my.movie.mkv'", &["C:\\videos\\my.movie.mkv"], "my.movie.vtt", true),
    ("timeline_preview/services_local_vtt_test.dart", 845, "vttFileNameForVideo", "'noext'", &["noext"], "noext.vtt", true),
    ("timeline_preview/services_local_vtt_test.dart", 846, "vttFileNameForVideo", "''", &[""], "", true),
    ("timeline_preview/services_local_vtt_test.dart", 847, "vttFileNameForVideo", "'C:/videos/'", &["C:/videos/"], "", true),
    ("timeline_preview/services_local_vtt_test.dart", 848, "vttFileNameForVideo", "'.mp4'", &[".mp4"], ".mp4.vtt", true),
    ("tmdb_auth_test.dart", 70, "redactQueryValues", "'plain error'", &["plain error"], "plain error", true),
    ("tmdb_network_test.dart", 21, "tmdbImageUrl", "'/abc123.jpg'", &["/abc123.jpg"], "https://image.tmdb.org/t/p/original/abc123.jpg", true),
    ("tmdb_network_test.dart", 25, "tmdbImageUrl", "'abc123.jpg', size: 'w780'", &[], "https://image.tmdb.org/t/p/w780/abc123.jpg", false),
    ("tmdb_network_test.dart", 29, "tmdbImageUrl", "'https://cdn.example.com/a.jpg'", &["https://cdn.example.com/a.jpg"], "https://cdn.example.com/a.jpg", true),
    ("torrent_test.dart", 15, "normalizeBtih", "'ABCDEF0123456789ABCDEF0123456789ABCDEF01'", &["ABCDEF0123456789ABCDEF0123456789ABCDEF01"], "abcdef0123456789abcdef0123456789abcdef01", true),
    ("torrent_test.dart", 26, "normalizeBtih", "'abc'", &["abc"], "", true),
    ("torrent_test.dart", 27, "normalizeBtih", "invalidBase32", &[], "", false),
    ("torrent_test.dart", 72, "withTrackers", "'not-magnet'", &["not-magnet"], "not-magnet", true),
    ("torrent_test.dart", 87, "extOf", "'C:\\\\\\\\a\\\\\\\\b.MP4'", &["C:\\a\\b.MP4"], "mp4", true),
    ("torrent_test.dart", 88, "extOf", "'.gitignore'", &[".gitignore"], "", true),
    ("torrent_test.dart", 89, "extOf", "'noext'", &["noext"], "", true),
    ("torrent_test.dart", 132, "firstFollowedBy", "['gid-1']", &[], "gid-1", false),
    ("torrent_test.dart", 133, "firstFollowedBy", "'gid-2'", &["gid-2"], "gid-2", true),
    ("torrent_test.dart", 134, "firstFollowedBy", "null", &[], "", false),
    ("torrent_test.dart", 135, "firstFollowedBy", "<Object?>[]", &[], "", false),
    ("torrent_test.dart", 199, "btStreamUrl", "'http://127.0.0.1:9978/', hash, 2", &[], "http://127.0.0.1:9978/bt/$hash/2", false),
    ("torrent_test.dart", 203, "btStreamUrl", "'http://127.0.0.1:9978', hash, 2", &[], "http://127.0.0.1:9978/bt/$hash/2", false),
    ("torrent_test.dart", 211, "magnetKey", "'bad'", &["bad"], "", true),
    ("tv_assist_service/tv_assist_http_test.dart", 136, "rawBody", "evilHost", &[], "forbiddenHost", false),
    ("tv_assist_service/tv_assist_http_test.dart", 143, "rawBody", "wrongPort", &[], "forbiddenHost", false),
    ("tv_assist_service/tv_assist_http_test.dart", 147, "rawBody", "noHost", &[], "forbiddenHost", false),
    ("tv_assist_service/tv_assist_service_test.dart", 56, "info.toQrPayload", "", &[], "misatv://assist?session=${info.sessionId}&secret=${info.secret}", false),
    ("tv_detail_remote_test.dart", 230, "focus", "", &[], "immersive-detail-play", true),
    ("tv_detail_remote_test.dart", 232, "focus", "", &[], "immersive-detail-line-0", true),
    ("tv_detail_remote_test.dart", 238, "focus", "", &[], "immersive-detail-episode-1", true),
    ("tv_detail_remote_test.dart", 247, "focus", "", &[], "immersive-detail-episode-1", true),
    ("tv_detail_remote_test.dart", 258, "focus", "", &[], "immersive-detail-play", true),
    ("tv_detail_remote_test.dart", 285, "focus", "", &[], "immersive-detail-page-1", true),
    ("tv_detail_remote_test.dart", 293, "focus", "", &[], "immersive-detail-episode-47", true),
    ("tv_detail_remote_test.dart", 302, "focus", "", &[], "tv-detail-play", true),
    ("tv_detail_remote_test.dart", 306, "focus", "", &[], "tv-line-备用", true),
    ("tv_detail_remote_test.dart", 308, "focus", "", &[], "tv-episode-0", true),
    ("tv_detail_remote_test.dart", 310, "focus", "", &[], "tv-line-备用", true),
    ("tv_detail_remote_test.dart", 313, "focus", "", &[], "tv-episode-1", true),
    ("tv_detail_remote_test.dart", 330, "focus", "", &[], "immersive-detail-folder-0", true),
    ("tv_detail_remote_test.dart", 345, "focus", "", &[], "tv-episode-19", true),
    ("tv_detail_remote_test.dart", 381, "label", "", &[], "tv-episode-$i", true),
    ("tv_detail_remote_test.dart", 387, "label", "", &[], "tv-episode-19", true),
    ("tv_detail_remote_test.dart", 401, "label", "", &[], "tv-episode-$i", true),
    ("tv_detail_remote_test.dart", 406, "label", "", &[], "tv-episode-0", true),
    ("update_service_test.dart", 16, "UpdateService.normalizeVersion", "'v0.9.1'", &["v0.9.1"], "0.9.1", true),
    ("update_service_test.dart", 17, "UpdateService.normalizeVersion", "' V1.2.3 '", &[" V1.2.3 "], "1.2.3", true),
    ("update_service_test.dart", 18, "UpdateService.normalizeVersion", "'1.2.3+45'", &["1.2.3+45"], "1.2.3", true),
    ("update_service_test.dart", 23, "UpdateService.compareVersions", "'0.9.0', '0.9.0'", &["0.9.0", "0.9.0"], "0", true),
    ("update_service_test.dart", 24, "UpdateService.compareVersions", "'v0.9.0+10', '0.9.0'", &["v0.9.0+10", "0.9.0"], "0", true),
    ("update_service_test.dart", 27, "UpdateService.compareVersions", "'1.2', '1.2.0'", &["1.2", "1.2.0"], "0", true),
    ("update_service_test.dart", 48, "UpdateService.compareVersions", "'1', '1.0.0'", &["1", "1.0.0"], "0", true),
    ("update_service_test.dart", 54, "UpdateService.compareVersions", "'', '0.0.0'", &["", "0.0.0"], "0", true),
    ("url_utils_test.dart", 8, "normalizeHostUrl", "'http://影视仓.com/'", &["http://影视仓.com/"], "http://xn--5mqx81b535a.com/", true),
    ("url_utils_test.dart", 12, "normalizeHostUrl", "'http://宝盒接口.top'", &["http://宝盒接口.top"], "http://xn--6orr3pi6g9uu.top", true),
    ("url_utils_test.dart", 16, "normalizeHostUrl", "'http://影视仓.com:8080/a?b=1'", &["http://影视仓.com:8080/a?b=1"], "http://xn--5mqx81b535a.com:8080/a?b=1", true),
    ("url_utils_test.dart", 23, "normalizeHostUrl", "'http://%E5%BD%B1%E8%A7%86%E4%BB%93.com/'", &["http://%E5%BD%B1%E8%A7%86%E4%BB%93.com/"], "http://xn--5mqx81b535a.com/", true),
    ("url_utils_test.dart", 30, "normalizeHostUrl", "'https://9280.kstore.vip/newwex.json'", &["https://9280.kstore.vip/newwex.json"], "https://9280.kstore.vip/newwex.json", true),
    ("url_utils_test.dart", 34, "normalizeHostUrl", "'http://xn--4kq62z5rby2qupq9ub.top/'", &["http://xn--4kq62z5rby2qupq9ub.top/"], "http://xn--4kq62z5rby2qupq9ub.top/", true),
    ("url_utils_test.dart", 41, "siteRootOf", "'https://影视仓.com/a/b.json?x=1'", &["https://影视仓.com/a/b.json?x=1"], "https://xn--5mqx81b535a.com/", true),
    ("url_utils_test.dart", 45, "protocolAltUrl", "'http://影视仓.com/a'", &["http://影视仓.com/a"], "https://xn--5mqx81b535a.com/a", true),
    ("url_utils_test.dart", 49, "protocolAltUrl", "'https://9280.kstore.vip/x'", &["https://9280.kstore.vip/x"], "http://9280.kstore.vip/x", true),
    ("video_download_test.dart", 25, "pickHlsVariant", "text, 'https://cdn.example.com/vod/master.m3u8'", &[], "https://cdn.example.com/vod/high/index.m3u8", false),
    ("video_download_test.dart", 32, "pickHlsVariant", "'#EXT-X-STREAM-INF:BANDWIDTH=1000\\\\nhttps://a.example.com/x.m3u8', 'https://cdn.example.com/master.m3u8',", &["#EXT-X-STREAM-INF:BANDWIDTH=1000\nhttps://a.example.com/x.m3u8", "https://cdn.example.com/master.m3u8"], "https://a.example.com/x.m3u8", true),
    ("video_download_test.dart", 153, "hlsAttribute", "line, 'METHOD'", &[], "AES-128", false),
    ("video_download_test.dart", 154, "hlsAttribute", "line, 'URI'", &[], "k.bin", false),
    ("video_download_test.dart", 155, "hlsAttribute", "line, 'IV'", &[], "0x01", false),
    ("viewer_identity_test.dart", 212, "s1e16.target.episode.toString", "", &[], "S1E16@standard", true),
    ("viewer_identity_test.dart", 213, "s2e16.target.episode.toString", "", &[], "S2E16@standard", true),
    ("viewer_identity_test.dart", 499, "legacyAuth.credentialRefOf", "ViewerId.defaultMember", &[], "legacy-default-grant", false),
    ("viewing_stats/viewing_stats_test.dart", 78, "_sum", "events", &[], "20000", false),
    ("webdav_test.dart", 15, "normalizeDavBase", "' https://host:5244/dav/// '", &[" https://host:5244/dav/// "], "https://host:5244/dav", true),
    ("webdav_test.dart", 19, "normalizeDavBase", "''", &[""], "", true),
    ("webdav_test.dart", 23, "davJoin", "'https://host/dav/', '/电影/流浪 地球.mp4'", &["https://host/dav/", "/电影/流浪 地球.mp4"], "https://host/dav/%E7%94%B5%E5%BD%B1/%E6%B5%81%E6%B5%AA%20%E5%9C%B0%E7%90%83.mp4", true),
    ("webdav_test.dart", 27, "davJoin", "'https://host/dav', '/'", &["https://host/dav", "/"], "https://host/dav", true),
    ("webdav_test.dart", 28, "davJoin", "'https://host/dav', ''", &["https://host/dav", ""], "https://host/dav", true),
    ("webdav_test.dart", 32, "davBasicAuth", "'', 'x'", &["", "x"], "", true),
    ("webdav_test.dart", 40, "davParentPath", "'/a/b'", &["/a/b"], "/a", true),
    ("webdav_test.dart", 41, "davParentPath", "'/a/b/'", &["/a/b/"], "/a", true),
    ("webdav_test.dart", 42, "davParentPath", "'/a'", &["/a"], "/", true),
    ("webdav_test.dart", 43, "davParentPath", "'/'", &["/"], "/", true),
    ("webdav_test.dart", 44, "davParentPath", "''", &[""], "/", true),
    ("webdav_test.dart", 107, "hrefToPath", "'/dav/a%20b.mp4', 'https://host/dav'", &["/dav/a%20b.mp4", "https://host/dav"], "/dav/a b.mp4", true),
    ("webdav_test.dart", 108, "hrefToPath", "'https://host/dav/%E7%94%B5%E5%BD%B1/', 'https://host/dav'", &["https://host/dav/%E7%94%B5%E5%BD%B1/", "https://host/dav"], "/dav/电影/", true),
    ("webdav_test.dart", 112, "hrefToPath", "'a.mp4', 'https://host/dav'", &["a.mp4", "https://host/dav"], "/dav/a.mp4", true),
    ("webdav_test.dart", 116, "davBasePath", "'https://host:5244/dav/'", &["https://host:5244/dav/"], "/dav", true),
    ("webdav_test.dart", 117, "davBasePath", "'https://host:5244/'", &["https://host:5244/"], "", true),
    ("webdav_test.dart", 118, "stripDavBase", "'/dav/movie/a.mp4', '/dav'", &["/dav/movie/a.mp4", "/dav"], "/movie/a.mp4", true),
    ("webdav_test.dart", 119, "stripDavBase", "'/dav', '/dav'", &["/dav", "/dav"], "/", true),
    ("webdav_test.dart", 120, "stripDavBase", "'/movie/a.mp4', ''", &["/movie/a.mp4", ""], "/movie/a.mp4", true),
    ("webdav_test.dart", 138, "wrapDavPlayUrl", "'', 'https://host/a.mp4', 'srv'", &["", "https://host/a.mp4", "srv"], "https://host/a.mp4", true),
    ("webdav_test.dart", 142, "wrapDavPlayUrl", "'http://127.0.0.1:9978', 'https://host/a.mp4', ''", &["http://127.0.0.1:9978", "https://host/a.mp4", ""], "https://host/a.mp4", true),
    ("webdav_test.dart", 157, "davSizeLabel", "0", &["0"], "", true),
    ("webdav_test.dart", 158, "davSizeLabel", "512", &["512"], "512 B", true),
    ("webdav_test.dart", 159, "davSizeLabel", "1536", &["1536"], "1.5 KB", true),
    ("webdav_test.dart", 160, "davSizeLabel", "1048576", &["1048576"], "1.0 MB", true),
    ("webdav_test.dart", 343, "service.authHeader", "'missing'", &["missing"], "", true),
];

// ── 上游 test/ 中 1:1 断言核对的纯函数实现（逐条对齐 yagami-hue/MisaTV@0c69b91d）──
// 每个函数均对照上游 lib/ 对应 Dart 源码移植，并在 UPSTREAM_EXECUTABLE_ASSERTIONS 上逐条在线 verify。

fn rx(pat: &str) -> Option<regex::Regex> {
    regex::Regex::new(pat).ok()
}

fn lower(s: &str) -> String { s.to_ascii_lowercase() }
fn lower_contains(s: &str, needle: &str) -> bool { lower(s).contains(&lower(needle)) }

/// 对齐 `lib/services/matching/text_key.dart::parseChineseNumber`
pub fn upstream_parse_chinese_number(value: &str) -> Option<i64> {
    let text = value.trim();
    if text.is_empty() { return None; }
    if rx(r"^\d+$").map(|r| r.is_match(text)).unwrap_or(false) {
        return text.parse::<i64>().ok();
    }
    let digits: Vec<char> = "零〇一二三四五六七八九两兩".chars().collect();
    let values: [i64; 12] = [0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 2];
    let mut total = 0i64;
    let mut current = 0i64;
    let mut matched = false;
    for ch in text.chars() {
        if let Some(i) = digits.iter().position(|d| *d == ch) {
            current = values[i];
            matched = true;
            continue;
        }
        if ch == '十' {
            total += if current == 0 { 1 } else { current } * 10;
            current = 0;
            matched = true;
            continue;
        }
        if ch == '百' {
            total += if current == 0 { 1 } else { current } * 100;
            current = 0;
            matched = true;
            continue;
        }
        return None;
    }
    let result = total + current;
    if matched && result > 0 { Some(result) } else { None }
}

/// 对齐 `lib/models/user_data.dart::kBossKeyShortcuts / normalizeBossKey / bossKeyLabel`
pub const BOSS_KEY_SHORTCUTS: &[(&str, &str)] = &[
    ("", "未设置"),
    ("ctrl+shift+b", "Ctrl + Shift + B"),
    ("ctrl+alt+b", "Ctrl + Alt + B"),
    ("ctrl+shift+f", "Ctrl + Shift + F"),
    ("alt+q", "Alt + Q"),
    ("alt+x", "Alt + X"),
    ("alt+z", "Alt + Z"),
    ("f12", "F12"),
];

pub fn upstream_normalize_boss_key(raw: &str) -> String {
    let value: String = raw.trim().to_ascii_lowercase().chars().filter(|c| *c != ' ').collect();
    if value.is_empty() || value == "off" { return String::new(); }
    if BOSS_KEY_SHORTCUTS.iter().any(|(k, _)| !k.is_empty() && *k == value) { value } else { String::new() }
}

pub fn upstream_boss_key_label(raw: &str) -> String {
    let value = upstream_normalize_boss_key(raw);
    BOSS_KEY_SHORTCUTS.iter().find(|(k, _)| *k == value).map(|(_, l)| l.to_string()).unwrap_or_else(|| "未设置".into())
}

/// 对齐 `lib/services/js_spider/node_cat_vod.dart::catVodScriptUrl`
pub fn upstream_cat_js_md5_target(input: &str) -> String {
    let text = input.trim();
    let Some(uri) = url::Url::parse(text).ok() else { return text.to_string(); };
    if !matches!(uri.scheme(), "http" | "https") || uri.host_str().unwrap_or("").is_empty() {
        return text.to_string();
    }
    if !uri.path().to_ascii_lowercase().ends_with(".js.md5") { return text.to_string(); }
    let cut = text.find(|c| c == '?' || c == '#').unwrap_or(text.len());
    format!("{}{}", &text[..cut.saturating_sub(4)], &text[cut..])
}

/// 对齐 `lib/services/danmaku/danmaku_endpoints.dart::normalizeEndpointBase`
pub fn upstream_normalize_endpoint_base(url_text: &str) -> String {
    let s = url_text.trim();
    if s.is_empty() { return String::new(); }
    let scheme_re = rx(r"^[a-z][a-z0-9+.\-]*://").unwrap();
    let with_scheme = if scheme_re.is_match(s) { s.to_string() } else { format!("https://{s}") };
    let host_part = scheme_re.replace(&with_scheme, "")
        .split(|c| c == '/' || c == '?' || c == '#').next().unwrap_or("").to_string();
    if host_part.is_empty() || !rx(r"^[A-Za-z0-9.\-:@\[\]%]+$").unwrap().is_match(&host_part) {
        return String::new();
    }
    let Ok(uri) = url::Url::parse(&with_scheme) else { return String::new(); };
    if !matches!(uri.scheme(), "http" | "https") || uri.host_str().unwrap_or("").is_empty() {
        return String::new();
    }
    rx(r"/+$").unwrap().replace(&with_scheme, "").into_owned()
}

/// 对齐 `lib/services/danmaku/danmaku_query.dart::episodeFieldFromName`
/// 与 `lib/services/matching/episode_normalizer.dart::normalizeEpisodeInfo` 的集号提取。
pub fn upstream_episode_field_from_name(name: &str) -> String {
    let s = half_width(name.trim());
    if s.is_empty() { return String::new(); }
    // SxxExx / SxxEPxx
    if let Some(c) = rx(r"(?i)\bS(\d{1,3})\s*E(?:P)?(\d{1,4})\b").unwrap().captures(&s) {
        let season = c.get(1).unwrap().as_str().trim_start_matches('0');
        let season = if season.is_empty() { "0" } else { season };
        let ep = c.get(2).unwrap().as_str().trim_start_matches('0');
        let ep = if ep.is_empty() { "0" } else { ep };
        return format!("S{season}E{ep:0>2}");
    }
    // 日期集（综艺）：日期本身即集标，不再把日期数字当集号
    if rx(r"(?:^|\D)(?:19|20)\d{2}[-.年/](?:1[0-2]|0?[1-9])[-.月/](?:[12]\d|3[01]|0?[1-9])[日号期\s]?")
        .unwrap().is_match(&s)
        || rx(r"(?:^|\D)(?:19|20)\d{2}(?:0[1-9]|1[0-2])(?:0[1-9]|[12]\d|3[01])(?:$|\D)")
            .unwrap().is_match(&s)
    {
        return String::new();
    }
    // 第N集 / 第十二集
    if let Some(c) = rx(r"第\s*([0-9零〇一二三四五六七八九十百两兩]+)\s*[集话話期回]")
        .unwrap().captures(&s)
    {
        if let Some(n) = upstream_parse_chinese_number(c.get(1).unwrap().as_str()) {
            return n.to_string();
        }
    }
    // EPxx / Exx
    if let Some(c) = rx(r"(?i)\b(?:S\s*\d{1,2}\s*)?E(?:P)?\s*0*(\d{1,4})\b")
        .unwrap().captures(&s)
    {
        return c.get(1).unwrap().as_str().to_string();
    }
    // 独立数字（未标注集/话/期的四位数按年份处理）
    if let Some(c) = rx(r"(?:^|[^0-9A-Za-z\u4e00-\u9fa5])0*(\d{1,4})\s*(?:集|话|期)?(?:$|[^0-9A-Za-z\u4e00-\u9fa5])")
        .unwrap().captures(&s)
    {
        let marked = rx(r"[集话期]").unwrap().is_match(c.get(0).unwrap().as_str());
        if let Ok(v) = c.get(1).unwrap().as_str().parse::<i64>() {
            if marked || v < 1900 || v > 2099 { return v.to_string(); }
        }
    }
    String::new()
}

/// 对齐 `lib/services/artwork/artwork_service.dart::_cnNumber`
fn artwork_cn_number(raw: &str) -> Option<i64> {
    if let Ok(direct) = raw.parse::<i64>() { return Some(direct); }
    let digits = [('零', 0), ('一', 1), ('二', 2), ('两', 2), ('三', 3), ('四', 4),
                  ('五', 5), ('六', 6), ('七', 7), ('八', 8), ('九', 9)];
    let lookup = |ch: char| digits.iter().find(|(k, _)| *k == ch).map(|(_, v)| *v);
    if raw == "十" { return Some(10); }
    let chars: Vec<char> = raw.chars().collect();
    if let Some(ten) = chars.iter().position(|c| *c == '十') {
        let tens = if ten == 0 { 1 } else { lookup(chars[0])? };
        let ones = if ten == chars.len() - 1 { 0 } else { lookup(chars[ten + 1])? };
        return Some(tens * 10 + ones);
    }
    lookup(chars.first().copied()?)
}

/// 对齐 `lib/services/artwork/artwork_service.dart::seasonHintOf`
pub fn upstream_artwork_season_hint_of(text: &str) -> Option<i64> {
    let value = half_width(text.trim());
    if value.is_empty() { return None; }
    if let Some(c) = rx(r"第\s*([0-9]+|[一二三四五六七八九十百零两]+)\s*[季部]").unwrap().captures(&value) {
        if let Some(n) = artwork_cn_number(c.get(1).unwrap().as_str()) {
            if n > 0 { return Some(n); }
        }
    }
    if let Some(c) = rx(r"(?i)(?:season|series)\s*([0-9]{1,2})").unwrap().captures(&value) {
        return c.get(1).unwrap().as_str().parse::<i64>().ok();
    }
    if let Some(c) = rx(r"(?i)([0-9]{1,2})(?:st|nd|rd|th)\s+season").unwrap().captures(&value) {
        return c.get(1).unwrap().as_str().parse::<i64>().ok();
    }
    if let Some(c) = rx(r"(?i)(?:^|[\s._\-:：])S(?:eason)?\s*([0-9]{1,2})(?:[\s._\-]|$)").unwrap().captures(&value) {
        return c.get(1).unwrap().as_str().parse::<i64>().ok();
    }
    None
}

fn half_width(s: &str) -> String {
    s.chars().map(|c| match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        '\u{3000}' => ' ',
        _ => c,
    }).collect()
}

/// 对齐 `lib/services/artwork/artwork_service.dart::episodeNumber`
pub fn upstream_artwork_episode_number(raw: &str) -> i64 {
    let mut text = rx(r"\[.*?\]|\(.*?\)|【.*?】").unwrap().replace_all(raw, "").into_owned();
    text = rx(r"(?i)\d+(?:\.\d+)?\s*(?:gb|mb|gib|mib)\b").unwrap().replace_all(&text, "").into_owned();
    text = rx(r"\b(19|20)\d{2}\b").unwrap().replace_all(&text, "").into_owned();
    text = rx(r"(?i)2160p|1080p|720p|480p|4k|h26[45]|x26[45]|hevc|avc|\b\d{3,4}[pi]\b|mp4|mkv")
        .unwrap().replace_all(&text.to_ascii_lowercase(), "").into_owned();
    if let Some(c) = rx(r"(?i)(?:ep|第|e)\s?(\d{1,4})").unwrap().captures(&text) {
        return c.get(1).unwrap().as_str().parse::<i64>().unwrap_or(-1);
    }
    if let Some(c) = rx(r"[\-.\s]\s?(\d{1,2})(?:[^0-9]|$)").unwrap().captures(&text) {
        return c.get(1).unwrap().as_str().parse::<i64>().unwrap_or(-1);
    }
    if rx(r"[a-z\u4e00-\u9fa5]").unwrap().is_match(&text) { return -1; }
    let digits: String = text.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() { -1 } else { digits.parse::<i64>().unwrap_or(-1) }
}

const ARTWORK_METADATA_TAGS: &[&str] = &[
    "2160p", "1080p", "720p", "480p", "4k", "hdr", "hdr10", "dolby", "bluray", "blu-ray",
    "web-dl", "webrip", "remux", "proper", "x265", "x264", "h264", "h265", "hevc", "avc",
    "aac", "dts", "atmos", "10bit", "8bit", "国语", "粤语", "中字", "中英", "双语", "无删减",
    "完整版", "加长版", "导演剪辑版", "加码臻享版", "臻享版", "加码版", "尊享版", "特别版",
    "重映版", "院线版", "imax版", "imax", "杜比版", "点映版", "公映版", "修复版", "高清版",
    "超清版", "蓝光版", "未删减版", "无删减版", "抢先版", "尝鲜版", "会员版", "网络版", "tv版",
    "普通话版", "原声版", "双语版", "中字版", "国粤双语", "国英双语", "中配版", "日语版",
    "国语版", "粤语版",
];

fn artwork_tag_regex() -> regex::Regex {
    let mut tags: Vec<&str> = ARTWORK_METADATA_TAGS.to_vec();
    tags.sort_by(|a, b| b.len().cmp(&a.len()));
    let body = tags.iter().map(|t| regex::escape(t)).collect::<Vec<_>>().join("|");
    regex::Regex::new(&format!("(?i){body}")).unwrap()
}

/// 对齐 `lib/services/artwork/artwork_service.dart::cleanMetadataTitle`
pub fn upstream_artwork_clean_metadata_title(raw: &str) -> String {
    let mut text = rx(r"\[[^\]]*\]|\([^)]*\)|【[^】]*】|（[^）]*）").unwrap().replace_all(raw, " ").into_owned();
    text = artwork_tag_regex().replace_all(&text, " ").into_owned();
    text = rx(r"(?i)\d+(?:\.\d+)?\s*(?:gb|mb|gib|mib)\b").unwrap().replace_all(&text, " ").into_owned();
    text = rx(r"(?i)\.(mkv|mp4|avi|ts|rmvb|flv|m2ts|mov|wmv)\b").unwrap().replace_all(&text, " ").into_owned();
    text = rx(r"\b(19|20)\d{2}\b").unwrap().replace_all(&text, " ").into_owned();
    text = rx(r"[_\.]+").unwrap().replace_all(&text, " ").into_owned();
    text = rx(r"\s+").unwrap().replace_all(&text, " ").trim().to_string();
    rx(r"^[-–—]+|[-–—]+$").unwrap().replace_all(&text, "").trim().to_string()
}

/// 对齐 `lib/services/artwork/artwork_service.dart::_isGenericResourceText`
fn artwork_is_generic_resource_text(text: &str) -> bool {
    let value = text.trim();
    if value.is_empty() { return true; }
    const WORDS: &[&str] = &[
        "直播", "回看", "回顾", "解说", "剪辑", "花絮", "完整版", "加长版", "抢先版",
        "片段", "正片", "预告", "二创", "混剪", "第",
    ];
    for word in WORDS {
        if value.starts_with(word) { return true; }
    }
    rx(r"[\d\s\p{P}\p{S}]").unwrap().replace_all(value, "").is_empty()
}

/// 对齐 `lib/services/artwork/artwork_service.dart::_extractDramaTitle`
fn artwork_extract_drama_title(raw: &str) -> String {
    let mut text = raw.trim().to_string();
    if text.is_empty() { return String::new(); }
    text = rx(r"^\s*\d{8}\s*").unwrap().replace_all(&text, " ").into_owned();
    text = rx(r"^\s*(?:19|20)\d{2}[-./年]\d{1,2}[-./月]\d{1,2}日?\s*")
        .unwrap().replace_all(&text, " ").into_owned();
    text = rx(r"^\s*「[^」]{1,30}」\s*").unwrap().replace_all(&text, " ").trim().to_string();
    if let Some(c) = rx(r"《([^》]{1,80})》").unwrap().captures(&text) {
        let inner = c.get(1).unwrap().as_str().trim();
        if !inner.is_empty() && !artwork_is_generic_resource_text(inner) {
            return inner.to_string();
        }
    }
    for _ in 0..3 {
        let before = text.clone();
        text = rx(r"\s*(?:【[^】]{1,40}】|\[[^\]]{1,40}\]|（[^）]{1,40}）|\([^)]{1,40}\))\s*$")
            .unwrap().replace_all(&text, " ").into_owned().trim().to_string();
        if text == before { break; }
    }
    if let Some(c) = rx(r"【([^】]{1,60})】").unwrap().captures(&text) {
        let inner = c.get(1).unwrap().as_str().trim();
        let outside = rx(r"【[^】]*】").unwrap().replace_all(&text, " ").into_owned().trim().to_string();
        if !inner.is_empty() && artwork_is_generic_resource_text(&outside) {
            return inner.to_string();
        }
    }
    text = rx(r"^\s*(?:「[^」]{1,30}」|【[^】]{1,30}】)\s*")
        .unwrap().replace_all(&text, " ").into_owned().trim().to_string();
    let parts: Vec<&str> = rx(r"\s*/\s*").unwrap().split(&text).collect();
    if parts.len() > 1 && parts[0].trim().chars().count() <= 24 {
        text = parts[0].trim().to_string();
    }
    text = rx(r"^\s*(?:直播|回看|回顾|解说|剪辑|花絮|片段|正片片段|二创|混剪)\s*")
        .unwrap().replace_all(&text, " ").into_owned().trim().to_string();
    text = rx(r"^\s*\d+秒\s*").unwrap().replace_all(&text, " ").into_owned().trim().to_string();
    text
}

/// 对齐 `lib/services/artwork/artwork_service.dart::dramaTitle`
pub fn upstream_artwork_drama_title(raw: &str) -> String {
    let extracted = artwork_extract_drama_title(raw);
    let cleaned = upstream_artwork_clean_metadata_title(&extracted);
    if cleaned.is_empty() { extracted.trim().to_string() } else { cleaned }
}

/// 对齐 `lib/services/drive/drive_cookie_input.dart::normalizeDriveCookieInput`
pub fn upstream_normalize_drive_cookie_input(raw: &str) -> String {
    let mut text = raw.trim().to_string();
    if text.is_empty() { return String::new(); }
    if let Some(prefix) = text.to_ascii_lowercase().find("cookie:") {
        text = text[prefix + 7..].to_string();
    }
    if let Some(q) = text.find(|c| c == '\'' || c == '"') { text.truncate(q); }
    text = text.replace("\\\r\n", " ").replace("\\\n", " ").replace('\r', "\n");
    let attrs = ["path", "domain", "expires", "max-age", "httponly", "secure", "samesite", "priority", "partitioned"];
    let mut jar: Vec<(String, String)> = Vec::new();
    for part in rx(r"[;\n]").unwrap().split(&text) {
        let seg = part.trim();
        if seg.is_empty() { continue; }
        let Some(eq) = seg.find('=') else { continue; };
        if eq == 0 { continue; }
        let name = seg[..eq].trim();
        let value = seg[eq + 1..].trim();
        if name.is_empty() || value.is_empty() { continue; }
        if rx(r"[=;,\s]").unwrap().is_match(name) || attrs.contains(&name.to_ascii_lowercase().as_str()) { continue; }
        if let Some(slot) = jar.iter_mut().find(|(k, _)| k == name) { slot.1 = value.to_string(); }
        else { jar.push((name.to_string(), value.to_string())); }
    }
    jar.into_iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ")
}

/// 对齐 `lib/services/follow_center/follow_catalog.dart::detectFollowVersionTag`
pub fn upstream_detect_follow_version_tag(label: &str) -> String {
    let text = label.trim();
    if text.is_empty() { return String::new(); }
    if text.contains("导演剪辑") || text.contains("导演版") { return "director".into(); }
    if text.contains("未删减") || text.contains("无删减") { return "uncut".into(); }
    if text.contains("加长版") || text.contains("延长版") { return "extended".into(); }
    if text.contains("电影版") || text.contains("剧场版") { return "theatrical".into(); }
    if text.contains("预告") || text.contains("花絮") { return "extra".into(); }
    String::new()
}

/// 对齐 `lib/services/matching/title_matching.dart::movieSearchTitle`
pub fn upstream_movie_search_title(value: &str) -> String {
    let mut title = half_width(value);
    title = rx(r"<[^>]*>").unwrap().replace_all(&title, "").into_owned().trim().to_string();
    if let Some(c) = rx(r"《([^》]+)》").unwrap().captures(&title) {
        let rest = &title[c.get(0).unwrap().end()..];
        let ep_suffix = r"(?:第\s*[0-9零〇一二三四五六七八九十百两兩]+\s*[集话話回]|(?:剧集|劇集)?更新(?:至|到)?\s*[0-9零〇一二三四五六七八九十百两兩]+|全\s*[0-9零〇一二三四五六七八九十百两兩]+\s*[集话話]|[0-9]+\s*[-~～至]\s*[0-9]+\s*[集话話]?).*$";
        if rx(ep_suffix).unwrap().is_match(rest) { title = c.get(1).unwrap().as_str().to_string(); }
    }
    let meta_val = r"(?i)^(?:[0-9]{4}|[0-9]*[kp]|hd|hd中字|1080p|2160p|4k|国语|國語|粤语|粵語|日语|日語|英语|英語|中字|中英双字|简体|繁体|超清|高清|蓝光|藍光|完整版|全集|完结|完結|无删减|無刪減|独播|獨播|抢先|搶先|杜比|hdr|内嵌字幕|內嵌字幕|3d|动漫|动画|国漫|日漫|电视剧|电影|综艺|纪录片|tv|ova)(?:[\s+/·-].*)?$";
    title = rx(r"[【\[（(]([^】\]）)]*)[】\]）)]").unwrap().replace_all(&title, |caps: &regex::Captures| {
        let inner = caps.get(1).map(|m| m.as_str().trim()).unwrap_or("");
        if rx(meta_val).unwrap().is_match(inner) { " ".to_string() } else { caps.get(0).unwrap().as_str().to_string() }
    }).into_owned();
    title = rx(r"(?i)\b(?:2160p|1440p|1080p|1080i|720p|576p|480p|4k|8k|uhd|hdr10\+?|hdr|hevc|x265|x264|av1|web-?dl|web-?rip|bluray|blu-?ray|remux|bdrip|hdtv)\b")
        .unwrap().replace_all(&title, " ").into_owned();
    title = rx(r"(?i)\bS\d{1,2}\s*E(?:P)?\d{1,4}\b|\bE(?:P)?\d{1,4}\b|\b\d{1,2}x\d{1,4}\b")
        .unwrap().replace_all(&title, " ").into_owned();
    title = rx("(?i)(?:第\\s*[0-9零〇一二三四五六七八九十百两兩]+\\s*[集话話回]|(?:剧集|劇集)?更新(?:至|到)?\\s*[0-9零〇一二三四五六七八九十百两兩]+|全\\s*[0-9零〇一二三四五六七八九十百两兩]+\\s*[集话話]|[0-9]+\\s*[-~～至]\\s*[0-9]+\\s*[集话話]?).*$")
        .unwrap().replace_all(&title, " ").into_owned();
    title = rx(r"(?i)(?:\bS\d{1,2}\s*E(?:P)?\d{1,4}\b|\bE(?:P)?\d{1,4}\b|\b\d{1,2}x\d{1,4}\b)\s*$")
        .unwrap().replace_all(&title, " ").into_owned();
    title = rx(r"(?:全集|完整版|无删减|無刪減|在线观看|在線觀看|一口气看完|一口氣看完).*$")
        .unwrap().replace_all(&title, " ").into_owned();
    title = rx(r"\s+").unwrap().replace_all(&title, " ").into_owned();
    title = rx(r"\s*\.\s*").unwrap().replace_all(&title, ".").into_owned();
    title = rx(r"\.{2,}").unwrap().replace_all(&title, ".").into_owned();
    title = title.trim().to_string();
    title = rx(r"^[\s《》「」『』:：-]+|[\s《》「」『』:：,，。._—-]+$")
        .unwrap().replace_all(&title, "").trim().to_string();
    if title.is_empty() { value.trim().to_string() } else { title }
}

/// 对齐 `lib/services/danmaku/danmaku_query.dart::formatCandidateLabel` 的标题部分
pub fn upstream_format_candidate_label(raw: &str) -> String {
    crate::services::subtitle_query::normalize_title(raw)
}

/// 对齐 `lib/services/matching/title_matching.dart::diceCoefficient`
pub fn upstream_dice_coefficient(a: &str, b: &str) -> f64 {
    let x: Vec<char> = a.chars().collect();
    let y: Vec<char> = b.chars().collect();
    if x.len() < 2 || y.len() < 2 { return 0.0; }
    let mut ca = std::collections::HashMap::<(char, char), usize>::new();
    let mut cb = std::collections::HashMap::<(char, char), usize>::new();
    for w in x.windows(2) { *ca.entry((w[0], w[1])).or_insert(0) += 1; }
    for w in y.windows(2) { *cb.entry((w[0], w[1])).or_insert(0) += 1; }
    let inter: usize = ca.iter().map(|(k, v)| (*v).min(cb.get(k).copied().unwrap_or(0))).sum();
    2.0 * inter as f64 / ((x.len() - 1) + (y.len() - 1)) as f64
}

fn compact_title(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase()
}

fn season_of(value: &str) -> Option<i64> {
    if let Some(c) = rx(r"第\s*([0-9零〇一二三四五六七八九十百两兩]+)\s*[季部]").unwrap().captures(value) {
        if let Some(n) = upstream_parse_chinese_number(c.get(1).unwrap().as_str()) { return Some(n); }
    }
    if let Some(c) = rx(r"(?i)(?:^|[^a-z0-9])s(?:eason)?\s*0*(\d{1,2})(?:[^0-9]|$)").unwrap().captures(value) {
        return c.get(1).unwrap().as_str().parse::<i64>().ok();
    }
    None
}

/// 对齐 `lib/services/matching/title_matching.dart::searchTitleScore`
pub fn upstream_search_title_score(query: &str, candidate: &str) -> i64 {
    let title = upstream_movie_search_title(query);
    let query_key = compact_title(&title);
    let raw_source = half_width(candidate);
    let raw = compact_title(candidate);
    let clean_title = upstream_movie_search_title(candidate);
    let clean = compact_title(&clean_title);
    if query_key.is_empty() || raw.is_empty() { return 0; }
    if raw == query_key { return 100; }
    let qs = season_of(&title);
    let cs = season_of(&raw_source);
    if qs.is_some() && cs.is_some() && qs != cs { return 0; }
    let low_title = title.to_ascii_lowercase();
    if rx(r"^[a-z]{1,3}$").unwrap().is_match(&low_title) {
        let boundary = format!(r"(?:^|[^a-z]){}(?:$|[^a-z])", regex::escape(&low_title));
        if !rx(&boundary).unwrap().is_match(&raw_source.to_ascii_lowercase()) { return 0; }
    }
    let clip = rx(r"解说|解說|速看|预告|預告|片段|首播|第\s*[0-9零一二三四五六七八九十百]+\s*[集话話]")
        .unwrap().is_match(&raw_source);
    let penalty = if clip { 15 } else { 0 };
    if !raw.contains(&query_key) && !clean.contains(&query_key) {
        let digit_end = |s: &str| rx(r"(?:^|\D)(\d+)$").unwrap().captures(s)
            .and_then(|c| c.get(1).map(|m| m.as_str().to_string()));
        let da = digit_end(&query_key);
        let db = digit_end(&clean);
        if da != db && (da.is_some() || db.is_some()) { return 0; }
        let sim = upstream_dice_coefficient(&query_key, &clean);
        if sim >= 0.75 {
            let score = (sim * 70.0).round() as i64 - penalty;
            return if score > 0 { score } else { 1 };
        }
        return 0;
    }
    let base = if clean == query_key { 90 } else if raw.starts_with(&query_key) { 75 } else { 60 };
    let score = base - penalty;
    if score > 0 { score } else { 1 }
}

/// 对齐 `lib/services/sync/profile_name_sync.dart::normalizeProfileUrlKey`
pub fn upstream_normalize_profile_url_key(raw: &str) -> String {
    let text = crate::services::app_http_rules::normalize_host_url(raw.trim());
    if text.is_empty() { return String::new(); }
    let Some(c) = rx(r"^([A-Za-z][A-Za-z0-9+.\-]*://)([^/?#]*)([^#]*)(?:#.*)?$").unwrap().captures(&text) else {
        return text;
    };
    let scheme = c.get(1).unwrap().as_str().to_ascii_lowercase();
    let authority = c.get(2).unwrap().as_str();
    let rest = c.get(3).unwrap().as_str();
    let (user_info, host_port) = match authority.rfind('@') {
        Some(at) => (authority[..=at].to_string(), &authority[at + 1..]),
        None => (String::new(), authority),
    };
    if host_port.is_empty() { return text; }
    let (host, port) = if !host_port.starts_with('[') {
        match host_port.rfind(':') {
            Some(colon) if host_port[colon + 1..].parse::<i64>().is_ok() =>
                (&host_port[..colon], host_port[colon..].to_string()),
            _ => (host_port, String::new()),
        }
    } else { (host_port, String::new()) };
    let host = host.to_ascii_lowercase();
    let scheme_name = scheme.trim_end_matches("://");
    let port = if (scheme_name == "http" && port == ":80") || (scheme_name == "https" && port == ":443") {
        String::new()
    } else { port };
    format!("{scheme}{user_info}{host}{port}{rest}")
}

/// 对齐 Dart 的 `raw.split(RegExp(r',\s*(?=[A-Za-z0-9_\-]+=)'))`；
/// Rust `regex` crate 不支持前瞻，用等价手工扫描替代。
fn split_set_cookie_header(raw: &str) -> Vec<String> {
    let chars: Vec<(usize, char)> = raw.char_indices().collect();
    let mut out = Vec::new();
    let mut last = 0usize;
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i].1 == ',' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].1.is_whitespace() { j += 1; }
            let mut k = j;
            while k < chars.len()
                && (chars[k].1.is_ascii_alphanumeric() || chars[k].1 == '_' || chars[k].1 == '-')
            {
                k += 1;
            }
            if k > j && k < chars.len() && chars[k].1 == '=' {
                out.push(raw[last..chars[i].0].to_string());
                last = if j < chars.len() { chars[j].0 } else { raw.len() };
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out.push(raw[last..].to_string());
    out
}

/// 对齐 `lib/core/net/app_http.dart::parseSetCookieHeader`
pub fn upstream_parse_set_cookie_header(raw: &str) -> String {
    let mut out = Vec::new();
    for line in split_set_cookie_header(raw) {
        let seg = line.split(';').next().unwrap_or("").trim();
        if seg.is_empty() || !seg.contains('=') || lower(seg).starts_with("expires=") {
            continue;
        }
        out.push(seg.to_string());
    }
    out.join("; ")
}
fn dispatch(name: &str, a: &[&str]) -> Option<String> {
    let s0 = || a.first().copied().unwrap_or("").to_string();
    let s1 = || a.get(1).copied().unwrap_or("").to_string();
    let n0 = || a.first().and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    let n1 = || a.get(1).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    let opt_str = |v: Option<String>| v.unwrap_or_default();
    match name {
        // 标题 / 剧集归一化（对齐 subtitle/normalize_query.dart、matching/title_matching.dart、artwork/artwork_service.dart）
        "normalizeTitle" => Some(crate::services::subtitle_query::normalize_title(&s0())),
        "canonicalEpisodeToken" => {
            let raw = s0();
            if crate::services::download_identity::is_trusted_episode_token(&raw) {
                Some(crate::services::download_identity::canonical_episode_token(&raw))
            } else {
                Some(String::new())
            }
        }
        "episodeSignature" => Some(crate::services::auto_line_switch::episode_signature(&s0())),
        "epOf" => Some(crate::services::subtitle_pick_entry::ep_of(&s0())),
        "extractEp" => Some(crate::services::subtitle::extract_ep(&s0())),
        "episodeFieldFromName" => Some(upstream_episode_field_from_name(&s0())),
        "titleSignature" => Some(crate::services::auto_line_switch::title_signature(&s0())),
        "ArtworkService.episodeNumber" => Some(upstream_artwork_episode_number(&s0()).to_string()),
        "ArtworkService.seasonHintOf" => Some(upstream_artwork_season_hint_of(&s0()).unwrap_or(-1).to_string()),
        "ArtworkService.dramaTitle" => Some(upstream_artwork_drama_title(&s0())),
        "ArtworkService.cleanMetadataTitle" => Some(upstream_artwork_clean_metadata_title(&s0())),
        "ArtworkService.so360SeasonNo" => Some(crate::services::artwork_probe_rules::so360_season_no(&s0()).to_string()),
        "formatCandidateLabel" => Some(upstream_format_candidate_label(&s0())),
        "detectFollowVersionTag" => Some(upstream_detect_follow_version_tag(&s0())),
        "parseChineseNumber" => Some(upstream_parse_chinese_number(&s0()).unwrap_or(-1).to_string()),
        "movieSearchTitle" => Some(upstream_movie_search_title(&s0())),
        "searchTitleScore" => Some(upstream_search_title_score(&s0(), &s1()).to_string()),
        "diceCoefficient" => Some(upstream_dice_coefficient(&s0(), &s1()).to_string()),
        // URL / 主机 / 路径 / Cookie
        "normalizeProfileUrlKey" => Some(upstream_normalize_profile_url_key(&s0())),
        "normalizeHostUrl" => Some(crate::services::app_http_rules::normalize_host_url(&s0())),
        "normalizeEndpointBase" => Some(upstream_normalize_endpoint_base(&s0())),
        "normalizeLanBase" => Some(crate::services::lan_sync::normalize_lan_base(&s0()).unwrap_or_default()),
        "normalizeDriveCookieInput" => Some(upstream_normalize_drive_cookie_input(&s0())),
        "davParentPath" => Some(crate::services::webdav::dav_parent_path(&s0())),
        "davSizeLabel" => Some(crate::services::webdav::dav_size_label(n0())),
        "bundleAssetKeyOf" => Some(opt_str(crate::services::js_asset_key::bundle_asset_key_of(&s0()))),
        "AppState.catJsMd5TargetForTest" => Some(upstream_cat_js_md5_target(&s0())),
        "parseSetCookieHeader" => Some(upstream_parse_set_cookie_header(&s0())),
        "ghProxyUrl" => Some(crate::services::update_download::gh_proxy_url(&s0())),
        "mediaServerItemIdFromUrl" => Some(crate::services::media_server_item_identity::media_server_item_id_from_url(&s0())),
        "stripDavBase" => Some(crate::services::dav_rules::strip_dav_base(&s0(), &s1())),
        "hrefToPath" => Some(crate::services::dav_rules::href_to_path(&s0(), &s1())),
        // 字幕 / 时长 / 进度 / 播放器
        "vttFileNameForVideo" => Some(crate::services::local_vtt_index::vtt_file_name_for_video(&s0())),
        "sanitizeVttImagePath" => Some(opt_str(crate::services::local_vtt_index::sanitize_vtt_image_path(&s0()))),
        "SleepTimer.formatDuration" => Some(crate::services::sleep_timer_sheet::format_duration(n0())),
        "formatFollowDuration" => Some(crate::services::follow_group_rules::format_follow_duration(n0())),
        "followProgressPercent" => Some(crate::services::follow_group_rules::follow_progress_percent(n0(), n1()).to_string()),
        "holdToSpeedRateLabel" => Some(crate::services::player_defaults::hold_to_speed_rate_label(
            a.first().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0))),
        "externalPlayerKind" => Some(crate::services::external_players::external_player_kind(&s0())),
        "bossKeyLabel" => Some(upstream_boss_key_label(&s0())),
        "normalizeBossKey" => Some(upstream_normalize_boss_key(&s0())),
        "castNameFromToken" => Some(opt_str(crate::services::discover_vocab::cast_name_from_token(&s0()))),
        "parseTzOffset" => Some(crate::services::epg::parse_tz_offset(&s0()).unwrap_or(0).to_string()),
        "LocalRelay.clampRange" => Some(opt_str(crate::services::local_relay_io_ext::clamp_range(
            Some(&s0()), a.get(1).and_then(|v| v.parse::<i64>().ok())))),
        _ => None,
    }
}

fn b(q: &Value, key: &str) -> bool {
    q.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
}

fn s<'a>(q: &'a Value, key: &str) -> &'a str {
    q.get(key).and_then(|v| v.as_str()).unwrap_or("")
}

fn num(q: &Value, key: &str, default: usize) -> usize {
    q.get(key).and_then(|v| v.as_u64()).map(|v| v as usize).unwrap_or(default)
}

fn hit(q: &Value, text: &str) -> bool {
    let needle = s(q, "q").to_lowercase();
    needle.is_empty()
        || text.to_lowercase().contains(&needle)
}

fn paginate(rows: Vec<Value>, q: &Value) -> Value {
    let offset = num(q, "offset", 0);
    let limit = num(q, "limit", 100).min(500);
    let total = rows.len();
    let page = rows.into_iter().skip(offset).take(limit).collect::<Vec<Value>>();
    json!({"total": total, "offset": offset, "limit": limit, "rows": page})
}

/// 逐条在线核对上游可执行纯函数断言与桌面端真实 Rust 函数。
pub fn verify_all() -> Value {
    let mut mapped = 0usize;
    let mut passed = 0usize;
    let mut failed = Vec::new();
    let mut catalog = 0usize;
    for (file, line, fn_name, args_raw, args, expected, clean) in UPSTREAM_EXECUTABLE_ASSERTIONS {
        if !*clean { catalog += 1; continue; }
        match dispatch(fn_name, args) {
            None => catalog += 1,
            Some(actual) => {
                mapped += 1;
                if &actual == *expected {
                    passed += 1;
                } else {
                    failed.push(json!({
                        "file": file, "line": line, "fn": fn_name,
                        "args": args_raw, "expected": expected, "actual": actual
                    }));
                }
            }
        }
    }
    json!({
        "upstreamHead": UPSTREAM_HEAD,
        "executableAssertionCount": EXECUTABLE_ASSERTION_COUNT,
        "mapped": mapped,
        "passed": passed,
        "failedCount": failed.len(),
        "catalogOnly": catalog,
        "failures": failed
    })
}

pub fn handle(q: &Value) -> Value {
    let op = s(q, "op");
    match op {
        "verify" => verify_all(),
        "audit" => json!({
            "upstreamHead": UPSTREAM_HEAD,
            "executableAssertionCount": EXECUTABLE_ASSERTION_COUNT,
            "pureCallCount": PURE_CALL_COUNT,
            "verify": verify_all(),
            "version": "3.60.0"
        }),
        "functions" => {
            let mut counts: std::collections::BTreeMap<&str, (usize, usize, usize)> = std::collections::BTreeMap::new();
            for (_f, _l, fn_name, _a, args, _e, clean) in UPSTREAM_EXECUTABLE_ASSERTIONS {
                let entry = counts.entry(fn_name).or_insert((0, 0, 0));
                entry.0 += 1;
                if *clean && dispatch(fn_name, args).is_some() { entry.1 += 1; } else { entry.2 += 1; }
            }
            let mut rows: Vec<Value> = counts.into_iter().map(|(k, (total, mapped, catalog))| json!({
                "fn": k, "total": total, "mapped": mapped, "catalog": catalog
            })).collect();
            rows.retain(|r| hit(q, &format!("{}", r["fn"])));
            paginate(rows, q)
        }
        _ => {
            let only_mapped = b(q, "mappedOnly");
            let only_uncovered = b(q, "uncoveredOnly");
            let mut rows: Vec<Value> = Vec::new();
            for (file, line, fn_name, args_raw, args, expected, clean) in UPSTREAM_EXECUTABLE_ASSERTIONS {
                let actual = if *clean { dispatch(fn_name, args) } else { None };
                let mapped = actual.is_some();
                if only_mapped && !mapped { continue; }
                if only_uncovered && mapped { continue; }
                let text = format!("{file} {fn_name} {args_raw} {expected}");
                if !hit(q, &text) { continue; }
                rows.push(json!({
                    "file": file, "line": line, "fn": fn_name,
                    "args": args_raw, "expected": expected,
                    "mapped": mapped, "actual": actual.clone().unwrap_or_default(),
                    "passed": actual.as_deref() == Some(*expected)
                }));
            }
            paginate(rows, q)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upstream_executable_assertions_zero_deviation() {
        let v = verify_all();
        assert_eq!(v["executableAssertionCount"], 677);
        assert!(v["mapped"].as_u64().unwrap_or(0) >= 200, "mapped too low: {}", v["mapped"]);
        assert_eq!(v["failedCount"], 0, "deviations: {}", v["failures"]);
    }

    #[test]
    fn handle_ops_and_pagination() {
        let res = handle(&json!({"op": "assertions", "limit": 5}));
        assert!(res["total"].as_u64().unwrap_or(0) > 0);
        assert_eq!(res["rows"].as_array().unwrap().len(), 5);
        let f = handle(&json!({"op": "functions", "limit": 500}));
        assert!(f["total"].as_u64().unwrap_or(0) > 100);
        assert_eq!(handle(&json!({"op": "audit"}))["version"], "3.60.0");
    }
}
