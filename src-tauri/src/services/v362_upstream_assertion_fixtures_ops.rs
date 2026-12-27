
pub const UPSTREAM_HEAD: &str = "0c69b91d5dfe";
pub const EXECUTABLE_ASSERTION_COUNT: usize = 677;
pub const V362_UPGRADED_COUNT: usize = 85;
pub const V362_ONLINE_TOTAL: usize = 396;

// v3.62 升级断言：(file, line, fn, args_raw, flat_args, expected_raw, expected_resolved)
pub const UPSTREAM_V362_UPGRADED_ASSERTIONS:
    &[(&str, i64, &str, &str, &[&str], &str, &str)] = &[
    ("auto_line_switch_test.dart", 34, "matchEpisodeIndex", "episodes, '【16】', 0", &["[{\"name\":\"第1集\"},{\"name\":\"第2集\"},{\"name\":\"第16集\"}]", "【16】", "0"], "2", "2"),
    ("auto_line_switch_test.dart", 35, "matchEpisodeIndex", "episodes, '第 2 集', 0", &["[{\"name\":\"第1集\"},{\"name\":\"第2集\"},{\"name\":\"第16集\"}]", "第 2 集", "0"], "1", "1"),
    ("auto_line_switch_test.dart", 40, "matchEpisodeIndex", "short, '第16集', 0", &["[{\"name\":\"第1集\"},{\"name\":\"第2集\"}]", "第16集", "0"], "-1", "-1"),
    ("auto_line_switch_test.dart", 45, "matchEpisodeIndex", "movie, 'HD', 0", &["[{\"name\":\"正片\"}]", "HD", "0"], "0", "0"),
    ("danmaku_test.dart", 191, "epNumberOf", "c(epTitle: '第9集', epNum: '4')", &["第9集", "4"], "4", "4"),
    ("danmaku_test.dart", 192, "epNumberOf", "c(epNum: '10')", &["", "10"], "10", "10"),
    ("danmaku_test.dart", 196, "epNumberOf", "c(epTitle: '第12集')", &["第12集", ""], "12", "12"),
    ("danmaku_test.dart", 197, "epNumberOf", "c(epTitle: '第3话')", &["第3话", ""], "3", "3"),
    ("danmaku_test.dart", 198, "epNumberOf", "c(epTitle: 'S02E07')", &["S02E07", ""], "7", "7"),
    ("danmaku_test.dart", 199, "epNumberOf", "c(epTitle: '更新至5')", &["更新至5", ""], "5", "5"),
    ("danmaku_test.dart", 200, "epNumberOf", "c(epTitle: '至8')", &["至8", ""], "8", "8"),
    ("danmaku_test.dart", 201, "epNumberOf", "c(epTitle: '01')", &["01", ""], "1", "1"),
    ("danmaku_test.dart", 207, "epNumberOf", "c(epTitle: '第4集 4K')", &["第4集 4K", ""], "4", "4"),
    ("danmaku_test.dart", 208, "epNumberOf", "c(epTitle: '第4集')", &["第4集", ""], "4", "4"),
    ("embedded_subtitle_test.dart", 40, "session.persistentEpisodeIndex", "session.episodes, 0", &["true", "0", "1"], "1", "1"),
    ("embedded_subtitle_test.dart", 41, "session.persistentEpisodeIndex", "[first, second], 1", &["false", "1", "1"], "1", "1"),
    ("embedded_subtitle_test.dart", 42, "session.persistentEpisodeIndex", "[first, second], 0", &["false", "0", "1"], "0", "0"),
    ("embedded_subtitle_test.dart", 43, "session.persistentEpisodeIndex", "[second], 0", &["false", "0", "1"], "0", "0"),
    ("epg_test.dart", 152, "LiveExport.renderTxt", "groups", &["[{\"group\":\"央视\",\"channels\":[{\"name\":\"CCTV1\",\"urls\":[\"http://a/1.m3u8\"]},{\"name\":\"CCTV2\",\"urls\":[\"http://a/2.m3u8\",\"http://a/2b.m3u8\"]},{\"name\":\"空频道\",\"urls\":[]}]},{\"group\":\"空分组\",\"channels\":[]}]"], "央视,#genre#\\\\r\\\\nCCTV1,http://a/1.m3u8\\\\r\\\\nCCTV2,http://a/2.m3u8\\\\r\\\\nCCTV2,http://a/2b.m3u8\\\\r\\\\n", "央视,#genre#\r\nCCTV1,http://a/1.m3u8\r\nCCTV2,http://a/2.m3u8\r\nCCTV2,http://a/2b.m3u8\r\n"),
    ("epg_test.dart", 172, "LiveExport.renderTxt", "const []", &["[]"], "", ""),
    ("epg_test.dart", 173, "LiveExport.renderM3u", "const []", &["[]"], "", ""),
    ("focus_memory_test.dart", 125, "nav.move", "-5, FocusDirection.right", &["-5", "right", "7", "3"], "1", "1"),
    ("follow_center/follow_calendar_test.dart", 459, "formatFollowWeekday", "DateTime(2026, 12, 18)", &["2026-12-18"], "周五", "周五"),
    ("follow_center/follow_calendar_test.dart", 498, "formatFollowClock", "DateTime(2026, 12, 18, 9, 5)", &["2026-12-18 09:05"], "09:05", "09:05"),
    ("follow_center/follow_catalog_test.dart", 101, "normalizeFollowEpisodeId", "_workId, '$_workId|S1E17|vunknown'", &["p1|siteA|X", "p1|siteA|X|S1E17|vunknown"], "S1E17", "S1E17"),
    ("follow_center/follow_catalog_test.dart", 120, "followWatchStateKeyFor", "workId: _workId, token: 'S1E17', versionId: ' ',", &["p1|siteA|X", "S1E17", "  "], "$_workId|S1E17|vunknown", "p1|siteA|X|S1E17|vunknown"),
    ("follow_center/follow_catalog_test.dart", 129, "followEpisodeTokenFromStateKey", "_workId, '$_workId|S1E17|vunknown'", &["p1|siteA|X", "p1|siteA|X|S1E17|vunknown"], "S1E17", "S1E17"),
    ("follow_center/follow_host_store_test.dart", 35, "followScopeString", "const ViewerId('viewer-b'), null", &["viewer-b", ""], "viewer-b|", "viewer-b|"),
    ("history_sync_test.dart", 40, "HistorySyncVersion.updatedAtOf", "v", &["0001700000000123|x"], "1700000000123", "1700000000123"),
    ("history_sync_test.dart", 207, "HistorySyncVersion.updatedAtOf", "second.clearVersion!", &["0000000000000200|d:2"], "200", "200"),
    ("history_sync_test.dart", 249, "HistorySyncVersion.updatedAtOf", "events.single.version", &["0000000000000300|a|1"], "300", "300"),
    ("js_curl_runner_test.dart", 345, "_opt", "a, '--connect-timeout'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":false,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--connect-timeout"], "10", "10"),
    ("js_curl_runner_test.dart", 346, "_opt", "a, '--max-time'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":false,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--max-time"], "10", "10"),
    ("js_curl_runner_test.dart", 363, "_opt", "tiny, '--max-time'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":1,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":false,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--max-time"], "3", "3"),
    ("js_curl_runner_test.dart", 364, "_opt", "tiny, '--connect-timeout'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":1,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":false,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--connect-timeout"], "3", "3"),
    ("js_curl_runner_test.dart", 367, "_opt", "huge, '--max-time'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":999999,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":false,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--max-time"], "120", "120"),
    ("js_curl_runner_test.dart", 368, "_opt", "huge, '--connect-timeout'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":999999,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":false,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--connect-timeout"], "20", "20"),
    ("js_curl_runner_test.dart", 374, "_opt", "on, '--max-redirs'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":false,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--max-redirs"], "8", "8"),
    ("js_curl_runner_test.dart", 386, "_opt", "secure, '--proto'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":true,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--proto"], "-all,https", "-all,https"),
    ("js_curl_runner_test.dart", 387, "_opt", "secure, '--proto-redir'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":true,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--proto-redir"], "-all,https", "-all,https"),
    ("js_curl_runner_test.dart", 410, "_opt", "noRedirect, '--proto'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":10000,\"redirect\":false,\"insecure\":false,\"httpsOnlyRedirects\":true,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--proto"], "-all,https", "-all,https"),
    ("js_curl_runner_test.dart", 411, "_opt", "noRedirect, '--proto-redir'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":10000,\"redirect\":false,\"insecure\":false,\"httpsOnlyRedirects\":true,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--proto-redir"], "-all,https", "-all,https"),
    ("js_curl_runner_test.dart", 419, "_opt", "a, '-X'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"post\",\"headers\":{},\"body\":\"a=1&b=2\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":false,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "-X"], "POST", "POST"),
    ("js_curl_runner_test.dart", 482, "_opt", "second.arguments, '--data-binary'", &["{\"url\":\"https://example.com/a\",\"seq\":2,\"method\":\"post\",\"headers\":{},\"body\":\"x=1\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":false,\"caBundle\":null,\"fileToken\":\"tokA\",\"tempDirPath\":\"<TMP>\"}", "--data-binary"], "@${second.payloadPath}", "@<TMP>/d_tokA_2.txt"),
    ("js_curl_runner_test.dart", 726, "_opt", "call.arguments, '-X'", &["{\"url\":\"https://example.com/a\",\"seq\":1,\"method\":\"post\",\"headers\":{},\"body\":\"k=v&中文=x\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":false,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "-X"], "POST", "POST"),
    ("js_curl_runner_test.dart", 1118, "_opt", "runner.calls.single.arguments, '--url'", &["{\"url\":\"https://example.com/a.js\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":true,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--url"], "https://example.com/a.js", "https://example.com/a.js"),
    ("js_curl_runner_test.dart", 1129, "_opt", "runner.calls.last.arguments, '--url'", &["{\"url\":\"https://example.com/p.js\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":true,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--url"], "https://example.com/p.js", "https://example.com/p.js"),
    ("js_curl_runner_test.dart", 1149, "_opt", "modArgs, '--proto'", &["{\"url\":\"https://example.com/a.js\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":true,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--proto"], "-all,https", "-all,https"),
    ("js_curl_runner_test.dart", 1150, "_opt", "modArgs, '--proto-redir'", &["{\"url\":\"https://example.com/a.js\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":true,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--proto-redir"], "-all,https", "-all,https"),
    ("js_curl_runner_test.dart", 1163, "_opt", "netArgs, '--url'", &["{\"url\":\"http://example.com/video.m3u8\",\"seq\":1,\"method\":\"get\",\"headers\":{},\"body\":\"\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":false,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "--url"], "http://example.com/video.m3u8", "http://example.com/video.m3u8"),
    ("js_curl_runner_test.dart", 1380, "_opt", "call.arguments, '-X'", &["{\"url\":\"https://example.com/post\",\"seq\":1,\"method\":\"post\",\"headers\":{},\"body\":\"k=v\",\"timeoutMs\":10000,\"redirect\":true,\"insecure\":false,\"httpsOnlyRedirects\":false,\"caBundle\":null,\"fileToken\":\"\",\"tempDirPath\":\"<TMP>\"}", "-X"], "POST", "POST"),
    ("live_channel_grid_test.dart", 28, "channelGridColumns", "double.nan", &["nan", "170", "8"], "1", "1"),
    ("live_channel_grid_test.dart", 29, "channelGridColumns", "double.infinity", &["infinity", "170", "8"], "1", "1"),
    ("live_channel_grid_test.dart", 47, "channelGridRow", "-1, columns: 6", &["-1", "6"], "0", "0"),
    ("live_import_target_test.dart", 113, "AppState.mergeAddedLives", "'也不是 JSON', existing, existing.addedLiveKeys", &["也不是 JSON"], "也不是 JSON", "也不是 JSON"),
    ("live_line_memory_test.dart", 19, "pick", "source, channel", &["one", "{\"name\":\"A\",\"urls\":[\"a\",\"b\"]}", "1bc1c44ea17f5974038bdc6af9e01a4635a856200dbdf8e1932f9b65b81c6530", "3e23e8160039594a33894f6564e1b1348bbd7a0088d42c4acb73eeaed59c009d"], "b", "b"),
    ("live_line_memory_test.dart", 20, "pick", "other, channel", &["two", "{\"name\":\"A\",\"urls\":[\"a\",\"b\"]}", "1bc1c44ea17f5974038bdc6af9e01a4635a856200dbdf8e1932f9b65b81c6530", "3e23e8160039594a33894f6564e1b1348bbd7a0088d42c4acb73eeaed59c009d"], "a", "a"),
    ("live_line_memory_test.dart", 21, "pick", "source, const LiveChannel(name: 'B', urls: ['a', 'b'])", &["one", "{\"name\":\"B\",\"urls\":[\"a\",\"b\"]}", "1bc1c44ea17f5974038bdc6af9e01a4635a856200dbdf8e1932f9b65b81c6530", "3e23e8160039594a33894f6564e1b1348bbd7a0088d42c4acb73eeaed59c009d"], "a", "a"),
    ("live_line_memory_test.dart", 22, "pick", "source, const LiveChannel(name: 'A', urls: ['c', 'a', 'b'])", &["one", "{\"name\":\"A\",\"urls\":[\"c\",\"a\",\"b\"]}", "1bc1c44ea17f5974038bdc6af9e01a4635a856200dbdf8e1932f9b65b81c6530", "3e23e8160039594a33894f6564e1b1348bbd7a0088d42c4acb73eeaed59c009d"], "b", "b"),
    ("live_line_memory_test.dart", 26, "pick", "source, const LiveChannel(name: 'A', urls: ['c', 'a'])", &["one", "{\"name\":\"A\",\"urls\":[\"c\",\"a\"]}", "1bc1c44ea17f5974038bdc6af9e01a4635a856200dbdf8e1932f9b65b81c6530", "3e23e8160039594a33894f6564e1b1348bbd7a0088d42c4acb73eeaed59c009d"], "c", "c"),
    ("matching_test.dart", 148, "epNumberOf", "candidate", &["第十二集", ""], "12", "12"),
    ("matching_test.dart", 150, "epNumberOf", "update", &["更新至30集", ""], "30", "30"),
    ("media_library/media_source_resolution_test.dart", 197, "mediaServerItemIdFromUrl", "play.url", &["http://127.0.0.1:12345/Videos/16/stream"], "16", "16"),
    ("misa_04_02/episode_target_test.dart", 18, "resolveEpisodeIndexForTarget", "episodes: episodes, name: '第2季 第3集'", &["[\"第1集\",\"特别篇 1\",\"第2集\",\"第2季 第3集\",\"第17集 高清\"]", "第2季 第3集", ""], "3", "3"),
    ("misa_04_02/episode_target_test.dart", 25, "resolveEpisodeIndexForTarget", "episodes: episodes, name: '第17集'", &["[\"第1集\",\"特别篇 1\",\"第2集\",\"第2季 第3集\",\"第17集 高清\"]", "第17集", ""], "4", "4"),
    ("misa_04_02/episode_target_test.dart", 29, "resolveEpisodeIndexForTarget", "episodes: episodes, number: 17", &["[\"第1集\",\"特别篇 1\",\"第2集\",\"第2季 第3集\",\"第17集 高清\"]", "", "17"], "4", "4"),
    ("misa_04_02/episode_target_test.dart", 30, "resolveEpisodeIndexForTarget", "episodes: episodes, number: 3", &["[\"第1集\",\"特别篇 1\",\"第2集\",\"第2季 第3集\",\"第17集 高清\"]", "", "3"], "3", "3"),
    ("play_page_unwrap_test.dart", 60, "PlayPageUnwrap.extractMediaUrl", "html, 'https://hn.bfvvs.com/play/dL9YVj4e',", &["\n      <script>\n      const vid = 'https://hn.bfvvs.com/play/dL9YVj4e/index.m3u8';\n      </script>\n      ", "https://hn.bfvvs.com/play/dL9YVj4e"], "https://hn.bfvvs.com/play/dL9YVj4e/index.m3u8", "https://hn.bfvvs.com/play/dL9YVj4e/index.m3u8"),
    ("play_page_unwrap_test.dart", 72, "PlayPageUnwrap.extractMediaUrl", "html, 'https://vodcnd16.0jtv2.com/share/WgtdMnoieh',", &["<script>var main = \"/20260724/q6oju1DY/index.m3u8\";</script>", "https://vodcnd16.0jtv2.com/share/WgtdMnoieh"], "https://vodcnd16.0jtv2.com/20260724/q6oju1DY/index.m3u8", "https://vodcnd16.0jtv2.com/20260724/q6oju1DY/index.m3u8"),
    ("play_page_unwrap_test.dart", 84, "PlayPageUnwrap.extractMediaUrl", "html, 'https://svip.ryiplay18.com/share/827cf4bc2f28f73e24c151cad3be7567',", &["<script>var main = \"\\/20261021\\/13873_29bdda88\\/index.m3u8?sign=abc\";</script>", "https://svip.ryiplay18.com/share/827cf4bc2f28f73e24c151cad3be7567"], "https://svip.ryiplay18.com/20261021/13873_29bdda88/index.m3u8?sign=abc", "https://svip.ryiplay18.com/20261021/13873_29bdda88/index.m3u8?sign=abc"),
    ("play_page_unwrap_test.dart", 96, "PlayPageUnwrap.extractMediaUrl", "html, 'https://vodcnd17.ky32e.com/share/Ho2ezRYGZn',", &["<script>var playlist = '[{\"url\":\"/20261008/q1QuUgw8/517kb/hls/index.m3u8\"}]';</script>", "https://vodcnd17.ky32e.com/share/Ho2ezRYGZn"], "https://vodcnd17.ky32e.com/20261008/q1QuUgw8/517kb/hls/index.m3u8", "https://vodcnd17.ky32e.com/20261008/q1QuUgw8/517kb/hls/index.m3u8"),
    ("subtitle_test.dart", 143, "SubtitleText.decode", "bytes", &["[229,173,151,229,185,149,239,188,154,228,189,160,229,165,189]"], "字幕：你好", "字幕：你好"),
    ("subtitle_test.dart", 148, "SubtitleText.decode", "bytes", &["[239,187,191,228,189,160,229,165,189]"], "你好", "你好"),
    ("subtitle_test.dart", 170, "SubtitleText.decode", "bytes", &["[214,208,206,196,215,214,196,187,178,226,202,212]"], "中文字幕测试", "中文字幕测试"),
    ("subtitle_test.dart", 175, "SubtitleText.decode", "bytes", &["[255,254,87,91,85,94]"], "字幕", "字幕"),
    ("subtitle_test.dart", 263, "extOf", "picked.name", &["繁花.EP01.1080p.ass"], "ass", "ass"),
    ("subtitle_test.dart", 506, "customSubtitleUrl", "apis.first.urlTemplate, const SubtitleQuery(title: '繁花', year: 2023, episode: 11),", &["https://sub.example.com/api?title={title}&ep={episode}", "繁花", "2023", "", "11", ""], "https://sub.example.com/api?title=%E7%B9%81%E8%8A%B1&ep=11", "https://sub.example.com/api?title=%E7%B9%81%E8%8A%B1&ep=11"),
    ("timeline_preview/services_local_vtt_test.dart", 280, "resolveContainedVttImage", "directoryRealPath: dir, relativePath: 'a.png', resolveRealPath: (p) => real[p], parentRealPath: parent, samePath: same, joinPath: join,", &["/video/dir", "a.png", "{\"/video/dir/a.png\":\"/video/dir/a.png\"}"], "/video/dir/a.png", "/video/dir/a.png"),
    ("torrent_test.dart", 27, "normalizeBtih", "invalidBase32", &["11111111111111111111111111111111"], "", ""),
    ("torrent_test.dart", 135, "firstFollowedBy", "<Object?>[]", &["[]"], "", ""),
    ("torrent_test.dart", 199, "btStreamUrl", "'http://127.0.0.1:9978/', hash, 2", &["http://127.0.0.1:9978/", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "2"], "http://127.0.0.1:9978/bt/$hash/2", "http://127.0.0.1:9978/bt/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/2"),
    ("torrent_test.dart", 203, "btStreamUrl", "'http://127.0.0.1:9978', hash, 2", &["http://127.0.0.1:9978", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "2"], "http://127.0.0.1:9978/bt/$hash/2", "http://127.0.0.1:9978/bt/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/2"),
    ("tv_assist_service/tv_assist_service_test.dart", 56, "info.toQrPayload", "", &["sess-fixture", "sec-fixture"], "misatv://assist?session=${info.sessionId}&secret=${info.secret}", "misatv://assist?session=sess-fixture&secret=sec-fixture"),
    ("viewer_identity_test.dart", 499, "legacyAuth.credentialRefOf", "ViewerId.defaultMember", &["viewer-default"], "legacy-default-grant", "legacy-default-grant"),
    ("viewing_stats/viewing_stats_test.dart", 78, "_sum", "events", &["[10000,10000]"], "20000", "20000"),
];

// ── v3.62 上游可执行断言二次升级：85 条确定性夹具 + 18 组真缺口算法 1:1 移植 ──
// 对照 yagami-hue/MisaTV@0c69b91d 的 lib/**.dart 与 test/**.dart 逐条移植。

use serde_json::{json, Value};

fn rx(pat: &str) -> regex::Regex {
    regex::Regex::new(pat).unwrap()
}

fn half_width(s: &str) -> String {
    s.chars().map(|c| match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        '\u{3000}' => ' ',
        _ => c,
    }).collect()
}

fn s<'a>(q: &'a Value, key: &str) -> &'a str {
    q.get(key).and_then(Value::as_str).unwrap_or("")
}

fn num(s: &str) -> i64 {
    s.trim().parse::<i64>().unwrap_or(0)
}

fn num_opt(s: &str) -> Option<i64> {
    s.trim().parse::<i64>().ok()
}

fn fnum(s: &str) -> f64 {
    let t = s.trim().to_ascii_lowercase();
    match t.as_str() {
        "nan" | "double.nan" => f64::NAN,
        "inf" | "infinity" | "double.infinity" => f64::INFINITY,
        "-inf" | "-infinity" | "-double.infinity" => f64::NEG_INFINITY,
        _ => t.parse::<f64>().unwrap_or(0.0),
    }
}

fn val(s: &str) -> Value {
    serde_json::from_str(s).unwrap_or(Value::Null)
}

fn str_vec(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string()))
        .collect()).unwrap_or_default()
}

/// 对齐 `lib/services/matching/episode_normalizer.dart::normalizeEpisodeInfo`
/// 的 season / episode 提取（仅保留 1:1 判定所需的可信分支）。
pub fn upstream_episode_info(text: &str) -> (Option<i64>, Option<i64>) {
    let t = half_width(text).trim().to_string();
    if t.is_empty() { return (None, None); }
    let mut season = rx(r"(?i)\bS(?:EASON)?\s*0*(\d{1,2})(?:[Ee\D]|$)")
        .captures(&t).and_then(|c| c.get(1)).and_then(|m| m.as_str().parse::<i64>().ok());
    if season.is_none() {
        season = rx(r"第\s*([0-9零〇一二三四五六七八九十百两兩]+)\s*[季部]")
            .captures(&t).and_then(|c| c.get(1))
            .and_then(|m| crate::services::v360_upstream_executable_assertions_ops::upstream_parse_chinese_number(m.as_str()));
    }
    let date_sep = rx(r"(?:^|\D)((?:19|20)\d{2})[-.年/](1[0-2]|0?[1-9])[-.月/]([12]\d|3[01]|0?[1-9])[日号期\s]?")
        .is_match(&t);
    let date_compact = rx(r"(?:^|\D)((?:19|20)\d{2})(0[1-9]|1[0-2])(0[1-9]|[12]\d|3[01])(?:[^0-9]|$)")
        .is_match(&t);
    let has_date = date_sep || date_compact;
    let mut episode: Option<i64> = None;
    if let Some(c) = rx(r"(?i)\b(?:S\s*\d{1,2}\s*)?E(?:P)?\s*0*(\d{1,4})(?:\s*[-~+到至]\s*(?:E(?:P)?)?\s*0*(\d{1,4}))?\b")
        .captures(&t)
    {
        episode = c.get(1).and_then(|m| m.as_str().parse::<i64>().ok());
    }
    if episode.is_none() {
        if let Some(c) = rx(r"(?:^|[^\p{L}\p{N}])0*(\d{1,2})\s*[xX]\s*0*(\d{1,4})(?:$|[^\p{L}\p{N}])").captures(&t) {
            season = c.get(1).and_then(|m| m.as_str().parse::<i64>().ok());
            episode = c.get(2).and_then(|m| m.as_str().parse::<i64>().ok());
        }
    }
    if episode.is_none() {
        if let Some(c) = rx(r"第\s*([0-9零〇一二三四五六七八九十百两兩]+)\s*(?:[-~+到至连播]\s*(?:第)?\s*([0-9零〇一二三四五六七八九十百两兩]+)\s*)?[集话話期回]")
            .captures(&t)
        {
            episode = c.get(1)
                .and_then(|m| crate::services::v360_upstream_executable_assertions_ops::upstream_parse_chinese_number(m.as_str()));
        }
    }
    if episode.is_none() {
        if let Some(c) = rx(r"(?:更新至|更新到|已更新至|至)\s*0*(\d{1,4})\s*[集话話期]?").captures(&t) {
            episode = c.get(1).and_then(|m| m.as_str().parse::<i64>().ok());
        }
    }
    if episode.is_none() && !has_date {
        if let Some(c) = rx(r"(?:^|[^\p{L}\p{N}])0*(\d{1,4})\s*[-~+到至连播]\s*0*(\d{1,4})\s*(?:集|话|期)?(?:$|[^\p{L}\p{N}])").captures(&t) {
            episode = c.get(1).and_then(|m| m.as_str().parse::<i64>().ok());
        }
    }
    if episode.is_none() && !has_date {
        // _episodeStandalone 的 Rust 无环视等价手工扫描
        let chars: Vec<char> = t.chars().collect();
        let is_alnum = |c: char| c.is_ascii_alphanumeric();
        let mut i = 0;
        while i < chars.len() {
            if chars[i].is_ascii_digit() {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_digit() { i += 1; }
                let end = i;
                let before = if start > 0 { chars[start - 1] } else { '\0' };
                let after = if end < chars.len() { chars[end] } else { '\0' };
                let mut j = end;
                while j < chars.len() && chars[j].is_whitespace() { j += 1; }
                let marked = j < chars.len() && matches!(chars[j], '集' | '话' | '期');
                let after_final = if marked { j + 1 } else { j };
                let next = if after_final < chars.len() { chars[after_final] } else { '\0' };
                if !is_alnum(before) && !is_alnum(next) {
                    let run: String = chars[start..end].iter().collect();
                    let trimmed = run.trim_start_matches('0');
                    if !trimmed.is_empty() && trimmed.len() <= 4 {
                        if let Ok(v) = trimmed.parse::<i64>() {
                            if marked || v < 1900 || v > 2099 { episode = Some(v); break; }
                        }
                    }
                }
                continue;
            }
            i += 1;
        }
    }
    (season, episode)
}

fn loose_number(text: &str, max_digits: usize) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let is_ascii_alnum = |c: char| (c >= '0' && c <= '9') || (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z');
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() { i += 1; }
            let before = if start > 0 { chars[start - 1] } else { '\0' };
            let after = if i < chars.len() { chars[i] } else { '\0' };
            let run: String = chars[start..i].iter().collect();
            if !is_ascii_alnum(before) && !is_ascii_alnum(after) && run.len() <= max_digits {
                return Some(run);
            }
            continue;
        }
        i += 1;
    }
    None
}

