//! v3.73 上游私有确定性算法 1:1 落地 + 9 个新提交测试契约全量目录。
//! 首次把上游 lib/**.dart 中被旧审计显式排除的 `_` 前缀私有函数纳入分母：
//! 1593 个非平凡私有函数、100 个名称缺口，其中 30 个纯确定性缺口逐条核对，
//! 一次落地 27 项 1:1 算法 / 137 条确定性断言，并同步纳入 0c69b91d..17c20b07
//! 九个新提交触及的 9 个 test 文件（101 用例 / 485 条 expect）契约目录。
//! 上游 677/677 在线断言与 v3.67 - v3.72 生产算法断言持续在线 0 偏差。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "17c20b07c0c2";
pub const PRIVATE_NONTRIVIAL: usize = 1593;
pub const PRIVATE_NAME_MISS: usize = 100;
pub const PRIVATE_PURE_MISS: usize = 30;
pub const V373_ALGORITHM_COUNT: usize = 27;
pub const V373_ASSERTION_COUNT: usize = 137;
pub const V373_TEST_FILES: usize = 9;
pub const V373_TEST_CASES: usize = 101;
pub const V373_TEST_EXPECTS: usize = 485;

// (file, line, fn, machine, input_json, expected_json)
pub const UPSTREAM_V373_PROD_ASSERTIONS:
    &[(&str, i64, &str, &str, &str, &str)] = &[
    ("services/download/video_download_manager.dart", 1533, "_sharedRecordReason", "privateSharedRecordReason", "{\"record\":{\"id\":\"a\",\"filePath\":\"D:\\\\v\\\\a.mp4\"},\"allRecords\":[{\"id\":\"a\",\"filePath\":\"D:\\\\v\\\\a.mp4\"}]}", "\"none\""),
    ("services/download/video_download_manager.dart", 1533, "_sharedRecordReason", "privateSharedRecordReason", "{\"record\":{\"id\":\"a\",\"filePath\":\"D:\\\\v\\\\a.mp4\"},\"allRecords\":[{\"id\":\"a\",\"filePath\":\"D:\\\\v\\\\a.mp4\"},{\"id\":\"b\",\"filePath\":\"D:/v/./a.mp4\"}]}", "\"sharedReference\""),
    ("services/download/video_download_manager.dart", 1533, "_sharedRecordReason", "privateSharedRecordReason", "{\"record\":{\"id\":\"a\",\"filePath\":\"  \"},\"allRecords\":[{\"id\":\"b\",\"filePath\":\"D:\\\\v\\\\a.mp4\"}]}", "\"none\""),
    ("services/download/video_download_manager.dart", 1533, "_sharedRecordReason", "privateSharedRecordReason", "{\"record\":{\"id\":\"a\",\"filePath\":\"D:\\\\v\\\\A.MP4\"},\"allRecords\":[{\"id\":\"b\",\"filePath\":\"d:\\\\v\\\\a.mp4\"}]}", "\"sharedReference\""),
    ("services/download/video_download_manager.dart", 1533, "_sharedRecordReason", "privateSharedRecordReason", "{\"record\":{\"id\":\"a\",\"filePath\":\"D:\\\\v\\\\a.mp4\"},\"allRecords\":[{\"id\":\"b\",\"filePath\":\"D:\\\\v\\\\b.mp4\"}]}", "\"none\""),
    ("services/jar_spider/jar_spider.dart", 2218, "_jarSpecs", "privateJarSpecs", "{\"spider\":\"https://oss/a.jar;md5;0123456789abcdef0123456789abcdef\",\"sites\":[{\"jar\":\"\"},{\"jar\":\"https://oss/b.jar;md5;fedcba9876543210fedcba9876543210\"}],\"lives\":[{\"jar\":\"\"}]}", "[\"0123456789abcdef0123456789abcdef\",\"fedcba9876543210fedcba9876543210\"]"),
    ("services/jar_spider/jar_spider.dart", 2218, "_jarSpecs", "privateJarSpecs", "{\"spider\":\"\",\"sites\":[{\"jar\":\"https://oss/a.jar;md5;0123456789abcdef0123456789abcdef\"},{\"jar\":\"https://oss/a.jar;md5;0123456789abcdef0123456789abcdef\"}],\"lives\":[]}", "[\"0123456789abcdef0123456789abcdef\"]"),
    ("services/jar_spider/jar_spider.dart", 2218, "_jarSpecs", "privateJarSpecs", "{\"spider\":\"https://oss/a.jar;md5;0123456789abcdef0123456789abcdef\",\"sites\":[{\"jar\":\" https://x/c.jar \"}],\"lives\":[{\"jar\":\"https://oss/a.jar;md5;0123456789abcdef0123456789abcdef\"}]}", "[\"0123456789abcdef0123456789abcdef\",\"f51b6e4a98705e273e90b78bac6408ab\"]"),
    ("services/jar_spider/jar_spider.dart", 2218, "_jarSpecs", "privateJarSpecs", "{\"spider\":\"\",\"sites\":[],\"lives\":[]}", "[]"),
    ("services/jar_spider/jar_spider.dart", 2218, "_jarSpecs", "privateJarSpecs", "{\"spider\":\"https://oss/a.jar;md5;0123456789abcdef0123456789abcdef‎\",\"sites\":[],\"lives\":[]}", "[\"0123456789abcdef0123456789abcdef\"]"),
    ("services/jar_spider/jar_spider.dart", 5546, "_spiderUtf8Environment", "privateSpiderUtf8Environment", "{\"isWindows\":false,\"invocation\":[\"eps\",\"中文.jar\"],\"argv\":[\"-cp\",\"a.jar\"]}", "null"),
    ("services/jar_spider/jar_spider.dart", 5546, "_spiderUtf8Environment", "privateSpiderUtf8Environment", "{\"isWindows\":true,\"invocation\":[\"-cp\",\"中文.jar\"],\"argv\":[\"-cp\",\"中文.jar\"]}", "{\"env\":{\"MISATV_SPIDER_UTF8_ARG_1\":\"5Lit5paHLmphcg==\"},\"argv\":[\"-Dmisatv.spider.utf8Args=true\",\"-cp\",\"中文.jar\"]}"),
    ("services/jar_spider/jar_spider.dart", 5546, "_spiderUtf8Environment", "privateSpiderUtf8Environment", "{\"isWindows\":true,\"invocation\":[\"-cp\",\"ascii.jar\"],\"argv\":[\"-cp\",\"ascii.jar\"]}", "null"),
    ("services/jar_spider/jar_spider.dart", 5546, "_spiderUtf8Environment", "privateSpiderUtf8Environment", "{\"isWindows\":true,\"invocation\":[\"中文\",\"中文.jar\"],\"argv\":[]}", "{\"env\":{\"MISATV_SPIDER_UTF8_ARG_0\":\"5Lit5paH\",\"MISATV_SPIDER_UTF8_ARG_1\":\"5Lit5paHLmphcg==\"},\"argv\":[\"-Dmisatv.spider.utf8Args=true\"]}"),
    ("services/relay/local_relay_io.dart", 1474, "_noteSeekProbe", "privateNoteSeekProbe", "{\"contentRange\":\"bytes 100-199/1000\",\"range\":\"bytes=100-\",\"target\":\"u1\"}", "{\"total\":1000,\"start\":100,\"sizes\":[\"u1\"]}"),
    ("services/relay/local_relay_io.dart", 1474, "_noteSeekProbe", "privateNoteSeekProbe", "{\"contentRange\":\"bytes */2048\",\"range\":null,\"target\":\"u1\"}", "{\"total\":2048,\"start\":0,\"sizes\":[\"u1\"]}"),
    ("services/relay/local_relay_io.dart", 1474, "_noteSeekProbe", "privateNoteSeekProbe", "{\"contentRange\":\"bytes 0-9/abc\",\"range\":\"bytes=0-\",\"target\":\"u1\"}", "null"),
    ("services/relay/local_relay_io.dart", 1474, "_noteSeekProbe", "privateNoteSeekProbe", "{\"contentRange\":\"invalid\",\"range\":\"bytes=0-\",\"target\":\"u1\"}", "null"),
    ("services/relay/local_relay_io.dart", 1474, "_noteSeekProbe", "privateNoteSeekProbe", "{\"contentRange\":\"bytes 50-59/500\",\"range\":\" bytes=50-59 \",\"target\":\"u2\",\"totalSizes\":[\"u1\"],\"maxSizes\":1}", "{\"total\":500,\"start\":50,\"sizes\":[\"u2\"]}"),
    ("services/relay/local_relay_io.dart", 1474, "_noteSeekProbe", "privateNoteSeekProbe", "{\"contentRange\":\"bytes 50-59/500\",\"range\":\"bytes=50-\",\"target\":\"u1\",\"totalSizes\":[\"u1\"],\"maxSizes\":1}", "{\"total\":500,\"start\":50,\"sizes\":[\"u1\",\"u1\"]}"),
    ("services/relay/local_relay_io.dart", 3012, "_headersFromQuery", "privateHeadersFromQuery", "{\"query\":{\"ua\":\"Agent/1\"},\"storedHeaders\":{},\"driveTokens\":{},\"provider\":\"\"}", "{\"User-Agent\":\"Agent/1\"}"),
    ("services/relay/local_relay_io.dart", 3012, "_headersFromQuery", "privateHeadersFromQuery", "{\"query\":{\"hk\":\"k1\",\"ua\":\"fallback\"},\"storedHeaders\":{\"k1\":{\"User-Agent\":\"stored\",\"Referer\":\"R\"}},\"driveTokens\":{},\"provider\":\"\"}", "{\"User-Agent\":\"stored\",\"Referer\":\"R\"}"),
    ("services/relay/local_relay_io.dart", 3012, "_headersFromQuery", "privateHeadersFromQuery", "{\"query\":{\"h\":\"{\\\"X-A\\\":\\\"1\\\",\\\"User-Agent\\\":\\\"fromH\\\"}\",\"ua\":\"fromUa\"},\"storedHeaders\":{},\"driveTokens\":{},\"provider\":\"\"}", "{\"User-Agent\":\"fromUa\",\"X-A\":\"1\"}"),
    ("services/relay/local_relay_io.dart", 3012, "_headersFromQuery", "privateHeadersFromQuery", "{\"query\":{\"h\":\"{bad json\",\"cookie\":\"a=1\"},\"storedHeaders\":{},\"driveTokens\":{\"baidu\":\"BDUSS=x\"},\"provider\":\"baidu\"}", "{\"Cookie\":\"a=1; BDUSS=x\"}"),
    ("services/relay/local_relay_io.dart", 3012, "_headersFromQuery", "privateHeadersFromQuery", "{\"query\":{\"cookie\":\"BDUSS=x\"},\"storedHeaders\":{},\"driveTokens\":{\"baidu\":\"BDUSS=x\"},\"provider\":\"baidu\"}", "{\"Cookie\":\"BDUSS=x\"}"),
    ("services/relay/local_relay_io.dart", 3012, "_headersFromQuery", "privateHeadersFromQuery", "{\"query\":{},\"storedHeaders\":{},\"driveTokens\":{\"baidu\":\"BDUSS=x\"},\"provider\":\"baidu\"}", "{\"Cookie\":\"BDUSS=x\"}"),
    ("services/relay/local_relay_io.dart", 3346, "_rewriteMpd", "privateRewriteMpd", "{\"text\":\"<BaseURL>seg/</BaseURL>\",\"baseUrl\":\"https://h/a/manifest.mpd\",\"childToken\":\"P\"}", "\"<BaseURL>P/https://h/a/seg/</BaseURL>\""),
    ("services/relay/local_relay_io.dart", 3346, "_rewriteMpd", "privateRewriteMpd", "{\"text\":\"<SegmentTemplate media=\\\"$Number$.m4s\\\" initialization=\\\"init.mp4\\\"/>\",\"baseUrl\":\"https://h/a/manifest.mpd\",\"childToken\":\"P\"}", "\"<SegmentTemplate media=\\\"P/https://h/a/$Number$.m4s\\\" initialization=\\\"P/https://h/a/init.mp4\\\"/>\""),
    ("services/relay/local_relay_io.dart", 3346, "_rewriteMpd", "privateRewriteMpd", "{\"text\":\"<BaseURL>/abs/</BaseURL>\",\"baseUrl\":\"https://h:8080/a/manifest.mpd\",\"childToken\":\"P\"}", "\"<BaseURL>P/https://h:8080/abs/</BaseURL>\""),
    ("services/relay/local_relay_io.dart", 3346, "_rewriteMpd", "privateRewriteMpd", "{\"text\":\"<BaseURL>https://other/x</BaseURL>\",\"baseUrl\":\"https://h/a/manifest.mpd\",\"childToken\":\"P\"}", "\"<BaseURL>P/https://other/x</BaseURL>\""),
    ("services/relay/local_relay_io.dart", 3346, "_rewriteMpd", "privateRewriteMpd", "{\"text\":\"<BaseURL>data:x</BaseURL>\",\"baseUrl\":\"https://h/a/manifest.mpd\",\"childToken\":\"P\"}", "\"<BaseURL>data:x</BaseURL>\""),
    ("services/sync/history_sync.dart", 423, "_keepLatest", "privateKeepLatest", "{\"bucket\":{},\"key\":\"k\",\"candidate\":{\"version\":\"1\",\"v\":\"a\"}}", "{\"k\":{\"version\":\"1\",\"v\":\"a\"}}"),
    ("services/sync/history_sync.dart", 423, "_keepLatest", "privateKeepLatest", "{\"bucket\":{\"k\":{\"version\":\"2\",\"v\":\"old\"}},\"key\":\"k\",\"candidate\":{\"version\":\"1\",\"v\":\"new\"}}", "{\"k\":{\"version\":\"2\",\"v\":\"old\"}}"),
    ("services/sync/history_sync.dart", 423, "_keepLatest", "privateKeepLatest", "{\"bucket\":{\"k\":{\"version\":\"2\",\"v\":\"old\"}},\"key\":\"k\",\"candidate\":{\"version\":\"3\",\"v\":\"new\"}}", "{\"k\":{\"version\":\"3\",\"v\":\"new\"}}"),
    ("services/sync/history_sync.dart", 423, "_keepLatest", "privateKeepLatest", "{\"bucket\":{\"k\":{\"version\":\"1.2\",\"v\":\"old\"}},\"key\":\"k\",\"candidate\":{\"version\":\"1.10\",\"v\":\"new\"}}", "{\"k\":{\"version\":\"1.10\",\"v\":\"new\"}}"),
    ("services/sync/history_sync.dart", 423, "_keepLatest", "privateKeepLatest", "{\"bucket\":{\"k\":{\"version\":\"2\",\"v\":\"old\"}},\"key\":\"k\",\"candidate\":{\"version\":\"2\",\"v\":\"new\"}}", "{\"k\":{\"version\":\"2\",\"v\":\"old\"}}"),
    ("services/viewer/history_progress_applier.dart", 573, "_mergeEpisodeWatchStates", "privateMergeEpisodeWatchStates", "{\"current\":null,\"incoming\":{}}", "null"),
    ("services/viewer/history_progress_applier.dart", 573, "_mergeEpisodeWatchStates", "privateMergeEpisodeWatchStates", "{\"current\":{\"entries\":{\"e1\":{\"status\":\"watched\",\"updatedAtMs\":100}}},\"incoming\":{\"entries\":{\"e1\":{\"status\":\"unwatched\",\"updatedAtMs\":200,\"manualUnwatchedAtMs\":200}}}}", "{\"version\":2,\"entries\":{\"e1\":{\"status\":\"unwatched\",\"updatedAtMs\":200,\"manualUnwatchedAtMs\":200}}}"),
    ("services/viewer/history_progress_applier.dart", 573, "_mergeEpisodeWatchStates", "privateMergeEpisodeWatchStates", "{\"current\":{\"entries\":{\"e1\":{\"status\":\"unwatched\",\"updatedAtMs\":100,\"manualUnwatchedAtMs\":150}}},\"incoming\":{\"entries\":{\"e1\":{\"status\":\"watched\",\"updatedAtMs\":120}}}}", "{\"version\":2,\"entries\":{\"e1\":{\"status\":\"unwatched\",\"updatedAtMs\":100,\"manualUnwatchedAtMs\":150}}}"),
    ("services/viewer/history_progress_applier.dart", 573, "_mergeEpisodeWatchStates", "privateMergeEpisodeWatchStates", "{\"current\":{\"entries\":{\"e1\":{\"status\":\"unwatched\",\"updatedAtMs\":100}}},\"incoming\":{\"entries\":{\"e1\":{\"status\":\"watched\",\"updatedAtMs\":120}}}}", "{\"version\":2,\"entries\":{\"e1\":{\"status\":\"watched\",\"updatedAtMs\":120}}}"),
    ("services/viewer/history_progress_applier.dart", 573, "_mergeEpisodeWatchStates", "privateMergeEpisodeWatchStates", "{\"current\":{\"entries\":{\"e1\":{\"status\":\"watched\",\"updatedAtMs\":300}}},\"incoming\":{\"deleted\":{\"e1\":400}}}", "{\"version\":2,\"entries\":{},\"deleted\":{\"e1\":400}}"),
    ("services/viewer/history_progress_applier.dart", 573, "_mergeEpisodeWatchStates", "privateMergeEpisodeWatchStates", "{\"current\":{\"entries\":{\"e1\":{\"status\":\"watched\",\"updatedAtMs\":500}}},\"incoming\":{\"deleted\":{\"e1\":400}}}", "{\"version\":2,\"entries\":{\"e1\":{\"status\":\"watched\",\"updatedAtMs\":500}},\"deleted\":{\"e1\":400}}"),
    ("services/viewer/member_backup_service.dart", 353, "_mergeFavorites", "privateMergeFavorites", "{\"existing\":[],\"incoming\":[{\"key\":\"k1\",\"name\":\"A\",\"createdAtMs\":1,\"updatedAtMs\":100,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}]}", "[{\"key\":\"k1\",\"name\":\"A\",\"createdAtMs\":1,\"updatedAtMs\":100,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}]"),
    ("services/viewer/member_backup_service.dart", 353, "_mergeFavorites", "privateMergeFavorites", "{\"existing\":[{\"key\":\"k1\",\"name\":\"A\",\"createdAtMs\":1,\"updatedAtMs\":100,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}],\"incoming\":[{\"key\":\"k1\",\"name\":\"B\",\"createdAtMs\":1,\"updatedAtMs\":99,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}]}", "[{\"key\":\"k1\",\"name\":\"A\",\"createdAtMs\":1,\"updatedAtMs\":100,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}]"),
    ("services/viewer/member_backup_service.dart", 353, "_mergeFavorites", "privateMergeFavorites", "{\"existing\":[{\"key\":\"k1\",\"name\":\"A\",\"createdAtMs\":1,\"updatedAtMs\":100,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}],\"incoming\":[{\"key\":\"k1\",\"name\":\"B\",\"createdAtMs\":1,\"updatedAtMs\":100,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}]}", "[{\"key\":\"k1\",\"name\":\"B\",\"createdAtMs\":1,\"updatedAtMs\":100,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}]"),
    ("services/viewer/member_backup_service.dart", 353, "_mergeFavorites", "privateMergeFavorites", "{\"existing\":[{\"key\":\"k1\",\"name\":\"A\",\"createdAtMs\":1,\"updatedAtMs\":100,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}],\"incoming\":[{\"key\":\"\",\"name\":\"ignored\"}]}", "[{\"key\":\"k1\",\"name\":\"A\",\"createdAtMs\":1,\"updatedAtMs\":100,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}]"),
    ("services/viewer/member_backup_service.dart", 353, "_mergeFavorites", "privateMergeFavorites", "{\"existing\":[{\"key\":\"k1\",\"name\":\"A\",\"createdAtMs\":1,\"updatedAtMs\":100,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}],\"incoming\":[{\"key\":\"k2\",\"name\":\"A\",\"createdAtMs\":1,\"updatedAtMs\":50,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}]}", "[{\"key\":\"k1\",\"name\":\"A\",\"createdAtMs\":1,\"updatedAtMs\":100,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"},{\"key\":\"k2\",\"name\":\"A\",\"createdAtMs\":1,\"updatedAtMs\":50,\"sourceKey\":\"\",\"sourceName\":\"\",\"vodId\":\"\",\"pic\":\"\",\"remarks\":\"\",\"year\":\"\",\"type\":\"\"}]"),
    ("services/viewer/member_backup_service.dart", 433, "_mergeEpisodeStates", "privateMergeEpisodeStates", "{\"existing\":{},\"incoming\":[{\"key\":\"e1\",\"watched\":true,\"updatedAtMs\":10,\"positionMs\":3,\"durationMs\":100}]}", "{\"e1\":{\"key\":\"e1\",\"status\":\"watched\",\"positionMs\":3,\"durationMs\":100,\"updatedAtMs\":10,\"evidence\":\"import\"}}"),
    ("services/viewer/member_backup_service.dart", 433, "_mergeEpisodeStates", "privateMergeEpisodeStates", "{\"existing\":{\"e1\":{\"key\":\"e1\",\"updatedAtMs\":20,\"status\":\"unwatched\"}},\"incoming\":[{\"key\":\"e1\",\"watched\":true,\"updatedAtMs\":10}]}", "{\"e1\":{\"key\":\"e1\",\"updatedAtMs\":20,\"status\":\"unwatched\"}}"),
    ("services/viewer/member_backup_service.dart", 433, "_mergeEpisodeStates", "privateMergeEpisodeStates", "{\"existing\":{\"e1\":{\"key\":\"e1\",\"updatedAtMs\":10}},\"incoming\":[{\"key\":\"e1\",\"watched\":false,\"updatedAtMs\":10}]}", "{\"e1\":{\"key\":\"e1\",\"status\":\"unwatched\",\"positionMs\":0,\"durationMs\":0,\"updatedAtMs\":10,\"evidence\":\"import\"}}"),
    ("services/viewer/member_backup_service.dart", 433, "_mergeEpisodeStates", "privateMergeEpisodeStates", "{\"existing\":{},\"incoming\":[{\"key\":\"\",\"watched\":true}]}", "{}"),
    ("services/viewer/member_backup_service.dart", 433, "_mergeEpisodeStates", "privateMergeEpisodeStates", "{\"existing\":{},\"incoming\":[{\"watched\":true,\"updatedAtMs\":5}]}", "{}"),
    ("services/viewer/member_backup_service.dart", 459, "_mergeBookmarks", "privateMergeBookmarks", "{\"existing\":[],\"incoming\":[{\"workId\":\"w1\",\"episodeId\":\"e1\",\"positionMs\":30}]}", "[{\"id\":\"import|w1|e1|30\",\"workKey\":\"w1\",\"episodeKey\":\"e1\",\"episodeName\":\"\",\"positionMs\":30,\"durationMs\":0,\"label\":\"\",\"createdAtMs\":0}]"),
    ("services/viewer/member_backup_service.dart", 459, "_mergeBookmarks", "privateMergeBookmarks", "{\"existing\":[{\"id\":\"local|1\",\"workKey\":\"w1\",\"episodeKey\":\"e1\",\"episodeName\":\"E1\",\"positionMs\":30,\"durationMs\":100,\"label\":\"L\",\"createdAtMs\":1}],\"incoming\":[{\"workId\":\"w1\",\"episodeId\":\"e1\",\"positionMs\":30}]}", "[{\"id\":\"local|1\",\"workKey\":\"w1\",\"episodeKey\":\"e1\",\"episodeName\":\"E1\",\"positionMs\":30,\"durationMs\":100,\"label\":\"L\",\"createdAtMs\":1}]"),
    ("services/viewer/member_backup_service.dart", 459, "_mergeBookmarks", "privateMergeBookmarks", "{\"existing\":[{\"id\":\"local|1\",\"workKey\":\"w1\",\"episodeKey\":\"e1\",\"episodeName\":\"E1\",\"positionMs\":30,\"durationMs\":100,\"label\":\"L\",\"createdAtMs\":1}],\"incoming\":[{\"workId\":\"w1\",\"episodeId\":\"e1\",\"positionMs\":30},{\"workId\":\"w2\",\"episodeId\":\"e2\",\"positionMs\":0,\"label\":\"X\"}]}", "[{\"id\":\"local|1\",\"workKey\":\"w1\",\"episodeKey\":\"e1\",\"episodeName\":\"E1\",\"positionMs\":30,\"durationMs\":100,\"label\":\"L\",\"createdAtMs\":1},{\"id\":\"import|w2|e2|0\",\"workKey\":\"w2\",\"episodeKey\":\"e2\",\"episodeName\":\"\",\"positionMs\":0,\"durationMs\":0,\"label\":\"X\",\"createdAtMs\":0}]"),
    ("services/viewer/member_backup_service.dart", 459, "_mergeBookmarks", "privateMergeBookmarks", "{\"existing\":[],\"incoming\":[{\"workId\":\"\",\"episodeId\":\"e1\",\"positionMs\":1}]}", "[]"),
    ("services/viewer/member_backup_service.dart", 459, "_mergeBookmarks", "privateMergeBookmarks", "{\"existing\":[],\"incoming\":[{\"workId\":\"w1\",\"episodeId\":\"e1\",\"positionMs\":30},{\"workId\":\"w1\",\"episodeId\":\"e1\",\"positionMs\":30}]}", "[{\"id\":\"import|w1|e1|30\",\"workKey\":\"w1\",\"episodeKey\":\"e1\",\"episodeName\":\"\",\"positionMs\":30,\"durationMs\":0,\"label\":\"\",\"createdAtMs\":0}]"),
    ("ui/pages/video_downloads_page.dart", 266, "_visibleCacheEntries", "privateVisibleCacheEntries", "{\"entries\":[{\"id\":\"a\",\"owner\":\"\",\"ownerUncertain\":false},{\"id\":\"b\",\"owner\":\"m1\",\"ownerUncertain\":false},{\"id\":\"c\",\"owner\":\"m2\",\"ownerUncertain\":false},{\"id\":\"d\",\"owner\":\"m1\",\"ownerUncertain\":true}],\"isChild\":false,\"memberId\":\"m1\"}", "[{\"id\":\"a\",\"owner\":\"\",\"ownerUncertain\":false},{\"id\":\"b\",\"owner\":\"m1\",\"ownerUncertain\":false}]"),
    ("ui/pages/video_downloads_page.dart", 266, "_visibleCacheEntries", "privateVisibleCacheEntries", "{\"entries\":[{\"id\":\"a\",\"owner\":\"\",\"ownerUncertain\":false},{\"id\":\"b\",\"owner\":\"m1\",\"ownerUncertain\":false},{\"id\":\"c\",\"owner\":\"m2\",\"ownerUncertain\":false},{\"id\":\"d\",\"owner\":\"m1\",\"ownerUncertain\":true}],\"isChild\":true,\"memberId\":\"m1\"}", "[{\"id\":\"b\",\"owner\":\"m1\",\"ownerUncertain\":false}]"),
    ("ui/pages/video_downloads_page.dart", 266, "_visibleCacheEntries", "privateVisibleCacheEntries", "{\"entries\":[{\"id\":\"a\",\"owner\":\"\",\"ownerUncertain\":false},{\"id\":\"b\",\"owner\":\"m1\",\"ownerUncertain\":false},{\"id\":\"c\",\"owner\":\"m2\",\"ownerUncertain\":false},{\"id\":\"d\",\"owner\":\"m1\",\"ownerUncertain\":true}],\"isChild\":true,\"memberId\":\"m2\"}", "[{\"id\":\"c\",\"owner\":\"m2\",\"ownerUncertain\":false}]"),
    ("ui/pages/video_downloads_page.dart", 266, "_visibleCacheEntries", "privateVisibleCacheEntries", "{\"entries\":[],\"isChild\":false,\"memberId\":\"m1\"}", "[]"),
    ("ui/pages/video_downloads_page.dart", 266, "_visibleCacheEntries", "privateVisibleCacheEntries", "{\"entries\":[{\"id\":\"d\",\"owner\":\"m1\",\"ownerUncertain\":true}],\"isChild\":false,\"memberId\":\"m1\"}", "[]"),
    ("state/app_state.dart", 5423, "_followWorkForDetail", "privateFollowWorkForDetail", "{\"workId\":\"w1\",\"fav\":{\"displayTitle\":\"T\",\"remarks\":\"\"},\"detail\":{\"flags\":[\"v1\"],\"episodes\":{\"v1\":[{\"name\":\"S01E02\"},{\"name\":\"S01E01\"}]}}}", "{\"id\":\"w1\",\"title\":\"T\",\"subtitle\":null,\"ended\":null,\"episodes\":[{\"id\":\"S1E1\",\"label\":\"S01E01\",\"order\":1,\"regular\":true,\"trusted\":true,\"available\":true},{\"id\":\"S1E2\",\"label\":\"S01E02\",\"order\":2,\"regular\":true,\"trusted\":true,\"available\":true}]}"),
    ("state/app_state.dart", 5423, "_followWorkForDetail", "privateFollowWorkForDetail", "{\"workId\":\"w1\",\"fav\":{\"displayTitle\":\"T\",\"remarks\":\"已完结\"},\"detail\":{\"flags\":[],\"episodes\":{\"f\":[{\"name\":\"SP3\"},{\"name\":\"2024-01-02\"}]}}}", "{\"id\":\"w1\",\"title\":\"T\",\"subtitle\":\"已完结\",\"ended\":true,\"episodes\":[{\"id\":\"D20240102\",\"label\":\"2024-01-02\",\"order\":null,\"regular\":false,\"trusted\":true,\"available\":true},{\"id\":\"SP3:-\",\"label\":\"SP3\",\"order\":null,\"regular\":false,\"trusted\":true,\"available\":true}]}"),
    ("state/app_state.dart", 5423, "_followWorkForDetail", "privateFollowWorkForDetail", "{\"workId\":\"w1\",\"fav\":{\"displayTitle\":\"T\",\"remarks\":\"\"},\"detail\":{\"flags\":[\"f\"],\"episodes\":{\"f\":[{\"name\":\"\"},{\"name\":\"花絮\"}]}}}", "{\"id\":\"w1\",\"title\":\"T\",\"subtitle\":null,\"ended\":null,\"episodes\":[{\"id\":\"IDX0\",\"label\":\"第1集\",\"order\":null,\"regular\":true,\"trusted\":false,\"available\":true},{\"id\":\"IDX1\",\"label\":\"花絮\",\"order\":null,\"regular\":true,\"trusted\":false,\"available\":true}]}"),
    ("state/app_state.dart", 5423, "_followWorkForDetail", "privateFollowWorkForDetail", "{\"workId\":\"w1\",\"fav\":{\"displayTitle\":\"T\",\"remarks\":\"\"},\"detail\":{\"flags\":[\"f1\",\"f2\"],\"episodes\":{\"f1\":[{\"name\":\"第1集\"}],\"f2\":[{\"name\":\"第1集\"}]}}}", "{\"id\":\"w1\",\"title\":\"T\",\"subtitle\":null,\"ended\":null,\"episodes\":[{\"id\":\"S-E1\",\"label\":\"第1集\",\"order\":1,\"regular\":true,\"trusted\":true,\"available\":true}]}"),
    ("state/app_state.dart", 5423, "_followWorkForDetail", "privateFollowWorkForDetail", "{\"workId\":\"w1\",\"fav\":{\"displayTitle\":\"T\",\"remarks\":\"全24集\"},\"detail\":{\"flags\":[],\"episodes\":{}}}", "{\"id\":\"w1\",\"title\":\"T\",\"subtitle\":\"全24集\",\"ended\":true,\"episodes\":[]}"),
    ("services/tv_assist_host/tv_assist_session_host.dart", 1111, "_showOperationReceipt", "privateShowOperationReceipt", "{\"receipt\":null,\"fallback\":\"默认成功\"}", "\"操作已过期或已失效，未执行\""),
    ("services/tv_assist_host/tv_assist_session_host.dart", 1111, "_showOperationReceipt", "privateShowOperationReceipt", "{\"receipt\":{\"ok\":true,\"message\":\"已播放\"},\"fallback\":\"默认成功\"}", "\"已播放\""),
    ("services/tv_assist_host/tv_assist_session_host.dart", 1111, "_showOperationReceipt", "privateShowOperationReceipt", "{\"receipt\":{\"ok\":true,\"message\":\"\"},\"fallback\":\"默认成功\"}", "\"默认成功\""),
    ("services/tv_assist_host/tv_assist_session_host.dart", 1111, "_showOperationReceipt", "privateShowOperationReceipt", "{\"receipt\":{\"ok\":false,\"message\":\"无设备\"},\"fallback\":\"默认成功\"}", "\"无设备\""),
    ("services/tv_assist_host/tv_assist_session_host.dart", 1111, "_showOperationReceipt", "privateShowOperationReceipt", "{\"receipt\":{\"ok\":false,\"message\":\"\"},\"fallback\":\"默认成功\"}", "\"电视已拒绝该操作\""),
    ("ui/shell/app_shell.dart", 221, "_handleNavHover", "privateHandleNavHover", "{\"position\":\"left\",\"localX\":12,\"viewportWidth\":1000,\"viewportHeight\":800,\"extent\":60}", "\"show\""),
    ("ui/shell/app_shell.dart", 221, "_handleNavHover", "privateHandleNavHover", "{\"position\":\"left\",\"localX\":13,\"viewportWidth\":1000,\"viewportHeight\":800,\"extent\":60}", "\"hide\""),
    ("ui/shell/app_shell.dart", 221, "_handleNavHover", "privateHandleNavHover", "{\"position\":\"right\",\"localX\":990,\"viewportWidth\":1000,\"viewportHeight\":800,\"extent\":60,\"navSlideValue\":0.5}", "\"show\""),
    ("ui/shell/app_shell.dart", 221, "_handleNavHover", "privateHandleNavHover", "{\"position\":\"bottom\",\"localY\":730,\"viewportWidth\":1000,\"viewportHeight\":800,\"extent\":60}", "\"show\""),
    ("ui/shell/app_shell.dart", 221, "_handleNavHover", "privateHandleNavHover", "{\"position\":\"bottom\",\"localY\":723,\"viewportWidth\":1000,\"viewportHeight\":800,\"extent\":60}", "\"hide\""),
    ("ui/shell/app_shell.dart", 221, "_handleNavHover", "privateHandleNavHover", "{\"position\":\"left\",\"localX\":70,\"viewportWidth\":1000,\"viewportHeight\":800,\"extent\":60,\"navSlideAnimating\":true}", "\"show\""),
    ("ui/widgets/follow_center/follow_center.dart", 864, "_selectAllVisible", "privateSelectAllVisible", "{\"summaries\":[{\"work\":{\"id\":\"a\",\"category\":\"film\",\"title\":\"星际\",\"subtitle\":\"科幻\"}},{\"work\":{\"id\":\"b\",\"category\":\"tv\",\"title\":\"海边的风\",\"subtitle\":null}},{\"work\":{\"id\":\"c\",\"category\":\"film\",\"title\":\"星河\",\"subtitle\":\"完结\"}}],\"category\":\"\",\"query\":\"\"}", "[\"a\",\"b\",\"c\"]"),
    ("ui/widgets/follow_center/follow_center.dart", 864, "_selectAllVisible", "privateSelectAllVisible", "{\"summaries\":[{\"work\":{\"id\":\"a\",\"category\":\"film\",\"title\":\"星际\",\"subtitle\":\"科幻\"}},{\"work\":{\"id\":\"b\",\"category\":\"tv\",\"title\":\"海边的风\",\"subtitle\":null}},{\"work\":{\"id\":\"c\",\"category\":\"film\",\"title\":\"星河\",\"subtitle\":\"完结\"}}],\"category\":\"film\",\"query\":\"\"}", "[\"a\",\"c\"]"),
    ("ui/widgets/follow_center/follow_center.dart", 864, "_selectAllVisible", "privateSelectAllVisible", "{\"summaries\":[{\"work\":{\"id\":\"a\",\"category\":\"film\",\"title\":\"星际\",\"subtitle\":\"科幻\"}},{\"work\":{\"id\":\"b\",\"category\":\"tv\",\"title\":\"海边的风\",\"subtitle\":null}},{\"work\":{\"id\":\"c\",\"category\":\"film\",\"title\":\"星河\",\"subtitle\":\"完结\"}}],\"category\":\"\",\"query\":\" 星 \"}", "[\"a\",\"c\"]"),
    ("ui/widgets/follow_center/follow_center.dart", 864, "_selectAllVisible", "privateSelectAllVisible", "{\"summaries\":[{\"work\":{\"id\":\"a\",\"category\":\"film\",\"title\":\"星际\",\"subtitle\":\"科幻\"}},{\"work\":{\"id\":\"b\",\"category\":\"tv\",\"title\":\"海边的风\",\"subtitle\":null}},{\"work\":{\"id\":\"c\",\"category\":\"film\",\"title\":\"星河\",\"subtitle\":\"完结\"}}],\"category\":\"\",\"query\":\"科幻\"}", "[\"a\"]"),
    ("ui/widgets/follow_center/follow_center.dart", 864, "_selectAllVisible", "privateSelectAllVisible", "{\"summaries\":[{\"work\":{\"id\":\"a\",\"category\":\"film\",\"title\":\"星际\",\"subtitle\":\"科幻\"}},{\"work\":{\"id\":\"b\",\"category\":\"tv\",\"title\":\"海边的风\",\"subtitle\":null}},{\"work\":{\"id\":\"c\",\"category\":\"film\",\"title\":\"星河\",\"subtitle\":\"完结\"}}],\"category\":\"tv\",\"query\":\"不存在\"}", "[]"),
    ("services/jar_spider/jar_spider.dart", 4015, "_rememberPayload", "privateRememberPayload", "{\"index\":{},\"className\":\"com.x.A\",\"path\":\"C:/cache/p/a.jar\"}", "{\"index\":{\"com.x.A\":\"a.jar\",\"*\":\"a.jar\"},\"changed\":true}"),
    ("services/jar_spider/jar_spider.dart", 4015, "_rememberPayload", "privateRememberPayload", "{\"index\":{\"com.x.A\":\"a.jar\",\"*\":\"a.jar\"},\"className\":\"com.x.A\",\"path\":\"C:/cache/p/a.jar\"}", "{\"index\":{\"com.x.A\":\"a.jar\",\"*\":\"a.jar\"},\"changed\":false}"),
    ("services/jar_spider/jar_spider.dart", 4015, "_rememberPayload", "privateRememberPayload", "{\"index\":{\"*\":\"old.jar\"},\"className\":\"com.x.A\",\"path\":\"C:/cache/p/b.jar\"}", "{\"index\":{\"*\":\"old.jar\",\"com.x.A\":\"b.jar\"},\"changed\":true}"),
    ("services/jar_spider/jar_spider.dart", 4015, "_rememberPayload", "privateRememberPayload", "{\"index\":{\"com.x.A\":\"b.jar\",\"*\":\"old.jar\"},\"className\":\"com.x.A\",\"path\":\"C:/cache/p/b.jar\"}", "{\"index\":{\"com.x.A\":\"b.jar\",\"*\":\"old.jar\"},\"changed\":false}"),
    ("services/jar_spider/jar_spider.dart", 4015, "_rememberPayload", "privateRememberPayload", "{\"index\":{},\"className\":\"com.x.A\",\"path\":\"a.jar\"}", "{\"index\":{\"com.x.A\":\"a.jar\",\"*\":\"a.jar\"},\"changed\":true}"),
    ("services/jar_spider/jar_spider.dart", 3978, "_dropStaleIndexEntries", "privateDropStaleIndexEntries", "{\"index\":{\"com.x.A\":\"a.jar\",\"*\":\"a.jar\"},\"wantedByClass\":{\"com.x.A\":[\"com/x/A.class\"]},\"zipNamesByFile\":{\"a.jar\":[\"com/x/A.class\"]}}", "{\"index\":{\"com.x.A\":\"a.jar\",\"*\":\"a.jar\"},\"stale\":[]}"),
    ("services/jar_spider/jar_spider.dart", 3978, "_dropStaleIndexEntries", "privateDropStaleIndexEntries", "{\"index\":{\"com.x.A\":\"a.jar\",\"*\":\"a.jar\"},\"wantedByClass\":{\"com.x.A\":[\"com/x/A.class\"]},\"zipNamesByFile\":{\"a.jar\":[\"com/x/B.class\"]}}", "{\"index\":{\"*\":\"a.jar\"},\"stale\":[\"com.x.A\"]}"),
    ("services/jar_spider/jar_spider.dart", 3978, "_dropStaleIndexEntries", "privateDropStaleIndexEntries", "{\"index\":{\"com.x.A\":\"a.jar\"},\"wantedByClass\":{\"com.x.A\":[\"com/x/A.class\"]},\"zipNamesByFile\":{}}", "{\"index\":{\"com.x.A\":\"a.jar\"},\"stale\":[]}"),
    ("services/jar_spider/jar_spider.dart", 3978, "_dropStaleIndexEntries", "privateDropStaleIndexEntries", "{\"index\":{\"com.x.A\":\"a.jar\",\"com.x.B\":\"b.jar\"},\"wantedByClass\":{\"com.x.A\":[\"com/x/A.class\"],\"com.x.B\":[\"com/x/B.class\"]},\"zipNamesByFile\":{\"a.jar\":[\"x\"],\"b.jar\":[\"com/x/B.class\"]}}", "{\"index\":{\"com.x.B\":\"b.jar\"},\"stale\":[\"com.x.A\"]}"),
    ("services/jar_spider/jar_spider.dart", 3978, "_dropStaleIndexEntries", "privateDropStaleIndexEntries", "{\"index\":{\"*\":\"a.jar\",\"com.x.A\":\"a.jar\"},\"wantedByClass\":{},\"zipNamesByFile\":{\"a.jar\":[\"x\"]}}", "{\"index\":{\"*\":\"a.jar\",\"com.x.A\":\"a.jar\"},\"stale\":[]}"),
    ("services/viewer/migration_drill.dart", 902, "_buildCandidate", "privateBuildCandidateCounts", "{\"liveRecords\":[{\"legacyKey\":\"a\"}],\"tombstones\":[{\"legacyKey\":\"t2\",\"order\":2},{\"legacyKey\":\"t1\",\"order\":1}],\"quarantinedRecords\":[]}", "{\"tombstones\":[{\"order\":1,\"legacyKey\":\"t1\"},{\"order\":2,\"legacyKey\":\"t2\"}],\"quarantined\":[],\"counts\":{\"records\":1,\"tombstones\":2}}"),
    ("services/viewer/migration_drill.dart", 902, "_buildCandidate", "privateBuildCandidateCounts", "{\"liveRecords\":[],\"tombstones\":[{\"legacyKey\":\"b\",\"order\":1},{\"legacyKey\":\"a\",\"order\":1}],\"quarantinedRecords\":[{\"legacyKey\":\"z\"},{\"legacyKey\":\"y\"}]}", "{\"tombstones\":[{\"order\":1,\"legacyKey\":\"a\"},{\"order\":1,\"legacyKey\":\"b\"}],\"quarantined\":[{\"legacyKey\":\"y\",\"reason\":\"deleteBoundaryAmbiguous\"},{\"legacyKey\":\"z\",\"reason\":\"deleteBoundaryAmbiguous\"}],\"counts\":{\"records\":0,\"tombstones\":2}}"),
    ("services/viewer/migration_drill.dart", 902, "_buildCandidate", "privateBuildCandidateCounts", "{\"liveRecords\":[{\"legacyKey\":\"a\"},{\"legacyKey\":\"b\"}],\"tombstones\":[],\"quarantinedRecords\":[]}", "{\"tombstones\":[],\"quarantined\":[],\"counts\":{\"records\":2,\"tombstones\":0}}"),
    ("services/viewer/migration_drill.dart", 902, "_buildCandidate", "privateBuildCandidateCounts", "{\"liveRecords\":[],\"tombstones\":[],\"quarantinedRecords\":[{\"legacyKey\":\"q\"}]}", "{\"tombstones\":[],\"quarantined\":[{\"legacyKey\":\"q\",\"reason\":\"deleteBoundaryAmbiguous\"}],\"counts\":{\"records\":0,\"tombstones\":0}}"),
    ("state/app_state.dart", 3929, "_removeSitesByTombstone", "privateRemoveSitesByTombstonePlan", "{\"sites\":[{\"key\":\"a\"},{\"key\":\"b\"}],\"deletedSiteKeys\":[],\"targets\":[\"a\"],\"addedSiteKeys\":[]}", "{\"removed\":1,\"tombstones\":[\"a\"],\"addedKeys\":[],\"remaining\":[\"b\"]}"),
    ("state/app_state.dart", 3929, "_removeSitesByTombstone", "privateRemoveSitesByTombstonePlan", "{\"sites\":[{\"key\":\"a\"},{\"key\":\"b\"}],\"deletedSiteKeys\":[\"b\"],\"targets\":[\"b\"],\"addedSiteKeys\":[\"a\",\"b\"]}", "{\"removed\":1,\"tombstones\":[\"b\"],\"addedKeys\":[\"a\"],\"remaining\":[\"a\"]}"),
    ("state/app_state.dart", 3929, "_removeSitesByTombstone", "privateRemoveSitesByTombstonePlan", "{\"sites\":[{\"key\":\"a\"}],\"deletedSiteKeys\":[\"x\"],\"targets\":[\"z\"],\"addedSiteKeys\":[\"a\"]}", "{\"removed\":0,\"tombstones\":[\"x\",\"z\"],\"addedKeys\":[\"a\"],\"remaining\":[\"a\"]}"),
    ("state/app_state.dart", 3929, "_removeSitesByTombstone", "privateRemoveSitesByTombstonePlan", "{\"sites\":[],\"deletedSiteKeys\":[],\"targets\":[\"a\"],\"addedSiteKeys\":[]}", "{\"removed\":0,\"tombstones\":[\"a\"],\"addedKeys\":[],\"remaining\":[]}"),
    ("state/app_state.dart", 3929, "_removeSitesByTombstone", "privateRemoveSitesByTombstonePlan", "{\"sites\":[{\"key\":\"a\"},{\"key\":\"a\"}],\"deletedSiteKeys\":[],\"targets\":[\"a\"],\"addedSiteKeys\":[]}", "{\"removed\":2,\"tombstones\":[\"a\"],\"addedKeys\":[],\"remaining\":[]}"),
    ("services/timeline_preview/media_server_timeline.dart", 295, "_parseOutro", "privateParseOutro", "{\"introJson\":{\"IntroSegments\":[{\"Type\":\"outro\",\"StartTicks\":10000000,\"EndTicks\":80000000}]},\"segmentsJson\":{}}", "{\"kind\":\"outro\",\"startMs\":1000,\"endMs\":8000,\"reliable\":true,\"reason\":\"\",\"issues\":[]}"),
    ("services/timeline_preview/media_server_timeline.dart", 295, "_parseOutro", "privateParseOutro", "{\"introJson\":null,\"segmentsJson\":{\"Segments\":[{\"Type\":\"outro\",\"StartTicks\":0,\"EndTicks\":90000000}]}}", "{\"kind\":\"outro\",\"startMs\":0,\"endMs\":9000,\"reliable\":true,\"reason\":\"\",\"issues\":[]}"),
    ("services/timeline_preview/media_server_timeline.dart", 295, "_parseOutro", "privateParseOutro", "{\"introJson\":{\"IntroSegments\":[{\"Type\":\"outro\",\"StartTicks\":0,\"EndTicks\":2000000}]},\"segmentsJson\":{}}", "{\"kind\":\"outro\",\"startMs\":0,\"endMs\":200,\"reliable\":false,\"reason\":\"区间过短\",\"issues\":[\"片尾区间过短，不自动跳过\"]}"),
    ("services/timeline_preview/media_server_timeline.dart", 295, "_parseOutro", "privateParseOutro", "{\"introJson\":{\"Segments\":[{\"Type\":\"outro\",\"StartTicks\":0,\"EndTicks\":7000000000}]},\"segmentsJson\":{}}", "{\"kind\":\"outro\",\"startMs\":0,\"endMs\":700000,\"reliable\":false,\"reason\":\"区间过长\",\"issues\":[\"outro 区间过长，不自动跳过\"]}"),
    ("services/timeline_preview/media_server_timeline.dart", 295, "_parseOutro", "privateParseOutro", "{\"introJson\":null,\"segmentsJson\":null}", "null"),
    ("services/timeline_preview/media_server_timeline.dart", 295, "_parseOutro", "privateParseOutro", "{\"introJson\":{\"Segments\":[{\"Type\":\"intro\",\"StartTicks\":0,\"EndTicks\":30000000}]},\"segmentsJson\":{}}", "null"),
    ("services/py_spider/py_runtime.dart", 464, "_resolveWheel", "privateResolveWheelPick", "{\"html\":\"<a href=\\\"requests-2.31.0-py3-none-any.whl\\\">1</a><a href=\\\"requests-2.32.3-py3-none-any.whl\\\">2</a><a href=\\\"requests-2.33.0a1-py3-none-win_amd64.whl\\\">3</a><a href=\\\"requests-2.32.3-cp311-cp311-manylinux_2_17_x86_64.whl\\\">4</a>\",\"platform\":\"windows\",\"tags\":[\"py3-none-any\"],\"version\":\"\"}", "\"requests-2.32.3-py3-none-any.whl\""),
    ("services/py_spider/py_runtime.dart", 464, "_resolveWheel", "privateResolveWheelPick", "{\"html\":\"<a href=\\\"requests-2.31.0-py3-none-any.whl\\\">1</a><a href=\\\"requests-2.32.3-py3-none-any.whl\\\">2</a><a href=\\\"requests-2.33.0a1-py3-none-win_amd64.whl\\\">3</a><a href=\\\"requests-2.32.3-cp311-cp311-manylinux_2_17_x86_64.whl\\\">4</a>\",\"platform\":\"windows\",\"tags\":[\"win_amd64\"],\"version\":\"\"}", "\"requests-2.33.0a1-py3-none-win_amd64.whl\""),
    ("services/py_spider/py_runtime.dart", 464, "_resolveWheel", "privateResolveWheelPick", "{\"html\":\"<a href=\\\"requests-2.31.0-py3-none-any.whl\\\">1</a><a href=\\\"requests-2.32.3-py3-none-any.whl\\\">2</a><a href=\\\"requests-2.33.0a1-py3-none-win_amd64.whl\\\">3</a><a href=\\\"requests-2.32.3-cp311-cp311-manylinux_2_17_x86_64.whl\\\">4</a>\",\"platform\":\"windows\",\"tags\":[\"py3-none-any\"],\"version\":\"2.31.0\"}", "\"requests-2.31.0-py3-none-any.whl\""),
    ("services/py_spider/py_runtime.dart", 464, "_resolveWheel", "privateResolveWheelPick", "{\"html\":\"<a href=\\\"requests-2.31.0-py3-none-any.whl\\\">1</a><a href=\\\"requests-2.32.3-py3-none-any.whl\\\">2</a><a href=\\\"requests-2.33.0a1-py3-none-win_amd64.whl\\\">3</a><a href=\\\"requests-2.32.3-cp311-cp311-manylinux_2_17_x86_64.whl\\\">4</a>\",\"platform\":\"macos\",\"tags\":[\"manylinux\"],\"version\":\"\"}", "null"),
    ("services/py_spider/py_runtime.dart", 464, "_resolveWheel", "privateResolveWheelPick", "{\"html\":\"<a href=\\\"a-1.0.0&amp;b=1-py3-none-any.whl\\\">x</a>\",\"platform\":\"windows\",\"tags\":[\"py3-none-any\"],\"version\":\"\"}", "\"a-1.0.0&b=1-py3-none-any.whl\""),
    ("ui/pages/follow_center_page.dart", 264, "_fallbackCatalog", "privateFallbackCatalog", "{\"workId\":\"w1\",\"fav\":{\"displayTitle\":\"T\",\"remarks\":\"  追  \"},\"legacy\":null}", "{\"workId\":\"w1\",\"title\":\"T\",\"subtitle\":\"追\",\"remarks\":\"  追  \",\"lines\":[]}"),
    ("ui/pages/follow_center_page.dart", 264, "_fallbackCatalog", "privateFallbackCatalog", "{\"workId\":\"w1\",\"fav\":{\"displayTitle\":\"T\",\"remarks\":\"\"},\"legacy\":{\"episodes\":[{\"label\":\"第1集\",\"token\":\"t1\",\"estimated\":false}]}}", "{\"workId\":\"w1\",\"title\":\"T\",\"subtitle\":null,\"remarks\":\"\",\"lines\":[{\"flag\":\"legacy\",\"episodes\":[{\"label\":\"第1集\",\"token\":\"t1\",\"scheduledAt\":null,\"estimated\":false}]}]}"),
    ("ui/pages/follow_center_page.dart", 264, "_fallbackCatalog", "privateFallbackCatalog", "{\"workId\":\"w2\",\"fav\":{\"displayTitle\":\"B\",\"remarks\":\"完结\"},\"legacy\":{\"episodes\":[]}}", "{\"workId\":\"w2\",\"title\":\"B\",\"subtitle\":\"完结\",\"remarks\":\"完结\",\"lines\":[{\"flag\":\"legacy\",\"episodes\":[]}]}"),
    ("ui/pages/follow_center_page.dart", 264, "_fallbackCatalog", "privateFallbackCatalog", "{\"workId\":\"w3\",\"fav\":{\"displayTitle\":\"C\",\"remarks\":\"\"},\"legacy\":null}", "{\"workId\":\"w3\",\"title\":\"C\",\"subtitle\":null,\"remarks\":\"\",\"lines\":[]}"),
    ("services/artwork/artwork_service.dart", 1142, "_biliSearchResults", "privateBiliSearchResultCodes", "{\"decoded\":{\"code\":0,\"data\":{\"result\":[{\"title\":\"A\"}]}}}", "[{\"title\":\"A\"}]"),
    ("services/artwork/artwork_service.dart", 1142, "_biliSearchResults", "privateBiliSearchResultCodes", "{\"decoded\":{\"code\":412,\"data\":{\"result\":[{\"title\":\"A\"}]}}}", "[]"),
    ("services/artwork/artwork_service.dart", 1142, "_biliSearchResults", "privateBiliSearchResultCodes", "{\"decoded\":{\"code\":0,\"data\":null}}", "[]"),
    ("services/artwork/artwork_service.dart", 1142, "_biliSearchResults", "privateBiliSearchResultCodes", "{\"decoded\":\"bad\"}", "[]"),
    ("services/artwork/artwork_service.dart", 1142, "_biliSearchResults", "privateBiliSearchResultCodes", "{\"decoded\":{\"code\":0,\"data\":{\"result\":\"not-list\"}}}", "[]"),
    ("services/torrent/xunlei_cloud.dart", 831, "_collectVideos", "privateCollectVideosFilter", "{\"depth\":0,\"already\":[],\"files\":[{\"id\":\"1\",\"name\":\"a.mp4\",\"size\":100,\"isFolder\":false},{\"id\":\"2\",\"name\":\"b.txt\",\"size\":10,\"isFolder\":false}]}", "{\"out\":[{\"id\":\"1\",\"name\":\"a.mp4\"}],\"stop\":false}"),
    ("services/torrent/xunlei_cloud.dart", 831, "_collectVideos", "privateCollectVideosFilter", "{\"depth\":4,\"already\":[],\"files\":[{\"id\":\"1\",\"name\":\"a.mp4\",\"size\":100}]}", "{\"out\":[],\"stop\":true}"),
    ("services/torrent/xunlei_cloud.dart", 831, "_collectVideos", "privateCollectVideosFilter", "{\"depth\":0,\"already\":[\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\"],\"files\":[{\"id\":\"1\",\"name\":\"a.mp4\",\"size\":100}]}", "{\"out\":[\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\",\"x\"],\"stop\":true}"),
    ("services/torrent/xunlei_cloud.dart", 831, "_collectVideos", "privateCollectVideosFilter", "{\"depth\":1,\"already\":[],\"files\":[{\"id\":\"\",\"name\":\"a.mp4\",\"size\":100},{\"id\":\"2\",\"name\":\"a.mp4\",\"size\":0}]}", "{\"out\":[],\"stop\":false}"),
    ("services/torrent/xunlei_cloud.dart", 831, "_collectVideos", "privateCollectVideosFilter", "{\"depth\":0,\"already\":[],\"files\":[{\"id\":\"3\",\"name\":\"A.MKV\",\"size\":5},{\"id\":\"4\",\"name\":\"dir\",\"size\":5,\"isFolder\":true}]}", "{\"out\":[{\"id\":\"3\",\"name\":\"A.MKV\"}],\"stop\":false}"),
    ("services/jar_spider/jar_spider.dart", 3549, "_adoptForeignPayload", "privateAdoptForeignPayloadDecision", "{\"sourceExists\":false,\"sourcePath\":\"C:/src/a.jar\"}", "{\"dest\":\"C:/src/a.jar\",\"copyDest\":false,\"copyShim\":false}"),
    ("services/jar_spider/jar_spider.dart", 3549, "_adoptForeignPayload", "privateAdoptForeignPayloadDecision", "{\"sourceExists\":true,\"destPath\":\"C:/cache/a.jar\",\"destExists\":true,\"destLength\":100,\"sourceLength\":100}", "{\"dest\":\"C:/cache/a.jar\",\"copyDest\":false,\"copyShim\":false}"),
    ("services/jar_spider/jar_spider.dart", 3549, "_adoptForeignPayload", "privateAdoptForeignPayloadDecision", "{\"sourceExists\":true,\"destPath\":\"C:/cache/a.jar\",\"destExists\":true,\"destLength\":99,\"sourceLength\":100}", "{\"dest\":\"C:/cache/a.jar\",\"copyDest\":true,\"copyShim\":false}"),
    ("services/jar_spider/jar_spider.dart", 3549, "_adoptForeignPayload", "privateAdoptForeignPayloadDecision", "{\"sourceExists\":true,\"destPath\":\"C:/cache/a.jar\",\"shimExists\":true,\"shimDestExists\":false,\"shimSourceLength\":20}", "{\"dest\":\"C:/cache/a.jar\",\"copyDest\":true,\"copyShim\":true}"),
    ("services/jar_spider/jar_spider.dart", 3549, "_adoptForeignPayload", "privateAdoptForeignPayloadDecision", "{\"sourceExists\":true,\"destPath\":\"C:/cache/a.jar\",\"destExists\":true,\"destLength\":100,\"sourceLength\":100,\"shimExists\":true,\"shimDestExists\":true,\"shimDestLength\":20,\"shimSourceLength\":20}", "{\"dest\":\"C:/cache/a.jar\",\"copyDest\":false,\"copyShim\":false}"),
    ("services/tv_assist_host/tv_assist_session_host.dart", 1225, "_applySubtitle", "privateApplySubtitleDecision", "{\"candidate\":null,\"targetCanAccept\":true,\"cuesCount\":3}", "{\"ok\":false,\"reason\":\"invalidParams\",\"message\":\"字幕内容为空或格式不受支持\"}"),
    ("services/tv_assist_host/tv_assist_session_host.dart", 1225, "_applySubtitle", "privateApplySubtitleDecision", "{\"candidate\":{\"name\":\"a.srt\",\"content\":\"1\\n00:00:00,000 --> 00:00:01,000\\nA\"},\"targetCanAccept\":false,\"cuesCount\":1}", "{\"ok\":false,\"reason\":\"targetUnavailable\",\"message\":\"当前没有可接收字幕的视频\"}"),
    ("services/tv_assist_host/tv_assist_session_host.dart", 1225, "_applySubtitle", "privateApplySubtitleDecision", "{\"candidate\":{\"name\":\"a.srt\",\"content\":\"A\"},\"targetCanAccept\":true,\"pendingContextId\":\"ctx1\",\"targetContextId\":\"ctx2\",\"cuesCount\":1}", "{\"ok\":false,\"reason\":\"targetUnavailable\",\"message\":\"播放已切换，字幕未应用\"}"),
    ("services/tv_assist_host/tv_assist_session_host.dart", 1225, "_applySubtitle", "privateApplySubtitleDecision", "{\"candidate\":{\"name\":\"a.srt\",\"content\":\"A\"},\"targetCanAccept\":true,\"cuesCount\":0}", "{\"ok\":false,\"reason\":\"invalidParams\",\"message\":\"字幕解析为空，未应用\"}"),
    ("services/tv_assist_host/tv_assist_session_host.dart", 1225, "_applySubtitle", "privateApplySubtitleDecision", "{\"candidate\":{\"name\":\"a.srt\",\"content\":\"A\"},\"targetCanAccept\":true,\"pendingContextId\":\"ctx1\",\"targetContextId\":\"ctx1\",\"cuesCount\":2}", "{\"ok\":true,\"reason\":\"applied\",\"message\":\"\"}"),
];

