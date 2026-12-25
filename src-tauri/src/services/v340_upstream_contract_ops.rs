//! v3.40 上游可执行契约对齐：static const 常量、RegExp 正则、enum 枚举。
//! 数据来源：_gap_scan_v340.py 对上游 yagami-hue/MisaTV 594 个 lib/**.dart 的全量审计。
use regex::Regex;
use serde_json::{json, Value};

/// (键名, 上游字面值, 上游文件)。私有凭据类字面值已脱敏。
pub const UPSTREAM_CONSTANTS: &[(&str, &str, &str)] = &[
    ("_androidDeviceChannel", "MethodChannel( 'com.kniephos.kniephos/sleep_inhibitor', )", "ui/pages/player_page.dart"),
    ("_api", "'https://hhjx.hhplayer.com/api/parse'", "services/parse/hhplayer_native.dart"),
    ("_apiKey", "<upstream-literal-redacted>", "services/jar_spider/hyms_native.dart"),
    ("_apiSign", "<upstream-literal-redacted>", "services/jar_spider/hyms_native.dart"),
    ("_base", "'https://u.gslock.com'", "services/jar_spider/hyms_native.dart"),
    ("_biliTimelineUrl", "'https://api.bilibili.com/pgc/web/timeline?types=1&before=0&after=6'", "services/kazumi/kazumi_source.dart"),
    ("_biliTtl", "Duration(hours: 1)", "services/kazumi/kazumi_source.dart"),
    ("_budget", "Duration(seconds: 45)", "services/parse/parse_service.dart"),
    ("_cacheVersion", "'v9'", "services/artwork/artwork_service.dart"),
    ("_channel", "MethodChannel('misatv/process_job')", "core/platform/process_job_io.dart"),
    ("_connectTimeout", "Duration(seconds: 15)", "services/webdav/dav_service.dart"),
    ("_deadTargetTtl", "Duration(seconds: 120)", "services/relay/local_relay_io.dart"),
    ("_defaultUa", "'Mozilla/5.0 (X11", "services/parse/hhplayer_native.dart"),
    ("_desktopUa", "'Mozilla/5.0 (Windows NT 10.0", "services/artwork/artwork_service.dart"),
    ("_detailTtl", "Duration(seconds: 45)", "services/source_service.dart"),
    ("_deviceFamilyLimits", "( maxRating: 18, allowSearch: true, allowDownloads: true, )", "state/app_state.dart"),
    ("_deviceId", "<upstream-literal-redacted>", "services/jar_spider/hyms_native.dart"),
    ("_failureTtl", "Duration(minutes: 1)", "services/artwork/artwork_service.dart"),
    ("_fallbackWait", "Duration(milliseconds: 1800)", "services/artwork/artwork_service.dart"),
    ("_flag", "'WebDAV'", "ui/pages/dav_browse_page.dart"),
    ("_imageKey", "Key('timeline-preview-image')", "ui/widgets/timeline_preview/timeline_preview_layer.dart"),
    ("_initSign", "<upstream-literal-redacted>", "services/jar_spider/hyms_native.dart"),
    ("_jsonTimeout", "Duration(seconds: 8)", "services/parse/parse_service.dart"),
    ("_kazumiMirror", "'https://api.kazumi.fyi'", "services/kazumi/kazumi_source.dart"),
    ("_newProfile", "'__new__'", "ui/widgets/name_input_dialog.dart"),
    ("_oneShotWaitTimeout", "Duration(seconds: 45)", "services/jar_spider/jar_spider.dart"),
    ("_origin", "'https://hhjx.hhplayer.com'", "services/parse/hhplayer_native.dart"),
    ("_overlayDeleted", "Object()", "services/local_store.dart"),
    ("_popularPath", "'/kazumi/v1/popular/subjects'", "services/kazumi/kazumi_source.dart"),
    ("_requestTimeout", "Duration(seconds: 45)", "services/webdav/dav_service.dart"),
    ("_seasonCalendarPath", "'/kazumi/v1/calendar/season'", "services/kazumi/kazumi_source.dart"),
    ("_seasonTtl", "Duration(hours: 6)", "services/kazumi/kazumi_source.dart"),
    ("_servePollInterval", "Duration(milliseconds: 120)", "services/jar_spider/jar_spider.dart"),
    ("_sourceTimeout", "Duration(seconds: 4)", "services/artwork/artwork_service.dart"),
    ("_spacing", "Duration(milliseconds: 50)", "services/artwork/artwork_service.dart"),
    ("_successTtl", "Duration(days: 7)", "services/artwork/artwork_service.dart"),
    ("_timeKey", "Key('timeline-preview-time')", "ui/widgets/timeline_preview/timeline_preview_layer.dart"),
    ("_tlsTimeout", "Duration(seconds: 15)", "services/party/syncplay_client.dart"),
    ("_trendingTtl", "Duration(hours: 1)", "services/kazumi/kazumi_source.dart"),
    ("_weekdayNames", "[ '周一', '周二', '周三', '周四', '周五', '周六', '周日', ]", "services/kazumi/kazumi_source.dart"),
    ("announceInterval", "Duration(seconds: 5)", "services/lan/lan_discovery_io.dart"),
    ("assetPath", "'assets/aria2/aria2c.exe'", "services/torrent/aria2_sidecar.dart"),
    ("bodyFontFamily", "'Microsoft YaHei UI'", "core/theme/app_theme.dart"),
    ("bodyFontFamilyFallback", "[ 'Microsoft YaHei', // 全功能版回退到随包 MiSans；TV 版没有该字体，会继续往后面的系统字体找。 'MiSans', 'Segoe UI', 'Segoe UI Emoji', ]", "core/theme/app_theme.dart"),
    ("commitIntentPath", "'viewer-data/commit.intent.json'", "services/viewer/migration_drill.dart"),
    ("commitMarkerPath", "'viewer-data/committed.json'", "services/viewer/migration_drill.dart"),
    ("cooldownLevels", "[ Duration(minutes: 15), Duration(hours: 2), Duration(hours: 24), ]", "services/source_circuit_breaker.dart"),
    ("curlUnavailable", "'curl_unavailable'", "services/js_spider/js_curl_http.dart"),
    ("debounce", "Duration(milliseconds: 80)", "services/timeline_preview/timeline_preview_contract.dart"),
    ("defaultRemotePath", "'/MisaTV/sync.json'", "models/sync_settings.dart"),
    ("deviceTtl", "Duration(seconds: 18)", "services/lan/lan_discovery_io.dart"),
    ("documentKey", "'kniephos.mediaServer.sync.document'", "services/media/media_server_sync_service.dart"),
    ("favoriteCategory", "'favorite'", "services/viewer/migration_drill.dart"),
    ("filterGraph", "'[ai0]loudnorm=I=-16:TP=-1.5:LRA=11[ao]'", "services/player/audio_loudness_processor.dart"),
    ("focusCurve", "Curves.easeOutCubic", "ui/immersive/immersive_tokens.dart"),
    ("focusDuration", "Duration(milliseconds: 145)", "ui/immersive/immersive_tokens.dart"),
    ("fontFamilyFallback", "[ 'Microsoft YaHei UI', 'Microsoft YaHei', 'Segoe UI', 'Segoe UI Emoji', 'Noto Sans CJK SC', 'sans-serif', ]", "core/theme/app_theme.dart"),
    ("historyCategory", "'history'", "services/viewer/migration_drill.dart"),
    ("hostDefaultUa", "{ 'live.ottiptv.cc': 'qqlive', }", "services/live_service.dart"),
    ("http4xx", "'http_4xx'", "services/js_spider/js_curl_http.dart"),
    ("http5xx", "'http_5xx'", "services/js_spider/js_curl_http.dart"),
    ("indexKey", "'kniephos.mediaLibrary.index.local'", "services/media/media_library_service.dart"),
    ("kFamilyAllowanceStoreKey", "'kniephos.family.allowances.v1'", "state/app_state.dart"),
    ("keyBase", "'kniephos.followReminders'", "services/follow_reminders/follow_reminder_store.dart"),
    ("keyPrefix", "'kniephos.offlineDownload.settings.'", "services/download/download_settings.dart"),
    ("killSwitch", "'kill_switch'", "services/js_spider/js_curl_http.dart"),
    ("latestUrl", "'https://api.github.com/repos/$kGithubRepo/releases/latest'", "services/update/update_service.dart"),
    ("legacyPath", "'legacy/viewer-data.json'", "services/viewer/migration_drill.dart"),
    ("legacyResource", "'sync.json'", "services/viewer/legacy_sync_guard.dart"),
    ("loadTimeout", "Duration(milliseconds: 5000)", "services/timeline_preview/timeline_preview_contract.dart"),
    ("nonzeroExit", "'nonzero_exit'", "services/js_spider/js_curl_http.dart"),
    ("pointerPath", "'viewer-data/active.json'", "services/viewer/migration_drill.dart"),
    ("providerTimeout", "Duration(milliseconds: 1500)", "services/timeline_preview/timeline_preview_contract.dart"),
    ("sampleInterval", "Duration(seconds: 2)", "services/player/drive_slow_switch.dart"),
    ("searchCategory", "'search'", "services/viewer/migration_drill.dart"),
    ("settingsKey", "'kniephos.mediaLibrary.settings.local'", "services/media/media_library_service.dart"),
    ("skipCategory", "'skip'", "services/viewer/migration_drill.dart"),
    ("spawnError", "'spawn_error'", "services/js_spider/js_curl_http.dart"),
    ("storageKey", "'source_quality_prefs_v1'", "services/matching/source_ranking.dart"),
    ("subtitleCategory", "'subtitle'", "services/viewer/migration_drill.dart"),
    ("syncCooldown", "Duration(seconds: 10)", "services/party/watch_party.dart"),
    ("tempDirError", "'temp_dir_error'", "services/js_spider/js_curl_http.dart"),
    ("timelineImageTimeout", "Duration(seconds: 8)", "services/media/media_server_service.dart"),
    ("unsupportedMessage", "'浏览器预览版不能开启手机协助本机服务，请在桌面或电视端使用；遥控器操作不受影响'", "services/tv_assist/tv_assist_service_web.dart"),
];