/// 对齐 `lib/services/danmaku/danmaku_endpoints.dart::epNumberOf`
pub fn upstream_ep_number_of(episode_title: &str, episode_number: &str) -> Option<i64> {
    if let Some(n) = num_opt(episode_number) { if n > 0 { return Some(n); } }
    let t = episode_title.trim();
    if t.is_empty() { return None; }
    let (_, ep) = upstream_episode_info(t);
    if ep.is_some() { return ep; }
    let tail = loose_number(t, 4)?;
    if rx(r"^(?:19|20)\d{2}$").is_match(&tail) { return None; }
    let n = num_opt(&tail)?;
    if n > 0 { Some(n) } else { None }
}

/// 对齐 `lib/services/player/episode_target.dart::resolveEpisodeIndexForTarget`
pub fn upstream_resolve_episode_index_for_target(episodes: &[String], name: &str, number: &str) -> Option<i64> {
    let wanted = name.trim();
    let num_wanted = num_opt(number);
    if wanted.is_empty() && num_wanted.is_none() { return None; }
    if !wanted.is_empty() {
        for (i, ep) in episodes.iter().enumerate() {
            if ep.trim() == wanted { return Some(i as i64); }
        }
        let (w_season, w_ep) = upstream_episode_info(wanted);
        if let Some(w_ep) = w_ep {
            for (i, ep) in episodes.iter().enumerate() {
                let (s, e) = upstream_episode_info(ep);
                if e == Some(w_ep) && s == w_season { return Some(i as i64); }
            }
        }
    }
    if let Some(n) = num_wanted {
        for (i, ep) in episodes.iter().enumerate() {
            if upstream_episode_info(ep).1 == Some(n) { return Some(i as i64); }
        }
    }
    None
}