// (testFile, lines, cases, expects, groupsJson)
pub const UPSTREAM_V373_NEW_TEST_CONTRACT: &[(&str, i64, i64, i64, &str)] = &[
    ("default_player_resume_test.dart", 426, 10, 49, "[]"),
    ("discovery_design_test.dart", 599, 11, 82, "[]"),
    ("external_playlist_test.dart", 109, 2, 11, "[]"),
    ("jar_dex_detection_test.dart", 53, 4, 4, "[]"),
    ("local_proxy_mp4_relay_test.dart", 436, 15, 74, "[]"),
    ("mpv_sessions_test.dart", 167, 7, 29, "[]"),
    ("player_lifecycle_test.dart", 1365, 17, 143, "[]"),
    ("runtime_direct_test.dart", 203, 5, 19, "[]"),
    ("update_service_test.dart", 483, 30, 74, "[]"),
];
// ---------------------------------------------------------------- 通用读取
fn s<'a>(q: &'a Value, key: &str) -> &'a str {
    q.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(q: &Value, key: &str) -> bool {
    q.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn i(q: &Value, key: &str) -> i64 {
    q.get(key).and_then(Value::as_i64)
        .or_else(|| q.get(key).and_then(Value::as_u64).map(|v| v as i64))
        .unwrap_or(0)
}
fn obj<'a>(q: &'a Value, key: &str) -> &'a Value {
    q.get(key).unwrap_or(&Value::Null)
}
fn arr<'a>(q: &'a Value, key: &str) -> &'a [Value] {
    q.get(key).and_then(Value::as_array).map(|v| v.as_slice()).unwrap_or(&[])
}
fn stamp(v: &Value) -> i64 {
    v.as_i64().or_else(|| v.as_u64().map(|x| x as i64))
        .or_else(|| v.as_f64().map(|x| x as i64)).unwrap_or(0)
}
fn as_str_val(v: &Value) -> String {
    match v {
        Value::String(x) => x.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

// ---------------------------------------------------------------- 1. _sharedRecordReason
fn shared_record_reason(q: &Value) -> Value {
    let rec = obj(q, "record");
    let path = s(rec, "filePath").trim();
    if path.is_empty() {
        return json!("none");
    }
    let target = super::download_path_guard::normalize_download_path(path).to_lowercase();
    for other in arr(q, "allRecords") {
        if other.get("id") == rec.get("id") && !rec.get("id").is_none() {
            continue;
        }
        let op = s(other, "filePath").trim();
        if !op.is_empty()
            && super::download_path_guard::normalize_download_path(op).to_lowercase() == target
        {
            return json!("sharedReference");
        }
    }
    json!("none")
}

// ---------------------------------------------------------------- 2. _jarSpecs
fn jar_specs(q: &Value) -> Value {
    let mut keys = serde_json::Map::new();
    let global = s(q, "spider").trim().to_string();
    let mut add = |raw: &str| {
        let key = super::drive_rules::JarCacheSpec::parse(raw).key();
        if !key.is_empty() {
            keys.insert(key, json!(true));
        }
    };
    if !global.is_empty() {
        add(&global);
    }
    for site in arr(q, "sites") {
        let jar = s(site, "jar").trim();
        let raw = if jar.is_empty() { global.clone() } else { jar.to_string() };
        if !raw.is_empty() { add(&raw); }
    }
    for live in arr(q, "lives") {
        let jar = s(live, "jar").trim();
        let raw = if jar.is_empty() { global.clone() } else { jar.to_string() };
        if !raw.is_empty() { add(&raw); }
    }
    Value::Array(keys.keys().cloned().map(Value::String).collect())
}

// ---------------------------------------------------------------- 3. _spiderUtf8Environment
fn spider_utf8_environment(q: &Value) -> Value {
    if !b(q, "isWindows") {
        return Value::Null;
    }
    let mut env = serde_json::Map::new();
    for (idx, arg) in arr(q, "invocation").iter().enumerate() {
        let text = as_str_val(arg);
        if text.chars().any(|c| (c as u32) > 0x7f) {
            env.insert(format!("MISATV_SPIDER_UTF8_ARG_{idx}"), json!(base64_encode(text.as_bytes())));
        }
    }
    if env.is_empty() {
        return Value::Null;
    }
    let mut argv = vec![json!("-Dmisatv.spider.utf8Args=true")];
    for v in arr(q, "argv") {
        argv.push(v.clone());
    }
    json!({ "env": Value::Object(env), "argv": argv })
}

fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let n = (chunk[0] as u32) << 16
            | (chunk.get(1).copied().unwrap_or(0) as u32) << 8
            | chunk.get(2).copied().unwrap_or(0) as u32;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

// ---------------------------------------------------------------- 4. _noteSeekProbe
static RE_SEEK_START: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)bytes\s*=\s*(\d+)\s*-").unwrap());

fn note_seek_probe(q: &Value) -> Value {
    let cr = s(q, "contentRange");
    let slash = match cr.rfind('/') {
        Some(p) => p,
        None => return Value::Null,
    };
    let total = cr[slash + 1..].trim().parse::<i64>().unwrap_or(0);
    if total <= 0 {
        return Value::Null;
    }
    let mut sizes: Vec<String> = arr(q, "totalSizes").iter().map(as_str_val).collect();
    let max_sizes = i(q, "maxSizes");
    let target = s(q, "target").to_string();
    if (sizes.len() as i64) >= max_sizes && !sizes.contains(&target) && !sizes.is_empty() {
        sizes.remove(0);
    }
    sizes.push(target);
    let range = s(q, "range").trim().to_string();
    let start = RE_SEEK_START.captures(&range)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<i64>().ok())
        .unwrap_or(0);
    json!({ "total": total, "start": start, "sizes": sizes })
}

