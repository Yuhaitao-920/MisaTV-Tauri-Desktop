/** v3.40 上游可执行契约目录与对照面板：static const / RegExp / enum。 */
import { V340UpstreamContractOpsHandle } from './api';

/** 轻量提示，保持本模块纯数据、不依赖 main.ts，便于规则模块安全导入。 */
function notify(message: string): void {
  const host = document.getElementById('toast-host') || document.body;
  const el = document.createElement('div');
  el.className = 'v340-toast';
  el.textContent = message;
  host.appendChild(el);
  window.setTimeout(() => el.remove(), 2200);
}

export interface UpstreamConst { name: string; type: string; value: string; source: string; }
export interface UpstreamRegex { pattern: string; source: string; dynamic: boolean; }
export interface UpstreamEnum { name: string; values: string[]; source: string; }

export const UPSTREAM_CONSTANTS: UpstreamConst[] = [
  { name: "_androidDeviceChannel", type: "MethodChannel", value: "MethodChannel( 'com.kniephos.kniephos/sleep_inhibitor', )", source: "ui/pages/player_page.dart" },
  { name: "_api", type: "String", value: "'https://hhjx.hhplayer.com/api/parse'", source: "services/parse/hhplayer_native.dart" },
  { name: "_apiKey", type: "String", value: "<upstream-literal-redacted>", source: "services/jar_spider/hyms_native.dart" },
  { name: "_apiSign", type: "String", value: "<upstream-literal-redacted>", source: "services/jar_spider/hyms_native.dart" },
  { name: "_base", type: "String", value: "'https://u.gslock.com'", source: "services/jar_spider/hyms_native.dart" },
  { name: "_biliTimelineUrl", type: "String", value: "'https://api.bilibili.com/pgc/web/timeline?types=1&before=0&after=6'", source: "services/kazumi/kazumi_source.dart" },
  { name: "_biliTtl", type: "Duration", value: "Duration(hours: 1)", source: "services/kazumi/kazumi_source.dart" },
  { name: "_budget", type: "Duration", value: "Duration(seconds: 45)", source: "services/parse/parse_service.dart" },
  { name: "_cacheVersion", type: "String", value: "'v9'", source: "services/artwork/artwork_service.dart" },
  { name: "_channel", type: "MethodChannel", value: "MethodChannel('misatv/process_job')", source: "core/platform/process_job_io.dart" },
  { name: "_connectTimeout", type: "Duration", value: "Duration(seconds: 15)", source: "services/webdav/dav_service.dart" },
  { name: "_deadTargetTtl", type: "Duration", value: "Duration(seconds: 120)", source: "services/relay/local_relay_io.dart" },
  { name: "_defaultUa", type: "String", value: "'Mozilla/5.0 (X11", source: "services/parse/hhplayer_native.dart" },
  { name: "_desktopUa", type: "String", value: "'Mozilla/5.0 (Windows NT 10.0", source: "services/artwork/artwork_service.dart" },
  { name: "_detailTtl", type: "Duration", value: "Duration(seconds: 45)", source: "services/source_service.dart" },
  { name: "_deviceFamilyLimits", type: "FamilyLimits", value: "( maxRating: 18, allowSearch: true, allowDownloads: true, )", source: "state/app_state.dart" },
  { name: "_deviceId", type: "String", value: "<upstream-literal-redacted>", source: "services/jar_spider/hyms_native.dart" },
  { name: "_failureTtl", type: "Duration", value: "Duration(minutes: 1)", source: "services/artwork/artwork_service.dart" },
  { name: "_fallbackWait", type: "Duration", value: "Duration(milliseconds: 1800)", source: "services/artwork/artwork_service.dart" },
  { name: "_flag", type: "String", value: "'WebDAV'", source: "ui/pages/dav_browse_page.dart" },
  { name: "_imageKey", type: "Key", value: "Key('timeline-preview-image')", source: "ui/widgets/timeline_preview/timeline_preview_layer.dart" },
  { name: "_initSign", type: "String", value: "<upstream-literal-redacted>", source: "services/jar_spider/hyms_native.dart" },
  { name: "_jsonTimeout", type: "Duration", value: "Duration(seconds: 8)", source: "services/parse/parse_service.dart" },
  { name: "_kazumiMirror", type: "String", value: "'https://api.kazumi.fyi'", source: "services/kazumi/kazumi_source.dart" },
  { name: "_newProfile", type: "String", value: "'__new__'", source: "ui/widgets/name_input_dialog.dart" },
  { name: "_oneShotWaitTimeout", type: "Duration", value: "Duration(seconds: 45)", source: "services/jar_spider/jar_spider.dart" },
  { name: "_origin", type: "String", value: "'https://hhjx.hhplayer.com'", source: "services/parse/hhplayer_native.dart" },
  { name: "_overlayDeleted", type: "Object", value: "Object()", source: "services/local_store.dart" },
  { name: "_popularPath", type: "String", value: "'/kazumi/v1/popular/subjects'", source: "services/kazumi/kazumi_source.dart" },
  { name: "_requestTimeout", type: "Duration", value: "Duration(seconds: 45)", source: "services/webdav/dav_service.dart" },
  { name: "_seasonCalendarPath", type: "String", value: "'/kazumi/v1/calendar/season'", source: "services/kazumi/kazumi_source.dart" },
  { name: "_seasonTtl", type: "Duration", value: "Duration(hours: 6)", source: "services/kazumi/kazumi_source.dart" },
  { name: "_servePollInterval", type: "Duration", value: "Duration(milliseconds: 120)", source: "services/jar_spider/jar_spider.dart" },
  { name: "_sourceTimeout", type: "Duration", value: "Duration(seconds: 4)", source: "services/artwork/artwork_service.dart" },
  { name: "_spacing", type: "Duration", value: "Duration(milliseconds: 50)", source: "services/artwork/artwork_service.dart" },
  { name: "_successTtl", type: "Duration", value: "Duration(days: 7)", source: "services/artwork/artwork_service.dart" },
  { name: "_timeKey", type: "Key", value: "Key('timeline-preview-time')", source: "ui/widgets/timeline_preview/timeline_preview_layer.dart" },
  { name: "_tlsTimeout", type: "Duration", value: "Duration(seconds: 15)", source: "services/party/syncplay_client.dart" },
  { name: "_trendingTtl", type: "Duration", value: "Duration(hours: 1)", source: "services/kazumi/kazumi_source.dart" },
  { name: "_weekdayNames", type: "List<String>", value: "[ '周一', '周二', '周三', '周四', '周五', '周六', '周日', ]", source: "services/kazumi/kazumi_source.dart" },
  { name: "announceInterval", type: "Duration", value: "Duration(seconds: 5)", source: "services/lan/lan_discovery_io.dart" },
  { name: "assetPath", type: "String", value: "'assets/aria2/aria2c.exe'", source: "services/torrent/aria2_sidecar.dart" },
  { name: "bodyFontFamily", type: "String", value: "'Microsoft YaHei UI'", source: "core/theme/app_theme.dart" },
  { name: "bodyFontFamilyFallback", type: "List<String>", value: "[ 'Microsoft YaHei', // 全功能版回退到随包 MiSans；TV 版没有该字体，会继续往后面的系统字体找。 'MiSans', 'Segoe UI', 'Segoe UI Emoji', ]", source: "core/theme/app_theme.dart" },
  { name: "commitIntentPath", type: "String", value: "'viewer-data/commit.intent.json'", source: "services/viewer/migration_drill.dart" },
  { name: "commitMarkerPath", type: "String", value: "'viewer-data/committed.json'", source: "services/viewer/migration_drill.dart" },
  { name: "cooldownLevels", type: "List<Duration>", value: "[ Duration(minutes: 15), Duration(hours: 2), Duration(hours: 24), ]", source: "services/source_circuit_breaker.dart" },
  { name: "curlUnavailable", type: "String", value: "'curl_unavailable'", source: "services/js_spider/js_curl_http.dart" },
  { name: "debounce", type: "Duration", value: "Duration(milliseconds: 80)", source: "services/timeline_preview/timeline_preview_contract.dart" },
  { name: "defaultRemotePath", type: "String", value: "'/MisaTV/sync.json'", source: "models/sync_settings.dart" },
  { name: "deviceTtl", type: "Duration", value: "Duration(seconds: 18)", source: "services/lan/lan_discovery_io.dart" },
  { name: "documentKey", type: "String", value: "'kniephos.mediaServer.sync.document'", source: "services/media/media_server_sync_service.dart" },
  { name: "favoriteCategory", type: "String", value: "'favorite'", source: "services/viewer/migration_drill.dart" },
  { name: "filterGraph", type: "String", value: "'[ai0]loudnorm=I=-16:TP=-1.5:LRA=11[ao]'", source: "services/player/audio_loudness_processor.dart" },
  { name: "focusCurve", type: "Curve", value: "Curves.easeOutCubic", source: "ui/immersive/immersive_tokens.dart" },
  { name: "focusDuration", type: "Duration", value: "Duration(milliseconds: 145)", source: "ui/immersive/immersive_tokens.dart" },
  { name: "fontFamilyFallback", type: "List<String>", value: "[ 'Microsoft YaHei UI', 'Microsoft YaHei', 'Segoe UI', 'Segoe UI Emoji', 'Noto Sans CJK SC', 'sans-serif', ]", source: "core/theme/app_theme.dart" },
  { name: "historyCategory", type: "String", value: "'history'", source: "services/viewer/migration_drill.dart" },
  { name: "hostDefaultUa", type: "Map<String, String>", value: "{ 'live.ottiptv.cc': 'qqlive', }", source: "services/live_service.dart" },
  { name: "http4xx", type: "String", value: "'http_4xx'", source: "services/js_spider/js_curl_http.dart" },
  { name: "http5xx", type: "String", value: "'http_5xx'", source: "services/js_spider/js_curl_http.dart" },
  { name: "indexKey", type: "String", value: "'kniephos.mediaLibrary.index.local'", source: "services/media/media_library_service.dart" },
  { name: "kFamilyAllowanceStoreKey", type: "String", value: "'kniephos.family.allowances.v1'", source: "state/app_state.dart" },
  { name: "keyBase", type: "String", value: "'kniephos.followReminders'", source: "services/follow_reminders/follow_reminder_store.dart" },
  { name: "keyPrefix", type: "String", value: "'kniephos.offlineDownload.settings.'", source: "services/download/download_settings.dart" },
  { name: "killSwitch", type: "String", value: "'kill_switch'", source: "services/js_spider/js_curl_http.dart" },
  { name: "latestUrl", type: "String", value: "'https://api.github.com/repos/$kGithubRepo/releases/latest'", source: "services/update/update_service.dart" },
  { name: "legacyPath", type: "String", value: "'legacy/viewer-data.json'", source: "services/viewer/migration_drill.dart" },
  { name: "legacyResource", type: "String", value: "'sync.json'", source: "services/viewer/legacy_sync_guard.dart" },
  { name: "loadTimeout", type: "Duration", value: "Duration(milliseconds: 5000)", source: "services/timeline_preview/timeline_preview_contract.dart" },
  { name: "nonzeroExit", type: "String", value: "'nonzero_exit'", source: "services/js_spider/js_curl_http.dart" },
  { name: "pointerPath", type: "String", value: "'viewer-data/active.json'", source: "services/viewer/migration_drill.dart" },
  { name: "providerTimeout", type: "Duration", value: "Duration(milliseconds: 1500)", source: "services/timeline_preview/timeline_preview_contract.dart" },
  { name: "sampleInterval", type: "Duration", value: "Duration(seconds: 2)", source: "services/player/drive_slow_switch.dart" },
  { name: "searchCategory", type: "String", value: "'search'", source: "services/viewer/migration_drill.dart" },
  { name: "settingsKey", type: "String", value: "'kniephos.mediaLibrary.settings.local'", source: "services/media/media_library_service.dart" },
  { name: "skipCategory", type: "String", value: "'skip'", source: "services/viewer/migration_drill.dart" },
  { name: "spawnError", type: "String", value: "'spawn_error'", source: "services/js_spider/js_curl_http.dart" },
  { name: "storageKey", type: "String", value: "'source_quality_prefs_v1'", source: "services/matching/source_ranking.dart" },
  { name: "subtitleCategory", type: "String", value: "'subtitle'", source: "services/viewer/migration_drill.dart" },
  { name: "syncCooldown", type: "Duration", value: "Duration(seconds: 10)", source: "services/party/watch_party.dart" },
  { name: "tempDirError", type: "String", value: "'temp_dir_error'", source: "services/js_spider/js_curl_http.dart" },
  { name: "timelineImageTimeout", type: "Duration", value: "Duration(seconds: 8)", source: "services/media/media_server_service.dart" },
  { name: "unsupportedMessage", type: "String", value: "'浏览器预览版不能开启手机协助本机服务，请在桌面或电视端使用；遥控器操作不受影响'", source: "services/tv_assist/tv_assist_service_web.dart" },
];