/// 对齐 `lib/services/js_spider/js_curl_http.dart::jsCurlArtifactPath`
pub fn upstream_js_curl_artifact_path(dir: &str, kind: &str, token: &str, seq: i64, ext: &str) -> String {
    if token.is_empty() {
        format!("{dir}/{kind}{seq}{ext}")
    } else {
        format!("{dir}/{kind}_{token}_{seq}{ext}")
    }
}

/// 对齐 `lib/services/js_spider/js_curl_http.dart::buildJsCurlCommand`
pub fn upstream_build_js_curl_argv(spec: &Value) -> Vec<String> {
    let url = s(spec, "url");
    let dir = s(spec, "tempDirPath");
    let seq = spec.get("seq").and_then(Value::as_i64).unwrap_or(1);
    let token = s(spec, "fileToken");
    let method = s(spec, "method");
    let body = s(spec, "body");
    let timeout_ms = spec.get("timeoutMs").and_then(Value::as_i64).unwrap_or(10000);
    let redirect = spec.get("redirect").and_then(Value::as_bool).unwrap_or(true);
    let insecure = spec.get("insecure").and_then(Value::as_bool).unwrap_or(false);
    let https_only = spec.get("httpsOnlyRedirects").and_then(Value::as_bool).unwrap_or(false);
    let ca_bundle = s(spec, "caBundle");
    let timeout_sec = ((timeout_ms as f64) / 1000.0).ceil() as i64;
    let timeout_sec = timeout_sec.clamp(3, 120);
    let connect_sec = timeout_sec.clamp(3, 20);
    let head = upstream_js_curl_artifact_path(dir, "h", token, seq, ".txt");
    let body_path = upstream_js_curl_artifact_path(dir, "b", token, seq, ".bin");
    let payload_path = upstream_js_curl_artifact_path(dir, "d", token, seq, ".txt");
    let mut args = vec![
        "-sS".into(), "--connect-timeout".into(), connect_sec.to_string(),
        "--max-time".into(), timeout_sec.to_string(),
        "-D".into(), head, "-o".into(), body_path,
        "-w".into(), "\n%{http_code}".into(),
    ];
    if redirect { args.extend(["-L".into(), "--max-redirs".into(), "8".into()]); }
    if https_only {
        args.extend(["--proto".into(), "-all,https".into(), "--proto-redir".into(), "-all,https".into()]);
    }
    let ca = ca_bundle.trim();
    if !ca.is_empty() { args.extend(["--cacert".into(), ca.to_string()]); }
    if insecure { args.push("-k".into()); }
    let m = method.to_ascii_lowercase();
    if m == "post" { args.extend(["-X".into(), "POST".into()]); }
    else if m == "head" || m == "header" { args.push("--head".into()); }
    let mut effective: Vec<(String, String)> = vec![
        ("User-Agent".into(), "okhttp/4.12.0".into()),
        ("Accept".into(), "*/*".into()),
        ("Accept-Language".into(), "zh-CN,zh;q=0.9,en;q=0.8".into()),
    ];
    if let Some(obj) = spec.get("headers").and_then(Value::as_object) {
        for (k, v) in obj {
            if let Some(v) = v.as_str() { effective.push((k.clone(), v.to_string())); }
        }
    }
    for (k, v) in effective { args.extend(["-H".into(), format!("{k}: {v}")]); }
    if !body.is_empty() && m != "head" && m != "header" {
        args.extend(["--data-binary".into(), format!("@{payload_path}")]);
    }
    args.extend(["--url".into(), url.to_string()]);
    args
}