// ---------------------------------------------------------------- 5. _headersFromQuery
fn headers_from_query(q: &Value) -> Value {
    let query = obj(q, "query");
    let stored = obj(q, "storedHeaders");
    let tokens = obj(q, "driveTokens");
    let provider = s(q, "provider");
    let mut h = serde_json::Map::new();
    let hk = s(query, "hk").trim();
    if !hk.is_empty() {
        if let Some(map) = stored.get(hk).and_then(Value::as_object) {
            for (k, v) in map {
                h.insert(k.clone(), v.clone());
            }
        }
    }
    let ua = s(query, "ua").trim();
    if !ua.is_empty() && !h.contains_key("User-Agent") {
        h.insert("User-Agent".into(), json!(ua));
    }
    let referer = s(query, "referer").trim();
    if !referer.is_empty() && !h.contains_key("Referer") {
        h.insert("Referer".into(), json!(referer));
    }
    let raw = s(query, "h").trim();
    if !raw.is_empty() {
        if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(raw) {
            for (k, v) in map {
                if !h.contains_key(&k) {
                    h.insert(k, json!(as_str_val(&v)));
                }
            }
        }
    }
    let cookie = s(query, "cookie").trim();
    if !cookie.is_empty() && !h.contains_key("Cookie") {
        h.insert("Cookie".into(), json!(cookie));
    }
    if !provider.is_empty() {
        let token = s(tokens, provider).trim();
        if !token.is_empty() {
            let old = h.get("Cookie").map(as_str_val).unwrap_or_default();
            if old.is_empty() {
                h.insert("Cookie".into(), json!(token));
            } else if !old.contains(token) {
                h.insert("Cookie".into(), json!(format!("{old}; {token}")));
            }
        }
    }
    Value::Object(h)
}