export const UPSTREAM_REGEXPS: UpstreamRegex[] = [
  { pattern: "#(?!\\uFE0F?\\u20E3)", source: "core/utils/text_utils.dart", dynamic: false },
  { pattern: "#(?=\\uFE0F?\\u20E3)", source: "core/utils/text_utils.dart", dynamic: false },
  { pattern: "#EXT-X-DISCONTINUITY[\\s\\S]*?(?=#EXT-X-DISCONTINUITY|$)", source: "services/relay/m3u8_purify.dart", dynamic: false },
  { pattern: "#EXTINF:([\\d\\.]+)\\b", source: "services/relay/m3u8_purify.dart", dynamic: false },
  { pattern: "#[0-9]+[\\s\\S]*$", source: "services/jar_spider/spider_failure.dart", dynamic: false },
  { pattern: "((?:19|20)\\d{2})\\s*\\)\\s*$", source: "services/discover/discover_service.dart", dynamic: false },
  { pattern: "(?:^|;\\\\s*)${RegExp.escape(name)}=([^;]*)", source: "services/drive/baidu_native.dart", dynamic: true },
  { pattern: "(?:^|[:,])${RegExp.escape(name)}=(\"[^\"]*\"|[^,]*)", source: "services/download/hls_playlist.dart", dynamic: true },
  { pattern: "(?:^|[\\]\\s._-])0*(\\d{1,3})[\\s.~_-]+(?:4k|2k|2160p|1080p|720p)(?![a-z0-9])", source: "services/drive/uc_native.dart", dynamic: false },
  { pattern: "(?:^|[^\\p{L}\\p{N}])0*(\\d{1,2})\\s*[xX]\\s*0*(\\d{1,4})(?=$|[^\\p{L}\\p{N}])", source: "services/matching/episode_normalizer.dart", dynamic: false },
  { pattern: "(?:^|[^\\p{L}\\p{N}])0*(\\d{1,4})\\s*(?:集|话|期)?(?=$|[^\\p{L}\\p{N}])", source: "services/matching/episode_normalizer.dart", dynamic: false },
  { pattern: "(?:^|[^a-z0-9])0*(\\d{1,3})(?=\\.[a-z0-9]{1,5}$|\\s*$)", source: "services/drive/uc_native.dart", dynamic: false },
  { pattern: "(?:^|[^a-z0-9])[Ee][Pp]?\\s*0*(\\d{1,4})(?![0-9])", source: "services/drive/uc_native.dart", dynamic: false },
  { pattern: "(?:^|[^a-z])${RegExp.escape(title.toLowerCase())}(?:\\$|[^a-z])", source: "services/matching/title_matching.dart", dynamic: true },
  { pattern: "(?:ep|第|e)\\s?(\\d{1,4})", source: "services/artwork/artwork_service.dart", dynamic: false },
  { pattern: "(?:http\\s*|status(?:code)?\\s*[:=]?\\s*)403\\b", source: "services/jar_spider/spider_failure.dart", dynamic: false },
  { pattern: "(?:var|let|const)\\s+(?:main|vid|url|videoUrl)\\s*=\\s*[\"\\x27]([^\"\\x27]+)[\"\\x27]", source: "services/play_page_unwrap.dart", dynamic: false },
  { pattern: "(?:上篇|下篇|上部|下部|前篇|后篇|[（(【\\[][上下][）)】\\]]|(?:^|[\\s._-])[上下]集|part\\s*[12一二]|前編|後編|前编|后编)", source: "services/matching/episode_matcher.dart", dynamic: false },
  { pattern: "(?:合集|连播|合辑|全\\s*\\d+\\s*[集话期]|\\d+\\s*[-~～至到]\\s*\\d+\\s*[集话期])", source: "services/matching/episode_matcher.dart", dynamic: false },
  { pattern: "(?:第\\\\s*$_episodeNumber\\\\s*[集话話回]", source: "services/matching/title_matching.dart", dynamic: false },
  { pattern: "(?<!\\d)(4320|2160|1440|1080|720|540|480|360)(?!\\d)", source: "services/player/episode_qualities.dart", dynamic: false },
  { pattern: "(?<=[\\s\\-—–_])(?:19|20)\\d{2}(?=\\s|$)", source: "services/subtitle/normalize_query.dart", dynamic: false },
  { pattern: "(Guard|Amns)$", source: "services/jar_spider/jar_spider.dart", dynamic: false },
  { pattern: "([\\d.]+)\\s*([KMGT])B", source: "ui/widgets/xunlei_share_view.dart", dynamic: false },
  { pattern: "(\\d+|\\D+)", source: "services/drive/drive_descriptor.dart,services/drive/drive_descriptor.dart", dynamic: false },
  { pattern: "(\\d{1,2}):(\\d{2}):(\\d{2})[,.](\\d{1,3})\\s*-->\\s*", source: "services/subtitle/subtitle_health.dart", dynamic: false },
  { pattern: "(^|;\\\\s*)${RegExp.escape(key)}=[^;]*", source: "services/drive/quark_session_io.dart", dynamic: true },
  { pattern: "(^|[-_.])${RegExp.escape(token)}([-_.]|\\$)", source: "services/update/update_service.dart", dynamic: true },
  { pattern: "(^|[/?&=_.-])(ads?|adv|advert(ise(ment)?)?|commercial|preroll|pre-roll|midroll|mid-roll|postroll|post-roll|sponsor|scte|vast|vmap|interstitial|bumper)([/?&=_.-]|$)", source: "services/relay/m3u8_purify.dart", dynamic: false },
  { pattern: "(^|[0-9])(a|b|rc|dev)[0-9]", source: "services/py_spider/py_runtime.dart", dynamic: false },
  { pattern: "(^|[;}])([ \\t]*)export\\s+(?:(default)\\s+)?class\\b", source: "services/js_spider/esm_transform.dart", dynamic: false },
  { pattern: "(^|[^a-z0-9])(hevc|x265|h\\.?265)([^a-z0-9]|$)", source: "services/torrent/magnet.dart", dynamic: false },
  { pattern: "(^|\\/)(readme|readme\\.txt|readme\\.md|.*\\.nfo|.*\\.sfv|.*\\.md5|.*\\.url|.*\\.ini|.*\\.ds_store)$", source: "services/subtitle/pick_entry.dart", dynamic: false },
  { pattern: "(^|\\/)\\.", source: "services/subtitle/pick_entry.dart", dynamic: false },
  { pattern: "(^|\\/)__MACOSX\\/", source: "services/subtitle/pick_entry.dart", dynamic: false },
  { pattern: "(media|initialization|sourceURL)=\"([^\"]+)\"", source: "services/relay/local_relay_io.dart", dynamic: false },
  { pattern: "(优汐|uc).*智", source: "services/jar_spider/jar_spider.dart", dynamic: false },
  { pattern: "(第|篇|季|章|剧场版|ova|oad|special|final|最终|完结|前传|后传|外传|特别|上篇|下篇|中篇|part|[0-9])", source: "services/artwork/artwork_service.dart", dynamic: false },
  { pattern: ",\\s*(?=[A-Za-z0-9_\\-]+=)", source: "core/net/app_http.dart", dynamic: false },
  { pattern: "/([0-9]+)$", source: "services/drive/uc_native.dart", dynamic: false },
  { pattern: "/chunk|/proxy|/play", source: "ui/pages/history_page.dart", dynamic: false },
  { pattern: "/provide/vod/?$", source: "services/config_parser.dart", dynamic: false },
  { pattern: "/public/(p\\d+)\\.jpg", source: "services/artwork/artwork_service.dart", dynamic: false },
  { pattern: "/subject/(\\d+)", source: "services/discover/discover_service.dart", dynamic: false },
  { pattern: "2160p|1080p|720p|480p|4k|h26[45]|x26[45]|hevc|avc|", source: "services/artwork/artwork_service.dart", dynamic: false },
  { pattern: "<$name[^>]*>([^<]*)</$name>", source: "services/media/local_media_scan_source_io.dart", dynamic: false },
  { pattern: "<BaseURL>([^<]+)</BaseURL>", source: "services/relay/local_relay_io.dart", dynamic: false },
  { pattern: "<d\\b([^>]*)>([\\s\\S]*?)</d>", source: "services/danmaku/danmaku_xml.dart", dynamic: false },
  { pattern: "<td\\b[^>]*>([\\s\\S]*?)</td>", source: "services/subtitle/subtitlecat_provider.dart", dynamic: false },
  { pattern: "<tr\\b[^>]*>([\\s\\S]*?)</tr>", source: "services/subtitle/subtitlecat_provider.dart", dynamic: false },
  { pattern: "AppSx|AppTT|AppSK", source: "services/jar_spider/jar_spider.dart", dynamic: false },
  { pattern: "Could not find or load main class (\\S+)", source: "services/jar_spider/jar_spider.dart", dynamic: false },
  { pattern: "HTTP/1\\.[01]\\s+(\\d{3})", source: "services/jar_spider/jar_spider.dart", dynamic: false },
  { pattern: "No module named '([^']+)'", source: "services/py_spider/py_spider.dart", dynamic: false },
  { pattern: "NoClassDefFoundError: ([^\\s]+)", source: "services/jar_spider/jar_spider.dart", dynamic: false },
  { pattern: "ProxyEnable\\s+REG_DWORD\\s+0x([0-9a-fA-F]+)", source: "services/fonts/hero_fonts.dart", dynamic: false },
  { pattern: "ProxyEnable\\s+REG_DWORD\\s+0x1\\b", source: "services/jar_spider/jar_spider.dart", dynamic: false },
  { pattern: "ProxyServer\\s+REG_SZ\\s+(.+)", source: "services/fonts/hero_fonts.dart,services/jar_spider/jar_spider.dart", dynamic: false },
  { pattern: "URI=\"(.+?)\"", source: "services/relay/m3u8_purify.dart", dynamic: false },
  { pattern: "URI=\"([^\"]*)\"", source: "services/relay/local_relay_io.dart", dynamic: false },
  { pattern: "[ \\t\\n\\r]", source: "core/utils/json_utils.dart", dynamic: false },
  { pattern: "[!'()*]", source: "services/artwork/artwork_service.dart", dynamic: false },
  { pattern: "[\"\\\\\\x00-\\x1F]", source: "services/media/media_server_service.dart", dynamic: false },
  { pattern: "[\"\\x27](/[^\"\\x27<>\\s\\\\]*?\\.(?:m3u8|mp4)(?:\\?[^\"\\x27<>\\s\\\\]*)?)[\"\\x27]", source: "services/play_page_unwrap.dart", dynamic: false },
  { pattern: "[$idPart]", source: "core/utils/json_utils.dart", dynamic: false },
  { pattern: "[$idStart]", source: "core/utils/json_utils.dart", dynamic: false },
  { pattern: "[,，/、;；|]+", source: "ui/pages/detail_page.dart", dynamic: false },
  { pattern: "[,，/、|;；]+", source: "ui/immersive/hero_title_style.dart", dynamic: false },
  { pattern: "[-/~/·:：|_]", source: "services/danmaku/danmaku_query.dart", dynamic: false },
  { pattern: "[-—–~]", source: "services/subtitle/normalize_query.dart", dynamic: false },
  { pattern: "[:*?\"<>|]", source: "services/tv_assist/tv_assist_service_io.dart", dynamic: false },
  { pattern: "[=?&/]$", source: "services/parse/parse_service.dart", dynamic: false },
  { pattern: "[?&](token|key|secret|password|auth)=[^\\s&]+", source: "ui/tv_assist/tv_assist_panel.dart", dynamic: false },
  { pattern: "[A-Za-z0-9+/=]{64,}", source: "services/config_parser.dart", dynamic: false },
  { pattern: "[Ss]\\d{1,2}\\s*[Ee]\\s*0*(\\d{1,4})", source: "services/drive/uc_native.dart", dynamic: false },
  { pattern: "[\\-.\\s]\\s?(\\d{1,2})(?![0-9])", source: "services/artwork/artwork_service.dart", dynamic: false },
  { pattern: "[\\r\\n]", source: "services/drive/uc_tv_token.dart,services/player/external_playlist_io.dart", dynamic: false },
  { pattern: "[\\s.\\-_,/+&]", source: "services/subtitle/normalize_query.dart", dynamic: false },
  { pattern: "[\\s._\\-\\[\\](){}（）【】]+", source: "services/subtitle/pick_entry.dart", dynamic: false },
  { pattern: "[\\s<>']", source: "services/parse/parse_service.dart", dynamic: false },
  { pattern: "[\\s<>]", source: "services/parse/parse_service.dart", dynamic: false },
  { pattern: "[\\s\\\\]", source: "services/player/push_headers.dart,services/sync/subscription_links.dart", dynamic: false },
  { pattern: "[\\u061c\\u200b-\\u200f\\u202a-\\u202e\\u2060\\u2066-\\u2069\\ufeff]", source: "services/jar_spider/jar_cache_spec.dart", dynamic: false },
  { pattern: "[\\u4e00-\\u9fff\\u3040-\\u30ff\\uac00-\\ud7af]", source: "ui/immersive/hero_title_style.dart", dynamic: false },
  { pattern: "[\\u4e00-\\u9fff]{2,}", source: "services/subtitle/assrt_provider.dart,services/subtitle/normalize_query.dart", dynamic: false },
  { pattern: "[\\uac00-\\ud7af\\u1100-\\u11ff\\u3130-\\u318f]", source: "ui/immersive/hero_title_style.dart", dynamic: false },
  { pattern: "[^0-9a-z\\u4e00-\\u9fff]+", source: "services/subtitle/subtitlecat_provider.dart,services/torrent/magnet.dart", dynamic: false },
  { pattern: "[^A-Za-z0-9._-]", source: "services/subtitle/subtitle_package_store_io.dart", dynamic: false },
  { pattern: "[^a-z0-9]+", source: "services/kazumi/kazumi_rule.dart", dynamic: false },
  { pattern: "[a-z\\u4e00-\\u9fa5]", source: "services/artwork/artwork_service.dart", dynamic: false },
  { pattern: "[：:·・，,、；;—–\\-\\s]+$", source: "ui/immersive/hero_title_style.dart", dynamic: false },
  { pattern: "\\$\\{([A-Za-z0-9_:-]+)\\}|\\{([A-Za-z0-9_:-]+)\\}", source: "services/live/catchup.dart", dynamic: false },
  { pattern: "\\(([\\s\\S]*)\\)\\s*;?\\s*$", source: "services/parse/parse_service.dart", dynamic: false },
  { pattern: "\\.(?:mp4|mkv|avi|mov|m4v|ts|m2ts|flv|wmv|webm|m3u8)\\s*$", source: "services/drive/uc_native.dart", dynamic: false },
  { pattern: "\\.(?:ts|m4s|mp2t|m4a|aac|key|vtt|srt)$|(?:^|/)(?:init|seg(?:ment)?|chunk|frag(?:ment)?)[-_.\\d]*\\.mp4$", source: "services/parse/web_media_candidate.dart", dynamic: false },
  { pattern: "\\.([a-z0-9]{1,5})$", source: "services/subtitle/pick_entry.dart", dynamic: false },
  { pattern: "\\.(html?|php|jsp|aspx?)([?#]|$)", source: "services/parse/parse_service.dart", dynamic: false },
  { pattern: "\\.(m3u8|mp4|flv|mkv|mov|m4v|mp2t|ts|m4s)([?#]|$)", source: "services/parse/parse_service.dart", dynamic: false },
  { pattern: "\\.(m3u8|mp4|flv|mkv|ts|m4v|mpd|webm|mov|avi)(\\?|#|$)", source: "services/kazumi/kazumi_source.dart", dynamic: false },
  { pattern: "\\.(m3u8|mp4|mkv|m4v|webm)$", source: "services/player/next_episode_preload.dart", dynamic: false },
  { pattern: "\\.(mkv|mp4|ts|avi|rmvb|flv|mov|wmv|m4v|webm)$", source: "services/drive/baidu_native.dart", dynamic: false },
  { pattern: "\\.(mp4|m4v|mkv|avi|mov|webm|ts|m2ts|flv|rmvb|wmv|mpg|mpeg|iso)$", source: "models/local_media.dart,services/media/media_library_index.dart", dynamic: false },
  { pattern: "\\.(mp4|mkv|m4v|webm|mov|avi|flv)$", source: "state/app_state.dart", dynamic: false },
  { pattern: "\\.?0+$", source: "models/user_data.dart", dynamic: false },
  { pattern: "\\.[0-9a-zA-Z]{2,4}$", source: "services/drive/baidu_native.dart", dynamic: false },
  { pattern: "\\.[a-z0-9]{1,5}$", source: "services/subtitle/pick_entry.dart", dynamic: false },
  { pattern: "\\.[a-z0-9]{1,6}$", source: "services/drive/uc_native.dart", dynamic: false },
  { pattern: "\\.srt$", source: "services/subtitle/subtitlecat_provider.dart", dynamic: false },
  { pattern: "\\[.*?\\]|\\(.*?\\)|【.*?】", source: "services/artwork/artwork_service.dart", dynamic: false },
  { pattern: "\\[\\s*\\d+(?:\\.\\d+)?\\s*(?:[KMGT]i?B)\\s*\\]$", source: "services/drive/uc_native.dart", dynamic: false },
  { pattern: "\\\\b$year\\\\b", source: "services/media/media_library_index.dart", dynamic: false },
  { pattern: "\\\\b${RegExp.escape(part)}\\\\b", source: "services/media/media_library_index.dart", dynamic: true },
  { pattern: "\\bclass\\s+\\w+", source: "services/py_spider/py_spider.dart", dynamic: false },
  { pattern: "\\d+(?:\\.\\d+)+", source: "services/mpv_extension_io.dart", dynamic: false },
  { pattern: "\\d+\\s*集\\s*全", source: "services/follow_center/follow_catalog.dart", dynamic: false },
  { pattern: "\\d{1,2}:\\d{2}:\\d{2}[,.]\\d{1,3}\\s*-->\\s*\\d{1,2}:\\d{2}:\\d{2}[,.]\\d{1,3}", source: "services/tv_assist/tv_assist_service_io.dart", dynamic: false },
  { pattern: "\\s*[-_|·]\\s*", source: "services/kazumi/kazumi_source.dart", dynamic: false },
  { pattern: "^$prefix-[0-9a-f]{32}\\$", source: "models/viewer_identity.dart", dynamic: false },
  { pattern: "^($_idSrc)(?:\\\\s+as\\\\s+($_idSrc))?\\$", source: "services/js_spider/esm_transform.dart", dynamic: false },
  { pattern: "^(2160p|1080p|720p|480p|4k|uhd|bluray|blu-ray|webrip|web-dl|webdl|hdtv|remux|hdr|dv|x264|x265|h264|h265|hevc|av1|aac|dts|atmos|proper|repack)$", source: "services/media/media_library_index.dart", dynamic: false },
  { pattern: "^(?:Caused by:\\s*)?(?:[A-Za-z_$][\\w$]*\\.)+[A-Za-z_$][\\w$]*(?:Exception|Error)(?::.*)?$", source: "services/jar_spider/spider_host.dart", dynamic: false },
  { pattern: "^(?:UC(?:\\b|网盘)|优汐)", source: "services/drive/uc_native.dart", dynamic: false },
  { pattern: "^(?:application|audio|video)/(?:vnd\\.apple\\.|x-)?mpegurl$", source: "services/parse/web_media_candidate.dart", dynamic: false },
  { pattern: "^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])$", source: "services/tv_assist/tv_assist_service_io.dart", dynamic: false },
  { pattern: "^([+-])(\\d{2})$", source: "services/live/epg.dart", dynamic: false },
  { pattern: "^([+-])(\\d{2}):?(\\d{2})$", source: "services/live/epg.dart", dynamic: false },
  { pattern: "^([+-]?)(\\d*)(?:\\.(\\d*))?$", source: "services/relay/m3u8_purify.dart", dynamic: false },
  { pattern: "^([0-9a-f]{32})(?:\\.v\\d+)?$", source: "services/jar_spider/jar_spider.dart", dynamic: false },
  { pattern: "^([A-Za-z][A-Za-z0-9+.\\-]*://)([^/?#]*)([^#]*)(?:#.*)?$", source: "services/sync/profile_name_sync.dart", dynamic: false },
  { pattern: "^([a-zA-Z0-9]+)://", source: "core/net/system_proxy.dart", dynamic: false },
  { pattern: "^(\\d{1,3})\\.(\\d{1,3})\\.(\\d{1,3})\\.(\\d{1,3})$", source: "core/net/proxy_runtime_io.dart", dynamic: false },
  { pattern: "^(cookie|ua|user-agent|referer)$", source: "services/parse/parse_service.dart", dynamic: false },
  { pattern: "^(https?:|data:|skd:|file:)", source: "services/relay/local_relay_io.dart", dynamic: false },
  { pattern: "^(https?:|magnet:|thunder:|ftp:|ed2k:|/|#|javascript:)", source: "services/kazumi/kazumi_source.dart", dynamic: false },
  { pattern: "^(https?|file|proxy)://", source: "services/local_import_service_io.dart", dynamic: false },
  { pattern: "^(mp4|m4v|mkv|mov|webm|flv|ts|avi|wmv|rmvb)$", source: "services/download/video_download_io.dart", dynamic: false },
  { pattern: "^(quark|uc|baidu)$", source: "services/drive/drive_descriptor.dart", dynamic: false },
  { pattern: "^(quark|uc|baidu|115|ali|alipan)@([A-Za-z0-9_+/=-]+)$", source: "services/drive/drive_descriptor.dart", dynamic: false },
  { pattern: "^(rtmp|rtsp|mms)", source: "services/source_service.dart", dynamic: false },
  { pattern: "^(stream|original)(\\.[a-z0-9]{1,12})?$", source: "services/player/media_server_item_identity.dart", dynamic: false },
  { pattern: "^/[A-Za-z]:", source: "core/utils/file_url.dart,services/player/local_media_open_path.dart", dynamic: false },
  { pattern: "^/bt/([0-9a-fA-F]{40})/(\\d{1,6})/?$", source: "services/relay/local_relay_io.dart,services/torrent/magnet.dart", dynamic: false },
  { pattern: "^172\\.(1[6-9]|2\\d|3[01])\\.", source: "services/lan/lan_server_io.dart,services/tv_assist/tv_assist_service_io.dart", dynamic: false },
  { pattern: "^2a03:2880:", source: "services/artwork/tmdb_network.dart", dynamic: false },
  { pattern: "^69\\.63\\.", source: "services/artwork/tmdb_network.dart", dynamic: false },
  { pattern: "^AA([\\s\\S]*?)ZZ$", source: "services/source_service.dart", dynamic: false },
  { pattern: "^Dialogue:\\s*[^,]*,\\s*", source: "services/subtitle/subtitle_health.dart", dynamic: false },
  { pattern: "^Exception in thread \"[^\"]*\"\\s+(?:[A-Za-z_$][\\w$]*\\.)+[A-Za-z_$][\\w$]*(?:Exception|Error)(?::.*)?$", source: "services/jar_spider/spider_host.dart", dynamic: false },
  { pattern: "^HTTP/1\\.[01] 206\\b", source: "services/player/next_episode_preload.dart", dynamic: false },
  { pattern: "^WEBVTT(\\s|$)", source: "services/tv_assist/tv_assist_service_io.dart", dynamic: false },
  { pattern: "^[0-9a-fA-F]+$", source: "services/config_parser.dart", dynamic: false },
  { pattern: "^[0-9a-fA-F]{40}$", source: "services/torrent/magnet.dart", dynamic: false },
  { pattern: "^[0-9a-fA-F]{8,64}$", source: "services/drive/quark_native.dart", dynamic: false },
  { pattern: "^[0-9a-f]{2}$", source: "services/relay/stream_cache_io.dart", dynamic: false },
  { pattern: "^[0-9a-f]{40}$", source: "services/relay/stream_cache_io.dart,services/relay/stream_cache_io.dart", dynamic: false },
  { pattern: "^[0-9a-f]{40}(?:\\.\\d+\\.\\d+)?\\.tmp$", source: "services/relay/stream_cache_io.dart", dynamic: false },
  { pattern: "^[0-9a-zA-Z]{8,64}$", source: "services/drive/quark_native.dart", dynamic: false },
  { pattern: "^[0-9a-z_-]+$", source: "services/drive/uc_native.dart", dynamic: false },
  { pattern: "^[A-Z][一-龥]", source: "ui/widgets/poster_image.dart", dynamic: false },
  { pattern: "^[A-Za-z0-9+/_=-]+$", source: "services/config_parser.dart", dynamic: false },
  { pattern: "^[A-Za-z0-9.\\-:@\\[\\]%]+$", source: "services/danmaku/danmaku_endpoints.dart", dynamic: false },
  { pattern: "^[A-Za-z0-9._-]+$", source: "services/tv_assist/tv_assist_service_io.dart", dynamic: false },
  { pattern: "^[A-Za-z0-9_-]+$", source: "services/tv_assist/tv_assist_service_io.dart", dynamic: false },
  { pattern: "^[A-Za-z2-7]{32}$", source: "services/torrent/magnet.dart", dynamic: false },
  { pattern: "^[a-f0-9]{32}$", source: "services/media/media_server_service.dart", dynamic: false },
  { pattern: "^[a-fA-F0-9]{32}$", source: "services/media/media_server_service.dart", dynamic: false },
  { pattern: "^[a-z0-9]{1,12}$", source: "services/media/media_server_service.dart", dynamic: false },
  { pattern: "^[a-zA-Z0-9_-]+$", source: "services/media/media_server_service.dart,services/media/media_server_service.dart", dynamic: false },
  { pattern: "^[a-zA-Z][a-zA-Z0-9+.\\-]*://", source: "models/vod.dart", dynamic: false },
  { pattern: "^[：:·・，,、；;—–\\-\\s]+", source: "ui/immersive/hero_title_style.dart", dynamic: false },
  { pattern: "^\\+?\\d{11,18}$", source: "ui/widgets/xunlei_login_dialog.dart", dynamic: false },
  { pattern: "^\\.{0,2}/+", source: "services/drive/drive_ext.dart,services/jar_spider/spider_env.dart", dynamic: false },
  { pattern: "^\\[|\\]$", source: "core/net/system_proxy.dart", dynamic: false },
  { pattern: "^\\d{14}$", source: "services/live/epg.dart", dynamic: false },
  { pattern: "^\\d{16}\\|.+$", source: "services/family_profiles/member_backup.dart,services/viewer/member_backup_service.dart", dynamic: false },
  { pattern: "^\\d{6,}$", source: "services/drive/baidu_native.dart", dynamic: false },
  { pattern: "^\\s*-{2,}", source: "services/config_parser.dart", dynamic: false },
  { pattern: "^\\s*Caused by:\\s*\\S", source: "services/jar_spider/spider_host.dart", dynamic: false },
  { pattern: "^\\s*Suppressed:\\s*\\S", source: "services/jar_spider/spider_host.dart", dynamic: false },
  { pattern: "^\\s*\\.\\.\\.\\s+\\d+\\s+more\\s*$", source: "services/jar_spider/spider_host.dart", dynamic: false },
  { pattern: "^\\s*dialogue\\s*:", source: "services/tv_assist/tv_assist_service_io.dart", dynamic: false },
  { pattern: "^\\s+at\\s+\\S", source: "services/jar_spider/spider_host.dart", dynamic: false },
  { pattern: "^\\uFEFF?WEBVTT[^\\n]*(?:\\n|$)", source: "services/subtitle/subtitle_text.dart", dynamic: false },
  { pattern: "^\\w+([-+.]\\w+)*@\\w+([-.]\\w+)*\\.\\w+([-.]\\w+)*$", source: "services/torrent/xunlei_cloud.dart", dynamic: false },
  { pattern: "^_+|_+$", source: "services/kazumi/kazumi_rule.dart", dynamic: false },
  { pattern: "^assets/([^/]+)\\.(guard|bin)$", source: "services/jar_spider/jar_spider.dart", dynamic: false },
  { pattern: "^bytes 0-(\\d+)/(\\d+)$", source: "services/player/next_episode_preload.dart", dynamic: false },
  { pattern: "^bytes 0-0/[1-9]\\d*$", source: "services/drive/baidu_native.dart", dynamic: false },
  { pattern: "^bytes\\s*=\\s*(\\d+)\\s*-\\s*(\\d*)$", source: "services/relay/local_relay_io.dart", dynamic: false },
  { pattern: "^bytes\\s+(?:(\\d+)-(\\d+)|\\*)/(\\d+|\\*)$", source: "services/download/download_resume.dart", dynamic: false },
  { pattern: "^ed2k://", source: "services/play_result_parser.dart,services/source_service.dart", dynamic: false },
  { pattern: "^fe[89ab]", source: "services/relay/relay_access.dart", dynamic: false },
  { pattern: "^ftp://", source: "services/source_service.dart", dynamic: false },
  { pattern: "^https?://(127\\.0\\.0\\.1|localhost):\\d+/play", source: "services/parse/parse_service.dart", dynamic: false },
  { pattern: "^https?://(?:127\\.0\\.0\\.1|localhost):\\d+(/file/.*)$", source: "services/drive/drive_ext.dart", dynamic: false },
  { pattern: "^https?://[^/?#\\s|]+", source: "services/player/push_headers.dart", dynamic: false },
  { pattern: "^magnet:\\?", source: "services/torrent/magnet.dart", dynamic: false },
  { pattern: "^seg(\\d+)\\.ts$", source: "services/download/hls_fixture.dart", dynamic: false },
  { pattern: "^socks(5)?(h)?://", source: "services/fonts/hero_fonts.dart", dynamic: false },
  { pattern: "^thunder://", source: "services/source_service.dart,services/source_service.dart", dynamic: false },
  { pattern: "^urn:btih:(.+)$", source: "services/torrent/magnet.dart", dynamic: false },
  { pattern: "^video/(?:mp4|webm|x-flv|quicktime|x-matroska)$", source: "services/parse/web_media_candidate.dart", dynamic: false },
  { pattern: "^viewer-data/gen-(\\d+)\\.json$", source: "services/viewer/migration_drill.dart", dynamic: false },
  { pattern: "bytes\\s*=\\s*(\\d+)\\s*-", source: "services/relay/local_relay_io.dart", dynamic: false },
  { pattern: "certificate|handshake|CERTIFICATE", source: "services/kazumi/kazumi_source.dart", dynamic: false },
  { pattern: "charset\\s*=\\s*([\\w-]+)", source: "core/net/app_http.dart,services/js_spider/js_spider_worker.dart", dynamic: false },
  { pattern: "chs&eng|简英|简繁", source: "services/subtitle/pick_entry.dart", dynamic: false },
  { pattern: "douban|豆瓣|豆豆|片单", source: "models/site_config.dart", dynamic: false },
  { pattern: "eng|english|\\.en\\b", source: "services/subtitle/pick_entry.dart", dynamic: false },
  { pattern: "export\\\\s*\\\\{([\\\\s\\\\S]*?)\\\\}\\\\s*from\\\\s*[\\'\"]([^\\'\"]+)[\\'\"]\\\\s*;?", source: "services/js_spider/esm_transform.dart", dynamic: false },
  { pattern: "export\\\\s+(async\\\\s+)?function\\\\s+($_idSrc)", source: "services/js_spider/esm_transform.dart", dynamic: false },
  { pattern: "export\\\\s+(const|let|var)\\\\s+($_idSrc)", source: "services/js_spider/esm_transform.dart", dynamic: false },
  { pattern: "href=\"([^\"]+\\.whl[^\"]*)\"", source: "services/py_spider/py_runtime.dart", dynamic: false },
  { pattern: "https?://[^\"\\x27<>\\s\\\\]+?\\.(?:m3u8|mp4)(?:\\?[^\"\\x27<>\\s\\\\]*)?", source: "services/play_page_unwrap.dart", dynamic: false },
  { pattern: "https?://[^\\s\"\\]]+", source: "services/mpv_extension_io.dart", dynamic: false },
  { pattern: "https?://github\\.com/", source: "services/jar_spider/jar_spider_android.dart,services/jar_spider/jar_spider_android.dart", dynamic: false },
  { pattern: "https?://|rtmp://|rtsp://|p3p://|mitv://", source: "state/app_state.dart", dynamic: false },
  { pattern: "imageView2/0/q/\\d+/w/\\d+/h/\\d+/format/jpg", source: "services/discover/discover_service.dart", dynamic: false },
  { pattern: "import\\\\s*[\\'\"]([^\\'\"]+)[\\'\"]\\\\s*;?", source: "services/js_spider/esm_transform.dart", dynamic: false },
  { pattern: "import\\\\s*\\\\*\\\\s*as\\\\s+($_idSrc)\\\\s+from\\\\s*[\\'\"]([^\\'\"]+)[\\'\"]\\\\s*;?", source: "services/js_spider/esm_transform.dart", dynamic: false },
  { pattern: "import\\\\s*\\\\{([\\\\s\\\\S]*?)\\\\}\\\\s*from\\\\s*[\\'\"]([^\\'\"]+)[\\'\"]\\\\s*;?", source: "services/js_spider/esm_transform.dart", dynamic: false },
  { pattern: "import\\\\s+($_idSrc)\\\\s*,\\\\s*\\\\{([\\\\s\\\\S]*?)\\\\}\\\\s*from\\\\s*[\\'\"]([^\\'\"]+)[\\'\"]\\\\s*;?", source: "services/js_spider/esm_transform.dart", dynamic: false },
  { pattern: "import\\\\s+($_idSrc)\\\\s+from\\\\s*[\\'\"]([^\\'\"]+)[\\'\"]\\\\s*;?", source: "services/js_spider/esm_transform.dart", dynamic: false },
  { pattern: "magnet:\\?[^\\s<>']+", source: "ui/pages/detail_page.dart", dynamic: false },
  { pattern: "movie\\.douban\\.com/subject/(\\d+)/?[^\"]*\"[^>]*>(.*?)</a>", source: "services/artwork/artwork_service.dart", dynamic: false },
  { pattern: "sdh|听障|聽障|hearing", source: "services/subtitle/pick_entry.dart", dynamic: false },
  { pattern: "text/|json|xml", source: "services/drive/baidu_native.dart", dynamic: false },
  { pattern: "vEthernet|VMware|VirtualBox|Hyper-V|WSL|Docker|Tailscale|ZeroTier", source: "services/lan/lan_server_io.dart,services/tv_assist/tv_assist_service_io.dart", dynamic: false },
  { pattern: "video|audio|octet-stream|matroska|mpeg|mp4|webm|quicktime", source: "services/drive/uc_native.dart", dynamic: false },
  { pattern: "window\\.__HHJX_BOOTSTRAP__\\s*=\\s*", source: "services/parse/hhplayer_native.dart", dynamic: false },
  { pattern: "中文|汉语|漢語|国语|國語|\\b(zh|zho|chi|cmn|chinese|mandarin)\\b", source: "services/subtitle/embedded_subtitle.dart", dynamic: false },
  { pattern: "全\\s*\\d+\\s*集", source: "services/follow_center/follow_catalog.dart", dynamic: false },
  { pattern: "共\\s*\\d+\\s*集", source: "services/follow_center/follow_catalog.dart", dynamic: false },
  { pattern: "双语|雙語|中英|bilingual", source: "services/subtitle/pick_entry.dart", dynamic: false },
  { pattern: "夸父|夸克|quark", source: "services/drive/quark_native.dart", dynamic: false },
  { pattern: "导演剪辑|导演版|director[\\s._-]*cut|director", source: "services/matching/episode_matcher.dart", dynamic: false },
  { pattern: "未删减|无删减|uncut", source: "services/matching/episode_matcher.dart", dynamic: false },
  { pattern: "正片|标准版|standard", source: "services/matching/episode_matcher.dart", dynamic: false },
  { pattern: "第\\s*0*(\\d{1,4})\\s*[集话期]", source: "services/drive/uc_native.dart", dynamic: false },
  { pattern: "简中|简體|简体|chs|zh[-_.]?cn|\\.chi|中文", source: "services/subtitle/pick_entry.dart", dynamic: false },
  { pattern: "简体|簡體|简中|簡中|中简|中簡|\\b(chs|hans|simplified|zh-cn|zh-sg)\\b", source: "services/subtitle/embedded_subtitle.dart", dynamic: false },
  { pattern: "繁中|繁體|繁体|cht|zh[-_.]?tw|\\.chtc?", source: "services/subtitle/pick_entry.dart", dynamic: false },
  { pattern: "繁体|繁體|繁中|中繁|\\b(cht|hant|traditional|zh-tw|zh-hk|zh-mo)\\b", source: "services/subtitle/embedded_subtitle.dart", dynamic: false },
  { pattern: "词|长度|keyword|101", source: "services/subtitle/assrt_provider.dart", dynamic: false },
  { pattern: "重制|remaster", source: "services/matching/episode_matcher.dart", dynamic: false },
];