/// (Dart 正则字面量, 上游文件)。
pub const UPSTREAM_REGEXPS: &[(&str, &str)] = &[
    ("#(?!\\uFE0F?\\u20E3)", "core/utils/text_utils.dart"),
    ("#(?=\\uFE0F?\\u20E3)", "core/utils/text_utils.dart"),
    ("#EXT-X-DISCONTINUITY[\\s\\S]*?(?=#EXT-X-DISCONTINUITY|$)", "services/relay/m3u8_purify.dart"),
    ("#EXTINF:([\\d\\.]+)\\b", "services/relay/m3u8_purify.dart"),
    ("#[0-9]+[\\s\\S]*$", "services/jar_spider/spider_failure.dart"),
    ("((?:19|20)\\d{2})\\s*\\)\\s*$", "services/discover/discover_service.dart"),
    ("(?:^|;\\\\s*)${RegExp.escape(name)}=([^;]*)", "services/drive/baidu_native.dart"),
    ("(?:^|[:,])${RegExp.escape(name)}=(\"[^\"]*\"|[^,]*)", "services/download/hls_playlist.dart"),
    ("(?:^|[\\]\\s._-])0*(\\d{1,3})[\\s.~_-]+(?:4k|2k|2160p|1080p|720p)(?![a-z0-9])", "services/drive/uc_native.dart"),
    ("(?:^|[^\\p{L}\\p{N}])0*(\\d{1,2})\\s*[xX]\\s*0*(\\d{1,4})(?=$|[^\\p{L}\\p{N}])", "services/matching/episode_normalizer.dart"),
    ("(?:^|[^\\p{L}\\p{N}])0*(\\d{1,4})\\s*(?:集|话|期)?(?=$|[^\\p{L}\\p{N}])", "services/matching/episode_normalizer.dart"),
    ("(?:^|[^a-z0-9])0*(\\d{1,3})(?=\\.[a-z0-9]{1,5}$|\\s*$)", "services/drive/uc_native.dart"),
    ("(?:^|[^a-z0-9])[Ee][Pp]?\\s*0*(\\d{1,4})(?![0-9])", "services/drive/uc_native.dart"),
    ("(?:^|[^a-z])${RegExp.escape(title.toLowerCase())}(?:\\$|[^a-z])", "services/matching/title_matching.dart"),
    ("(?:ep|第|e)\\s?(\\d{1,4})", "services/artwork/artwork_service.dart"),
    ("(?:http\\s*|status(?:code)?\\s*[:=]?\\s*)403\\b", "services/jar_spider/spider_failure.dart"),
    ("(?:var|let|const)\\s+(?:main|vid|url|videoUrl)\\s*=\\s*[\"\\x27]([^\"\\x27]+)[\"\\x27]", "services/play_page_unwrap.dart"),
    ("(?:上篇|下篇|上部|下部|前篇|后篇|[（(【\\[][上下][）)】\\]]|(?:^|[\\s._-])[上下]集|part\\s*[12一二]|前編|後編|前编|后编)", "services/matching/episode_matcher.dart"),
    ("(?:合集|连播|合辑|全\\s*\\d+\\s*[集话期]|\\d+\\s*[-~～至到]\\s*\\d+\\s*[集话期])", "services/matching/episode_matcher.dart"),
    ("(?:第\\\\s*$_episodeNumber\\\\s*[集话話回]", "services/matching/title_matching.dart"),
    ("(?<!\\d)(4320|2160|1440|1080|720|540|480|360)(?!\\d)", "services/player/episode_qualities.dart"),
    ("(?<=[\\s\\-—–_])(?:19|20)\\d{2}(?=\\s|$)", "services/subtitle/normalize_query.dart"),
    ("(Guard|Amns)$", "services/jar_spider/jar_spider.dart"),
    ("([\\d.]+)\\s*([KMGT])B", "ui/widgets/xunlei_share_view.dart"),
    ("(\\d+|\\D+)", "services/drive/drive_descriptor.dart,services/drive/drive_descriptor.dart"),
    ("(\\d{1,2}):(\\d{2}):(\\d{2})[,.](\\d{1,3})\\s*-->\\s*", "services/subtitle/subtitle_health.dart"),
    ("(^|;\\\\s*)${RegExp.escape(key)}=[^;]*", "services/drive/quark_session_io.dart"),
    ("(^|[-_.])${RegExp.escape(token)}([-_.]|\\$)", "services/update/update_service.dart"),
    ("(^|[/?&=_.-])(ads?|adv|advert(ise(ment)?)?|commercial|preroll|pre-roll|midroll|mid-roll|postroll|post-roll|sponsor|scte|vast|vmap|interstitial|bumper)([/?&=_.-]|$)", "services/relay/m3u8_purify.dart"),
    ("(^|[0-9])(a|b|rc|dev)[0-9]", "services/py_spider/py_runtime.dart"),
    ("(^|[;}])([ \\t]*)export\\s+(?:(default)\\s+)?class\\b", "services/js_spider/esm_transform.dart"),
    ("(^|[^a-z0-9])(hevc|x265|h\\.?265)([^a-z0-9]|$)", "services/torrent/magnet.dart"),
    ("(^|\\/)(readme|readme\\.txt|readme\\.md|.*\\.nfo|.*\\.sfv|.*\\.md5|.*\\.url|.*\\.ini|.*\\.ds_store)$", "services/subtitle/pick_entry.dart"),
    ("(^|\\/)\\.", "services/subtitle/pick_entry.dart"),
    ("(^|\\/)__MACOSX\\/", "services/subtitle/pick_entry.dart"),
    ("(media|initialization|sourceURL)=\"([^\"]+)\"", "services/relay/local_relay_io.dart"),
    ("(优汐|uc).*智", "services/jar_spider/jar_spider.dart"),
    ("(第|篇|季|章|剧场版|ova|oad|special|final|最终|完结|前传|后传|外传|特别|上篇|下篇|中篇|part|[0-9])", "services/artwork/artwork_service.dart"),
    (",\\s*(?=[A-Za-z0-9_\\-]+=)", "core/net/app_http.dart"),
    ("/([0-9]+)$", "services/drive/uc_native.dart"),
    ("/chunk|/proxy|/play", "ui/pages/history_page.dart"),
    ("/provide/vod/?$", "services/config_parser.dart"),
    ("/public/(p\\d+)\\.jpg", "services/artwork/artwork_service.dart"),
    ("/subject/(\\d+)", "services/discover/discover_service.dart"),
    ("2160p|1080p|720p|480p|4k|h26[45]|x26[45]|hevc|avc|", "services/artwork/artwork_service.dart"),
    ("<$name[^>]*>([^<]*)</$name>", "services/media/local_media_scan_source_io.dart"),
    ("<BaseURL>([^<]+)</BaseURL>", "services/relay/local_relay_io.dart"),
    ("<d\\b([^>]*)>([\\s\\S]*?)</d>", "services/danmaku/danmaku_xml.dart"),
    ("<td\\b[^>]*>([\\s\\S]*?)</td>", "services/subtitle/subtitlecat_provider.dart"),
    ("<tr\\b[^>]*>([\\s\\S]*?)</tr>", "services/subtitle/subtitlecat_provider.dart"),
    ("AppSx|AppTT|AppSK", "services/jar_spider/jar_spider.dart"),
    ("Could not find or load main class (\\S+)", "services/jar_spider/jar_spider.dart"),
    ("HTTP/1\\.[01]\\s+(\\d{3})", "services/jar_spider/jar_spider.dart"),
    ("No module named '([^']+)'", "services/py_spider/py_spider.dart"),
    ("NoClassDefFoundError: ([^\\s]+)", "services/jar_spider/jar_spider.dart"),
    ("ProxyEnable\\s+REG_DWORD\\s+0x([0-9a-fA-F]+)", "services/fonts/hero_fonts.dart"),
    ("ProxyEnable\\s+REG_DWORD\\s+0x1\\b", "services/jar_spider/jar_spider.dart"),
    ("ProxyServer\\s+REG_SZ\\s+(.+)", "services/fonts/hero_fonts.dart,services/jar_spider/jar_spider.dart"),
    ("URI=\"(.+?)\"", "services/relay/m3u8_purify.dart"),
    ("URI=\"([^\"]*)\"", "services/relay/local_relay_io.dart"),
    ("[ \\t\\n\\r]", "core/utils/json_utils.dart"),
    ("[!'()*]", "services/artwork/artwork_service.dart"),
    ("[\"\\\\\\x00-\\x1F]", "services/media/media_server_service.dart"),
    ("[\"\\x27](/[^\"\\x27<>\\s\\\\]*?\\.(?:m3u8|mp4)(?:\\?[^\"\\x27<>\\s\\\\]*)?)[\"\\x27]", "services/play_page_unwrap.dart"),
    ("[$idPart]", "core/utils/json_utils.dart"),
    ("[$idStart]", "core/utils/json_utils.dart"),
    ("[,，/、;；|]+", "ui/pages/detail_page.dart"),
    ("[,，/、|;；]+", "ui/immersive/hero_title_style.dart"),
    ("[-/~/·:：|_]", "services/danmaku/danmaku_query.dart"),
    ("[-—–~]", "services/subtitle/normalize_query.dart"),
    ("[:*?\"<>|]", "services/tv_assist/tv_assist_service_io.dart"),
    ("[=?&/]$", "services/parse/parse_service.dart"),
    ("[?&](token|key|secret|password|auth)=[^\\s&]+", "ui/tv_assist/tv_assist_panel.dart"),
    ("[A-Za-z0-9+/=]{64,}", "services/config_parser.dart"),
    ("[Ss]\\d{1,2}\\s*[Ee]\\s*0*(\\d{1,4})", "services/drive/uc_native.dart"),
    ("[\\-.\\s]\\s?(\\d{1,2})(?![0-9])", "services/artwork/artwork_service.dart"),
    ("[\\r\\n]", "services/drive/uc_tv_token.dart,services/player/external_playlist_io.dart"),
    ("[\\s.\\-_,/+&]", "services/subtitle/normalize_query.dart"),
    ("[\\s._\\-\\[\\](){}（）【】]+", "services/subtitle/pick_entry.dart"),
    ("[\\s<>']", "services/parse/parse_service.dart"),
    ("[\\s<>]", "services/parse/parse_service.dart"),
    ("[\\s\\\\]", "services/player/push_headers.dart,services/sync/subscription_links.dart"),
    ("[\\u061c\\u200b-\\u200f\\u202a-\\u202e\\u2060\\u2066-\\u2069\\ufeff]", "services/jar_spider/jar_cache_spec.dart"),
    ("[\\u4e00-\\u9fff\\u3040-\\u30ff\\uac00-\\ud7af]", "ui/immersive/hero_title_style.dart"),
    ("[\\u4e00-\\u9fff]{2,}", "services/subtitle/assrt_provider.dart,services/subtitle/normalize_query.dart"),
    ("[\\uac00-\\ud7af\\u1100-\\u11ff\\u3130-\\u318f]", "ui/immersive/hero_title_style.dart"),
    ("[^0-9a-z\\u4e00-\\u9fff]+", "services/subtitle/subtitlecat_provider.dart,services/torrent/magnet.dart"),
    ("[^A-Za-z0-9._-]", "services/subtitle/subtitle_package_store_io.dart"),
    ("[^a-z0-9]+", "services/kazumi/kazumi_rule.dart"),
    ("[a-z\\u4e00-\\u9fa5]", "services/artwork/artwork_service.dart"),
    ("[：:·・，,、；;—–\\-\\s]+$", "ui/immersive/hero_title_style.dart"),
    ("\\$\\{([A-Za-z0-9_:-]+)\\}|\\{([A-Za-z0-9_:-]+)\\}", "services/live/catchup.dart"),
    ("\\(([\\s\\S]*)\\)\\s*;?\\s*$", "services/parse/parse_service.dart"),
    ("\\.(?:mp4|mkv|avi|mov|m4v|ts|m2ts|flv|wmv|webm|m3u8)\\s*$", "services/drive/uc_native.dart"),
    ("\\.(?:ts|m4s|mp2t|m4a|aac|key|vtt|srt)$|(?:^|/)(?:init|seg(?:ment)?|chunk|frag(?:ment)?)[-_.\\d]*\\.mp4$", "services/parse/web_media_candidate.dart"),
    ("\\.([a-z0-9]{1,5})$", "services/subtitle/pick_entry.dart"),
    ("\\.(html?|php|jsp|aspx?)([?#]|$)", "services/parse/parse_service.dart"),
    ("\\.(m3u8|mp4|flv|mkv|mov|m4v|mp2t|ts|m4s)([?#]|$)", "services/parse/parse_service.dart"),
    ("\\.(m3u8|mp4|flv|mkv|ts|m4v|mpd|webm|mov|avi)(\\?|#|$)", "services/kazumi/kazumi_source.dart"),
    ("\\.(m3u8|mp4|mkv|m4v|webm)$", "services/player/next_episode_preload.dart"),
    ("\\.(mkv|mp4|ts|avi|rmvb|flv|mov|wmv|m4v|webm)$", "services/drive/baidu_native.dart"),
    ("\\.(mp4|m4v|mkv|avi|mov|webm|ts|m2ts|flv|rmvb|wmv|mpg|mpeg|iso)$", "models/local_media.dart,services/media/media_library_index.dart"),
    ("\\.(mp4|mkv|m4v|webm|mov|avi|flv)$", "state/app_state.dart"),
    ("\\.?0+$", "models/user_data.dart"),
    ("\\.[0-9a-zA-Z]{2,4}$", "services/drive/baidu_native.dart"),
    ("\\.[a-z0-9]{1,5}$", "services/subtitle/pick_entry.dart"),
    ("\\.[a-z0-9]{1,6}$", "services/drive/uc_native.dart"),
    ("\\.srt$", "services/subtitle/subtitlecat_provider.dart"),
    ("\\[.*?\\]|\\(.*?\\)|【.*?】", "services/artwork/artwork_service.dart"),
    ("\\[\\s*\\d+(?:\\.\\d+)?\\s*(?:[KMGT]i?B)\\s*\\]$", "services/drive/uc_native.dart"),
    ("\\\\b$year\\\\b", "services/media/media_library_index.dart"),
    ("\\\\b${RegExp.escape(part)}\\\\b", "services/media/media_library_index.dart"),
    ("\\bclass\\s+\\w+", "services/py_spider/py_spider.dart"),
    ("\\d+(?:\\.\\d+)+", "services/mpv_extension_io.dart"),
    ("\\d+\\s*集\\s*全", "services/follow_center/follow_catalog.dart"),
    ("\\d{1,2}:\\d{2}:\\d{2}[,.]\\d{1,3}\\s*-->\\s*\\d{1,2}:\\d{2}:\\d{2}[,.]\\d{1,3}", "services/tv_assist/tv_assist_service_io.dart"),
    ("\\s*[-_|·]\\s*", "services/kazumi/kazumi_source.dart"),
    ("^$prefix-[0-9a-f]{32}\\$", "models/viewer_identity.dart"),
    ("^($_idSrc)(?:\\\\s+as\\\\s+($_idSrc))?\\$", "services/js_spider/esm_transform.dart"),
    ("^(2160p|1080p|720p|480p|4k|uhd|bluray|blu-ray|webrip|web-dl|webdl|hdtv|remux|hdr|dv|x264|x265|h264|h265|hevc|av1|aac|dts|atmos|proper|repack)$", "services/media/media_library_index.dart"),
    ("^(?:Caused by:\\s*)?(?:[A-Za-z_$][\\w$]*\\.)+[A-Za-z_$][\\w$]*(?:Exception|Error)(?::.*)?$", "services/jar_spider/spider_host.dart"),
    ("^(?:UC(?:\\b|网盘)|优汐)", "services/drive/uc_native.dart"),
    ("^(?:application|audio|video)/(?:vnd\\.apple\\.|x-)?mpegurl$", "services/parse/web_media_candidate.dart"),
    ("^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])$", "services/tv_assist/tv_assist_service_io.dart"),
    ("^([+-])(\\d{2})$", "services/live/epg.dart"),
    ("^([+-])(\\d{2}):?(\\d{2})$", "services/live/epg.dart"),
    ("^([+-]?)(\\d*)(?:\\.(\\d*))?$", "services/relay/m3u8_purify.dart"),
    ("^([0-9a-f]{32})(?:\\.v\\d+)?$", "services/jar_spider/jar_spider.dart"),
    ("^([A-Za-z][A-Za-z0-9+.\\-]*://)([^/?#]*)([^#]*)(?:#.*)?$", "services/sync/profile_name_sync.dart"),
    ("^([a-zA-Z0-9]+)://", "core/net/system_proxy.dart"),
    ("^(\\d{1,3})\\.(\\d{1,3})\\.(\\d{1,3})\\.(\\d{1,3})$", "core/net/proxy_runtime_io.dart"),
    ("^(cookie|ua|user-agent|referer)$", "services/parse/parse_service.dart"),
    ("^(https?:|data:|skd:|file:)", "services/relay/local_relay_io.dart"),
    ("^(https?:|magnet:|thunder:|ftp:|ed2k:|/|#|javascript:)", "services/kazumi/kazumi_source.dart"),
    ("^(https?|file|proxy)://", "services/local_import_service_io.dart"),
    ("^(mp4|m4v|mkv|mov|webm|flv|ts|avi|wmv|rmvb)$", "services/download/video_download_io.dart"),
    ("^(quark|uc|baidu)$", "services/drive/drive_descriptor.dart"),
    ("^(quark|uc|baidu|115|ali|alipan)@([A-Za-z0-9_+/=-]+)$", "services/drive/drive_descriptor.dart"),
    ("^(rtmp|rtsp|mms)", "services/source_service.dart"),
    ("^(stream|original)(\\.[a-z0-9]{1,12})?$", "services/player/media_server_item_identity.dart"),
    ("^/[A-Za-z]:", "core/utils/file_url.dart,services/player/local_media_open_path.dart"),
    ("^/bt/([0-9a-fA-F]{40})/(\\d{1,6})/?$", "services/relay/local_relay_io.dart,services/torrent/magnet.dart"),
    ("^172\\.(1[6-9]|2\\d|3[01])\\.", "services/lan/lan_server_io.dart,services/tv_assist/tv_assist_service_io.dart"),
    ("^2a03:2880:", "services/artwork/tmdb_network.dart"),
    ("^69\\.63\\.", "services/artwork/tmdb_network.dart"),
    ("^AA([\\s\\S]*?)ZZ$", "services/source_service.dart"),
    ("^Dialogue:\\s*[^,]*,\\s*", "services/subtitle/subtitle_health.dart"),
    ("^Exception in thread \"[^\"]*\"\\s+(?:[A-Za-z_$][\\w$]*\\.)+[A-Za-z_$][\\w$]*(?:Exception|Error)(?::.*)?$", "services/jar_spider/spider_host.dart"),
    ("^HTTP/1\\.[01] 206\\b", "services/player/next_episode_preload.dart"),
    ("^WEBVTT(\\s|$)", "services/tv_assist/tv_assist_service_io.dart"),
    ("^[0-9a-fA-F]+$", "services/config_parser.dart"),
    ("^[0-9a-fA-F]{40}$", "services/torrent/magnet.dart"),
    ("^[0-9a-fA-F]{8,64}$", "services/drive/quark_native.dart"),
    ("^[0-9a-f]{2}$", "services/relay/stream_cache_io.dart"),
    ("^[0-9a-f]{40}$", "services/relay/stream_cache_io.dart,services/relay/stream_cache_io.dart"),
    ("^[0-9a-f]{40}(?:\\.\\d+\\.\\d+)?\\.tmp$", "services/relay/stream_cache_io.dart"),
    ("^[0-9a-zA-Z]{8,64}$", "services/drive/quark_native.dart"),
    ("^[0-9a-z_-]+$", "services/drive/uc_native.dart"),
    ("^[A-Z][一-龥]", "ui/widgets/poster_image.dart"),
    ("^[A-Za-z0-9+/_=-]+$", "services/config_parser.dart"),
    ("^[A-Za-z0-9.\\-:@\\[\\]%]+$", "services/danmaku/danmaku_endpoints.dart"),
    ("^[A-Za-z0-9._-]+$", "services/tv_assist/tv_assist_service_io.dart"),
    ("^[A-Za-z0-9_-]+$", "services/tv_assist/tv_assist_service_io.dart"),
    ("^[A-Za-z2-7]{32}$", "services/torrent/magnet.dart"),
    ("^[a-f0-9]{32}$", "services/media/media_server_service.dart"),
    ("^[a-fA-F0-9]{32}$", "services/media/media_server_service.dart"),
    ("^[a-z0-9]{1,12}$", "services/media/media_server_service.dart"),
    ("^[a-zA-Z0-9_-]+$", "services/media/media_server_service.dart,services/media/media_server_service.dart"),
    ("^[a-zA-Z][a-zA-Z0-9+.\\-]*://", "models/vod.dart"),
    ("^[：:·・，,、；;—–\\-\\s]+", "ui/immersive/hero_title_style.dart"),
    ("^\\+?\\d{11,18}$", "ui/widgets/xunlei_login_dialog.dart"),
    ("^\\.{0,2}/+", "services/drive/drive_ext.dart,services/jar_spider/spider_env.dart"),
    ("^\\[|\\]$", "core/net/system_proxy.dart"),
    ("^\\d{14}$", "services/live/epg.dart"),
    ("^\\d{16}\\|.+$", "services/family_profiles/member_backup.dart,services/viewer/member_backup_service.dart"),
    ("^\\d{6,}$", "services/drive/baidu_native.dart"),
    ("^\\s*-{2,}", "services/config_parser.dart"),
    ("^\\s*Caused by:\\s*\\S", "services/jar_spider/spider_host.dart"),
    ("^\\s*Suppressed:\\s*\\S", "services/jar_spider/spider_host.dart"),
    ("^\\s*\\.\\.\\.\\s+\\d+\\s+more\\s*$", "services/jar_spider/spider_host.dart"),
    ("^\\s*dialogue\\s*:", "services/tv_assist/tv_assist_service_io.dart"),
    ("^\\s+at\\s+\\S", "services/jar_spider/spider_host.dart"),
    ("^\\uFEFF?WEBVTT[^\\n]*(?:\\n|$)", "services/subtitle/subtitle_text.dart"),
    ("^\\w+([-+.]\\w+)*@\\w+([-.]\\w+)*\\.\\w+([-.]\\w+)*$", "services/torrent/xunlei_cloud.dart"),
    ("^_+|_+$", "services/kazumi/kazumi_rule.dart"),
    ("^assets/([^/]+)\\.(guard|bin)$", "services/jar_spider/jar_spider.dart"),
    ("^bytes 0-(\\d+)/(\\d+)$", "services/player/next_episode_preload.dart"),
    ("^bytes 0-0/[1-9]\\d*$", "services/drive/baidu_native.dart"),
    ("^bytes\\s*=\\s*(\\d+)\\s*-\\s*(\\d*)$", "services/relay/local_relay_io.dart"),
    ("^bytes\\s+(?:(\\d+)-(\\d+)|\\*)/(\\d+|\\*)$", "services/download/download_resume.dart"),
    ("^ed2k://", "services/play_result_parser.dart,services/source_service.dart"),
    ("^fe[89ab]", "services/relay/relay_access.dart"),
    ("^ftp://", "services/source_service.dart"),
    ("^https?://(127\\.0\\.0\\.1|localhost):\\d+/play", "services/parse/parse_service.dart"),
    ("^https?://(?:127\\.0\\.0\\.1|localhost):\\d+(/file/.*)$", "services/drive/drive_ext.dart"),
    ("^https?://[^/?#\\s|]+", "services/player/push_headers.dart"),
    ("^magnet:\\?", "services/torrent/magnet.dart"),
    ("^seg(\\d+)\\.ts$", "services/download/hls_fixture.dart"),
    ("^socks(5)?(h)?://", "services/fonts/hero_fonts.dart"),
    ("^thunder://", "services/source_service.dart,services/source_service.dart"),
    ("^urn:btih:(.+)$", "services/torrent/magnet.dart"),
    ("^video/(?:mp4|webm|x-flv|quicktime|x-matroska)$", "services/parse/web_media_candidate.dart"),
    ("^viewer-data/gen-(\\d+)\\.json$", "services/viewer/migration_drill.dart"),
    ("bytes\\s*=\\s*(\\d+)\\s*-", "services/relay/local_relay_io.dart"),
    ("certificate|handshake|CERTIFICATE", "services/kazumi/kazumi_source.dart"),
    ("charset\\s*=\\s*([\\w-]+)", "core/net/app_http.dart,services/js_spider/js_spider_worker.dart"),
    ("chs&eng|简英|简繁", "services/subtitle/pick_entry.dart"),
    ("douban|豆瓣|豆豆|片单", "models/site_config.dart"),
    ("eng|english|\\.en\\b", "services/subtitle/pick_entry.dart"),
    ("export\\\\s*\\\\{([\\\\s\\\\S]*?)\\\\}\\\\s*from\\\\s*[\\'\"]([^\\'\"]+)[\\'\"]\\\\s*;?", "services/js_spider/esm_transform.dart"),
    ("export\\\\s+(async\\\\s+)?function\\\\s+($_idSrc)", "services/js_spider/esm_transform.dart"),
    ("export\\\\s+(const|let|var)\\\\s+($_idSrc)", "services/js_spider/esm_transform.dart"),
    ("href=\"([^\"]+\\.whl[^\"]*)\"", "services/py_spider/py_runtime.dart"),
    ("https?://[^\"\\x27<>\\s\\\\]+?\\.(?:m3u8|mp4)(?:\\?[^\"\\x27<>\\s\\\\]*)?", "services/play_page_unwrap.dart"),
    ("https?://[^\\s\"\\]]+", "services/mpv_extension_io.dart"),
    ("https?://github\\.com/", "services/jar_spider/jar_spider_android.dart,services/jar_spider/jar_spider_android.dart"),
    ("https?://|rtmp://|rtsp://|p3p://|mitv://", "state/app_state.dart"),
    ("imageView2/0/q/\\d+/w/\\d+/h/\\d+/format/jpg", "services/discover/discover_service.dart"),
    ("import\\\\s*[\\'\"]([^\\'\"]+)[\\'\"]\\\\s*;?", "services/js_spider/esm_transform.dart"),
    ("import\\\\s*\\\\*\\\\s*as\\\\s+($_idSrc)\\\\s+from\\\\s*[\\'\"]([^\\'\"]+)[\\'\"]\\\\s*;?", "services/js_spider/esm_transform.dart"),
    ("import\\\\s*\\\\{([\\\\s\\\\S]*?)\\\\}\\\\s*from\\\\s*[\\'\"]([^\\'\"]+)[\\'\"]\\\\s*;?", "services/js_spider/esm_transform.dart"),
    ("import\\\\s+($_idSrc)\\\\s*,\\\\s*\\\\{([\\\\s\\\\S]*?)\\\\}\\\\s*from\\\\s*[\\'\"]([^\\'\"]+)[\\'\"]\\\\s*;?", "services/js_spider/esm_transform.dart"),
    ("import\\\\s+($_idSrc)\\\\s+from\\\\s*[\\'\"]([^\\'\"]+)[\\'\"]\\\\s*;?", "services/js_spider/esm_transform.dart"),
    ("magnet:\\?[^\\s<>']+", "ui/pages/detail_page.dart"),
    ("movie\\.douban\\.com/subject/(\\d+)/?[^\"]*\"[^>]*>(.*?)</a>", "services/artwork/artwork_service.dart"),
    ("sdh|听障|聽障|hearing", "services/subtitle/pick_entry.dart"),
    ("text/|json|xml", "services/drive/baidu_native.dart"),
    ("vEthernet|VMware|VirtualBox|Hyper-V|WSL|Docker|Tailscale|ZeroTier", "services/lan/lan_server_io.dart,services/tv_assist/tv_assist_service_io.dart"),
    ("video|audio|octet-stream|matroska|mpeg|mp4|webm|quicktime", "services/drive/uc_native.dart"),
    ("window\\.__HHJX_BOOTSTRAP__\\s*=\\s*", "services/parse/hhplayer_native.dart"),
    ("中文|汉语|漢語|国语|國語|\\b(zh|zho|chi|cmn|chinese|mandarin)\\b", "services/subtitle/embedded_subtitle.dart"),
    ("全\\s*\\d+\\s*集", "services/follow_center/follow_catalog.dart"),
    ("共\\s*\\d+\\s*集", "services/follow_center/follow_catalog.dart"),
    ("双语|雙語|中英|bilingual", "services/subtitle/pick_entry.dart"),
    ("夸父|夸克|quark", "services/drive/quark_native.dart"),
    ("导演剪辑|导演版|director[\\s._-]*cut|director", "services/matching/episode_matcher.dart"),
    ("未删减|无删减|uncut", "services/matching/episode_matcher.dart"),
    ("正片|标准版|standard", "services/matching/episode_matcher.dart"),
    ("第\\s*0*(\\d{1,4})\\s*[集话期]", "services/drive/uc_native.dart"),
    ("简中|简體|简体|chs|zh[-_.]?cn|\\.chi|中文", "services/subtitle/pick_entry.dart"),
    ("简体|簡體|简中|簡中|中简|中簡|\\b(chs|hans|simplified|zh-cn|zh-sg)\\b", "services/subtitle/embedded_subtitle.dart"),
    ("繁中|繁體|繁体|cht|zh[-_.]?tw|\\.chtc?", "services/subtitle/pick_entry.dart"),
    ("繁体|繁體|繁中|中繁|\\b(cht|hant|traditional|zh-tw|zh-hk|zh-mo)\\b", "services/subtitle/embedded_subtitle.dart"),
    ("词|长度|keyword|101", "services/subtitle/assrt_provider.dart"),
    ("重制|remaster", "services/matching/episode_matcher.dart"),
];