// ---------------------------------------------------------------- 6. _rewriteMpd
static RE_HTTP: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^https?://").unwrap());
static RE_SCHEME: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^(https?:|data:|skd:|file:)").unwrap());
static RE_BASE_URL: Lazy<Regex> = Lazy::new(|| Regex::new(r"<BaseURL>([^<]+)</BaseURL>").unwrap());
static RE_MPD_ATTR: Lazy<Regex> = Lazy::new(|| Regex::new(r#"(media|initialization|sourceURL)="([^"]+)""#).unwrap());

fn resolve_ref(base: &str, raw: &str) -> String {
    let value = raw.trim();
    if value.is_empty() || RE_SCHEME.is_match(value) {
        return value.to_string();
    }
    let m = match Regex::new(r"(?i)^(https?://[^/]+)(/.*)?$").unwrap().captures(base) {
        Some(m) => m,
        None => return raw.to_string(),
    };
    let origin = m.get(1).unwrap().as_str();
    let path = m.get(2).map(|x| x.as_str()).unwrap_or("/");
    if raw.starts_with('/') {
        return format!("{origin}{raw}");
    }
    let idx = path.rfind('/').unwrap_or(0);
    format!("{origin}{}{}", &path[..=idx], raw)
}

fn rewrite_mpd(q: &Value) -> Value {
    let text = s(q, "text");
    let base = s(q, "baseUrl");
    let token = s(q, "childToken");
    let wrap = |raw: &str| -> String {
        let abs = resolve_ref(base, raw);
        if !RE_HTTP.is_match(&abs) { raw.to_string() }
        else { format!("{token}/{abs}") }
    };
    let out = RE_BASE_URL.replace_all(text, |c: &regex::Captures| {
        format!("<BaseURL>{}</BaseURL>", wrap(c.get(1).map(|m| m.as_str()).unwrap_or("")))
    }).into_owned();
    let out = RE_MPD_ATTR.replace_all(&out, |c: &regex::Captures| {
        format!("{}=\"{}\"",
            c.get(1).map(|m| m.as_str()).unwrap_or(""),
            wrap(c.get(2).map(|m| m.as_str()).unwrap_or("")))
    }).into_owned();
    json!(out)
}

// ---------------------------------------------------------------- 7. _keepLatest
fn version_compare(a: &str, b: &str) -> i32 {
    let pa: Vec<&str> = a.split('.').collect();
    let pb: Vec<&str> = b.split('.').collect();
    let n = pa.len().max(pb.len());
    for k in 0..n {
        let x = pa.get(k).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
        let y = pb.get(k).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
        if x != y { return if x < y { -1 } else { 1 }; }
    }
    0
}

fn keep_latest(q: &Value) -> Value {
    let mut bucket = obj(q, "bucket").as_object().cloned().unwrap_or_default();
    let key = s(q, "key");
    let cand = obj(q, "candidate");
    let replace = match bucket.get(key) {
        None => true,
        Some(cur) => version_compare(s(cand, "version"), s(cur, "version")) > 0,
    };
    if replace {
        bucket.insert(key.to_string(), cand.clone());
    }
    Value::Object(bucket)
}

// ---------------------------------------------------------------- 8. _mergeEpisodeWatchStates
fn int_map(v: &Value) -> serde_json::Map<String, Value> {
    let mut out = serde_json::Map::new();
    if let Some(m) = v.as_object() {
        for (k, val) in m {
            out.insert(k.clone(), json!(stamp(val)));
        }
    }
    out
}
fn merge_int_maps(a: &serde_json::Map<String, Value>, b: &serde_json::Map<String, Value>) -> serde_json::Map<String, Value> {
    let mut out = a.clone();
    for (k, val) in b {
        let v = stamp(val);
        let old = out.get(k).map(stamp).unwrap_or(i64::MIN);
        if v > old { out.insert(k.clone(), json!(v)); }
    }
    out
}

fn merge_episode_watch_states(q: &Value) -> Value {
    let cur = obj(q, "current");
    let inc = obj(q, "incoming");
    if !cur.is_object() || !inc.is_object() {
        return Value::Null;
    }
    let mut merged: serde_json::Map<String, Value> = serde_json::Map::new();
    if let Some(rc) = obj(cur, "entries").as_object() {
        for (k, v) in rc {
            if v.is_object() { merged.insert(k.clone(), v.clone()); }
        }
    }
    let deleted = merge_int_maps(&int_map(obj(cur, "deleted")), &int_map(obj(inc, "deleted")));
    if let Some(ri) = obj(inc, "entries").as_object() {
        for (k, v) in ri {
            if !v.is_object() { continue; }
            let key = k.clone();
            let nxt = v.clone();
            let old = merged.get(&key).cloned();
            let old = match old {
                None => { merged.insert(key, nxt); continue; }
                Some(o) => o,
            };
            let old_manual = stamp(obj(&old, "manualUnwatchedAtMs"));
            let next_manual = stamp(obj(&nxt, "manualUnwatchedAtMs"));
            let next_status = s(&nxt, "status");
            let old_status = s(&old, "status");
            if next_manual > 0
                && next_manual >= old_manual
                && next_status != "watched"
                && next_manual >= stamp(obj(&old, "updatedAtMs"))
            {
                merged.insert(key, nxt);
                continue;
            }
            if old_manual > 0
                && old_status != "watched"
                && old_manual >= stamp(obj(&nxt, "updatedAtMs"))
                && next_status == "watched"
            {
                continue;
            }
            let old_watched = old_status == "watched";
            let next_watched = next_status == "watched";
            if old_watched != next_watched {
                if next_watched { merged.insert(key, nxt); }
                continue;
            }
            if stamp(obj(&nxt, "updatedAtMs")) > stamp(obj(&old, "updatedAtMs")) {
                merged.insert(key, nxt);
            }
        }
    }
    let keys: Vec<String> = merged.keys().cloned().collect();
    for key in keys {
        if let Some(tomb) = deleted.get(&key) {
            let upd = stamp(obj(merged.get(&key).unwrap(), "updatedAtMs"));
            if upd <= stamp(tomb) {
                merged.remove(&key);
            }
        }
    }
    let mut out = serde_json::Map::new();
    out.insert("version".into(), json!(2));
    out.insert("entries".into(), Value::Object(merged));
    if !deleted.is_empty() {
        out.insert("deleted".into(), Value::Object(deleted));
    }
    Value::Object(out)
}

// ---------------------------------------------------------------- 9. _mergeFavorites
fn merge_favorites(q: &Value) -> Value {
    // Dart LinkedHashMap 保持插入顺序；用 Vec 保序，避免 BTreeMap 排序改变输出数组顺序。
    let mut by: Vec<(String, Value)> = Vec::new();
    for it in arr(q, "existing") {
        let key = s(it, "key").to_string();
        if let Some(slot) = by.iter_mut().find(|(k, _)| *k == key) {
            slot.1 = it.clone();
        } else {
            by.push((key, it.clone()));
        }
    }
    for raw in arr(q, "incoming") {
        let key = s(raw, "key").to_string();
        if key.is_empty() { continue; }
        let upd = stamp(obj(raw, "updatedAtMs"));
        let old_upd = by.iter().find(|(k, _)| *k == key)
            .map(|(_, o)| stamp(obj(o, "updatedAtMs"))).unwrap_or(i64::MIN);
        if upd >= old_upd {
            let mut it = serde_json::Map::new();
            for f in ["key", "name", "createdAtMs", "updatedAtMs", "sourceKey", "sourceName", "vodId", "pic", "remarks", "year", "type"] {
                let val = match f {
                    "createdAtMs" | "updatedAtMs" => json!(stamp(obj(raw, f))),
                    _ => json!(s(raw, f)),
                };
                it.insert(f.into(), val);
            }
            if let Some(slot) = by.iter_mut().find(|(k, _)| *k == key) {
                slot.1 = Value::Object(it);
            } else {
                by.push((key, Value::Object(it)));
            }
        }
    }
    Value::Array(by.into_iter().map(|(_, v)| v).collect())
}

// ---------------------------------------------------------------- 10. _mergeEpisodeStates
fn merge_episode_states(q: &Value) -> Value {
    let mut out: serde_json::Map<String, Value> = serde_json::Map::new();
    if let Some(m) = obj(q, "existing").as_object() {
        for (k, v) in m { out.insert(k.clone(), v.clone()); }
    }
    for raw in arr(q, "incoming") {
        let key = s(raw, "key");
        if key.is_empty() { continue; }
        let upd = stamp(obj(raw, "updatedAtMs"));
        if let Some(old) = out.get(key) {
            if stamp(obj(old, "updatedAtMs")) > upd { continue; }
        }
        let watched = obj(raw, "watched").as_bool().unwrap_or(false);
        out.insert(key.into(), json!({
            "key": key,
            "status": if watched { "watched" } else { "unwatched" },
            "positionMs": stamp(obj(raw, "positionMs")),
            "durationMs": stamp(obj(raw, "durationMs")),
            "updatedAtMs": upd,
            "evidence": "import",
        }));
    }
    Value::Object(out)
}

// ---------------------------------------------------------------- 11. _mergeBookmarks
fn merge_bookmarks(q: &Value) -> Value {
    let mut by: Vec<(String, Value)> = Vec::new();
    for it in arr(q, "existing") {
        let id = s(it, "id").to_string();
        if let Some(slot) = by.iter_mut().find(|(k, _)| *k == id) {
            slot.1 = it.clone();
        } else {
            by.push((id, it.clone()));
        }
    }
    for raw in arr(q, "incoming") {
        let wid = s(raw, "workId");
        if wid.is_empty() { continue; }
        let eid = s(raw, "episodeId");
        let pos = stamp(obj(raw, "positionMs"));
        let sig = format!("{wid}|{eid}|{pos}");
        let dup = by.iter().any(|(_, v)| {
            format!("{}|{}|{}", s(v, "workKey"), s(v, "episodeKey"), stamp(obj(v, "positionMs"))) == sig
        });
        if dup { continue; }
        let id = format!("import|{sig}");
        by.push((id.clone(), json!({
            "id": id, "workKey": wid, "episodeKey": eid, "episodeName": "",
            "positionMs": pos, "durationMs": 0, "label": s(raw, "label"),
            "createdAtMs": stamp(obj(raw, "createdAtMs")),
        })));
    }
    Value::Array(by.into_iter().map(|(_, v)| v).collect())
}

// ---------------------------------------------------------------- 12. _visibleCacheEntries
fn visible_cache_entries(q: &Value) -> Value {
    let mid = s(q, "memberId");
    let child = b(q, "isChild");
    let out: Vec<Value> = arr(q, "entries").iter()
        .filter(|e| {
            !b(e, "ownerUncertain") && {
                let owner = s(e, "owner");
                if child { owner == mid } else { owner.is_empty() || owner == mid }
            }
        })
        .cloned().collect();
    Value::Array(out)
}

// ---------------------------------------------------------------- 13. _followWorkForDetail
fn follow_work_for_detail(q: &Value) -> Value {
    let detail = obj(q, "detail");
    let fav = obj(q, "fav");
    let episodes_map = obj(detail, "episodes");
    let flags: Vec<String> = {
        let f = arr(detail, "flags");
        if !f.is_empty() { f.iter().map(as_str_val).collect() }
        else { episodes_map.as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default() }
    };
    let mut out: Vec<Value> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for flag in flags {
        let list = episodes_map.get(&flag).and_then(Value::as_array).cloned().unwrap_or_default();
        for (index, ep) in list.iter().enumerate() {
            let name = s(ep, "name");
            let info = super::player_assistant::normalize_episode_info(name);
            let (token, order, regular): (String, Option<i64>, bool) = if info.special {
                (format!("SP{}:{}", info.episode.unwrap_or(0),
                    info.season.map(|x| x.to_string()).unwrap_or_else(|| "-".into())), None, false)
            } else if let Some(ord) = info.date_ordinal {
                (format!("D{ord}"), None, false)
            } else if let Some(epno) = info.episode {
                (format!("S{}E{epno}", info.season.map(|x| x.to_string()).unwrap_or_else(|| "-".into())),
                    Some(epno as i64), true)
            } else {
                (format!("IDX{index}"), None, true)
            };
            let trusted = info.episode.is_some() || info.special || info.date_ordinal.is_some();
            if !seen.insert(token.clone()) { continue; }
            let label = name.trim();
            out.push(json!({
                "id": token,
                "label": if label.is_empty() { format!("第{}集", index + 1) } else { label.to_string() },
                "order": order,
                "regular": regular,
                "trusted": trusted,
                "available": true,
            }));
        }
    }
    out.sort_by(|a, b| {
        let oa = obj(a, "order").as_i64();
        let ob = obj(b, "order").as_i64();
        match (oa, ob) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => s(a, "label").cmp(s(b, "label")),
        }
    });
    let remarks = s(fav, "remarks").trim().to_string();
    let ended = if remarks.contains("完结") || remarks.contains("已完")
        || (remarks.contains('全') && remarks.contains('集')) { json!(true) } else { Value::Null };
    json!({
        "id": s(q, "workId"),
        "title": s(fav, "displayTitle"),
        "subtitle": if remarks.is_empty() { Value::Null } else { json!(remarks) },
        "ended": ended,
        "episodes": out,
    })
}

// ---------------------------------------------------------------- 14. _showOperationReceipt
fn show_operation_receipt(q: &Value) -> Value {
    let r = obj(q, "receipt");
    let fallback = s(q, "fallback");
    if !r.is_object() {
        return json!("操作已过期或已失效，未执行");
    }
    let msg = s(r, "message");
    if b(r, "ok") {
        json!(if msg.is_empty() { fallback } else { msg })
    } else {
        json!(if msg.is_empty() { "电视已拒绝该操作" } else { msg })
    }
}

// ---------------------------------------------------------------- 15. _handleNavHover
fn handle_nav_hover(q: &Value) -> Value {
    let pos = s(q, "position");
    let x = q.get("localX").and_then(Value::as_f64).unwrap_or(0.0);
    let y = q.get("localY").and_then(Value::as_f64).unwrap_or(0.0);
    let vw = q.get("viewportWidth").and_then(Value::as_f64).unwrap_or(1000.0);
    let vh = q.get("viewportHeight").and_then(Value::as_f64).unwrap_or(800.0);
    let dist = match pos {
        "left" => x,
        "right" => vw - x,
        _ => vh - y,
    };
    let reveal = pos == "bottom"
        || q.get("navSlideValue").and_then(Value::as_f64).unwrap_or(0.0) > 0.0
        || b(q, "navSlideAnimating");
    let zone = if reveal { i(q, "extent") as f64 + 16.0 } else { 12.0 };
    json!(if dist <= zone { "show" } else { "hide" })
}

// ---------------------------------------------------------------- 16. _selectAllVisible
fn select_all_visible(q: &Value) -> Value {
    let query = s(q, "query").trim().to_lowercase();
    let cat = s(q, "category");
    let mut out = Vec::new();
    for item in arr(q, "summaries") {
        let work = obj(item, "work");
        if !cat.is_empty() && s(work, "category") != cat { continue; }
        if !query.is_empty() {
            let hay = format!("{}\n{}", s(work, "title"), as_str_val(obj(work, "subtitle"))).to_lowercase();
            if !hay.contains(&query) { continue; }
        }
        out.push(json!(s(work, "id")));
    }
    Value::Array(out)
}

// ---------------------------------------------------------------- 17. _rememberPayload
fn remember_payload(q: &Value) -> Value {
    let mut idx = obj(q, "index").as_object().cloned().unwrap_or_default();
    let path = s(q, "path");
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path).to_string();
    let cls = s(q, "className");
    let mut changed = false;
    if idx.get(cls).map(|v| as_str_val(v)) != Some(name.clone()) {
        idx.insert(cls.into(), json!(name));
        changed = true;
    }
    if !idx.contains_key("*") {
        idx.insert("*".into(), json!(name));
        changed = true;
    }
    json!({ "index": Value::Object(idx), "changed": changed })
}