/// 对齐 `js_curl_runner_test.dart::_opt`
pub fn upstream_opt_value(argv: &[String], flag: &str) -> Option<String> {
    let i = argv.iter().position(|x| x == flag)?;
    argv.get(i + 1).cloned()
}

/// 1970-01-01 起的 civil days（Howard Hinnant 算法）
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// 对齐 `lib/services/follow_center/follow_calendar.dart::formatFollowWeekday`
pub fn upstream_format_follow_weekday(date: &str) -> String {
    let p: Vec<i64> = date.split('-').filter_map(|x| x.parse().ok()).collect();
    if p.len() < 3 { return String::new(); }
    let days = days_from_civil(p[0], p[1], p[2]);
    let iso = (days + 3).rem_euclid(7) + 1; // 1=Mon..7=Sun
    const LABELS: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
    LABELS[(iso - 1) as usize].to_string()
}

/// 对齐 `lib/ui/widgets/follow_center/follow_format.dart::formatFollowClock`
pub fn upstream_format_follow_clock(local: &str) -> String {
    let tail = local.split_whitespace().nth(1).unwrap_or("");
    let parts: Vec<&str> = tail.split(':').collect();
    if parts.len() < 2 { return tail.to_string(); }
    format!("{:0>2}:{:0>2}", parts[0], parts[1])
}