export const UPSTREAM_ENUMS: UpstreamEnum[] = [
  { name: "BackupRestoreOutcome", values: ["imported", "cancelled", "rejected", "failed"], source: "ui/widgets/backup_restore_flow.dart" },
  { name: "BtPlayKind", values: ["inline", "external", "unsupported"], source: "services/torrent/torrent_play.dart" },
  { name: "BundleImportChannel", values: ["localRestore", "remoteReceive"], source: "services/viewer/progress_service.dart" },
  { name: "ContinuationStatus", values: ["autoPlay", "needsConfirmation", "noCandidate"], source: "services/matching/episode_continuation.dart" },
  { name: "DownloadDeleteBlockReason", values: ["none", "emptyPath", "externalOriginal", "notManagedCopy", "unowned", "outsideManagedRoot", "notAFile", "symlinkOrJunction", "inUse", "sharedReference", "missing", "protectedRetained", "notCompleted", "ambiguousTarget", "notOwned", "memberChanged", "permissionDenied", "fileChanged", "taskStopFailed", "protectedPath", "recordMissing", "other"], source: "services/download/download_storage_guard.dart" },
  { name: "DownloadOwnership", values: ["member", "legacyUnowned"], source: "models/video_download_record.dart" },
  { name: "DownloadResourceKind", values: ["offlineCopy", "streamCache", "externalOriginal", "legacyUnknown"], source: "models/video_download.dart" },
  { name: "DownloadVerification", values: ["unverified", "verified", "failed"], source: "models/video_download.dart" },
  { name: "FocusDirection", values: ["left", "right", "up", "down"], source: "ui/immersive/focus_memory.dart" },
  { name: "FollowButtonVariant", values: ["primary", "secondary", "ghost", "danger", "tab", "tabSelected"], source: "ui/widgets/follow_center/follow_widgets.dart" },
  { name: "FollowGlyph", values: ["play", "check", "close", "plus", "chevronRight", "chevronLeft", "search", "refresh", "calendar", "list", "folder", "sliders", "trash", "edit", "undo", "alert", "clock", "checkCircle", "more"], source: "ui/widgets/follow_center/follow_theme.dart" },
  { name: "FollowLaunchKind", values: ["openable", "needsChoice", "unavailable"], source: "services/follow_center/follow_catalog.dart" },
  { name: "FollowLaunchReason", values: ["ready", "resume", "nextUnwatched", "needsEpisodeChoice", "notFollowed", "episodeNotFound", "episodeUntrusted", "episodeUnavailable", "identityConflict", "caughtUp", "completed", "detailUnavailable", "scopeMismatch"], source: "services/follow_center/follow_catalog.dart" },
  { name: "FollowNotificationPermission", values: ["granted", "denied", "notDetermined", "unsupported"], source: "services/follow_reminders/follow_reminder_models.dart" },
  { name: "FollowReminderHintKind", values: ["none", "permissionDenied", "foregroundOnly", "recheckOnResume", "backgroundUnsupported"], source: "services/follow_reminders/follow_reminder_models.dart" },
  { name: "FollowSaveState", values: ["idle", "saving", "saved", "failed"], source: "ui/widgets/follow_center/follow_center.dart" },
  { name: "FollowScheduleBucket", values: ["available", "estimated", "upcoming"], source: "services/follow_center/follow_calendar.dart" },
  { name: "FollowScheduleTrust", values: ["estimated", "none"], source: "services/follow_center/follow_catalog.dart" },
  { name: "HeroTitleOrientation", values: ["horizontal", "vertical"], source: "ui/immersive/hero_title_style.dart" },
  { name: "HeroTitleShape", values: ["slanted", "notched", "torn", "band"], source: "ui/immersive/hero_title_style.dart" },
  { name: "HistorySyncOp", values: ["upsert", "delete", "clearAll"], source: "services/sync/history_sync.dart" },
  { name: "LiveKeyAction", values: ["none", "closePanel", "digit", "openChannels", "openMenu", "channelUp", "channelDown", "volumeUp", "volumeDown", "toggleMute", "toggleFullscreen", "back", "showHelp", "togglePlay", "stop"], source: "ui/pages/player/live_player_key_map.dart" },
  { name: "MatchReason", values: ["trustedExternalId", "trustedNameAndYear", "trustedSameWork", "weakTitleOnly", "weakYearMissing", "titleMismatch", "yearConflict", "workIdConflict", "typeConflict", "seasonConflict", "seasonUnknown", "seasonMappingMissing", "specialVsRegular", "episodeNumberMismatch", "episodeRangeUnsupported", "episodePartUnsupported", "episodeMetaMissing", "dateMismatch", "dateFormatConflict", "versionConflict", "durationMismatch", "durationShorterThanPosition", "ambiguousCandidates", "humanRejected", "splitAssociation", "subscriptionContextUnknown", "siteLocalIdIgnored", "legacyEpisodeUnknown", "uniqueEpisode", "positionCarried", "restartSuggested", "incognitoNoPersist", "workIdentityAmbiguous", "runtimeTimelineCheckRequired", "versionUnknown", "durationUnknown", "negativePosition"], source: "services/matching/episode_matcher.dart" },
  { name: "MediaCorrectionKind", values: ["renameWork", "mergeWorks", "splitVersion", "unlinkVersion", "confirmMove"], source: "services/media/media_library_index.dart" },
  { name: "MediaServerCapability", values: ["chapters", "trickplay", "introSegments", "nativeProgress", "nativeWatched"], source: "services/media/media_server_sync.dart" },
  { name: "MediaServerKind", values: ["emby", "jellyfin"], source: "models/media_server.dart" },
  { name: "MediaServerResumeAction", values: ["useLocal", "useRemote", "fromStart", "choose"], source: "services/media/media_server_playback.dart" },
  { name: "MediaServerSkipKind", values: ["intro", "outro"], source: "services/timeline_preview/media_server_timeline.dart" },
  { name: "MediaServerSyncAction", values: ["none", "push", "pull", "choose"], source: "services/media/media_server_sync_service.dart" },
  { name: "MergeReason", values: ["accepted", "duplicateIgnored", "invalidPayload", "unknownSession", "sessionBindingMismatch", "wrongViewer", "unauthorized", "sessionRevoked", "sessionSuperseded", "ephemeralNotPersisted", "seqGap", "staleSeq", "futureClearEpoch", "clearedStaleEpoch", "futureGeneration", "staleGeneration", "deletedTombstone", "replayRequired", "notPaired", "unknownViewer", "bundleViewerMismatch", "staleBundleClearEpoch", "futureBundleClearEpoch", "concurrentWriterConflict", "invalidTarget", "invalidClearEpoch", "invalidTombstone"], source: "services/viewer/progress_merge.dart" },
  { name: "MigrationReadStatus", values: ["ok", "absent", "error"], source: "services/viewer/migration_drill.dart" },
  { name: "PlaybackKernelId", values: ["windowsFvpLibmdk", "macosFvpLibmdk", "androidOfficialExoPlayer", "androidFvpLibmdk", "androidTv", "web"], source: "services/player/audio_loudness_capability.dart" },
  { name: "PlayerKeyAction", values: ["none", "focusTimeline", "closePanel", "togglePlay", "stop", "seekBackward", "seekForward", "volumeUp", "volumeDown", "toggleMute", "toggleFullscreen", "back", "openMenu", "showHelp", "nextEpisode", "previousEpisode"], source: "ui/pages/player/player_key_map.dart" },
  { name: "PlayerKeyLayer", values: ["panel", "chrome", "root"], source: "ui/pages/player/player_key_map.dart" },
  { name: "PlayerPlaybackSignal", values: ["received", "started", "failed", "cancelled"], source: "ui/pages/player_page.dart" },
  { name: "PrefetchSkipReason", values: ["none", "disabled", "notPlaying", "stalled", "memberDisallowed", "unsupportedPlatform", "networkNotWifi", "networkUnknown", "budgetUnknown", "spaceInsufficient", "trafficInsufficient", "noNextEpisode", "unsupportedToken", "workChanged", "alreadyAttempted", "canceled", "unsupportedSource", "fetchFailed"], source: "services/player/next_episode_preload.dart" },
  { name: "ProgressOutcome", values: ["accepted", "ignored", "conflict"], source: "services/viewer/progress_merge.dart" },
  { name: "SyncplayRoomEventKind", values: ["joined", "userJoined", "userLeft", "fileChanged"], source: "services/party/syncplay_client.dart" },
  { name: "ThroughputAvailability", values: ["measured", "directNoRelay", "unattributedSharedCounter", "notMeasured"], source: "services/diagnostics/play_diagnosis.dart" },
  { name: "TimelineMarkShape", values: ["circle", "diamond", "triangle", "square"], source: "ui/widgets/timeline_preview/timeline_preview_painter.dart" },
  { name: "UcTvPollState", values: ["wait", "ok", "expired", "error"], source: "services/drive/uc_tv_token_web.dart" },
  { name: "_HeroGenre", values: ["horror", "period", "wuxia", "war", "crime", "scifi", "animation", "fantasy", "western", "action", "comedy", "romance", "modern", "drama"], source: "ui/immersive/hero_title_style.dart" },
  { name: "_HeroRegion", values: ["china", "japan", "korea", "latin"], source: "ui/immersive/hero_title_style.dart" },
  { name: "_LoginMode", values: ["password", "refreshToken"], source: "ui/widgets/xunlei_login_dialog.dart" },
  { name: "_NoticeKind", values: ["info", "error", "undo"], source: "ui/widgets/follow_center/follow_center.dart" },
  { name: "_PanelKind", values: ["none", "episodes", "move", "preferences", "groupEditor", "confirmDeleteGroup"], source: "ui/widgets/follow_center/follow_center.dart" },
  { name: "_PointerStatus", values: ["absent", "valid", "corrupted", "readError"], source: "services/viewer/migration_drill.dart" },
  { name: "_WorkKind", values: ["movie", "series", "variety", "unknown"], source: "services/matching/episode_matcher.dart" },
];