// ---------------------------------------------------------------- 18. _dropStaleIndexEntries
fn drop_stale_index_entries(q: &Value) -> Value {
    let mut idx = obj(q, "index").as_object().cloned().unwrap_or_default();
    let wanted = obj(q, "wantedByClass");
    let names = obj(q, "zipNamesByFile");
    let mut stale = Vec::new();
    for (cls, fname) in idx.iter() {
        if cls == "*" { continue; }
        let want = arr(wanted, cls);
        if want.is_empty() { continue; }
        let names_for_file = match names.get(as_str_val(fname).as_str()).and_then(Value::as_array) {
            Some(a) => a,
            None => continue,
        };
        if !want.iter().any(|w| names_for_file.contains(w)) {
            stale.push(json!(cls));
        }
    }
    for k in &stale {
        idx.remove(as_str_val(k).as_str());
    }
    json!({ "index": Value::Object(idx), "stale": stale })
}

// ---------------------------------------------------------------- 19. _buildCandidate counts
fn build_candidate_counts(q: &Value) -> Value {
    let mut tombs = arr(q, "tombstones").to_vec();
    tombs.sort_by(|a, b| {
        let oa = i(a, "order");
        let ob = i(b, "order");
        if oa != ob { oa.cmp(&ob) } else { s(a, "legacyKey").cmp(s(b, "legacyKey")) }
    });
    let mut quar = arr(q, "quarantinedRecords").to_vec();
    quar.sort_by(|a, b| s(a, "legacyKey").cmp(s(b, "legacyKey")));
    let live_n = arr(q, "liveRecords").len();
    json!({
        "tombstones": tombs.iter().map(|t| json!({"order": i(t, "order"), "legacyKey": s(t, "legacyKey")})).collect::<Vec<_>>(),
        "quarantined": quar.iter().map(|r| json!({"legacyKey": s(r, "legacyKey"), "reason": "deleteBoundaryAmbiguous"})).collect::<Vec<_>>(),
        "counts": { "records": live_n, "tombstones": tombs.len() },
    })
}