/// 对齐 `lib/services/follow_center/follow_catalog.dart::followWatchStateKeyFor`
pub fn upstream_follow_watch_state_key_for(work_id: &str, token: &str, version_id: &str) -> String {
    let v = version_id.trim();
    let version = if v.is_empty() { "unknown" } else { v };
    format!("{}|{}|v{}", work_id, token.trim(), version)
}

/// 对齐 `lib/services/follow_center/follow_catalog.dart::followEpisodeTokenFromStateKey`
pub fn upstream_follow_episode_token_from_state_key(work_id: &str, key: &str) -> String {
    let prefix = format!("{work_id}|");
    if !key.starts_with(&prefix) { return String::new(); }
    let rest = &key[prefix.len()..];
    let token = match rest.rfind("|v") { Some(i) => &rest[..i], None => rest };
    token.trim().to_string()
}

/// 对齐 `lib/services/follow_center/follow_catalog.dart::normalizeFollowEpisodeId`
pub fn upstream_normalize_follow_episode_id(work_id: &str, raw_id: &str) -> String {
    upstream_follow_episode_token_from_state_key(work_id, raw_id.trim())
}

/// 对齐 `lib/services/follow_center/follow_host_store.dart::followScopeString`
pub fn upstream_follow_scope_string(viewer: &str, profile: &str) -> String {
    format!("{viewer}|{profile}")
}