/** 上游分辨率识别正则（services/player/episode_qualities.dart），供清晰度规则真实消费。 */
export const UPSTREAM_REGEX_RESOLUTION =
  UPSTREAM_REGEXPS.find(r => r.pattern === '(?<!\\d)(4320|2160|1440|1080|720|540|480|360)(?!\\d)')?.pattern
  || '(?<!\\d)(4320|2160|1440|1080|720|540|480|360)(?!\\d)';

/** 按上游常量键名取字面值（不存在时返回 undefined）。 */
export function upstreamConst(name: string): string | undefined {
  return UPSTREAM_CONSTANTS.find(c => c.name === name)?.value;
}

/** 按上游常量字面值解析 Duration(...) 毫秒，供桌面端阈值直接消费。 */
export function upstreamDurationMs(name: string): number | undefined {
  const raw = upstreamConst(name);
  if (!raw) return undefined;
  const m = /Duration\((?:seconds|milliseconds|minutes|hours|days):\s*([\d.]+)\)/.exec(raw);
  if (!m) return undefined;
  const n = Number(m[1]);
  if (/milliseconds/.test(raw)) return Math.round(n);
  if (/seconds/.test(raw)) return Math.round(n * 1000);
  if (/minutes/.test(raw)) return Math.round(n * 60000);
  if (/hours/.test(raw)) return Math.round(n * 3600000);
  if (/days/.test(raw)) return Math.round(n * 86400000);
  return undefined;
}