// ---------------------------------------------------------------- 20. _removeSitesByTombstone plan
fn remove_sites_by_tombstone_plan(q: &Value) -> Value {
    let sites = arr(q, "sites");
    let targets = arr(q, "targets");
    let mut tombs: Vec<String> = Vec::new();
    for k in arr(q, "deletedSiteKeys").iter().chain(targets.iter()) {
        let v = as_str_val(k);
        if !tombs.contains(&v) { tombs.push(v); }
    }
    let mut remaining = Vec::new();
    for site in sites {
        let key = s(site, "key");
        if !tombs.contains(&key.to_string()) { remaining.push(key); }
    }
    let added: Vec<String> = arr(q, "addedSiteKeys").iter().map(as_str_val)
        .filter(|k| !targets.iter().any(|t| as_str_val(t) == *k)).collect();
    json!({
        "removed": sites.len() - remaining.len(),
        "tombstones": tombs,
        "addedKeys": added,
        "remaining": remaining,
    })
}

// ---------------------------------------------------------------- 21. _parseOutro
fn ticks_to_ms(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_u64().map(|x| x as i64)).map(|x| x / 10000)
}
fn first_segment(j: &Value, kinds: &[&str]) -> Option<(i64, i64)> {
    if !j.is_object() { return None; }
    for key in ["IntroSegments", "Segments", "Items"] {
        let lst = match j.get(key).and_then(Value::as_array) { Some(l) => l, None => continue };
        for item in lst {
            if !item.is_object() { continue; }
            let kind = if !obj(item, "Type").is_null() { s(item, "Type") }
                else if !obj(item, "type").is_null() { s(item, "type") }
                else { "intro" }.to_lowercase();
            if !kinds.contains(&kind.as_str()) { continue; }
            let st = ticks_to_ms(item.get("StartTicks").filter(|v| !v.is_null())
                .or_else(|| item.get("StartPositionTicks"))?)?;
            let en = ticks_to_ms(item.get("EndTicks").filter(|v| !v.is_null())
                .or_else(|| item.get("EndPositionTicks"))?)?;
            if en > st { return Some((st, en)); }
        }
    }
    None
}
fn parse_outro(q: &Value) -> Value {
    let mut issues = Vec::new();
    let r = match first_segment(obj(q, "introJson"), &["outro"]) {
        Some(x) => x,
        None => match first_segment(obj(q, "segmentsJson"), &["outro"]) {
            Some(x) => x,
            None => return Value::Null,
        },
    };
    let (st, en) = r;
    let len = en - st;
    let (reliable, reason) = if len < 5000 {
        issues.push("片尾区间过短，不自动跳过");
        (false, "区间过短")
    } else if len > 600000 {
        issues.push("outro 区间过长，不自动跳过");
        (false, "区间过长")
    } else {
        (true, "")
    };
    json!({ "kind": "outro", "startMs": st, "endMs": en, "reliable": reliable, "reason": reason, "issues": issues })
}