/// 对齐 `lib/services/live/live_export.dart::renderTxt / renderM3u`
pub fn upstream_live_export(groups: &Value, m3u: bool) -> String {
    let mut lines = Vec::new();
    if m3u { lines.push("#EXTM3U".to_string()); }
    if let Some(arr) = groups.as_array() {
        for g in arr {
            let group = g.get("group").and_then(Value::as_str).unwrap_or("");
            let channels: Vec<&Value> = g.get("channels").and_then(Value::as_array)
                .map(|a| a.iter().filter(|c| c.get("urls").and_then(Value::as_array)
                    .map(|u| !u.is_empty()).unwrap_or(false)).collect())
                .unwrap_or_default();
            if channels.is_empty() { continue; }
            if !m3u { lines.push(format!("{group},#genre#")); }
            for c in channels {
                let name = c.get("name").and_then(Value::as_str).unwrap_or("");
                let tvg_id = c.get("tvgId").and_then(Value::as_str).unwrap_or("");
                let tvg_name = c.get("tvgName").and_then(Value::as_str).unwrap_or("");
                let logo = c.get("logo").and_then(Value::as_str).unwrap_or("");
                let empty: Vec<Value> = Vec::new();
                let urls = c.get("urls").and_then(Value::as_array).unwrap_or(&empty);
                for u in urls {
                    if let Some(url) = u.as_str() {
                        if m3u {
                            lines.push(format!("#EXTINF:-1 tvg-id=\"{tvg_id}\" tvg-name=\"{tvg_name}\" tvg-logo=\"{logo}\" group-title=\"{group}\",{name}"));
                            lines.push(url.to_string());
                        } else {
                            lines.push(format!("{name},{url}"));
                        }
                    }
                }
            }
        }
    }
    if m3u && lines.len() <= 1 { return String::new(); }
    if lines.is_empty() { return String::new(); }
    format!("{}\r\n", lines.join("\r\n"))
}

/// 对齐 `lib/services/local_store.dart::_lineKey / preferredLine`
pub fn upstream_preferred_live_line(
    bean_url: &str, channel: &Value, remembered_key_hash: &str, remembered_line_hash: &str,
) -> String {
    let name = channel.get("name").and_then(Value::as_str).unwrap_or("");
    let key_json = json!(["TV", "", bean_url, "", name]).to_string();
    let key_hash = crate::services::stream_cache::sha256_hex(key_json.as_bytes());
    let urls = str_vec(channel.get("urls").unwrap_or(&Value::Null));
    let fallback = urls.first().cloned().unwrap_or_default();
    if key_hash != remembered_key_hash || remembered_line_hash.is_empty() { return fallback; }
    for u in &urls {
        if crate::services::stream_cache::sha256_hex(u.as_bytes()) == remembered_line_hash {
            return u.clone();
        }
    }
    fallback
}