/// (枚举名, 枚举值列表)。
pub const UPSTREAM_ENUMS: &[(&str, &[&str])] = &[
    ("BackupRestoreOutcome", &["imported", "cancelled", "rejected", "failed"]),
    ("BtPlayKind", &["inline", "external", "unsupported"]),
    ("BundleImportChannel", &["localRestore", "remoteReceive"]),
    ("ContinuationStatus", &["autoPlay", "needsConfirmation", "noCandidate"]),
    ("DownloadDeleteBlockReason", &["none", "emptyPath", "externalOriginal", "notManagedCopy", "unowned", "outsideManagedRoot", "notAFile", "symlinkOrJunction", "inUse", "sharedReference", "missing", "protectedRetained", "notCompleted", "ambiguousTarget", "notOwned", "memberChanged", "permissionDenied", "fileChanged", "taskStopFailed", "protectedPath", "recordMissing", "other"]),
    ("DownloadOwnership", &["member", "legacyUnowned"]),
    ("DownloadResourceKind", &["offlineCopy", "streamCache", "externalOriginal", "legacyUnknown"]),
    ("DownloadVerification", &["unverified", "verified", "failed"]),
    ("FocusDirection", &["left", "right", "up", "down"]),
    ("FollowButtonVariant", &["primary", "secondary", "ghost", "danger", "tab", "tabSelected"]),
    ("FollowGlyph", &["play", "check", "close", "plus", "chevronRight", "chevronLeft", "search", "refresh", "calendar", "list", "folder", "sliders", "trash", "edit", "undo", "alert", "clock", "checkCircle", "more"]),
    ("FollowLaunchKind", &["openable", "needsChoice", "unavailable"]),
    ("FollowLaunchReason", &["ready", "resume", "nextUnwatched", "needsEpisodeChoice", "notFollowed", "episodeNotFound", "episodeUntrusted", "episodeUnavailable", "identityConflict", "caughtUp", "completed", "detailUnavailable", "scopeMismatch"]),
    ("FollowNotificationPermission", &["granted", "denied", "notDetermined", "unsupported"]),
    ("FollowReminderHintKind", &["none", "permissionDenied", "foregroundOnly", "recheckOnResume", "backgroundUnsupported"]),
    ("FollowSaveState", &["idle", "saving", "saved", "failed"]),
    ("FollowScheduleBucket", &["available", "estimated", "upcoming"]),
    ("FollowScheduleTrust", &["estimated", "none"]),
    ("HeroTitleOrientation", &["horizontal", "vertical"]),
    ("HeroTitleShape", &["slanted", "notched", "torn", "band"]),
    ("HistorySyncOp", &["upsert", "delete", "clearAll"]),
    ("LiveKeyAction", &["none", "closePanel", "digit", "openChannels", "openMenu", "channelUp", "channelDown", "volumeUp", "volumeDown", "toggleMute", "toggleFullscreen", "back", "showHelp", "togglePlay", "stop"]),
    ("MatchReason", &["trustedExternalId", "trustedNameAndYear", "trustedSameWork", "weakTitleOnly", "weakYearMissing", "titleMismatch", "yearConflict", "workIdConflict", "typeConflict", "seasonConflict", "seasonUnknown", "seasonMappingMissing", "specialVsRegular", "episodeNumberMismatch", "episodeRangeUnsupported", "episodePartUnsupported", "episodeMetaMissing", "dateMismatch", "dateFormatConflict", "versionConflict", "durationMismatch", "durationShorterThanPosition", "ambiguousCandidates", "humanRejected", "splitAssociation", "subscriptionContextUnknown", "siteLocalIdIgnored", "legacyEpisodeUnknown", "uniqueEpisode", "positionCarried", "restartSuggested", "incognitoNoPersist", "workIdentityAmbiguous", "runtimeTimelineCheckRequired", "versionUnknown", "durationUnknown", "negativePosition"]),
    ("MediaCorrectionKind", &["renameWork", "mergeWorks", "splitVersion", "unlinkVersion", "confirmMove"]),
    ("MediaServerCapability", &["chapters", "trickplay", "introSegments", "nativeProgress", "nativeWatched"]),
    ("MediaServerKind", &["emby", "jellyfin"]),
    ("MediaServerResumeAction", &["useLocal", "useRemote", "fromStart", "choose"]),
    ("MediaServerSkipKind", &["intro", "outro"]),
    ("MediaServerSyncAction", &["none", "push", "pull", "choose"]),
    ("MergeReason", &["accepted", "duplicateIgnored", "invalidPayload", "unknownSession", "sessionBindingMismatch", "wrongViewer", "unauthorized", "sessionRevoked", "sessionSuperseded", "ephemeralNotPersisted", "seqGap", "staleSeq", "futureClearEpoch", "clearedStaleEpoch", "futureGeneration", "staleGeneration", "deletedTombstone", "replayRequired", "notPaired", "unknownViewer", "bundleViewerMismatch", "staleBundleClearEpoch", "futureBundleClearEpoch", "concurrentWriterConflict", "invalidTarget", "invalidClearEpoch", "invalidTombstone"]),
    ("MigrationReadStatus", &["ok", "absent", "error"]),
    ("PlaybackKernelId", &["windowsFvpLibmdk", "macosFvpLibmdk", "androidOfficialExoPlayer", "androidFvpLibmdk", "androidTv", "web"]),
    ("PlayerKeyAction", &["none", "focusTimeline", "closePanel", "togglePlay", "stop", "seekBackward", "seekForward", "volumeUp", "volumeDown", "toggleMute", "toggleFullscreen", "back", "openMenu", "showHelp", "nextEpisode", "previousEpisode"]),
    ("PlayerKeyLayer", &["panel", "chrome", "root"]),
    ("PlayerPlaybackSignal", &["received", "started", "failed", "cancelled"]),
    ("PrefetchSkipReason", &["none", "disabled", "notPlaying", "stalled", "memberDisallowed", "unsupportedPlatform", "networkNotWifi", "networkUnknown", "budgetUnknown", "spaceInsufficient", "trafficInsufficient", "noNextEpisode", "unsupportedToken", "workChanged", "alreadyAttempted", "canceled", "unsupportedSource", "fetchFailed"]),
    ("ProgressOutcome", &["accepted", "ignored", "conflict"]),
    ("SyncplayRoomEventKind", &["joined", "userJoined", "userLeft", "fileChanged"]),
    ("ThroughputAvailability", &["measured", "directNoRelay", "unattributedSharedCounter", "notMeasured"]),
    ("TimelineMarkShape", &["circle", "diamond", "triangle", "square"]),
    ("UcTvPollState", &["wait", "ok", "expired", "error"]),
    ("_HeroGenre", &["horror", "period", "wuxia", "war", "crime", "scifi", "animation", "fantasy", "western", "action", "comedy", "romance", "modern", "drama"]),
    ("_HeroRegion", &["china", "japan", "korea", "latin"]),
    ("_LoginMode", &["password", "refreshToken"]),
    ("_NoticeKind", &["info", "error", "undo"]),
    ("_PanelKind", &["none", "episodes", "move", "preferences", "groupEditor", "confirmDeleteGroup"]),
    ("_PointerStatus", &["absent", "valid", "corrupted", "readError"]),
    ("_WorkKind", &["movie", "series", "variety", "unknown"]),
];