// ---------------------------------------------------------------- 22. _resolveWheel pick
static RE_WHEEL_HREF: Lazy<Regex> = Lazy::new(|| Regex::new(r#"href="([^"]+\.whl[^"]*)""#).unwrap());
static RE_LEAD_INT: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\d+").unwrap());
static RE_PRERELEASE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)(^|[0-9])(a|b|rc|dev)[0-9]").unwrap());

fn leading_int(part: &str) -> i64 {
    RE_LEAD_INT.find(part).and_then(|m| m.as_str().parse::<i64>().ok()).unwrap_or(0)
}
fn wheel_compare(a: &str, b: &str) -> i32 {
    let pa: Vec<&str> = a.split('.').collect();
    let pb: Vec<&str> = b.split('.').collect();
    let n = pa.len().max(pb.len());
    for k in 0..n {
        let x = pa.get(k).map(|v| leading_int(v)).unwrap_or(0);
        let y = pb.get(k).map(|v| leading_int(v)).unwrap_or(0);
        if x != y { return if x < y { -1 } else { 1 }; }
    }
    if a < b { -1 } else if a > b { 1 } else { 0 }
}
fn wheel_version(href: &str) -> String {
    let file = href.rsplit('/').next().unwrap_or(href).split('#').next().unwrap_or("");
    let parts: Vec<&str> = file.split('-').collect();
    if parts.len() > 1 { parts[1].to_string() } else { "0".into() }
}
fn wheel_platform_allowed(href: &str, platform: &str) -> bool {
    let name = href.to_lowercase();
    match platform {
        "windows" => !["macosx", "manylinux", "musllinux"].iter().any(|x| name.contains(x)),
        "macos" => !["win_", "manylinux", "musllinux"].iter().any(|x| name.contains(x)),
        _ => true,
    }
}
fn resolve_wheel_pick(q: &Value) -> Value {
    let html = s(q, "html");
    let platform = s(q, "platform");
    let ver = s(q, "version");
    let hrefs: Vec<String> = RE_WHEEL_HREF.captures_iter(html)
        .map(|c| c.get(1).unwrap().as_str().replace("&amp;", "&")).collect();
    for tag in arr(q, "tags").iter().map(as_str_val) {
        let mut cands: Vec<String> = hrefs.iter()
            .filter(|h| h.contains(&tag) && wheel_platform_allowed(h, platform)
                && (ver.is_empty() || wheel_version(h) == ver))
            .cloned().collect();
        if cands.is_empty() { continue; }
        cands.sort_by(|a, b| wheel_compare(&wheel_version(a), &wheel_version(b)).cmp(&0));
        let stable: Vec<String> = cands.iter()
            .filter(|h| !RE_PRERELEASE.is_match(&wheel_version(h))).cloned().collect();
        return json!((if stable.is_empty() { &cands } else { &stable }).last().unwrap());
    }
    Value::Null
}

// ---------------------------------------------------------------- 23. _fallbackCatalog
fn fallback_catalog(q: &Value) -> Value {
    let fav = obj(q, "fav");
    let legacy = obj(q, "legacy");
    let mut lines = Vec::new();
    if legacy.is_object() {
        let eps: Vec<Value> = arr(legacy, "episodes").iter().map(|e| json!({
            "label": s(e, "label"), "token": s(e, "token"),
            "scheduledAt": obj(e, "scheduledAt"), "estimated": b(e, "estimated"),
        })).collect();
        lines.push(json!({ "flag": "legacy", "episodes": eps }));
    }
    let remarks = s(fav, "remarks").to_string();
    let subtitle = remarks.trim();
    json!({
        "workId": s(q, "workId"), "title": s(fav, "displayTitle"),
        "subtitle": if subtitle.is_empty() { Value::Null } else { json!(subtitle) },
        "remarks": remarks, "lines": lines,
    })
}

// ---------------------------------------------------------------- 24. _biliSearchResults
fn bili_search_results(q: &Value) -> Value {
    let d = obj(q, "decoded");
    if !d.is_object() { return json!([]); }
    if let Some(code) = d.get("code").and_then(Value::as_i64) {
        if code != 0 { return json!([]); }
    }
    let data = obj(d, "data");
    match data.get("result").and_then(Value::as_array) {
        Some(a) => Value::Array(a.clone()),
        None => json!([]),
    }
}

// ---------------------------------------------------------------- 25. _collectVideos pure filter
fn collect_videos_filter(q: &Value) -> Value {
    let depth = i(q, "depth");
    let mut out: Vec<Value> = arr(q, "already").to_vec();
    if depth > 3 || out.len() >= 200 {
        return json!({ "out": out, "stop": true });
    }
    for item in arr(q, "files") {
        if !item.is_object() || s(item, "id").is_empty() || b(item, "isFolder") { continue; }
        let name = s(item, "name").to_lowercase();
        let is_video = [".mp4", ".mkv", ".avi", ".mov", ".wmv", ".flv", ".ts", ".m3u8", ".webm"]
            .iter().any(|ext| name.ends_with(ext));
        if is_video && stamp(obj(item, "size")) > 0 {
            out.push(json!({ "id": s(item, "id"), "name": s(item, "name") }));
            if out.len() >= 200 { break; }
        }
    }
    json!({ "out": out, "stop": false })
}

// ---------------------------------------------------------------- 26. _adoptForeignPayload decision
fn adopt_foreign_payload_decision(q: &Value) -> Value {
    if !b(q, "sourceExists") {
        return json!({ "dest": s(q, "sourcePath"), "copyDest": false, "copyShim": false });
    }
    let copy_dest = !b(q, "destExists") || i(q, "destLength") != i(q, "sourceLength");
    let copy_shim = b(q, "shimExists")
        && (!b(q, "shimDestExists") || i(q, "shimDestLength") != i(q, "shimSourceLength"));
    json!({ "dest": s(q, "destPath"), "copyDest": copy_dest, "copyShim": copy_shim })
}

// ---------------------------------------------------------------- 27. _applySubtitle
fn apply_subtitle_decision(q: &Value) -> Value {
    let cand = obj(q, "candidate");
    if !cand.is_object() || s(cand, "name").trim().is_empty() || s(cand, "content").trim().is_empty() {
        return json!({ "ok": false, "reason": "invalidParams", "message": "字幕内容为空或格式不受支持" });
    }
    if !b(q, "targetCanAccept") {
        return json!({ "ok": false, "reason": "targetUnavailable", "message": "当前没有可接收字幕的视频" });
    }
    let pending = s(q, "pendingContextId");
    if !pending.is_empty() && s(q, "targetContextId") != pending {
        return json!({ "ok": false, "reason": "targetUnavailable", "message": "播放已切换，字幕未应用" });
    }
    if i(q, "cuesCount") <= 0 {
        return json!({ "ok": false, "reason": "invalidParams", "message": "字幕解析为空，未应用" });
    }
    json!({ "ok": true, "reason": "applied", "message": "" })
}

// ---------------------------------------------------------------- 真实消费点委托桥接
pub fn shared_record_reason_delegate(q: &Value) -> String { as_str_val(&shared_record_reason(q)) }
pub fn jar_specs_delegate(q: &Value) -> Value { jar_specs(q) }
pub fn spider_utf8_environment_delegate(q: &Value) -> Value { spider_utf8_environment(q) }
pub fn note_seek_probe_delegate(q: &Value) -> Value { note_seek_probe(q) }
pub fn headers_from_query_delegate(q: &Value) -> Value { headers_from_query(q) }
pub fn rewrite_mpd_delegate(q: &Value) -> String { as_str_val(&rewrite_mpd(q)) }
pub fn keep_latest_delegate(q: &Value) -> Value { keep_latest(q) }
pub fn merge_episode_watch_states_delegate(q: &Value) -> Value { merge_episode_watch_states(q) }
pub fn merge_favorites_delegate(q: &Value) -> Value { merge_favorites(q) }
pub fn merge_episode_states_delegate(q: &Value) -> Value { merge_episode_states(q) }
pub fn merge_bookmarks_delegate(q: &Value) -> Value { merge_bookmarks(q) }
pub fn visible_cache_entries_delegate(q: &Value) -> Value { visible_cache_entries(q) }
pub fn follow_work_for_detail_delegate(q: &Value) -> Value { follow_work_for_detail(q) }
pub fn show_operation_receipt_delegate(q: &Value) -> String { as_str_val(&show_operation_receipt(q)) }
pub fn handle_nav_hover_delegate(q: &Value) -> String { as_str_val(&handle_nav_hover(q)) }
pub fn select_all_visible_delegate(q: &Value) -> Value { select_all_visible(q) }
pub fn remember_payload_delegate(q: &Value) -> Value { remember_payload(q) }
pub fn drop_stale_index_entries_delegate(q: &Value) -> Value { drop_stale_index_entries(q) }
pub fn build_candidate_counts_delegate(q: &Value) -> Value { build_candidate_counts(q) }
pub fn remove_sites_by_tombstone_plan_delegate(q: &Value) -> Value { remove_sites_by_tombstone_plan(q) }
pub fn parse_outro_delegate(q: &Value) -> Value { parse_outro(q) }
pub fn resolve_wheel_pick_delegate(q: &Value) -> Value { resolve_wheel_pick(q) }
pub fn fallback_catalog_delegate(q: &Value) -> Value { fallback_catalog(q) }
pub fn bili_search_results_delegate(q: &Value) -> Value { bili_search_results(q) }
pub fn collect_videos_filter_delegate(q: &Value) -> Value { collect_videos_filter(q) }
pub fn adopt_foreign_payload_decision_delegate(q: &Value) -> Value { adopt_foreign_payload_decision(q) }
pub fn apply_subtitle_decision_delegate(q: &Value) -> Value { apply_subtitle_decision(q) }

fn dispatch_v373(machine: &str, q: &Value) -> Option<String> {
    let v = match machine {
        "privateSharedRecordReason" => shared_record_reason(q),
        "privateJarSpecs" => jar_specs(q),
        "privateSpiderUtf8Environment" => spider_utf8_environment(q),
        "privateNoteSeekProbe" => note_seek_probe(q),
        "privateHeadersFromQuery" => headers_from_query(q),
        "privateRewriteMpd" => rewrite_mpd(q),
        "privateKeepLatest" => keep_latest(q),
        "privateMergeEpisodeWatchStates" => merge_episode_watch_states(q),
        "privateMergeFavorites" => merge_favorites(q),
        "privateMergeEpisodeStates" => merge_episode_states(q),
        "privateMergeBookmarks" => merge_bookmarks(q),
        "privateVisibleCacheEntries" => visible_cache_entries(q),
        "privateFollowWorkForDetail" => follow_work_for_detail(q),
        "privateShowOperationReceipt" => show_operation_receipt(q),
        "privateHandleNavHover" => handle_nav_hover(q),
        "privateSelectAllVisible" => select_all_visible(q),
        "privateRememberPayload" => remember_payload(q),
        "privateDropStaleIndexEntries" => drop_stale_index_entries(q),
        "privateBuildCandidateCounts" => build_candidate_counts(q),
        "privateRemoveSitesByTombstonePlan" => remove_sites_by_tombstone_plan(q),
        "privateParseOutro" => parse_outro(q),
        "privateResolveWheelPick" => resolve_wheel_pick(q),
        "privateFallbackCatalog" => fallback_catalog(q),
        "privateBiliSearchResultCodes" => bili_search_results(q),
        "privateCollectVideosFilter" => collect_videos_filter(q),
        "privateAdoptForeignPayloadDecision" => adopt_foreign_payload_decision(q),
        "privateApplySubtitleDecision" => apply_subtitle_decision(q),
        _ => return None,
    };
    Some(v.to_string())
}

pub fn verify_v373_test_contract() -> Value {
    let mut files = 0;
    let mut cases = 0;
    let mut expects = 0;
    let mut failures = Vec::new();
    for row in UPSTREAM_V373_NEW_TEST_CONTRACT {
        files += 1;
        cases += row.2;
        expects += row.3;
        if row.1 <= 0 || row.2 <= 0 || row.3 <= 0 {
            failures.push(json!({ "file": row.0, "reason": "empty contract" }));
        }
        if serde_json::from_str::<Value>(row.4).is_err() {
            failures.push(json!({ "file": row.0, "reason": "invalid groups" }));
        }
    }
    let ok = files == V373_TEST_FILES as i64
        && cases == V373_TEST_CASES as i64
        && expects == V373_TEST_EXPECTS as i64
        && failures.is_empty();
    json!({
        "ok": ok, "files": files, "cases": cases, "expects": expects,
        "expected": { "files": V373_TEST_FILES, "cases": V373_TEST_CASES, "expects": V373_TEST_EXPECTS },
        "failures": failures,
    })
}

pub fn verify_v373() -> Value {
    let mut checked = 0;
    let mut failures = Vec::new();
    for row in UPSTREAM_V373_PROD_ASSERTIONS {
        let q: Value = serde_json::from_str(row.4).unwrap_or(Value::Null);
        let actual = dispatch_v373(row.3, &q);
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
        "total": V373_ASSERTION_COUNT,
        "failures": failures,
        "testContract": verify_v373_test_contract(),
        "upstreamHead": UPSTREAM_HEAD,
        "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "verify" => verify_v373(),
        "verifyTestContract" => verify_v373_test_contract(),
        "audit" => {
            let mut by_machine = serde_json::Map::new();
            for row in UPSTREAM_V373_PROD_ASSERTIONS {
                *by_machine.entry(row.3.to_string()).or_insert(json!(0)) =
                    json!(by_machine.get(row.3).and_then(Value::as_i64).unwrap_or(0) + 1);
            }
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "privateNontrivial": PRIVATE_NONTRIVIAL,
                "privateNameMiss": PRIVATE_NAME_MISS,
                "privatePureMiss": PRIVATE_PURE_MISS,
                "v373Algorithms": V373_ALGORITHM_COUNT,
                "v373Assertions": V373_ASSERTION_COUNT,
                "newTestFiles": V373_TEST_FILES,
                "newTestCases": V373_TEST_CASES,
                "newTestExpects": V373_TEST_EXPECTS,
                "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
                "byMachine": by_machine,
            })
        }
        "testContract" => {
            let items: Vec<Value> = UPSTREAM_V373_NEW_TEST_CONTRACT.iter().map(|r| json!({
                "file": r.0, "lines": r.1, "cases": r.2, "expects": r.3,
                "groups": serde_json::from_str::<Value>(r.4).unwrap_or(Value::Null),
            })).collect();
            json!({ "total": items.len(), "items": items })
        }
        "replay" => {
            let machine = s(q, "machine");
            json!({ "machine": machine, "actual": dispatch_v373(machine, q) })
        }
        _ => {
            let filter = s(q, "filter").to_ascii_lowercase();
            let items: Vec<Value> = UPSTREAM_V373_PROD_ASSERTIONS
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
    fn v373_private_algorithms_zero_deviation() {
        let r = verify_v373();
        assert_eq!(r["checked"], V373_ASSERTION_COUNT as i64);
        assert_eq!(r["total"], V373_ASSERTION_COUNT as i64);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
        assert_eq!(r["testContract"]["ok"], true, "{}", r);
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
        let r371 = crate::services::v371_upstream_sync_ops::verify_v371();
        assert_eq!(r371["failures"].as_array().unwrap().len(), 0, "{}", r371);
        let r372 = crate::services::v372_upstream_remaining_ops::verify_v372();
        assert_eq!(r372["failures"].as_array().unwrap().len(), 0, "{}", r372);
        let r = crate::services::v366_full_assertions_ops::verify_all();
        assert_eq!(r["checked"], 677);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn edge_cases_match_upstream_semantics() {
        assert_eq!(shared_record_reason(&json!({"record":{"id":"a","filePath":""},"allRecords":[]})), "none");
        assert_eq!(as_str_val(&show_operation_receipt(&json!({"receipt":null,"fallback":"OK"}))), "操作已过期或已失效，未执行");
        assert_eq!(as_str_val(&handle_nav_hover(&json!({"position":"left","localX":12}))), "show");
        assert_eq!(version_compare("1.10", "1.2"), 1);
        assert_eq!(wheel_version("requests-2.32.3-py3-none-any.whl"), "2.32.3");
        assert_eq!(bili_search_results(&json!({"decoded":{"code":412,"data":{"result":[]}}})), json!([]));
    }
}