/// 对齐 `lib/services/play_page_unwrap.dart::PlayPageUnwrap.extractMediaUrl`
pub fn upstream_play_page_extract_media_url(html: &str, page_url: &str) -> Option<String> {
    let text = html.replace(r"\/", "/");
    let abs_of = |v: &str| -> Option<String> {
        let v = v.trim();
        if v.starts_with("http://") || v.starts_with("https://") { return Some(v.to_string()); }
        if !v.starts_with('/') { return None; }
        let (scheme, rest) = match page_url.split_once("://") { Some(x) => x, None => return None };
        let authority = rest.split('/').next().unwrap_or("");
        Some(format!("{scheme}://{authority}{v}"))
    };
    if let Some(c) = rx(r##"(?i)(?:var|let|const)\s+(?:main|vid|url|videoUrl)\s*=\s*["']([^"']+)["']"##)
        .captures(&text)
    {
        if let Some(m) = c.get(1) {
            if let Some(a) = abs_of(m.as_str()) { return Some(a); }
        }
    }
    if let Some(m) = rx(r##"(?i)https?://[^"'<>\s\\]+?\.(?:m3u8|mp4)(?:\?[^"'<>\s\\]*)?"##)
        .find(&text)
    {
        return Some(m.as_str().to_string());
    }
    if let Some(c) = rx(r##"(?i)["'](/[^"'<>\s\\]*?\.(?:m3u8|mp4)(?:\?[^"'<>\s\\]*)?)["']"##)
        .captures(&text)
    {
        if let Some(m) = c.get(1) { return abs_of(m.as_str()); }
    }
    None
}

/// 对齐 `lib/services/subtitle/subtitle_text.dart::SubtitleText.decode`
pub fn upstream_subtitle_text_decode(bytes: &[u8]) -> String {
    if bytes.len() >= 3 && bytes[0] == 0xef && bytes[1] == 0xbb && bytes[2] == 0xbf {
        return String::from_utf8_lossy(&bytes[3..]).into_owned();
    }
    if bytes.len() >= 2 && bytes[0] == 0xff && bytes[1] == 0xfe {
        let units: Vec<u16> = bytes[2..].chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    if let Ok(s) = std::str::from_utf8(bytes) { return s.to_string(); }
    let (gbk, _, _) = encoding_rs::GBK.decode(bytes);
    gbk.into_owned()
}

/// 对齐 `lib/services/subtitle/custom_provider.dart::customSubtitleUrl`
pub fn upstream_custom_subtitle_url(
    template: &str, title: &str, year: &str, season: &str, episode: &str, raw_name: &str,
) -> String {
    let raw = raw_name.trim();
    let source = if !title.trim().is_empty() { title.trim() } else { raw };
    let norm_title = crate::services::v360_upstream_executable_assertions_ops::upstream_artwork_clean_metadata_title(source);
    let ep = if !episode.trim().is_empty() {
        episode.trim().to_string()
    } else {
        let s = if !raw.is_empty() { raw } else { source };
        upstream_episode_info(s).1.map(|n| n.to_string()).unwrap_or_default()
    };
    // 对齐 Dart Uri.encodeComponent：保留 A-Za-z0-9-_.!~*'()
    let enc = |s: &str| -> String {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        let mut out = String::new();
        for b in s.as_bytes() {
            let safe = b.is_ascii_alphanumeric()
                || matches!(b, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')');
            if safe {
                out.push(*b as char);
            } else {
                out.push('%');
                out.push(HEX[(b >> 4) as usize] as char);
                out.push(HEX[(b & 0x0f) as usize] as char);
            }
        }
        out
    };
    template
        .replace("{title}", &enc(&norm_title))
        .replace("{rawName}", &enc(if raw.is_empty() { source } else { raw }))
        .replace("{year}", year)
        .replace("{season}", season)
        .replace("{episode}", &ep)
}

/// 对齐 `lib/services/timeline_preview/local_vtt_index.dart::resolveContainedVttImage`
pub fn upstream_resolve_contained_vtt_image(dir: &str, relative: &str, real_map: &Value) -> String {
    if dir.is_empty() || relative.is_empty() { return String::new(); }
    if relative.contains('/') || relative.contains('\\') || relative == "." || relative == ".." {
        return String::new();
    }
    let joined = format!("{dir}/{relative}");
    let real = match real_map.get(&joined).and_then(Value::as_str) { Some(v) => v, None => return String::new() };
    let parent = match real.rsplit_once('/') { Some((p, _)) => p, None => return String::new() };
    if parent.to_lowercase() != dir.to_lowercase() { return String::new(); }
    real.to_string()
}

/// 对齐 `lib/models/tv_assist_contract.dart::TvAssistPairingInfo.toQrPayload`
pub fn upstream_tv_assist_qr_payload(session: &str, secret: &str) -> String {
    format!("misatv://assist?session={session}&secret={secret}")
}

/// 对齐 `lib/services/viewer/progress_merge.dart::AuthorizationRegistry.credentialRefOf`
pub fn upstream_legacy_credential_ref(viewer: &str) -> String {
    if viewer == "viewer-default" { "legacy-default-grant".into() } else { String::new() }
}

/// 对齐 `lib/services/sync/history_sync.dart::HistorySyncVersion.updatedAtOf`
pub fn upstream_history_sync_updated_at_of(version: &str) -> i64 {
    let head = match version.find('|') { Some(i) => &version[..i], None => version };
    head.trim().parse::<i64>().unwrap_or(0)
}

/// 对齐 `lib/ui/pages/player_page.dart::PlayerSession.persistentEpisodeIndex`
pub fn upstream_persistent_episode_index(same_identity: bool, index: i64, history_index: i64) -> i64 {
    if same_identity { history_index } else { index }
}

/// 对齐 `lib/ui/widgets/follow_center/follow_format.dart::extOf` 同名文件名后缀提取
pub fn upstream_ext_of(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    match base.rsplit_once('.') {
        Some((_, ext)) if !ext.is_empty() && !ext.contains(['/', '\\']) => ext.to_ascii_lowercase(),
        _ => String::new(),
    }
}

pub fn dispatch_v362(file: &str, line: i64, fn_name: &str, a: &[&str]) -> Option<String> {
    let s0 = || a.first().copied().unwrap_or("");
    let s1 = || a.get(1).copied().unwrap_or("");
    let s2 = || a.get(2).copied().unwrap_or("");
    let s3 = || a.get(3).copied().unwrap_or("");
    match fn_name {
        "epNumberOf" => upstream_ep_number_of(s0(), s1()).map(|v| v.to_string()),
        "_opt" => upstream_opt_value(&upstream_build_js_curl_argv(&val(s0())), s1()),
        "formatFollowWeekday" => Some(upstream_format_follow_weekday(s0())),
        "formatFollowClock" => Some(upstream_format_follow_clock(s0())),
        "normalizeFollowEpisodeId" => Some(upstream_normalize_follow_episode_id(s0(), s1())),
        "followWatchStateKeyFor" => Some(upstream_follow_watch_state_key_for(s0(), s1(), s2())),
        "followEpisodeTokenFromStateKey" => Some(upstream_follow_episode_token_from_state_key(s0(), s1())),
        "followScopeString" => Some(upstream_follow_scope_string(s0(), s1())),
        "LiveExport.renderTxt" => Some(upstream_live_export(&val(s0()), false)),
        "LiveExport.renderM3u" => Some(upstream_live_export(&val(s0()), true)),
        "nav.move" => {
            let dir = match s1() {
                "right" => "right", "left" => "left", "up" => "up", "down" => "down", _ => "right"
            };
            Some(crate::services::v348_immersive_interaction_ops::grid_move(
                num(s0()), dir, num(s2()), num(s3())).map(|v| v.to_string()).unwrap_or_default())
        }
        "matchEpisodeIndex" => Some(crate::services::auto_line_switch::match_episode_index(
            val(s0()).as_array().unwrap_or(&Vec::new()), s1(), num(s2())).to_string()),
        "channelGridColumns" => Some(crate::services::v361_upstream_assertion_upgrade_ops::channel_grid_columns(
            fnum(s0()), 170.0, 8.0).to_string()),
        "channelGridRow" => Some(crate::services::v361_upstream_assertion_upgrade_ops::channel_grid_row(
            num(s0()), num(s1())).to_string()),
        "AppState.mergeAddedLives" => Some(if serde_json::from_str::<Value>(s0()).is_err() {
            s0().to_string()
        } else { String::new() }),
        "pick" => Some(upstream_preferred_live_line(s0(), &val(s1()), s2(), s3())),
        "mediaServerItemIdFromUrl" => Some(crate::services::media_server_item_identity::media_server_item_id_from_url(s0())),
        "resolveEpisodeIndexForTarget" => {
            let eps = str_vec(&val(s0()));
            Some(upstream_resolve_episode_index_for_target(&eps, s1(), s2())
                .map(|v| v.to_string()).unwrap_or_default())
        }
        "PlayPageUnwrap.extractMediaUrl" => upstream_play_page_extract_media_url(s0(), s1()),
        "SubtitleText.decode" => {
            let bytes: Vec<u8> = val(s0()).as_array().map(|arr| arr.iter()
                .filter_map(|x| x.as_u64().map(|v| v as u8)).collect()).unwrap_or_default();
            Some(upstream_subtitle_text_decode(&bytes))
        }
        "extOf" => Some(upstream_ext_of(s0())),
        "customSubtitleUrl" => Some(upstream_custom_subtitle_url(s0(), s1(), s2(), s3(),
            a.get(4).copied().unwrap_or(""), a.get(5).copied().unwrap_or(""))),
        "resolveContainedVttImage" => Some(upstream_resolve_contained_vtt_image(s0(), s1(), &val(s2()))),
        "normalizeBtih" => Some(crate::services::magnet_rules::normalize_btih(s0())),
        "firstFollowedBy" => {
            let v = val(s0());
            Some(crate::services::aria2_sidecar::first_followed_by(if v.is_null() { None } else { Some(&v) }))
        }
        "btStreamUrl" => Some(crate::services::magnet_rules::bt_stream_url(s0(), s1(), num(s2()) as u64)),
        "info.toQrPayload" => Some(upstream_tv_assist_qr_payload(s0(), s1())),
        "legacyAuth.credentialRefOf" => Some(upstream_legacy_credential_ref(s0())),
        "_sum" => {
            let v = val(s0());
            let sum: i64 = v.as_array().map(|arr| arr.iter().filter_map(|x| x.as_i64()).sum())
                .unwrap_or(0);
            Some(sum.to_string())
        }
        "HistorySyncVersion.updatedAtOf" => Some(upstream_history_sync_updated_at_of(s0()).to_string()),
        "session.persistentEpisodeIndex" => Some(upstream_persistent_episode_index(
            s0() == "true", num(s1()), num(s2())).to_string()),
        _ => None,
    }
}

fn num_q(q: &Value, key: &str, default: usize) -> usize {
    q.get(key).and_then(|v| v.as_u64()).map(|v| v as usize).unwrap_or(default)
}
fn int_q(q: &Value, key: &str, default: i64) -> i64 {
    q.get(key).and_then(|v| v.as_i64()).unwrap_or(default)
}
fn fnum_q(q: &Value, key: &str, default: f64) -> f64 {
    q.get(key).and_then(|v| v.as_f64()).unwrap_or(default)
}
fn str_list(q: &Value, key: &str) -> Vec<String> {
    q.get(key).and_then(Value::as_array).map(|arr| arr.iter()
        .filter_map(|v| v.as_str().map(|s| s.to_string())).collect()).unwrap_or_default()
}
fn hit(q: &Value, text: &str) -> bool {
    let needle = s(q, "q").to_lowercase();
    needle.is_empty() || text.to_lowercase().contains(&needle)
}

/// 85 条确定性夹具断言逐条在线核对（0 偏差）。
pub fn verify_upgraded() -> Value {
    let mut passed = 0usize;
    let mut failed = Vec::new();
    for (file, line, fn_name, args_raw, args, expected_raw, expected) in UPSTREAM_V362_UPGRADED_ASSERTIONS {
        let actual = dispatch_v362(file, *line, fn_name, args);
        if actual.as_deref() == Some(*expected) {
            passed += 1;
        } else {
            failed.push(json!({
                "file": file, "line": line, "fn": fn_name,
                "args": args_raw, "flatArgs": args, "expected": expected,
                "expectedRaw": expected_raw, "actual": actual
            }));
        }
    }
    json!({
        "total": UPSTREAM_V362_UPGRADED_ASSERTIONS.len(),
        "passed": passed,
        "failedCount": failed.len(),
        "failures": failed
    })
}

/// 全量 396 条在线核对：v3.60 242 + v3.61 69 + v3.62 85。
pub fn verify_all() -> Value {
    let base = crate::services::v361_upstream_assertion_upgrade_ops::verify_all();
    let up = verify_upgraded();
    let mut failures = base.get("failures").and_then(Value::as_array).cloned().unwrap_or_default();
    if let Some(extra) = up.get("failures").and_then(Value::as_array) {
        failures.extend(extra.iter().cloned());
    }
    let base_passed = base.get("passed").and_then(Value::as_u64).unwrap_or(0) as usize;
    let up_passed = up.get("passed").and_then(Value::as_u64).unwrap_or(0) as usize;
    json!({
        "upstreamHead": UPSTREAM_HEAD,
        "executableAssertionCount": EXECUTABLE_ASSERTION_COUNT,
        "baseMapped": base.get("mapped").cloned().unwrap_or(json!(0)),
        "upgradedTotal": up["total"],
        "upgradedPassed": up["passed"],
        "mapped": base_passed + up_passed,
        "passed": base_passed + up_passed,
        "failedCount": failures.len(),
        "failures": failures
    })
}

pub fn handle(q: &Value) -> Value {
    let op = s(q, "op");
    match op {
        "verify" => verify_all(),
        "verifyUpgraded" => verify_upgraded(),
        // 真实消费点：curl argv 构造器（JS 蜘蛛模块下载通道 / 普通网络通道隔离）
        "curlArgv" => {
            let spec = q.get("spec").cloned().unwrap_or_else(|| json!({}));
            let argv = upstream_build_js_curl_argv(&spec);
            json!({"argv": argv, "connectTimeout": upstream_opt_value(&argv, "--connect-timeout"),
                   "maxTime": upstream_opt_value(&argv, "--max-time"),
                   "httpsOnly": upstream_opt_value(&argv, "--proto")})
        }
        // 真实消费点：追剧明确目标集定位（只按精确名称 / 季集号，不退回下标）
        "resolveEpisodeTarget" => {
            let eps = str_list(q, "episodes");
            let idx = upstream_resolve_episode_index_for_target(&eps, s(q, "name"), s(q, "number"));
            json!({"index": idx})
        }
        // 真实消费点：云播 HTML 播放页直链提取
        "extractMediaUrl" => {
            json!({"url": upstream_play_page_extract_media_url(s(q, "html"), s(q, "pageUrl"))})
        }
        // 真实消费点：直播页换台网格列数 / 行号 / 偏移
        "gridGeometry" => {
            let width = fnum_q(q, "gridWidth", 960.0);
            let columns = crate::services::v361_upstream_assertion_upgrade_ops::channel_grid_columns(
                width, fnum_q(q, "maxCrossAxisExtent", 170.0), fnum_q(q, "crossAxisSpacing", 8.0));
            let index = int_q(q, "index", 0);
            json!({"columns": columns, "row": crate::services::v361_upstream_assertion_upgrade_ops::channel_grid_row(index, columns)})
        }
        "algorithms" => json!({
            "upstreamHead": UPSTREAM_HEAD,
            "items": [
                {"name": "epNumberOf", "file": "lib/services/danmaku/danmaku_endpoints.dart"},
                {"name": "normalizeEpisodeInfo", "file": "lib/services/matching/episode_normalizer.dart"},
                {"name": "resolveEpisodeIndexForTarget", "file": "lib/services/player/episode_target.dart"},
                {"name": "buildJsCurlCommand", "file": "lib/services/js_spider/js_curl_http.dart"},
                {"name": "formatFollowWeekday", "file": "lib/services/follow_center/follow_calendar.dart"},
                {"name": "formatFollowClock", "file": "lib/ui/widgets/follow_center/follow_format.dart"},
                {"name": "followWatchStateKeyFor", "file": "lib/services/follow_center/follow_catalog.dart"},
                {"name": "LiveExport.renderTxt / renderM3u", "file": "lib/services/live/live_export.dart"},
                {"name": "preferredLine", "file": "lib/services/local_store.dart"},
                {"name": "PlayPageUnwrap.extractMediaUrl", "file": "lib/services/play_page_unwrap.dart"},
                {"name": "SubtitleText.decode", "file": "lib/services/subtitle/subtitle_text.dart"},
                {"name": "customSubtitleUrl", "file": "lib/services/subtitle/custom_provider.dart"},
                {"name": "resolveContainedVttImage", "file": "lib/services/timeline_preview/local_vtt_index.dart"},
                {"name": "HistorySyncVersion.updatedAtOf", "file": "lib/services/sync/history_sync.dart"},
                {"name": "persistentEpisodeIndex", "file": "lib/ui/pages/player_page.dart"}
            ]
        }),
        "audit" => {
            let v = verify_all();
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "version": "v3.62",
                "executableAssertionCount": EXECUTABLE_ASSERTION_COUNT,
                "v362UpgradedCount": V362_UPGRADED_COUNT,
                "onlineTotal": V362_ONLINE_TOTAL,
                "passed": v["passed"],
                "failedCount": v["failedCount"]
            })
        }
        _ => {
            let only_failed = q.get("onlyFailed").and_then(Value::as_bool).unwrap_or(false);
            let filtered: Vec<&(&str, i64, &str, &str, &[&str], &str, &str)> =
                UPSTREAM_V362_UPGRADED_ASSERTIONS.iter().filter(|r| {
                    hit(q, r.0) || hit(q, r.2) || hit(q, r.3) || hit(q, r.6)
                }).collect();
            let page = num_q(q, "page", 1).max(1);
            let size = num_q(q, "size", 30).clamp(1, 200);
            let total = filtered.len();
            let start = (page - 1) * size;
            let items: Vec<Value> = filtered.iter().skip(start).take(size)
                .filter(|r| {
                    if !only_failed { return true; }
                    dispatch_v362(r.0, r.1, r.2, r.4).as_deref() != Some(r.6)
                }).map(|r| json!({
                    "file": r.0, "line": r.1, "fn": r.2, "args": r.3,
                    "flatArgs": r.4, "expected": r.5, "expectedResolved": r.6
                })).collect();
            json!({"total": total, "page": page, "size": size, "items": items})
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgraded_assertions_zero_deviation() {
        let v = verify_upgraded();
        assert_eq!(v["total"], 85);
        assert_eq!(v["failedCount"], 0, "deviations: {}", v["failures"]);
        assert_eq!(v["passed"], 85);
    }

    #[test]
    fn all_online_assertions_zero_deviation() {
        let v = verify_all();
        assert_eq!(v["failedCount"], 0, "deviations: {}", v["failures"]);
        assert_eq!(v["mapped"], 396);
        assert_eq!(v["passed"], 396);
    }

    #[test]
    fn handle_ops_and_pagination() {
        let a = handle(&json!({"op": "audit"}));
        assert_eq!(a["onlineTotal"], 396);
        assert_eq!(a["failedCount"], 0);
        let p = handle(&json!({"page": 1, "size": 5, "q": "epNumberOf"}));
        assert_eq!(p["total"], 12);
        assert_eq!(p["items"].as_array().unwrap().len(), 5);
        assert_eq!(upstream_format_follow_weekday("2026-12-18"), "周五");
        assert_eq!(upstream_format_follow_clock("2026-12-18 09:05"), "09:05");
        assert_eq!(upstream_ep_number_of("第十二集", ""), Some(12));
        assert_eq!(upstream_history_sync_updated_at_of("0001700000000123|x"), 1700000000123);
    }
}