/// Dart 的 `\u4e00` 形式转 Rust regex 的 `\u{4e00}`；含 `${...}` 的是运行时模板，不可直接编译。
pub fn dart_pattern_to_rust(pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len() + 8);
    let chars: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' && i + 5 < chars.len() && chars[i + 1] == 'u'
            && chars[i + 2..i + 6].iter().all(|c| c.is_ascii_hexdigit())
        {
            let hex: String = chars[i + 2..i + 6].iter().collect();
            out.push_str(&format!("\\u{{{}}}", hex));
            i += 6;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

pub fn is_dynamic_pattern(pattern: &str) -> bool {
    pattern.contains("${")
}

pub fn constant_value(name: &str) -> Option<&'static str> {
    UPSTREAM_CONSTANTS.iter().find(|(n, _, _)| *n == name).map(|(_, v, _)| *v)
}

pub fn enum_values(name: &str) -> Option<&'static [&'static str]> {
    UPSTREAM_ENUMS.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

/// Rust regex crate 不支持 look-around：将常见 Dart 环视转为等价的边界消费形式。
pub fn approximate_lookaround(pattern: &str) -> String {
    pattern
        .replace("(?<!\\d)", "(?:^|\\D)")
        .replace("(?!\\d)", "(?:$|\\D)")
        .replace("(?<![a-z0-9])", "(?:^|[^a-z0-9])")
        .replace("(?![a-z0-9])", "(?:$|[^a-z0-9])")
        .replace("(?<![^a-z0-9])", "(?:^|[a-z0-9])")
        .replace("(?![^a-z0-9])", "(?:$|[a-z0-9])")
        .replace("(?<=[\\s\\-—–_])", "(?:[\\s\\-—–_])")
        .replace("(?=\\s|$)", "(?:\\s|$)")
}

pub fn has_lookaround(pattern: &str) -> bool {
    pattern.contains("(?<") || pattern.contains("(?=") || pattern.contains("(?!")
}

pub fn test_regex(pattern: &str, text: &str) -> Value {
    if is_dynamic_pattern(pattern) {
        return json!({"compiled": false, "matched": false, "dynamic": true,
                      "error": "运行时 Dart 插值模板，需先代入变量"});
    }
    let rust_pat = dart_pattern_to_rust(pattern);
    let mut approximated = false;
    let compiled = match Regex::new(&rust_pat) {
        Ok(_) => rust_pat.to_string(),
        Err(_) if has_lookaround(&rust_pat) => {
            approximated = true;
            approximate_lookaround(&rust_pat)
        }
        Err(e) => return json!({"compiled": false, "matched": false, "dynamic": false,
                                "error": format!("{}", e), "rust_pattern": rust_pat}),
    };
    match Regex::new(&compiled) {
        Ok(re) => {
            let captures: Vec<Value> = re.captures(text)
                .map(|c| c.iter().map(|m| json!(m.map(|x| x.as_str()))).collect())
                .unwrap_or_default();
            json!({"compiled": true, "matched": re.is_match(text), "dynamic": false,
                   "approximated": approximated, "captures": captures, "rust_pattern": compiled})
        }
        Err(e) => json!({"compiled": false, "matched": false, "dynamic": false,
                         "approximated": approximated,
                         "error": format!("{}", e), "rust_pattern": compiled}),
    }
}

pub fn handle(q: &Value) -> Value {
    let op = q.get("op").and_then(Value::as_str).unwrap_or("stats");
    let keyword = q.get("keyword").and_then(Value::as_str).unwrap_or("").to_lowercase();
    let kw = |s: &str| keyword.is_empty() || s.to_lowercase().contains(&keyword);
    match op {
        "stats" => json!({
            "constant_count": UPSTREAM_CONSTANTS.len(),
            "regex_count": UPSTREAM_REGEXPS.len(),
            "static_regex_count": UPSTREAM_REGEXPS.iter().filter(|(p, _)| !is_dynamic_pattern(p)).count(),
            "dynamic_regex_count": UPSTREAM_REGEXPS.iter().filter(|(p, _)| is_dynamic_pattern(p)).count(),
            "enum_count": UPSTREAM_ENUMS.len(),
            "enum_value_count": UPSTREAM_ENUMS.iter().map(|(_, v)| v.len()).sum::<usize>(),
        }),
        "constants" => json!(UPSTREAM_CONSTANTS.iter()
            .filter(|(n, v, s)| kw(n) || kw(v) || kw(s))
            .map(|(n, v, s)| json!({"name": n, "value": v, "source": s})).collect::<Vec<_>>()),
        "regexps" => json!(UPSTREAM_REGEXPS.iter()
            .filter(|(p, s)| kw(p) || kw(s))
            .map(|(p, s)| json!({"pattern": p, "source": s, "dynamic": is_dynamic_pattern(p)}))
            .collect::<Vec<_>>()),
        "enums" => json!(UPSTREAM_ENUMS.iter()
            .filter(|(n, v)| kw(n) || v.iter().any(|x| kw(x)))
            .map(|(n, v)| json!({"name": n, "values": v})).collect::<Vec<_>>()),
        "const" => match q.get("name").and_then(Value::as_str).and_then(constant_value) {
            Some(v) => json!({"found": true, "name": q["name"], "value": v}),
            None => json!({"found": false, "name": q["name"]}),
        },
        "enum" => match q.get("name").and_then(Value::as_str).and_then(enum_values) {
            Some(v) => json!({"found": true, "name": q["name"], "values": v}),
            None => json!({"found": false, "name": q["name"]}),
        },
        "regex" => match q.get("pattern").and_then(Value::as_str) {
            Some(p) => json!({"found": UPSTREAM_REGEXPS.iter().any(|(x, _)| *x == p), "pattern": p}),
            None => json!({"found": false}),
        },
        "test_regex" => {
            let pat = q.get("pattern").and_then(Value::as_str).unwrap_or("");
            let text = q.get("text").and_then(Value::as_str).unwrap_or("");
            test_regex(pat, text)
        }
        "search" => {
            let mut hits = Vec::new();
            for (n, v, s) in UPSTREAM_CONSTANTS {
                if kw(n) || kw(v) || kw(s) { hits.push(json!({"kind": "const", "key": n, "value": v, "source": s})); }
            }
            for (p, s) in UPSTREAM_REGEXPS {
                if kw(p) || kw(s) { hits.push(json!({"kind": "regex", "key": p, "source": s})); }
            }
            for (n, v) in UPSTREAM_ENUMS {
                if kw(n) || v.iter().any(|x| kw(x)) { hits.push(json!({"kind": "enum", "key": n, "values": v})); }
            }
            json!(hits)
        }
        "audit" => {
            let corpus = q.get("corpus").and_then(Value::as_str).unwrap_or("");
            let mut miss_c = 0; let mut miss_r = 0; let mut miss_e = 0;
            for (n, v, _) in UPSTREAM_CONSTANTS { if !corpus.contains(*n) && !corpus.contains(*v) { miss_c += 1; } }
            for (p, _) in UPSTREAM_REGEXPS { if !corpus.contains(*p) { miss_r += 1; } }
            for (n, _) in UPSTREAM_ENUMS { if !corpus.contains(*n) { miss_e += 1; } }
            json!({"constant_miss": miss_c, "regex_miss": miss_r, "enum_miss": miss_e,
                   "constant_total": UPSTREAM_CONSTANTS.len(), "regex_total": UPSTREAM_REGEXPS.len(),
                   "enum_total": UPSTREAM_ENUMS.len()})
        }
        _ => json!({"error": "unknown v340_upstream_contract_ops op", "op": op}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_counts() {
        assert_eq!(UPSTREAM_CONSTANTS.len(), 84);
        assert_eq!(UPSTREAM_REGEXPS.len(), 245);
        assert_eq!(UPSTREAM_ENUMS.len(), 48);
    }

    #[test]
    fn dart_unicode_escape() {
        assert_eq!(dart_pattern_to_rust(r"[\u4e00-\u9fff]{2,}"), r"[\u{4e00}-\u{9fff}]{2,}");
    }

    #[test]
    fn regex_matches_upstream_cases() {
        let r = test_regex(r"^/[A-Za-z]:", "/C:/Movies/a.mp4");
        assert_eq!(r["matched"].as_bool(), Some(true));
        let r2 = test_regex(r"(?<!\d)(4320|2160|1440|1080|720|540|480|360)(?!\d)", "1080P");
        assert_eq!(r2["compiled"].as_bool(), Some(true));
        assert_eq!(r2["approximated"].as_bool(), Some(true));
        assert_eq!(r2["matched"].as_bool(), Some(true));
        let r3 = test_regex(r"^172\.(1[6-9]|2\d|3[01])\.", "172.16.0.1");
        assert_eq!(r3["matched"].as_bool(), Some(true));
    }

    #[test]
    fn dynamic_regex_rejected() {
        let r = test_regex(r"(?:^|;\s*)${RegExp.escape(name)}=([^;]*)", "a=1");
        assert_eq!(r["dynamic"].as_bool(), Some(true));
        assert_eq!(r["compiled"].as_bool(), Some(false));
    }

    #[test]
    fn constants_and_enums() {
        assert!(constant_value("filterGraph").unwrap().contains("loudnorm"));
        assert!(enum_values("DownloadDeleteBlockReason").unwrap().len() >= 10);
        assert!(constant_value("_apiKey").unwrap().contains("redacted"));
    }
}