/** 在 JS 侧测试上游正则（含 \p{...} 时自动加 u 标志）。 */
export function testUpstreamRegex(pattern: string, text: string): { compiled: boolean; matched: boolean; error?: string } {
  if (pattern.includes('${')) return { compiled: false, matched: false, error: '运行时 Dart 插值模板' };
  try {
    const flags = /\\p\{/.test(pattern) ? 'u' : '';
    return { compiled: true, matched: new RegExp(pattern, flags).test(text) };
  } catch (e) {
    return { compiled: false, matched: false, error: String(e) };
  }
}

/** 上游可执行契约对照面板：常量 / 正则 / 枚举三页签，搜索、正则实时测试、后端核对。 */
export async function openV340ContractsPanel(initialTab: 'const' | 'regex' | 'enum' = 'const'): Promise<void> {
  let tab = initialTab;
  let keyword = '';
  let testText = '1080P 第 03 集 /C:/Movies/a.mp4 172.16.0.1';
  let backend = '';
  const esc = (s: string) => s.replace(/[&<>"']/g, c =>
    ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c] || c));

  const host = document.getElementById('dialog-host') || document.body;
  const box = document.createElement('div');
  box.id = 'v340-contracts-dialog';
  box.className = 'dialog-backdrop';
  host.appendChild(box);
  const close = () => box.remove();

  const render = () => {
    const kw = keyword.toLowerCase();
    let rows = '';
    if (tab === 'const') {
      const list = UPSTREAM_CONSTANTS.filter(c =>
        !kw || [c.name, c.value, c.source].some(x => x.toLowerCase().includes(kw)));
      rows = `<div class="v338-meta">上游 static const ${list.length} / ${UPSTREAM_CONSTANTS.length} 项</div>
        <div class="v339-list">${list.map(c => `<div class="v339-row">
          <code class="v339-tpl">${esc(c.name)}</code>
          <span class="v339-preview">${esc(c.value)}</span>
          <div class="v339-sub">${esc(c.type)} · ${esc(c.source)}</div>
          <button class="btn-ghost" data-copy="${esc(c.value)}" type="button">复制</button>
        </div>`).join('')}</div>`;
    } else if (tab === 'regex') {
      const list = UPSTREAM_REGEXPS.filter(r =>
        !kw || [r.pattern, r.source].some(x => x.toLowerCase().includes(kw)));
      rows = `<div class="v338-meta">上游 RegExp ${list.length} / ${UPSTREAM_REGEXPS.length} 条（含 ${UPSTREAM_REGEXPS.filter(r => r.dynamic).length} 条运行时模板）</div>
        <div class="v335-row">
          <input id="v340-test-text" class="dialog-input" style="flex:1" placeholder="输入待匹配文本…" value="${esc(testText)}" />
          <button class="btn-ghost" id="v340-test-run" type="button">后端测正则</button>
        </div>
        <div id="v340-test-out" class="v339-sub"></div>
        <div class="v339-list">${list.slice(0, 320).map(r => {
          const t = testUpstreamRegex(r.pattern, testText);
          return `<div class="v339-row">
            <code class="v339-tpl">${esc(r.pattern)}</code>
            <span class="v339-preview">${r.dynamic ? '运行时模板' : t.compiled ? (t.matched ? '命中样例' : '未命中') : '不兼容'}</span>
            <div class="v339-sub">${esc(r.source)}</div>
            <button class="btn-ghost" data-test="${esc(r.pattern)}" type="button">测试</button>
          </div>`;
        }).join('')}</div>`;
    } else {
      const list = UPSTREAM_ENUMS.filter(e =>
        !kw || [e.name, ...e.values, e.source].some(x => x.toLowerCase().includes(kw)));
      rows = `<div class="v338-meta">上游 enum ${list.length} / ${UPSTREAM_ENUMS.length} 个</div>
        <div class="v339-list">${list.map(e => `<div class="v339-row">
          <code class="v339-tpl">${esc(e.name)}</code>
          <span class="v339-preview">${esc(e.values.join(' · '))}</span>
          <div class="v339-sub">${esc(e.source)}</div>
          <button class="btn-ghost" data-copy="${esc(e.values.join(', '))}" type="button">复制</button>
        </div>`).join('')}</div>`;
    }
    box.innerHTML = `<div class="dialog-card" style="max-width:980px;max-height:88vh;overflow:auto">
      <div class="dialog-head"><strong>上游可执行契约对照（v3.40）</strong>
        <button class="btn-ghost" data-close type="button">✕</button></div>
      <div class="v338-tabs">
        <button class="btn-ghost ${tab === 'const' ? 'is-on' : ''}" data-tab="const" type="button">常量 ${UPSTREAM_CONSTANTS.length}</button>
        <button class="btn-ghost ${tab === 'regex' ? 'is-on' : ''}" data-tab="regex" type="button">正则 ${UPSTREAM_REGEXPS.length}</button>
        <button class="btn-ghost ${tab === 'enum' ? 'is-on' : ''}" data-tab="enum" type="button">枚举 ${UPSTREAM_ENUMS.length}</button>
      </div>
      <div class="v335-row">
        <input id="v340-kw" class="dialog-input" style="flex:1" placeholder="搜索键名 / 正则 / 枚举值 / 来源文件…" value="${esc(keyword)}" />
        <button class="btn-ghost" id="v340-verify" type="button">后端核对</button>
      </div>
      ${backend ? `<div class="v339-sub">${esc(backend)}</div>` : ''}
      ${rows}
    </div>`;
    box.querySelector<HTMLButtonElement>('[data-close]')?.addEventListener('click', close);
    box.querySelectorAll<HTMLButtonElement>('[data-tab]').forEach(b => b.addEventListener('click', () => {
      tab = b.dataset.tab as 'const' | 'regex' | 'enum'; render();
    }));
    box.querySelector<HTMLInputElement>('#v340-kw')?.addEventListener('input', e => {
      keyword = (e.target as HTMLInputElement).value; render();
      const input = box.querySelector<HTMLInputElement>('#v340-kw');
      if (input) { input.focus(); input.setSelectionRange(keyword.length, keyword.length); }
    });
    box.querySelectorAll<HTMLButtonElement>('[data-copy]').forEach(b => b.addEventListener('click', async () => {
      try { await navigator.clipboard.writeText(b.dataset.copy || ''); notify('已复制上游契约'); }
      catch { notify('复制失败，请手动选择'); }
    }));
    box.querySelector<HTMLInputElement>('#v340-test-text')?.addEventListener('input', e => {
      testText = (e.target as HTMLInputElement).value; render();
      const input = box.querySelector<HTMLInputElement>('#v340-test-text');
      if (input) { input.focus(); input.setSelectionRange(testText.length, testText.length); }
    });
    const runBackendTest = async (pattern: string) => {
      try {
        const r = await V340UpstreamContractOpsHandle({ op: 'test_regex', pattern, text: testText });
        const out = box.querySelector<HTMLElement>('#v340-test-out');
        if (out) out.textContent = r.compiled
          ? `Rust 后端：${r.matched ? '命中' : '未命中'}，捕获 ${(r.captures as unknown[])?.length ?? 0} 组${r.approximated ? '（环视已等价降级）' : ''}`
          : `Rust 后端：${r.error || '不可编译'}`;
      } catch (e) { notify('后端测正则失败：' + String(e)); }
    };
    box.querySelector<HTMLButtonElement>('#v340-test-run')?.addEventListener('click', () => {
      const first = UPSTREAM_REGEXPS.find(r => !r.dynamic && testUpstreamRegex(r.pattern, testText).matched);
      if (first) void runBackendTest(first.pattern);
      else notify('先输入能被上游正则命中的文本');
    });
    box.querySelectorAll<HTMLButtonElement>('[data-test]').forEach(b => b.addEventListener('click', () =>
      void runBackendTest(b.dataset.test || '')));
    box.querySelector<HTMLButtonElement>('#v340-verify')?.addEventListener('click', async () => {
      try {
        const r = await V340UpstreamContractOpsHandle({ op: 'stats' });
        backend = `后端目录：${r.constant_count} 常量 / ${r.regex_count} 正则（${r.static_regex_count} 静态 + ${r.dynamic_regex_count} 模板） / ${r.enum_count} 枚举（${r.enum_value_count} 值）`;
        render();
      } catch (e) { notify('后端核对失败：' + String(e)); }
    });
  };
  render();
}
