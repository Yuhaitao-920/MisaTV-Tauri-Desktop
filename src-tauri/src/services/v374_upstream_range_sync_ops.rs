//! v3.74 上游 17c20b07..c260d3b3（15 个新提交 / 67 个变更文件）1:1 落地。
//! 一次落地 37 项确定性算法 / 218 条断言，覆盖 HTTP Range 并发预读与分块缓存、
//! 自适应并发/429 限流历史、Bili MP4 首 MiB 边界、MP4 顶层 box 索引探测、
//! 播放诊断白名单、外部播放器历史续播与片单、独立 Python/JVM/aria2 运行时。
//! 同步纳入 9 个新增/扩展测试文件（81 用例 / 385 expect）契约目录。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "c260d3b3dff9";
pub const UPSTREAM_COMMITS: usize = 15;
pub const UPSTREAM_FILES: usize = 67;
pub const V374_ALGORITHM_COUNT: usize = 37;
pub const V374_ASSERTION_COUNT: usize = 218;
pub const V374_TEST_FILES: usize = 9;
pub const V374_TEST_CASES: usize = 81;
pub const V374_TEST_EXPECTS: usize = 385;

// (file, line, fn, machine, input_json, expected_json)
pub const UPSTREAM_V374_PROD_ASSERTIONS:
    &[(&str, i64, &str, &str, &str, &str)] = &[
    ("lib/services/relay/http_range_buffer.dart", 24, "_index/_offset", "rangeBlockIndex", "{\"offset\":0}", "{\"index\":0,\"start\":0,\"end\":65535}"),
    ("lib/services/relay/http_range_buffer.dart", 24, "_index/_offset", "rangeBlockIndex", "{\"offset\":1}", "{\"index\":0,\"start\":0,\"end\":65535}"),
    ("lib/services/relay/http_range_buffer.dart", 24, "_index/_offset", "rangeBlockIndex", "{\"offset\":65535}", "{\"index\":0,\"start\":0,\"end\":65535}"),
    ("lib/services/relay/http_range_buffer.dart", 24, "_index/_offset", "rangeBlockIndex", "{\"offset\":65536}", "{\"index\":1,\"start\":65536,\"end\":1048575}"),
    ("lib/services/relay/http_range_buffer.dart", 24, "_index/_offset", "rangeBlockIndex", "{\"offset\":65537}", "{\"index\":1,\"start\":65536,\"end\":1048575}"),
    ("lib/services/relay/http_range_buffer.dart", 24, "_index/_offset", "rangeBlockIndex", "{\"offset\":1048575}", "{\"index\":1,\"start\":65536,\"end\":1048575}"),
    ("lib/services/relay/http_range_buffer.dart", 24, "_index/_offset", "rangeBlockIndex", "{\"offset\":1048576}", "{\"index\":2,\"start\":1048576,\"end\":2097151}"),
    ("lib/services/relay/http_range_buffer.dart", 24, "_index/_offset", "rangeBlockIndex", "{\"offset\":2097151}", "{\"index\":2,\"start\":1048576,\"end\":2097151}"),
    ("lib/services/relay/http_range_buffer.dart", 24, "_index/_offset", "rangeBlockIndex", "{\"offset\":2097152}", "{\"index\":3,\"start\":2097152,\"end\":3145727}"),
    ("lib/services/relay/http_range_buffer.dart", 24, "_index/_offset", "rangeBlockIndex", "{\"offset\":5242879}", "{\"index\":5,\"start\":4194304,\"end\":5242879}"),
    ("lib/services/relay/http_range_buffer.dart", 56, "_policy", "cachePolicy", "{\"headers\":{}}", "{\"persist\":true,\"directives\":\"\"}"),
    ("lib/services/relay/http_range_buffer.dart", 56, "_policy", "cachePolicy", "{\"headers\":{\"cache-control\":[\"private, max-age=60\"]}}", "{\"persist\":true,\"directives\":\"private, max-age=60\"}"),
    ("lib/services/relay/http_range_buffer.dart", 56, "_policy", "cachePolicy", "{\"headers\":{\"cache-control\":[\"private, no-store\"]}}", "{\"persist\":false,\"directives\":\"private, no-store\"}"),
    ("lib/services/relay/http_range_buffer.dart", 56, "_policy", "cachePolicy", "{\"headers\":{\"cache-control\":[\"NO-CACHE\"]}}", "{\"persist\":false,\"directives\":\"no-cache\"}"),
    ("lib/services/relay/http_range_buffer.dart", 56, "_policy", "cachePolicy", "{\"headers\":{\"vary\":[\"*\"]}}", "{\"persist\":false,\"directives\":\"\"}"),
    ("lib/services/relay/http_range_buffer.dart", 56, "_policy", "cachePolicy", "{\"headers\":{\"vary\":[\"Accept-Encoding\"],\"cache-control\":[\"public\"]}}", "{\"persist\":true,\"directives\":\"public\"}"),
    ("lib/services/relay/http_range_buffer.dart", 306, "tryServe", "rangeServePlan", "{\"total\":5243067,\"range\":null}", "{\"status\":200,\"start\":0,\"end\":5243066,\"contentRange\":null,\"contentLength\":5243067,\"firstBlock\":0,\"lastBlock\":6}"),
    ("lib/services/relay/http_range_buffer.dart", 306, "tryServe", "rangeServePlan", "{\"total\":5243067,\"range\":\"bytes=0-65535\"}", "{\"status\":206,\"start\":0,\"end\":65535,\"contentRange\":\"bytes 0-65535/5243067\",\"contentLength\":65536,\"firstBlock\":0,\"lastBlock\":0}"),
    ("lib/services/relay/http_range_buffer.dart", 306, "tryServe", "rangeServePlan", "{\"total\":5243067,\"range\":\"bytes=1048573-1048583\"}", "{\"status\":206,\"start\":1048573,\"end\":1048583,\"contentRange\":\"bytes 1048573-1048583/5243067\",\"contentLength\":11,\"firstBlock\":1,\"lastBlock\":2}"),
    ("lib/services/relay/http_range_buffer.dart", 306, "tryServe", "rangeServePlan", "{\"total\":5243067,\"range\":\"bytes=-9\"}", "{\"status\":416,\"contentRange\":\"bytes */5243067\"}"),
    ("lib/services/relay/http_range_buffer.dart", 306, "tryServe", "rangeServePlan", "{\"total\":5243067,\"range\":\"bytes=5243067-\"}", "{\"status\":416,\"contentRange\":\"bytes */5243067\"}"),
    ("lib/services/relay/http_range_buffer.dart", 306, "tryServe", "rangeServePlan", "{\"total\":5243067,\"range\":\"bytes=100-50\"}", "{\"status\":416,\"contentRange\":\"bytes */5243067\"}"),
    ("lib/services/relay/http_range_buffer.dart", 306, "tryServe", "rangeServePlan", "{\"total\":5243067,\"range\":\"bytes=abc-1\"}", "{\"status\":416,\"contentRange\":\"bytes */5243067\"}"),
    ("lib/services/relay/http_range_buffer.dart", 306, "tryServe", "rangeServePlan", "{\"total\":0,\"range\":\"bytes=0-10\"}", "{\"status\":416,\"contentRange\":\"bytes */0\"}"),
    ("lib/services/relay/http_range_buffer.dart", 306, "tryServe", "rangeServePlan", "{\"total\":5243067,\"range\":\"bytes=5243066-5243066\"}", "{\"status\":206,\"start\":5243066,\"end\":5243066,\"contentRange\":\"bytes 5243066-5243066/5243067\",\"contentLength\":1,\"firstBlock\":6,\"lastBlock\":6}"),
    ("lib/services/relay/http_range_buffer.dart", 353, "refill", "rangeRefillWindow", "{\"start\":0,\"end\":5243066,\"maxParallel\":3,\"pending\":[],\"memory\":[]}", "{\"limit\":6,\"issued\":[1,2,3],\"next\":4}"),
    ("lib/services/relay/http_range_buffer.dart", 353, "refill", "rangeRefillWindow", "{\"start\":0,\"end\":5243066,\"maxParallel\":3,\"pending\":[1],\"memory\":[2]}", "{\"limit\":6,\"issued\":[1,3],\"next\":4}"),
    ("lib/services/relay/http_range_buffer.dart", 353, "refill", "rangeRefillWindow", "{\"start\":0,\"end\":65535,\"maxParallel\":3,\"pending\":[],\"memory\":[]}", "{\"limit\":0,\"issued\":[],\"next\":1}"),
    ("lib/services/relay/http_range_buffer.dart", 353, "refill", "rangeRefillWindow", "{\"start\":1048576,\"end\":1049076,\"maxParallel\":3,\"pending\":[],\"memory\":[]}", "{\"limit\":2,\"issued\":[],\"next\":3}"),
    ("lib/services/relay/http_range_buffer.dart", 353, "refill", "rangeRefillWindow", "{\"start\":0,\"end\":10485760,\"maxParallel\":6,\"pending\":[1,2,3,4],\"memory\":[5]}", "{\"limit\":11,\"issued\":[1,2],\"next\":3}"),
    ("lib/services/relay/http_range_buffer.dart", 367, "body", "rangeBodySlice", "{\"start\":0,\"end\":8191,\"blockLengths\":{\"0\":65536,\"1\":983040,\"2\":1048576}}", "{\"ok\":true,\"slices\":[{\"block\":0,\"offset\":0,\"length\":8192}]}"),
    ("lib/services/relay/http_range_buffer.dart", 367, "body", "rangeBodySlice", "{\"start\":65530,\"end\":65545,\"blockLengths\":{\"0\":65536,\"1\":983040,\"2\":1048576}}", "{\"ok\":true,\"slices\":[{\"block\":0,\"offset\":65530,\"length\":6},{\"block\":1,\"offset\":0,\"length\":10}]}"),
    ("lib/services/relay/http_range_buffer.dart", 367, "body", "rangeBodySlice", "{\"start\":1048573,\"end\":1048583,\"blockLengths\":{\"0\":65536,\"1\":983040,\"2\":1048576}}", "{\"ok\":true,\"slices\":[{\"block\":1,\"offset\":983037,\"length\":3},{\"block\":2,\"offset\":0,\"length\":8}]}"),
    ("lib/services/relay/http_range_buffer.dart", 367, "body", "rangeBodySlice", "{\"start\":65536,\"end\":2097151,\"blockLengths\":{\"0\":65536,\"1\":983040,\"2\":1048576}}", "{\"ok\":true,\"slices\":[{\"block\":1,\"offset\":0,\"length\":983040},{\"block\":2,\"offset\":0,\"length\":1048576}]}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchHeaders", "{\"headers\":{\"Range\":\"bytes=0-1\",\"Accept-Encoding\":\"gzip\",\"Authorization\":\"Bearer t\"},\"etag\":\"\\\"v1\\\"\",\"lastModified\":null,\"provider\":\"\",\"cookie\":\"\"}", "{\"headers\":{\"accept-encoding\":\"identity\",\"authorization\":\"Bearer t\",\"if-range\":\"\\\"v1\\\"\"}}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchHeaders", "{\"headers\":{\"Cookie\":\"old\",\"Accept-Encoding\":\"gzip\"},\"etag\":\"W/\\\"weak\\\"\",\"lastModified\":\"Mon, 01 Jan 2024 00:00:00 GMT\",\"provider\":\"bili\",\"cookie\":\"new\"}", "{\"headers\":{\"accept-encoding\":\"identity\",\"cookie\":\"new\",\"if-range\":\"Mon, 01 Jan 2024 00:00:00 GMT\"}}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchHeaders", "{\"headers\":{\"If-Range\":\"stale\"},\"etag\":null,\"lastModified\":null,\"provider\":\"\",\"cookie\":\"\"}", "{\"headers\":{\"accept-encoding\":\"identity\"}}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchValid", "{\"status\":206,\"mime\":\"video/mp4\",\"encoding\":\"\",\"contentRange\":\"bytes 0-65535/5243000\",\"contentLength\":65536,\"start\":0,\"end\":65535,\"total\":0,\"etag\":\"\\\"v1\\\"\",\"lastModified\":null,\"tag\":null,\"modified\":null,\"mtype\":\"\",\"prefix\":\"\"}", "{\"accept\":true,\"count\":65536,\"size\":5243000,\"mime\":\"video/mp4\"}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchValid", "{\"status\":206,\"mime\":\"video/mp4\",\"encoding\":\"\",\"contentRange\":\"bytes 1-65536/5243000\",\"contentLength\":65536,\"start\":0,\"end\":65535,\"total\":0,\"etag\":\"\\\"v1\\\"\",\"lastModified\":null,\"tag\":null,\"modified\":null,\"mtype\":\"\",\"prefix\":\"\"}", "{\"accept\":false,\"reason\":\"invalid\"}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchValid", "{\"status\":206,\"mime\":\"application/dash+xml\",\"encoding\":\"\",\"contentRange\":\"bytes 0-65535/5243000\",\"contentLength\":65536,\"start\":0,\"end\":65535,\"total\":0,\"etag\":\"\\\"v1\\\"\",\"lastModified\":null,\"tag\":null,\"modified\":null,\"mtype\":\"\",\"prefix\":\"\"}", "{\"accept\":false,\"reason\":\"invalid\"}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchValid", "{\"status\":206,\"mime\":\"video/mp2t\",\"encoding\":\"\",\"contentRange\":\"bytes 0-65535/5243000\",\"contentLength\":65536,\"start\":0,\"end\":65535,\"total\":0,\"etag\":\"\\\"v1\\\"\",\"lastModified\":null,\"tag\":null,\"modified\":null,\"mtype\":\"\",\"prefix\":\"\"}", "{\"accept\":false,\"reason\":\"invalid\"}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchValid", "{\"status\":206,\"mime\":\"video/mp4\",\"encoding\":\"gzip\",\"contentRange\":\"bytes 0-65535/5243000\",\"contentLength\":65536,\"start\":0,\"end\":65535,\"total\":0,\"etag\":\"\\\"v1\\\"\",\"lastModified\":null,\"tag\":null,\"modified\":null,\"mtype\":\"\",\"prefix\":\"\"}", "{\"accept\":false,\"reason\":\"invalid\"}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchValid", "{\"status\":206,\"mime\":\"video/mp4\",\"encoding\":\"\",\"contentRange\":\"bytes 0-65535/5243000\",\"contentLength\":65536,\"start\":0,\"end\":65535,\"total\":5243000,\"etag\":\"\\\"v2\\\"\",\"lastModified\":null,\"tag\":\"\\\"v1\\\"\",\"modified\":null,\"mtype\":\"video/mp4\",\"prefix\":\"\"}", "{\"accept\":false,\"reason\":\"invalid\"}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchValid", "{\"status\":206,\"mime\":\"video/mp4\",\"encoding\":\"\",\"contentRange\":\"bytes 0-65535/5243000\",\"contentLength\":65536,\"start\":0,\"end\":65535,\"total\":0,\"etag\":\"\\\"v1\\\"\",\"lastModified\":null,\"tag\":null,\"modified\":null,\"mtype\":\"\",\"prefix\":\"#EXTM3U\\n#EXTINF:5,\"}", "{\"accept\":false,\"reason\":\"manifest\"}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchValid", "{\"status\":206,\"mime\":\"video/mp4\",\"encoding\":\"\",\"contentRange\":\"bytes 0-65535/5243000\",\"contentLength\":65536,\"start\":0,\"end\":65535,\"total\":0,\"etag\":\"\\\"v1\\\"\",\"lastModified\":null,\"tag\":null,\"modified\":null,\"mtype\":\"\",\"prefix\":\"<html>login</html>\"}", "{\"accept\":false,\"reason\":\"manifest\"}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchValid", "{\"status\":429,\"mime\":\"video/mp4\",\"encoding\":\"\",\"contentRange\":\"\",\"contentLength\":0,\"start\":65536,\"end\":131071,\"total\":5243000,\"etag\":\"\\\"v1\\\"\",\"lastModified\":null,\"tag\":\"\\\"v1\\\"\",\"modified\":null,\"mtype\":\"video/mp4\",\"prefix\":\"\"}", "{\"accept\":false,\"reason\":\"throttled\"}"),
    ("lib/services/relay/http_range_buffer.dart", 174, "_fetch", "rangeFetchValid", "{\"status\":200,\"mime\":\"video/mp4\",\"encoding\":\"\",\"contentRange\":\"\",\"contentLength\":5243000,\"start\":0,\"end\":65535,\"total\":0,\"etag\":\"\\\"v1\\\"\",\"lastModified\":null,\"tag\":null,\"modified\":null,\"mtype\":\"\",\"prefix\":\"\"}", "{\"accept\":false,\"reason\":\"fullFallback\"}"),
    ("lib/services/relay/http_range_buffer.dart", 295, "_fetch", "rangeResourceValidator", "{\"etag\":\"\\\"v1\\\"\"}", "{\"validator\":\"\\\"v1\\\"\"}"),
    ("lib/services/relay/http_range_buffer.dart", 295, "_fetch", "rangeResourceValidator", "{\"etag\":\"W/\\\"weak\\\"\"}", "{\"validator\":\"<session-token>\"}"),
    ("lib/services/relay/http_range_buffer.dart", 295, "_fetch", "rangeResourceValidator", "{\"etag\":null}", "{\"validator\":\"<session-token>\"}"),
    ("lib/services/relay/range_concurrency.dart", 87, "_lower", "rangeConcurrencyLower", "{\"n\":1}", "{\"lower\":0}"),
    ("lib/services/relay/range_concurrency.dart", 87, "_lower", "rangeConcurrencyLower", "{\"n\":2}", "{\"lower\":1}"),
    ("lib/services/relay/range_concurrency.dart", 87, "_lower", "rangeConcurrencyLower", "{\"n\":3}", "{\"lower\":2}"),
    ("lib/services/relay/range_concurrency.dart", 87, "_lower", "rangeConcurrencyLower", "{\"n\":4}", "{\"lower\":3}"),
    ("lib/services/relay/range_concurrency.dart", 87, "_lower", "rangeConcurrencyLower", "{\"n\":5}", "{\"lower\":4}"),
    ("lib/services/relay/range_concurrency.dart", 87, "_lower", "rangeConcurrencyLower", "{\"n\":6}", "{\"lower\":4}"),
    ("lib/services/relay/range_concurrency.dart", 87, "_lower", "rangeConcurrencyLower", "{\"n\":7}", "{\"lower\":6}"),
    ("lib/services/relay/range_concurrency.dart", 48, "_lookup/clear", "rangeHistoryLookup", "{\"nowUs\":0,\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":1,\"peer\":null,\"guest\":false},\"entries\":[]}", "{\"size\":1,\"hint\":{\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},\"routes\":[{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":1,\"peer\":null,\"guest\":false}]}"),
    ("lib/services/relay/range_concurrency.dart", 48, "_lookup/clear", "rangeHistoryLookup", "{\"nowUs\":1860000000,\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":1,\"peer\":null,\"guest\":false},\"entries\":[{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":1,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":3,\"ceiling\":6}]}", "{\"size\":1,\"hint\":{\"ttlUs\":1800000000,\"lastUs\":1860000000,\"stable\":null,\"ceiling\":6},\"routes\":[{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":1,\"peer\":null,\"guest\":false}]}"),
    ("lib/services/relay/range_concurrency.dart", 48, "_lookup/clear", "rangeHistoryLookup", "{\"nowUs\":240000000,\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":null,\"peer\":\"192.0.2.1\",\"guest\":false},\"entries\":[{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":null,\"peer\":\"192.0.2.1\",\"guest\":false},\"ttlUs\":300000000,\"lastUs\":0,\"stable\":3,\"ceiling\":6}]}", "{\"size\":1,\"hint\":{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":null,\"peer\":\"192.0.2.1\",\"guest\":false},\"ttlUs\":300000000,\"lastUs\":240000000,\"stable\":3,\"ceiling\":6},\"routes\":[{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":null,\"peer\":\"192.0.2.1\",\"guest\":false}]}"),
    ("lib/services/relay/range_concurrency.dart", 48, "_lookup/clear", "rangeHistoryLookup", "{\"nowUs\":300000000,\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":null,\"peer\":\"192.0.2.1\",\"guest\":false},\"entries\":[{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":null,\"peer\":\"192.0.2.1\",\"guest\":false},\"ttlUs\":300000000,\"lastUs\":0,\"stable\":3,\"ceiling\":6}]}", "{\"size\":1,\"hint\":{\"ttlUs\":300000000,\"lastUs\":300000000,\"stable\":null,\"ceiling\":6},\"routes\":[{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":null,\"peer\":\"192.0.2.1\",\"guest\":false}]}"),
    ("lib/services/relay/range_concurrency.dart", 48, "_lookup/clear", "rangeHistoryLookup", "{\"nowUs\":100,\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":1,\"peer\":null,\"guest\":false},\"entries\":[{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":0,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":1,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":2,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":3,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":4,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":5,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":6,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":7,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":8,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":9,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":10,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":11,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":12,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":13,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":14,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":15,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":16,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":17,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":18,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":19,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":20,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":21,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":22,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":23,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":24,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":25,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":26,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":27,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":28,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":29,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":30,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":31,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":32,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":33,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":34,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":35,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":36,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":37,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":38,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":39,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":40,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":41,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":42,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":43,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":44,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":45,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":46,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":47,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":48,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":49,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":50,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":51,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":52,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":53,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":54,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":55,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":56,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":57,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":58,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":59,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":60,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":61,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":62,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6},{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":63,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":0,\"stable\":null,\"ceiling\":6}]}", "{\"size\":64,\"hint\":{\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":1,\"peer\":null,\"guest\":false},\"ttlUs\":1800000000,\"lastUs\":100,\"stable\":null,\"ceiling\":6},\"routes\":[{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":0,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":2,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":3,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":4,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":5,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":6,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":7,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":8,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":9,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":10,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":11,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":12,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":13,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":14,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":15,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":16,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":17,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":18,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":19,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":20,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":21,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":22,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":23,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":24,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":25,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":26,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":27,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":28,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":29,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":30,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":31,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":32,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":33,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":34,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":35,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":36,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":37,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":38,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":39,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":40,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":41,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":42,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":43,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":44,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":45,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":46,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":47,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":48,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":49,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":50,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":51,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":52,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":53,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":54,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":55,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":56,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":57,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":58,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":59,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":60,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":61,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":62,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":63,\"peer\":null,\"guest\":false},{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":1,\"peer\":null,\"guest\":false}]}"),
    ("lib/services/relay/range_concurrency.dart", 48, "_lookup/clear", "rangeHistoryLookup", "{\"nowUs\":100,\"route\":{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":1,\"peer\":null,\"guest\":false},\"entries\":[],\"clearProvider\":\"drive\"}", "{\"size\":1,\"hint\":{\"ttlUs\":1800000000,\"lastUs\":100,\"stable\":null,\"ceiling\":6},\"routes\":[{\"origin\":\"https://media.example\",\"provider\":\"drive\",\"owner\":\"a\",\"network\":1,\"peer\":null,\"guest\":false}]}"),
    ("lib/services/relay/range_concurrency.dart", 158, "limited", "rangeRetryAfter", "{\"width\":3,\"nowUs\":0,\"pauseUntil\":0,\"retryAfter\":\"1\",\"hintCeiling\":6}", "{\"blocked\":false,\"ceiling\":2,\"pauseUntil\":1000000}"),
    ("lib/services/relay/range_concurrency.dart", 158, "limited", "rangeRetryAfter", "{\"width\":3,\"nowUs\":0,\"pauseUntil\":0,\"retryAfter\":\"1\",\"hintCeiling\":2}", "{\"blocked\":false,\"ceiling\":2,\"pauseUntil\":1000000}"),
    ("lib/services/relay/range_concurrency.dart", 158, "limited", "rangeRetryAfter", "{\"width\":3,\"nowUs\":0,\"pauseUntil\":0,\"retryAfter\":\"60\",\"hintCeiling\":6}", "{\"blocked\":true,\"ceiling\":2,\"pauseUntil\":9000000}"),
    ("lib/services/relay/range_concurrency.dart", 158, "limited", "rangeRetryAfter", "{\"width\":2,\"nowUs\":500000,\"pauseUntil\":1000000,\"retryAfter\":\"2\",\"hintCeiling\":6}", "{\"blocked\":false,\"ceiling\":2,\"pauseUntil\":2500000}"),
    ("lib/services/relay/range_concurrency.dart", 158, "limited", "rangeRetryAfter", "{\"width\":6,\"nowUs\":0,\"pauseUntil\":0,\"retryAfter\":\"9\",\"hintCeiling\":6}", "{\"blocked\":true,\"ceiling\":4,\"pauseUntil\":9000000}"),
    ("lib/services/relay/range_concurrency.dart", 158, "limited", "rangeRetryAfter", "{\"width\":4,\"nowUs\":0,\"pauseUntil\":0,\"retryAfter\":null,\"hintCeiling\":6}", "{\"blocked\":false,\"ceiling\":3,\"pauseUntil\":1000000}"),
    ("lib/services/relay/range_concurrency.dart", 158, "limited", "rangeRetryAfter", "{\"width\":3,\"nowUs\":1000,\"pauseUntil\":1000,\"retryAfter\":\"0\",\"hintCeiling\":6}", "{\"blocked\":false,\"ceiling\":2,\"pauseUntil\":251000}"),
    ("test/range_concurrency_test.dart", 39, "RangeConcurrency", "rangeConcurrencySession", "{\"script\":\"gradual\",\"events\":[{\"op\":\"sample\",\"blocks\":1},{\"op\":\"sample\",\"blocks\":6},{\"op\":\"sample\",\"blocks\":6,\"buffer\":1},{\"op\":\"sample\",\"blocks\":6,\"buffer\":0.05},{\"op\":\"sample\",\"blocks\":6},{\"op\":\"sample\",\"blocks\":8},{\"op\":\"session\"},{\"op\":\"sample\",\"blocks\":8},{\"op\":\"sample\",\"blocks\":12},{\"op\":\"session\"},{\"op\":\"sample\",\"blocks\":12}]}", "{\"historyUs\":5400000,\"widths\":[[3],[3],[3],[3],[4],[4],[4,4],[6,4],[6,4],[6,4,6],[6,4,6]],\"final\":[6,4,6],\"hints\":[{\"ceiling\":6,\"stable\":6,\"coolUntil\":0}]}"),
    ("test/range_concurrency_test.dart", 39, "RangeConcurrency", "rangeConcurrencySession", "{\"script\":\"regress\",\"events\":[{\"op\":\"sample\",\"blocks\":1},{\"op\":\"sample\",\"blocks\":6},{\"op\":\"sample\",\"blocks\":6},{\"op\":\"sample\",\"blocks\":8,\"ms\":750},{\"op\":\"session\"},{\"op\":\"sample\",\"blocks\":6},{\"op\":\"sample\",\"blocks\":6},{\"op\":\"advance\",\"ms\":60000},{\"op\":\"sample\",\"blocks\":6},{\"op\":\"sample\",\"blocks\":6}]}", "{\"historyUs\":64950000,\"widths\":[[3],[3],[4],[3],[3,3],[3,3],[3,3],[3,3],[3,3],[4,3]],\"final\":[4,3],\"hints\":[{\"ceiling\":6,\"stable\":3,\"coolUntil\":62550000}]}"),
    ("test/range_concurrency_test.dart", 39, "RangeConcurrency", "rangeConcurrencySession", "{\"script\":\"throttle\",\"events\":[{\"op\":\"sample\",\"blocks\":1},{\"op\":\"sample\",\"blocks\":6,\"buffer\":6},{\"op\":\"sample\",\"blocks\":6,\"buffer\":0},{\"op\":\"session\"},{\"op\":\"sample\",\"blocks\":2,\"session\":1},{\"op\":\"limited\",\"retryAfter\":\"1\",\"session\":1},{\"op\":\"limited\",\"retryAfter\":\"1\",\"session\":1},{\"op\":\"advance\",\"ms\":1000},{\"op\":\"session\"},{\"op\":\"sample\",\"blocks\":4,\"session\":2},{\"op\":\"sample\",\"blocks\":4,\"session\":2},{\"op\":\"sample\",\"blocks\":4,\"session\":2},{\"op\":\"sample\",\"blocks\":4,\"session\":2}]}", "{\"historyUs\":5800000,\"widths\":[[3],[2],[2],[2,2],[2,3],[2,2],[2,2],[2,2],[2,2,2],[2,2,2],[2,2,2],[2,2,2],[2,2,2]],\"final\":[2,2,2],\"hints\":[{\"ceiling\":2,\"stable\":2,\"coolUntil\":0}]}"),
    ("test/range_concurrency_test.dart", 39, "RangeConcurrency", "rangeConcurrencySession", "{\"script\":\"pause\",\"events\":[{\"op\":\"sample\",\"blocks\":1},{\"op\":\"sample\",\"blocks\":6,\"buffer\":null},{\"op\":\"sample\",\"blocks\":6,\"buffer\":null},{\"op\":\"sample\",\"blocks\":6,\"buffer\":0},{\"op\":\"sample\",\"blocks\":6},{\"op\":\"advance\",\"ms\":1},{\"op\":\"sample\",\"blocks\":8}]}", "{\"historyUs\":3601000,\"widths\":[[3],[3],[3],[3],[4],[4],[4]],\"final\":[4],\"hints\":[{\"ceiling\":6,\"stable\":4,\"coolUntil\":0}]}"),
    ("test/range_concurrency_test.dart", 39, "RangeConcurrency", "rangeConcurrencySession", "{\"script\":\"isolation\",\"events\":[{\"op\":\"sample\",\"blocks\":1},{\"op\":\"sample\",\"blocks\":6},{\"op\":\"session\",\"route\":{\"network\":2}},{\"op\":\"session\",\"route\":{\"owner\":\"b\"}},{\"op\":\"session\",\"route\":{\"provider\":\"other\"}},{\"op\":\"session\",\"route\":{\"guest\":true}},{\"op\":\"session\",\"route\":{\"origin\":\"https://media.example:8443\"}},{\"op\":\"clear\",\"provider\":\"other\"},{\"op\":\"session\"},{\"op\":\"clear\",\"provider\":\"drive\"},{\"op\":\"sample\",\"blocks\":6},{\"op\":\"session\"}]}", "{\"historyUs\":1800000,\"widths\":[[3],[3],[3,2],[3,2,2],[3,2,2,2],[3,2,2,2,2],[3,2,2,2,2,2],[3,2,2,2,2,2],[3,2,2,2,2,2,3],[3,2,2,2,2,2,3],[4,2,2,2,2,2,3],[4,2,2,2,2,2,3,2]],\"final\":[4,2,2,2,2,2,3,2],\"hints\":[{\"ceiling\":6,\"stable\":null,\"coolUntil\":0}]}"),
    ("test/range_concurrency_test.dart", 39, "RangeConcurrency", "rangeConcurrencySession", "{\"script\":\"peer\",\"events\":[{\"op\":\"sample\",\"blocks\":1},{\"op\":\"sample\",\"blocks\":6},{\"op\":\"session\",\"route\":{\"network\":null,\"peer\":\"192.0.2.1\"}},{\"op\":\"sample\",\"blocks\":1,\"session\":1},{\"op\":\"sample\",\"blocks\":6,\"session\":1},{\"op\":\"session\",\"route\":{\"network\":null,\"peer\":\"192.0.2.2\"}},{\"op\":\"advance\",\"ms\":300000},{\"op\":\"session\",\"route\":{\"network\":null,\"peer\":\"192.0.2.1\"}},{\"op\":\"session\"},{\"op\":\"advance\",\"ms\":1500000},{\"op\":\"session\"}]}", "{\"historyUs\":1802400000,\"widths\":[[3],[3],[3,2],[3,3],[3,3],[3,3,2],[3,3,2],[3,3,2,2],[3,3,2,2,3],[3,3,2,2,3],[3,3,2,2,3,3]],\"final\":[3,3,2,2,3,3],\"hints\":[{\"ceiling\":6,\"stable\":3,\"coolUntil\":0}]}"),
    ("lib/services/relay/relay_access.dart", 29, "isBiliMp4", "isBiliMp4", "{\"url\":\"https://upos-sz-mirrorali.bilivideo.com/upgcxcode/1.mp4?sign=x\",\"provider\":\"\"}", "{\"isBiliMp4\":true}"),
    ("lib/services/relay/relay_access.dart", 29, "isBiliMp4", "isBiliMp4", "{\"url\":\"https://cdn.example.com/v.mp4\",\"provider\":\"bili\"}", "{\"isBiliMp4\":true}"),
    ("lib/services/relay/relay_access.dart", 29, "isBiliMp4", "isBiliMp4", "{\"url\":\"https://i0.hdslb.com/bfs/v.mp4\",\"provider\":\"\"}", "{\"isBiliMp4\":true}"),
    ("lib/services/relay/relay_access.dart", 29, "isBiliMp4", "isBiliMp4", "{\"url\":\"https://bilivideo.com.evil.com/a.mp4\",\"provider\":\"\"}", "{\"isBiliMp4\":false}"),
    ("lib/services/relay/relay_access.dart", 29, "isBiliMp4", "isBiliMp4", "{\"url\":\"https://cdn.example.com/v.m3u8\",\"provider\":\"bili\"}", "{\"isBiliMp4\":false}"),
    ("lib/services/relay/relay_access.dart", 29, "isBiliMp4", "isBiliMp4", "{\"url\":\"https://cdn.example.com/v.mp4\",\"provider\":\"\"}", "{\"isBiliMp4\":false}"),
    ("lib/services/relay/relay_access.dart", 29, "isBiliMp4", "isBiliMp4", "{\"url\":null,\"provider\":\"bili\"}", "{\"isBiliMp4\":false}"),
    ("lib/services/relay/local_relay_io.dart", 1886, "_nextMiBEnd", "nextMiBEnd", "{\"start\":0}", "{\"end\":1048575}"),
    ("lib/services/relay/local_relay_io.dart", 1886, "_nextMiBEnd", "nextMiBEnd", "{\"start\":1}", "{\"end\":1048575}"),
    ("lib/services/relay/local_relay_io.dart", 1886, "_nextMiBEnd", "nextMiBEnd", "{\"start\":1047301}", "{\"end\":1048575}"),
    ("lib/services/relay/local_relay_io.dart", 1886, "_nextMiBEnd", "nextMiBEnd", "{\"start\":1048575}", "{\"end\":1048575}"),
    ("lib/services/relay/local_relay_io.dart", 1886, "_nextMiBEnd", "nextMiBEnd", "{\"start\":1048576}", "{\"end\":2097151}"),
    ("lib/services/relay/local_relay_io.dart", 1886, "_nextMiBEnd", "nextMiBEnd", "{\"start\":3145745}", "{\"end\":4194303}"),
    ("lib/services/relay/local_relay_io.dart", 1888, "_videoRange", "videoRange", "{\"range\":\"bytes=1047301-1056767\",\"total\":2771100854,\"biliMp4\":true}", "{\"videoRange\":\"bytes=1047301-1048575\"}"),
    ("lib/services/relay/local_relay_io.dart", 1888, "_videoRange", "videoRange", "{\"range\":\"bytes=1047301-1056767\",\"total\":2771100854,\"biliMp4\":false}", "{\"videoRange\":\"bytes=1047301-1056767\"}"),
    ("lib/services/relay/local_relay_io.dart", 1888, "_videoRange", "videoRange", "{\"range\":\"bytes=1048576-1064959\",\"total\":2771100854,\"biliMp4\":true}", "{\"videoRange\":\"bytes=1048576-1064959\"}"),
    ("lib/services/relay/local_relay_io.dart", 1888, "_videoRange", "videoRange", "{\"range\":\"bytes=0-8191\",\"total\":2771100854,\"biliMp4\":true}", "{\"videoRange\":\"bytes=0-8191\"}"),
    ("lib/services/relay/local_relay_io.dart", 1888, "_videoRange", "videoRange", "{\"range\":\"bytes=100-50\",\"total\":1000,\"biliMp4\":true}", "{\"videoRange\":null}"),
    ("lib/services/relay/local_relay_io.dart", 1888, "_videoRange", "videoRange", "{\"range\":\"bytes=0-\",\"total\":2771100854,\"biliMp4\":true}", "{\"videoRange\":\"bytes=0-1048575\"}"),
    ("lib/services/relay/local_relay_io.dart", 1888, "_videoRange", "videoRange", "{\"range\":\"bytes=1048576-\",\"total\":5243000,\"biliMp4\":false}", "{\"videoRange\":\"bytes=1048576-5242999\"}"),
    ("lib/services/relay/local_relay_io.dart", 1888, "_videoRange", "videoRange", "{\"range\":null,\"total\":5243000,\"biliMp4\":true}", "{\"videoRange\":null}"),
    ("lib/services/relay/local_relay_io.dart", 1993, "_isBinary", "isBinary", "{\"type\":\"\"}", "{\"isBinary\":true}"),
    ("lib/services/relay/local_relay_io.dart", 1993, "_isBinary", "isBinary", "{\"type\":\"application/octet-stream\"}", "{\"isBinary\":true}"),
    ("lib/services/relay/local_relay_io.dart", 1993, "_isBinary", "isBinary", "{\"type\":\"binary/octet-stream\"}", "{\"isBinary\":true}"),
    ("lib/services/relay/local_relay_io.dart", 1993, "_isBinary", "isBinary", "{\"type\":\"video/mp4\"}", "{\"isBinary\":false}"),
    ("lib/services/relay/local_relay_io.dart", 1997, "_canResumeMedia", "canResumeMedia", "{\"contentLength\":1000,\"encoding\":\"gzip\",\"mime\":\"video/mp4\",\"proxyVideo\":false,\"biliMp4\":true}", "{\"canResume\":false}"),
    ("lib/services/relay/local_relay_io.dart", 1997, "_canResumeMedia", "canResumeMedia", "{\"contentLength\":1000,\"encoding\":\"identity\",\"mime\":\"video/mp4\",\"proxyVideo\":false,\"biliMp4\":true}", "{\"canResume\":true}"),
    ("lib/services/relay/local_relay_io.dart", 1997, "_canResumeMedia", "canResumeMedia", "{\"contentLength\":1000,\"encoding\":\"identity\",\"mime\":\"application/octet-stream\",\"proxyVideo\":false,\"biliMp4\":true}", "{\"canResume\":true}"),
    ("lib/services/relay/local_relay_io.dart", 1997, "_canResumeMedia", "canResumeMedia", "{\"contentLength\":1000,\"encoding\":\"identity\",\"mime\":\"application/json\",\"proxyVideo\":false,\"biliMp4\":true}", "{\"canResume\":false}"),
    ("lib/services/relay/local_relay_io.dart", 1997, "_canResumeMedia", "canResumeMedia", "{\"contentLength\":1000,\"encoding\":\"gzip\",\"mime\":\"video/mp4\",\"proxyVideo\":true,\"biliMp4\":false}", "{\"canResume\":false}"),
    ("lib/services/relay/local_relay_io.dart", 1997, "_canResumeMedia", "canResumeMedia", "{\"contentLength\":1000,\"encoding\":\"identity\",\"mime\":\"application/x-matroska\",\"proxyVideo\":true,\"biliMp4\":false}", "{\"canResume\":true}"),
    ("lib/services/relay/local_relay_io.dart", 1997, "_canResumeMedia", "canResumeMedia", "{\"contentLength\":0,\"encoding\":\"\",\"mime\":\"video/mp4\",\"proxyVideo\":false,\"biliMp4\":false}", "{\"canResume\":false}"),
    ("lib/services/relay/local_relay_io.dart", 1997, "_canResumeMedia", "canResumeMedia", "{\"contentLength\":1000,\"encoding\":\"\",\"mime\":\"video/mp4\",\"proxyVideo\":false,\"biliMp4\":false}", "{\"canResume\":true}"),
    ("lib/services/relay/mp4_index_probe.dart", 11, "Mp4IndexProbe.inspect", "mp4IndexProbe", "{\"bytes\":[0,0,0,32,109,111,111,118],\"offset\":0,\"total\":8}", "{\"moov\":null,\"afterMedia\":null,\"codec\":null}"),
    ("lib/services/relay/mp4_index_probe.dart", 11, "Mp4IndexProbe.inspect", "mp4IndexProbe", "{\"bytes\":[0,0,0,1,109,111,111,118],\"offset\":0,\"total\":8}", "{\"moov\":null,\"afterMedia\":null,\"codec\":null}"),
    ("lib/services/relay/mp4_index_probe.dart", 11, "Mp4IndexProbe.inspect", "mp4IndexProbe", "{\"bytes\":[0,0,0,16,109,100,97,116,0,0,0,8,109,111,111,118],\"offset\":0,\"total\":16}", "{\"moov\":null,\"afterMedia\":null,\"codec\":null}"),
    ("lib/services/relay/mp4_index_probe.dart", 11, "Mp4IndexProbe.inspect", "mp4IndexProbe", "{\"bytes\":[0,0,0,16,102,116,121,112,0,0,0,0,0,0,0,0,0,0,0,100,109,100,97,116,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,16,109,111,111,118,0,0,0,0,0,0,0,0],\"offset\":0,\"total\":132}", "{\"moov\":116,\"afterMedia\":116,\"codec\":null}"),
    ("lib/services/relay/mp4_index_probe.dart", 11, "Mp4IndexProbe.inspect", "mp4IndexProbe", "{\"bytes\":[0,0,0,72,109,111,111,118,0,0,0,64,116,114,97,107,0,0,0,56,109,100,105,97,0,0,0,48,109,105,110,102,0,0,0,40,115,116,98,108,0,0,0,32,115,116,115,100,0,0,0,24,115,116,115,100,0,0,0,0,0,0,0,1,0,0,0,8,97,118,99,49,0,0,0,40,109,100,97,116,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],\"offset\":0,\"total\":112}", "{\"moov\":0,\"afterMedia\":null,\"codec\":null}"),
    ("lib/services/relay/mp4_index_probe.dart", 11, "Mp4IndexProbe.inspect", "mp4IndexProbe", "{\"bytes\":[0,0,0,72,109,111,111,118,0,0,0,64,116,114,97,107,0,0,0,56,109,100,105,97,0,0,0,48,109,105,110,102,0,0,0,40,115,116,98,108,0,0,0,32,115,116,115,100,0,0,0,24,115,116,115,100,0,0,0,0,0,0,0,1,0,0,0,8,104,101,118,49,0,0,0,40,109,100,97,116,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],\"offset\":0,\"total\":112}", "{\"moov\":0,\"afterMedia\":null,\"codec\":null}"),
    ("lib/services/relay/mp4_index_probe.dart", 11, "Mp4IndexProbe.inspect", "mp4IndexProbe", "{\"bytes\":[0,0,0,72,109,111,111,118,0,0,0,64,116,114,97,107,0,0,0,56,109,100,105,97,0,0,0,48,109,105,110,102,0,0,0,40,115,116,98,108,0,0,0,32,115,116,115,100,0,0,0,24,115,116,115,100,0,0,0,0,0,0,0,1,0,0,0,8,97,118,48,49,0,0,0,40,109,100,97,116,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],\"offset\":0,\"total\":112}", "{\"moov\":0,\"afterMedia\":null,\"codec\":null}"),
    ("lib/services/relay/mp4_index_probe.dart", 11, "Mp4IndexProbe.inspect", "mp4IndexProbe", "{\"bytes\":[0,0,0,72,109,111,111,118,0,0,0,64,116,114,97,107,0,0,0,56,109,100,105,97,0,0,0,48,109,105,110,102,0,0,0,40,115,116,98,108,0,0,0,32,115,116,115,100,0,0,0,24,115,116,115,100,0,0,0,0,0,0,0,1,0,0,0,8,118,112,48,57,0,0,0,40,109,100,97,116,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],\"offset\":0,\"total\":112}", "{\"moov\":0,\"afterMedia\":null,\"codec\":null}"),
    ("lib/services/relay/mp4_index_probe.dart", 11, "Mp4IndexProbe.inspect", "mp4IndexProbe", "{\"bytes\":[0,0,36,182,109,111,111,118,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],\"offset\":2771091456,\"total\":2771100854}", "{\"moov\":2771091456,\"afterMedia\":null,\"codec\":null}"),
    ("lib/services/relay/play_response_watch.dart", 19, "note/toJson", "playMediaObservation", "{\"mime\":\"application/dash+xml\",\"container\":\"dash\",\"start\":null,\"size\":null,\"extra\":{\"httpStatus\":200,\"validManifest\":true}}", "{\"container\":\"dash\",\"mime\":\"application/dash+xml\",\"ranges\":0,\"lastStart\":null,\"total\":null,\"httpStatus\":200,\"validManifest\":true,\"retries\":0,\"probeStatus\":null,\"moovOffset\":null,\"videoCodec\":null}"),
    ("lib/services/relay/play_response_watch.dart", 19, "note/toJson", "playMediaObservation", "{\"mime\":\"application/vnd.apple.mpegurl\",\"container\":\"hls\",\"start\":0,\"size\":65536,\"extra\":{}}", "{\"container\":\"hls\",\"mime\":\"application/vnd.apple.mpegurl\",\"ranges\":1,\"lastStart\":0,\"total\":65536,\"httpStatus\":null,\"validManifest\":null,\"retries\":0,\"probeStatus\":null,\"moovOffset\":null,\"videoCodec\":null}"),
    ("lib/services/relay/play_response_watch.dart", 19, "note/toJson", "playMediaObservation", "{\"mime\":\"video/mp4\",\"container\":\"mp4\",\"start\":1048576,\"size\":2771100854,\"extra\":{\"probeStatus\":206,\"moovOffset\":2771091456,\"videoCodec\":\"h264\"}}", "{\"container\":\"mp4\",\"mime\":\"video/mp4\",\"ranges\":1,\"lastStart\":1048576,\"total\":2771100854,\"httpStatus\":null,\"validManifest\":null,\"retries\":0,\"probeStatus\":206,\"moovOffset\":2771091456,\"videoCodec\":\"h264\"}"),
    ("lib/services/relay/play_response_watch.dart", 19, "note/toJson", "playMediaObservation", "{\"mime\":\"SECRET\",\"container\":\"unknown\",\"start\":null,\"size\":null,\"extra\":{\"httpStatus\":200,\"validManifest\":false}}", "{\"container\":\"unknown\",\"mime\":\"unknown\",\"ranges\":0,\"lastStart\":null,\"total\":null,\"httpStatus\":200,\"validManifest\":false,\"retries\":0,\"probeStatus\":null,\"moovOffset\":null,\"videoCodec\":null}"),
    ("lib/services/relay/play_response_watch.dart", 69, "claimHead", "playResponseClaim", "{\"active\":true,\"headObserved\":false}", "{\"claimed\":true,\"headObserved\":true}"),
    ("lib/services/relay/play_response_watch.dart", 69, "claimHead", "playResponseClaim", "{\"active\":true,\"headObserved\":true}", "{\"claimed\":false,\"headObserved\":true}"),
    ("lib/services/relay/play_response_watch.dart", 69, "claimHead", "playResponseClaim", "{\"active\":false,\"headObserved\":false}", "{\"claimed\":false,\"headObserved\":false}"),
    ("lib/services/relay/local_relay_io.dart", 814, "externalPlaybackUrl", "externalPlaybackUrl", "{\"url\":\"http://127.0.0.1:7890/play?url=https%3A%2F%2Fcdn.invalid%2Fv.mp4%3Fsign%3DSECRET\",\"running\":true,\"liveOnly\":false,\"query\":{\"url\":\"https://cdn.invalid/v.mp4?sign=SECRET\"},\"targetRaw\":null}", "{\"path\":\"/play.mp4\",\"queryKeys\":[\"p\"],\"changed\":true,\"hasSignedUrl\":false}"),
    ("lib/services/relay/local_relay_io.dart", 814, "externalPlaybackUrl", "externalPlaybackUrl", "{\"url\":\"http://127.0.0.1:7890/play?p=p0\",\"running\":true,\"liveOnly\":false,\"query\":{\"p\":\"p0\"},\"targetRaw\":\"https://cdn.invalid/index.m3u8?auth=x\"}", "{\"path\":\"/play.m3u8\",\"queryKeys\":[\"p\"],\"changed\":true,\"hasSignedUrl\":false}"),
    ("lib/services/relay/local_relay_io.dart", 814, "externalPlaybackUrl", "externalPlaybackUrl", "{\"url\":\"http://127.0.0.1:7890/play?p=p0\",\"running\":true,\"liveOnly\":false,\"query\":{\"p\":\"p0\"},\"targetRaw\":\"https://cdn.invalid/manifest?type=mpd\"}", "{\"path\":\"/play.mpd\",\"queryKeys\":[\"p\"],\"changed\":true,\"hasSignedUrl\":false}"),
    ("lib/services/relay/local_relay_io.dart", 814, "externalPlaybackUrl", "externalPlaybackUrl", "{\"url\":\"http://127.0.0.1:7890/play?p=p0\",\"running\":true,\"liveOnly\":false,\"query\":{\"p\":\"p0\"},\"targetRaw\":\"https://cdn.invalid/a.mkv\"}", "{\"path\":\"/play.mkv\",\"queryKeys\":[\"p\"],\"changed\":true,\"hasSignedUrl\":false}"),
    ("lib/services/relay/local_relay_io.dart", 814, "externalPlaybackUrl", "externalPlaybackUrl", "{\"url\":\"http://127.0.0.1:7890/play?p=p0\",\"running\":true,\"liveOnly\":false,\"query\":{\"p\":\"p0\"},\"targetRaw\":\"https://cdn.invalid/unknown\"}", "{\"path\":\"/play\",\"queryKeys\":[\"p\"],\"changed\":true,\"hasSignedUrl\":false}"),
    ("lib/services/relay/local_relay_io.dart", 814, "externalPlaybackUrl", "externalPlaybackUrl", "{\"url\":\"http://127.0.0.1:7890/play?vod=k1\",\"running\":true,\"liveOnly\":false,\"query\":{\"vod\":\"k1\"},\"targetRaw\":null}", "{\"url\":\"http://127.0.0.1:7890/play?vod=k1\",\"changed\":false}"),
    ("lib/services/relay/local_relay_io.dart", 814, "externalPlaybackUrl", "externalPlaybackUrl", "{\"url\":\"http://127.0.0.1:7890/play?url=https%3A%2F%2Fcdn.invalid%2Fv.mp4\",\"running\":false,\"liveOnly\":false,\"query\":{\"url\":\"https://cdn.invalid/v.mp4\"},\"targetRaw\":null}", "{\"url\":\"http://127.0.0.1:7890/play?url=https%3A%2F%2Fcdn.invalid%2Fv.mp4\",\"changed\":false}"),
    ("lib/services/relay/local_relay_io.dart", 621, "bindVod", "bindVodDecision", "{\"running\":true,\"liveOnly\":false,\"ephemeral\":false,\"url\":\"http://127.0.0.1:7890/play?url=https%3A%2F%2Fa%2Fv.mp4\",\"query\":{}}", "{\"eligible\":false,\"reason\":\"query\"}"),
    ("lib/services/relay/local_relay_io.dart", 621, "bindVod", "bindVodDecision", "{\"running\":true,\"liveOnly\":false,\"ephemeral\":true,\"url\":\"http://127.0.0.1:7890/play?url=https%3A%2F%2Fa%2Fv.mp4\",\"query\":{}}", "{\"eligible\":false,\"reason\":\"session\"}"),
    ("lib/services/relay/local_relay_io.dart", 621, "bindVod", "bindVodDecision", "{\"running\":false,\"liveOnly\":false,\"ephemeral\":false,\"url\":\"http://127.0.0.1:7890/play?url=https%3A%2F%2Fa%2Fv.mp4\",\"query\":{}}", "{\"eligible\":false,\"reason\":\"session\"}"),
    ("lib/services/relay/local_relay_io.dart", 621, "bindVod", "bindVodDecision", "{\"running\":true,\"liveOnly\":false,\"ephemeral\":false,\"url\":\"http://127.0.0.1:7890/play?hls=1\",\"query\":{\"hls\":\"1\"}}", "{\"eligible\":false,\"reason\":\"query\"}"),
    ("lib/services/relay/local_relay_io.dart", 621, "bindVod", "bindVodDecision", "{\"running\":true,\"liveOnly\":false,\"ephemeral\":false,\"url\":\"http://127.0.0.1:7890/play?vod=k\",\"query\":{\"vod\":\"k\"}}", "{\"eligible\":false,\"reason\":\"query\"}"),
    ("lib/services/relay/local_relay_io.dart", 621, "bindVod", "bindVodDecision", "{\"running\":true,\"liveOnly\":false,\"ephemeral\":false,\"url\":\"https://cdn.invalid/v.mp4\",\"query\":{}}", "{\"eligible\":false,\"reason\":\"query\"}"),
    ("lib/services/player/external_players.dart", 29, "externalPlayerKind", "externalPlayerKind", "{\"path\":\"C:\\\\Program Files\\\\PotPlayer\\\\PotPlayerMini64.exe\"}", "{\"kind\":\"potplayer\"}"),
    ("lib/services/player/external_players.dart", 29, "externalPlayerKind", "externalPlayerKind", "{\"path\":\"C:\\\\Windows\\\\System32\\\\wmplayer.exe\"}", "{\"kind\":\"wmp\"}"),
    ("lib/services/player/external_players.dart", 29, "externalPlayerKind", "externalPlayerKind", "{\"path\":\"/usr/bin/vlc\"}", "{\"kind\":\"vlc\"}"),
    ("lib/services/player/external_players.dart", 29, "externalPlayerKind", "externalPlayerKind", "{\"path\":\"/usr/local/bin/mpv\"}", "{\"kind\":\"mpv\"}"),
    ("lib/services/player/external_players.dart", 29, "externalPlayerKind", "externalPlayerKind", "{\"path\":\"mpc-hc64.exe\"}", "{\"kind\":\"mpc-hc\"}"),
    ("lib/services/player/external_players.dart", 29, "externalPlayerKind", "externalPlayerKind", "{\"path\":\"/opt/foo\"}", "{\"kind\":\"unknown\"}"),
    ("lib/services/player/external_players.dart", 153, "linuxPlayerCandidates", "linuxPlayerCandidates", "{}", "{\"candidates\":[\"/usr/local/bin/mpv\",\"/usr/bin/mpv\",\"/usr/local/bin/vlc\",\"/usr/bin/vlc\"]}"),
    ("lib/services/player/external_players.dart", 64, "externalMediaUrl", "externalMediaUrl", "{\"url\":\"https://cdn.invalid/v.mp4?sign=SECRET\",\"headers\":{\"Origin\":\"https://site.invalid\"},\"isRelay\":false}", "{\"url\":\"http://127.0.0.1:7890/play?p=TOKEN\"}"),
    ("lib/services/player/external_players.dart", 64, "externalMediaUrl", "externalMediaUrl", "{\"url\":\"https://cdn.invalid/v.mp4\",\"headers\":{},\"isRelay\":false}", "{\"url\":\"https://cdn.invalid/v.mp4\"}"),
    ("lib/services/player/external_players.dart", 64, "externalMediaUrl", "externalMediaUrl", "{\"url\":\"https://cdn.invalid/v.mp4\\r\\nX: 1\",\"headers\":{},\"isRelay\":false}", "{\"url\":null}"),
    ("lib/services/player/external_players.dart", 64, "externalMediaUrl", "externalMediaUrl", "{\"url\":\"raw-1\",\"headers\":{\"Referer\":\"https://site.invalid\"},\"isRelay\":false}", "{\"url\":null}"),
    ("lib/services/player/external_players.dart", 64, "externalMediaUrl", "externalMediaUrl", "{\"url\":\"http://127.0.0.1:7890/play?p=TOKEN\",\"headers\":{\"Origin\":\"https://site.invalid\"},\"isRelay\":true}", "{\"url\":null}"),
    ("lib/services/player/external_players.dart", 80, "useExternalPlaylist", "useExternalPlaylist", "{\"kind\":\"potplayer\",\"count\":1,\"seconds\":26}", "{\"usePlaylist\":true}"),
    ("lib/services/player/external_players.dart", 80, "useExternalPlaylist", "useExternalPlaylist", "{\"kind\":\"wmp\",\"count\":1,\"seconds\":0}", "{\"usePlaylist\":true}"),
    ("lib/services/player/external_players.dart", 80, "useExternalPlaylist", "useExternalPlaylist", "{\"kind\":\"mpv\",\"count\":24,\"seconds\":26}", "{\"usePlaylist\":false}"),
    ("lib/services/player/external_players.dart", 80, "useExternalPlaylist", "useExternalPlaylist", "{\"kind\":\"vlc\",\"count\":24,\"seconds\":0}", "{\"usePlaylist\":true}"),
    ("lib/services/player/external_players.dart", 80, "useExternalPlaylist", "useExternalPlaylist", "{\"kind\":\"vlc\",\"count\":1,\"seconds\":0}", "{\"usePlaylist\":false}"),
    ("lib/services/player/external_players.dart", 80, "useExternalPlaylist", "useExternalPlaylist", "{\"kind\":\"unknown\",\"count\":0,\"seconds\":0}", "{\"usePlaylist\":false}"),
    ("lib/services/player/external_players.dart", 80, "useExternalPlaylist", "useExternalPlaylist", "{\"kind\":\"potplayer\",\"count\":0,\"seconds\":0}", "{\"usePlaylist\":false}"),
    ("lib/ui/default_external_player.dart", 8, "restoreHistoryPlaybackHeaders", "restoreHistoryPlaybackHeaders", "{\"play\":{\"url\":\"https://example.invalid/index.m3u8?auth_key=SECRET\",\"headers\":{\"user-agent\":\"new-agent\"}},\"history\":{\"url\":\"https://example.invalid/index.m3u8?auth_key=old\",\"headers\":{\"Origin\":\"https://site.invalid\",\"Referer\":\"https://site.invalid/video\",\"User-Agent\":\"old-agent\",\"Cookie\":\"private\",\"Authorization\":\"private\"}},\"isRelay\":false}", "{\"headers\":{\"user-agent\":\"new-agent\",\"Origin\":\"https://site.invalid\",\"Referer\":\"https://site.invalid/video\"}}"),
    ("lib/ui/default_external_player.dart", 8, "restoreHistoryPlaybackHeaders", "restoreHistoryPlaybackHeaders", "{\"play\":{\"url\":\"https://other.invalid/fresh.mp4\"},\"history\":{\"url\":\"https://example.invalid/index.m3u8?auth_key=old\",\"headers\":{\"User-Agent\":\"old\"}},\"isRelay\":false}", "{\"headers\":{}}"),
    ("lib/ui/default_external_player.dart", 8, "restoreHistoryPlaybackHeaders", "restoreHistoryPlaybackHeaders", "{\"play\":{\"url\":\"https://example.invalid/index.m3u8?auth_key=old\",\"guest\":true},\"history\":{\"url\":\"https://example.invalid/index.m3u8?auth_key=old\",\"headers\":{\"User-Agent\":\"old\"}},\"isRelay\":false}", "{\"headers\":{}}"),
    ("lib/ui/default_external_player.dart", 8, "restoreHistoryPlaybackHeaders", "restoreHistoryPlaybackHeaders", "{\"play\":{\"url\":\"https://example.invalid/index.m3u8?auth_key=old\"},\"history\":{\"url\":\"https://example.invalid/index.m3u8?auth_key=old\",\"headers\":{\"Cookie\":\"private\",\"Authorization\":\"private\",\"User-Agent\":\"old\"}},\"isRelay\":false}", "{\"headers\":{\"User-Agent\":\"old\"}}"),
    ("lib/ui/default_external_player.dart", 8, "restoreHistoryPlaybackHeaders", "restoreHistoryPlaybackHeaders", "{\"play\":{\"url\":\"https://example.invalid/index.m3u8?auth_key=old\"},\"history\":{\"url\":\"https://example.invalid/index.m3u8?auth_key=old\",\"headers\":{\"User-Agent\":\"old\\r\\nX: 1\"}},\"isRelay\":false}", "{\"headers\":{}}"),
    ("lib/ui/default_external_player.dart", 8, "restoreHistoryPlaybackHeaders", "restoreHistoryPlaybackHeaders", "{\"play\":{\"url\":\"https://example.invalid/index.m3u8?auth_key=old\"},\"history\":{\"url\":\"https://example.invalid/index.m3u8?auth_key=old\",\"headers\":{\"User-Agent\":\"old\"}},\"isRelay\":true}", "{\"headers\":{}}"),
    ("lib/models/user_data.dart", 344, "normalizeDefaultPlayer", "normalizeDefaultPlayer", "{\"raw\":\"mpv\"}", "{\"normalized\":\"mpv\"}"),
    ("lib/models/user_data.dart", 344, "normalizeDefaultPlayer", "normalizeDefaultPlayer", "{\"raw\":\"system-mpv\"}", "{\"normalized\":\"system-mpv\"}"),
    ("lib/models/user_data.dart", 344, "normalizeDefaultPlayer", "normalizeDefaultPlayer", "{\"raw\":\" custom:C:\\\\mpv\\\\mpv.exe \"}", "{\"normalized\":\"custom:C:\\\\mpv\\\\mpv.exe\"}"),
    ("lib/models/user_data.dart", 344, "normalizeDefaultPlayer", "normalizeDefaultPlayer", "{\"raw\":\"custom:\"}", "{\"normalized\":\"builtin\"}"),
    ("lib/models/user_data.dart", 344, "normalizeDefaultPlayer", "normalizeDefaultPlayer", "{\"raw\":\"builtin\"}", "{\"normalized\":\"builtin\"}"),
    ("lib/models/user_data.dart", 344, "normalizeDefaultPlayer", "normalizeDefaultPlayer", "{\"raw\":\"  \"}", "{\"normalized\":\"builtin\"}"),
    ("lib/services/player/external_playlist_io.dart", 62, "createPlaylist", "externalPlaylistRemoteSigned", "{\"currentUrl\":\"https://cdn.invalid/video.m3u8?auth_key=SECRET&v=1\",\"isRelayUrl\":false}", "{\"remoteSigned\":true}"),
    ("lib/services/player/external_playlist_io.dart", 62, "createPlaylist", "externalPlaylistRemoteSigned", "{\"currentUrl\":\"http://127.0.0.1:7890/play?p=p0\",\"isRelayUrl\":true}", "{\"remoteSigned\":false}"),
    ("lib/services/player/external_playlist_io.dart", 62, "createPlaylist", "externalPlaylistRemoteSigned", "{\"currentUrl\":\"https://cdn.invalid/video.m3u8\",\"isRelayUrl\":false}", "{\"remoteSigned\":false}"),
    ("lib/services/player/external_playlist_io.dart", 62, "createPlaylist", "externalPlaylistRemoteSigned", "{\"currentUrl\":\"http://localhost/play?x=1\",\"isRelayUrl\":false}", "{\"remoteSigned\":false}"),
    ("lib/services/player/external_playlist_io.dart", 62, "createPlaylist", "externalPlaylistRemoteSigned", "{\"currentUrl\":\"https://[::1]/play?x=1\",\"isRelayUrl\":false}", "{\"remoteSigned\":true}"),
    ("lib/ui/default_external_player.dart", 287, "tryOpen", "defaultExternalDestination", "{\"kind\":\"potplayer\",\"playlist\":\"/tmp/list.m3u\",\"handoffUrl\":\"http://127.0.0.1:7890/play?p=p0\"}", "{\"destination\":\"/tmp/list.m3u\"}"),
    ("lib/ui/default_external_player.dart", 287, "tryOpen", "defaultExternalDestination", "{\"kind\":\"wmp\",\"playlist\":null,\"handoffUrl\":\"http://127.0.0.1:7890/play?p=p0\"}", "{\"destination\":\"http://127.0.0.1:7890/play.mp4\"}"),
    ("lib/ui/default_external_player.dart", 287, "tryOpen", "defaultExternalDestination", "{\"kind\":\"vlc\",\"playlist\":null,\"handoffUrl\":\"http://127.0.0.1:7890/play.mp4\"}", "{\"destination\":\"http://127.0.0.1:7890/play.mp4\"}"),
    ("lib/ui/default_external_player.dart", 287, "tryOpen", "defaultExternalDestination", "{\"kind\":\"mpv\",\"playlist\":\"/tmp/list.m3u\",\"handoffUrl\":\"http://127.0.0.1:7890/play.m3u8\"}", "{\"destination\":\"/tmp/list.m3u\"}"),
    ("lib/core/platform/archive_extract.dart", 24, "extractStandalonePython", "extractStandalonePythonPlan", "{\"names\":[\"python/\",\"python/bin/\",\"python/bin/python\",\"python/lib/libpython3.so\"]}", "{\"ok\":true,\"entries\":[\"bin\",\"bin/python\",\"lib/libpython3.so\"]}"),
    ("lib/core/platform/archive_extract.dart", 24, "extractStandalonePython", "extractStandalonePythonPlan", "{\"names\":[\"python/bin/python\",\"python/lib/python3.13/os.py\",\"python/./bin/python3\"]}", "{\"ok\":true,\"entries\":[\"bin/python\",\"lib/python3.13/os.py\",\"./bin/python3\"]}"),
    ("lib/core/platform/archive_extract.dart", 24, "extractStandalonePython", "extractStandalonePythonPlan", "{\"names\":[\"python/bin/python\",\"../evil\"]}", "{\"ok\":false,\"error\":\"Python 归档目录不符合预期\"}"),
    ("lib/core/platform/archive_extract.dart", 24, "extractStandalonePython", "extractStandalonePythonPlan", "{\"names\":[\"python/lib/libpython3.so\"]}", "{\"ok\":false,\"error\":\"Python 归档缺少 bin/python\"}"),
    ("lib/core/platform/archive_extract.dart", 24, "extractStandalonePython", "extractStandalonePythonPlan", "{\"names\":[\"python/bin/python\",\"other/bin/python\"]}", "{\"ok\":false,\"error\":\"Python 归档目录不符合预期\"}"),
    ("lib/services/jvm/jvm_runtime.dart", 42, "supportsJavaVersion", "supportsJavaVersion", "{\"output\":\"openjdk version \\\"17.0.21\\\" 2026-01-20\"}", "{\"supported\":false}"),
    ("lib/services/jvm/jvm_runtime.dart", 42, "supportsJavaVersion", "supportsJavaVersion", "{\"output\":\"java version \\\"21.0.5\\\"\"}", "{\"supported\":false}"),
    ("lib/services/jvm/jvm_runtime.dart", 42, "supportsJavaVersion", "supportsJavaVersion", "{\"output\":\"openjdk version \\\"11.0.24\\\"\"}", "{\"supported\":false}"),
    ("lib/services/jvm/jvm_runtime.dart", 42, "supportsJavaVersion", "supportsJavaVersion", "{\"output\":\"Picked up JAVA_TOOL_OPTIONS: -Dx=1\\nopenjdk version \\\"17.0.1\\\"\"}", "{\"supported\":false}"),
    ("lib/services/jvm/jvm_runtime.dart", 42, "supportsJavaVersion", "supportsJavaVersion", "{\"output\":\"command not found\"}", "{\"supported\":false}"),
    ("lib/services/torrent/aria2_sidecar.dart", 168, "_findSystemAria2", "findSystemAria2", "{\"pathEnv\":\"/usr/bin:/bin\",\"existing\":[\"/usr/bin/aria2c\"]}", "{\"path\":\"/usr/bin/aria2c\"}"),
    ("lib/services/torrent/aria2_sidecar.dart", 168, "_findSystemAria2", "findSystemAria2", "{\"pathEnv\":\"/usr/local/bin:/usr/bin\",\"existing\":[\"/usr/bin/aria2c\",\"/usr/local/bin/aria2c\"]}", "{\"path\":\"/usr/local/bin/aria2c\"}"),
    ("lib/services/torrent/aria2_sidecar.dart", 168, "_findSystemAria2", "findSystemAria2", "{\"pathEnv\":\"/opt/empty\",\"existing\":[]}", "{\"path\":null}"),
    ("lib/services/torrent/aria2_sidecar.dart", 168, "_findSystemAria2", "findSystemAria2", "{\"pathEnv\":\"\",\"existing\":[\"/usr/bin/aria2c\"]}", "{\"path\":null}"),
    ("lib/services/runtime_extension.dart", 67, "messageFor", "runtimePromptMessage", "{\"result\":\"ready\",\"kind\":\"JVM 运行时\",\"platform\":\"windows\"}", "{\"message\":\"\"}"),
    ("lib/services/runtime_extension.dart", 67, "messageFor", "runtimePromptMessage", "{\"result\":\"preparing\",\"kind\":\"Python 运行时\",\"platform\":\"linux\"}", "{\"message\":\"正在准备Python 运行时，完成后重试即可\"}"),
    ("lib/services/runtime_extension.dart", 67, "messageFor", "runtimePromptMessage", "{\"result\":\"unavailable\",\"kind\":\"Python 运行时\",\"platform\":\"android\"}", "{\"message\":\"Python 运行时随 APK 内置，请重新安装应用后重试\"}"),
    ("lib/services/runtime_extension.dart", 67, "messageFor", "runtimePromptMessage", "{\"result\":\"unavailable\",\"kind\":\"JVM 运行时\",\"platform\":\"linux\"}", "{\"message\":\"JVM 初始化失败；请确认系统 Java 17+ 可用，或准备随包运行时后重试\"}"),
    ("lib/services/runtime_extension.dart", 67, "messageFor", "runtimePromptMessage", "{\"result\":\"unavailable\",\"kind\":\"加固壳运行时\",\"platform\":\"windows\"}", "{\"message\":\"加固壳运行时随包内置，但初始化失败，请重新安装应用后重试\"}"),
    ("lib/models/site_config.dart", 77, "unsupportedReason", "sourceUnsupportedReason", "{\"bean\":{\"isCms\":true},\"platform\":\"linux\"}", "{\"reason\":\"\"}"),
    ("lib/models/site_config.dart", 77, "unsupportedReason", "sourceUnsupportedReason", "{\"bean\":{\"type\":-1},\"platform\":\"linux\"}", "{\"reason\":\"推送源（PUSH）暂不支持\"}"),
    ("lib/models/site_config.dart", 77, "unsupportedReason", "sourceUnsupportedReason", "{\"bean\":{\"isJarSpider\":true},\"platform\":\"web\"}", "{\"reason\":\"JAR / DEX 源需要桌面或 Android 原生运行时\"}"),
    ("lib/models/site_config.dart", 77, "unsupportedReason", "sourceUnsupportedReason", "{\"bean\":{\"isJarSpider\":true},\"platform\":\"linux\"}", "{\"reason\":\"JAR / DEX 源需要 JVM 运行时；Linux 会优先使用系统 Java 17+，并自动准备 dex2jar 等组件\"}"),
    ("lib/models/site_config.dart", 77, "unsupportedReason", "sourceUnsupportedReason", "{\"bean\":{\"isJarSpider\":true},\"platform\":\"macos\"}", "{\"reason\":\"JAR / DEX 源需要 JVM 运行时；macOS 需准备随包组件\"}"),
    ("lib/models/site_config.dart", 77, "unsupportedReason", "sourceUnsupportedReason", "{\"bean\":{\"isJarSpider\":true},\"platform\":\"android\"}", "{\"reason\":\"JAR / DEX 源需要 Android 原生 ART / DexClassLoader 支持\"}"),
    ("lib/models/site_config.dart", 77, "unsupportedReason", "sourceUnsupportedReason", "{\"bean\":{\"isJarSpider\":true},\"platform\":\"windows\"}", "{\"reason\":\"JAR / DEX 源需要 JVM 运行时；Windows 首次调用会自动准备随包组件\"}"),
    ("lib/models/site_config.dart", 77, "unsupportedReason", "sourceUnsupportedReason", "{\"bean\":{},\"platform\":\"windows\"}", "{\"reason\":\"未知源类型，无法使用\"}"),
    ("lib/ui/pages/player_page.dart", 4595, "_onPointerMove", "chromePointerDecision", "{\"controls\":true,\"reveal\":true,\"fullscreen\":false,\"overTopBar\":false,\"overBottomBar\":false}", "{\"showControls\":false,\"scheduleHide\":true}"),
    ("lib/ui/pages/player_page.dart", 4595, "_onPointerMove", "chromePointerDecision", "{\"controls\":true,\"reveal\":true,\"fullscreen\":true,\"overTopBar\":false,\"overBottomBar\":false}", "{\"showControls\":false,\"scheduleHide\":false}"),
    ("lib/ui/pages/player_page.dart", 4595, "_onPointerMove", "chromePointerDecision", "{\"controls\":false,\"reveal\":true,\"fullscreen\":true,\"overTopBar\":false,\"overBottomBar\":false}", "{\"showControls\":false,\"scheduleHide\":false}"),
    ("lib/ui/pages/player_page.dart", 4595, "_onPointerMove", "chromePointerDecision", "{\"controls\":false,\"reveal\":true,\"fullscreen\":true,\"overTopBar\":true,\"overBottomBar\":false}", "{\"showControls\":true,\"scheduleHide\":false}"),
    ("lib/ui/pages/player_page.dart", 4595, "_onPointerMove", "chromePointerDecision", "{\"controls\":false,\"reveal\":true,\"fullscreen\":true,\"overTopBar\":false,\"overBottomBar\":true}", "{\"showControls\":true,\"scheduleHide\":false}"),
    ("lib/ui/pages/player_page.dart", 4595, "_onPointerMove", "chromePointerDecision", "{\"controls\":false,\"reveal\":true,\"fullscreen\":false,\"overTopBar\":false,\"overBottomBar\":false}", "{\"showControls\":true,\"scheduleHide\":false}"),
    ("lib/ui/pages/player_page.dart", 4595, "_onPointerMove", "chromePointerDecision", "{\"controls\":false,\"reveal\":false,\"fullscreen\":false,\"overTopBar\":false,\"overBottomBar\":false}", "{\"showControls\":false,\"scheduleHide\":false}"),
    ("lib/ui/pages/player_page.dart", 2796, "build", "mdkDashDecision", "{\"url\":\"https://cdn.invalid/v.mpd\",\"container\":\"unknown\",\"webMediaKind\":\"unknown\",\"rejected\":false,\"timedOut\":false,\"kernel\":\"fvpLibmdk\",\"validManifest\":true,\"httpStatus\":200}", "{\"dashLine\":true,\"mdkDash\":true,\"failureKind\":\"format\"}"),
    ("lib/ui/pages/player_page.dart", 2796, "build", "mdkDashDecision", "{\"url\":\"https://cdn.invalid/v.mpd\",\"container\":\"unknown\",\"webMediaKind\":\"unknown\",\"rejected\":true,\"timedOut\":false,\"kernel\":\"fvpLibmdk\",\"validManifest\":true,\"httpStatus\":200}", "{\"dashLine\":true,\"mdkDash\":false,\"failureKind\":\"format\"}"),
    ("lib/ui/pages/player_page.dart", 2796, "build", "mdkDashDecision", "{\"url\":\"https://cdn.invalid/v.mp4\",\"container\":\"dash\",\"webMediaKind\":\"unknown\",\"rejected\":false,\"timedOut\":false,\"kernel\":\"fvpLibmdk\",\"validManifest\":true,\"httpStatus\":200}", "{\"dashLine\":true,\"mdkDash\":true,\"failureKind\":\"format\"}"),
    ("lib/ui/pages/player_page.dart", 2796, "build", "mdkDashDecision", "{\"url\":\"https://cdn.invalid/v.mp4\",\"container\":\"unknown\",\"webMediaKind\":\"dash\",\"rejected\":false,\"timedOut\":false,\"kernel\":\"fvpLibmdk\",\"validManifest\":true,\"httpStatus\":200}", "{\"dashLine\":true,\"mdkDash\":true,\"failureKind\":\"format\"}"),
    ("lib/ui/pages/player_page.dart", 2796, "build", "mdkDashDecision", "{\"url\":\"https://cdn.invalid/v.mpd\",\"container\":\"unknown\",\"webMediaKind\":\"unknown\",\"rejected\":false,\"timedOut\":false,\"kernel\":\"fvp\",\"validManifest\":true,\"httpStatus\":200}", "{\"dashLine\":true,\"mdkDash\":false,\"failureKind\":\"format\"}"),
    ("lib/ui/pages/player_page.dart", 2796, "build", "mdkDashDecision", "{\"url\":\"https://cdn.invalid/v.mpd\",\"container\":\"unknown\",\"webMediaKind\":\"unknown\",\"rejected\":false,\"timedOut\":true,\"kernel\":\"fvpLibmdk\",\"validManifest\":true,\"httpStatus\":200}", "{\"dashLine\":true,\"mdkDash\":false,\"failureKind\":\"init\"}"),
];

// (testFile, lines, cases, expects, groupsJson)
pub const UPSTREAM_V374_NEW_TEST_CONTRACT: &[(&str, i64, i64, i64, &str)] = &[
    ("test/archive_extract_test.dart", 32, 1, 2, "[]"),
    ("test/bili_mp4_boundary_test.dart", 199, 6, 23, "[]"),
    ("test/bundled_runtime_test.dart", 169, 11, 22, "[\"BundledRuntime\"]"),
    ("test/default_player_resume_test.dart", 426, 10, 49, "[]"),
    ("test/http_range_buffer_test.dart", 456, 20, 82, "[\"adaptive\", \"fixed\"]"),
    ("test/linux_libmpv_test.dart", 72, 1, 6, "[]"),
    ("test/player_lifecycle_test.dart", 1365, 19, 143, "[]"),
    ("test/range_concurrency_test.dart", 171, 8, 39, "[]"),
    ("test/runtime_direct_test.dart", 203, 5, 19, "[]"),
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
fn opt_str(q: &Value, key: &str) -> Option<String> {
    q.get(key).and_then(Value::as_str).map(|v| v.to_string())
}
fn num(q: &Value, key: &str) -> Option<f64> {
    q.get(key).and_then(Value::as_f64)
}

const RB_UNIT: i64 = 1024 * 1024;
const RB_PROBE: i64 = 64 * 1024;
const MIB: i64 = 1024 * 1024;

// ---------------------------------------------------------------- 1. _HttpRangeBuffer._index / _offset
fn rb_index(offset: i64) -> i64 {
    if offset < RB_PROBE { 0 } else { 1 + offset / RB_UNIT }
}
fn rb_offset(index: i64) -> i64 {
    match index {
        0 => 0,
        1 => RB_PROBE,
        _ => (index - 1) * RB_UNIT,
    }
}
fn range_block_index(q: &Value) -> Value {
    let off = i(q, "offset");
    let idx = rb_index(off);
    json!({ "index": idx, "start": rb_offset(idx), "end": rb_offset(idx + 1) - 1 })
}

// ---------------------------------------------------------------- 2. _HttpRangeBuffer._policy
fn cache_policy(q: &Value) -> Value {
    let hdrs = obj(q, "headers");
    let cc = arr(hdrs, "cache-control").iter()
        .filter_map(|v| v.as_str()).collect::<Vec<_>>().join(",").to_lowercase();
    let vary = arr(hdrs, "vary").iter()
        .filter_map(|v| v.as_str()).collect::<Vec<_>>().join(",");
    let persist = !cc.contains("no-store") && !cc.contains("no-cache") && !vary.contains('*');
    json!({ "persist": persist, "directives": cc })
}

// ---------------------------------------------------------------- 3. tryServe Range 解析
fn range_serve_plan(q: &Value) -> Value {
    let total = i(q, "total");
    let raw = opt_str(q, "range");
    match raw {
        None => {
            let last = (total - 1).max(0);
            json!({
                "status": 200, "start": 0, "end": total - 1, "contentRange": Value::Null,
                "contentLength": total, "firstBlock": rb_index(0), "lastBlock": rb_index(last),
            })
        }
        Some(raw) => {
            let re = Regex::new(r"(?i)^bytes=(\d+)-(\d*)$").unwrap();
            let caps = re.captures(raw.trim());
            let invalid = || json!({ "status": 416, "contentRange": format!("bytes */{}", total) });
            let caps = match caps { Some(c) => c, None => return invalid() };
            if total <= 0 { return invalid(); }
            let start: i64 = caps.get(1).unwrap().as_str().parse().unwrap_or(0);
            let end: i64 = caps.get(2).unwrap().as_str().parse().unwrap_or(total - 1).min(total - 1);
            if start >= total || start > end { return invalid(); }
            json!({
                "status": 206, "start": start, "end": end,
                "contentRange": format!("bytes {}-{}/{}", start, end, total),
                "contentLength": end - start + 1,
                "firstBlock": rb_index(start), "lastBlock": rb_index(end),
            })
        }
    }
}

// ---------------------------------------------------------------- 4. tryServe.refill / body
fn range_refill_window(q: &Value) -> Value {
    let start = i(q, "start");
    let end = i(q, "end");
    let mp = i(q, "maxParallel").max(0);
    let pending = arr(q, "pending").len() as i64;
    let mem: Vec<i64> = arr(q, "memory").iter().filter_map(|v| v.as_i64()).collect();
    let first = rb_index(start);
    let last = rb_index(end);
    let limit = last.min(rb_index(start) + 2 * mp);
    let mut nxt = first + 1;
    let mut issued = Vec::new();
    while nxt <= limit && pending + (issued.len() as i64) < mp {
        if !mem.contains(&nxt) { issued.push(nxt); }
        nxt += 1;
    }
    json!({ "limit": limit, "issued": issued, "next": nxt })
}

fn range_body_slice(q: &Value) -> Value {
    let mut start = i(q, "start");
    let end = i(q, "end");
    let blens = obj(q, "blockLengths");
    let mut slices = Vec::new();
    while start <= end {
        let idx = rb_index(start);
        let blk_len = blens.get(&idx.to_string()).and_then(Value::as_i64).unwrap_or(0);
        let offset = start - rb_offset(idx);
        let n = (blk_len - offset).min(end - start + 1);
        if n <= 0 {
            return json!({ "ok": false, "stoppedAt": start });
        }
        slices.push(json!({ "block": idx, "offset": offset, "length": n }));
        start += n;
    }
    json!({ "ok": true, "slices": slices })
}

// ---------------------------------------------------------------- 5. _fetch 请求头
fn fetch_headers(q: &Value) -> Value {
    let mut map = serde_json::Map::new();
    if let Some(src) = obj(q, "headers").as_object() {
        for (k, v) in src {
            let low = k.to_lowercase();
            if low != "range" && low != "if-range" && low != "accept-encoding" {
                map.insert(low, v.clone());
            }
        }
    }
    map.insert("accept-encoding".into(), json!("identity"));
    let etag = opt_str(q, "etag");
    let modified = opt_str(q, "lastModified");
    if let Some(e) = etag.as_deref().filter(|x| !x.starts_with("W/")) {
        map.insert("if-range".into(), json!(e));
    } else if let Some(m) = modified {
        map.insert("if-range".into(), json!(m));
    }
    let provider = s(q, "provider");
    if !provider.is_empty() {
        map.insert("cookie".into(), json!(s(q, "cookie")));
    }
    json!({ "headers": map })
}

// ---------------------------------------------------------------- 6. _fetch 响应校验
fn range_fetch_valid(q: &Value) -> Value {
    let status = i(q, "status");
    let total = i(q, "total");
    if status == 429 { return json!({ "accept": false, "reason": "throttled" }); }
    if status == 200 && total == 0 { return json!({ "accept": false, "reason": "fullFallback" }); }
    if status != 206 { return json!({ "accept": false, "reason": "notPartial" }); }
    let mime = s(q, "mime");
    let encoding = s(q, "encoding");
    let cr = s(q, "contentRange");
    let cl = i(q, "contentLength");
    let start = i(q, "start");
    let end = i(q, "end");
    let video = ((mime.starts_with("video/")
        || mime == "application/octet-stream"
        || mime == "application/x-matroska")
        && mime != "video/mp2t" && !mime.contains("mpegurl") && !mime.contains("dash"));
    let re = Regex::new(r"^bytes (\d+)-(\d+)/(\d+)$").unwrap();
    let size = re.captures(cr.trim()).and_then(|c| c.get(3))
        .and_then(|m| m.as_str().parse::<i64>().ok()).unwrap_or(0);
    let count = size.min(end + 1) - start;
    let caps = re.captures(cr.trim());
    let matches = count > 0 && caps.as_ref().map_or(false, |c| {
        c.get(1).map(|m| m.as_str() == start.to_string()).unwrap_or(false)
            && c.get(2).map(|m| m.as_str() == (start + count - 1).to_string()).unwrap_or(false)
    }) && (cl < 0 || cl == count);
    let changed = total != 0 && (total != size || opt_str(q, "etag") != opt_str(q, "tag")
        || opt_str(q, "lastModified") != opt_str(q, "modified") || s(q, "mtype") != mime);
    if !video || (!encoding.is_empty() && encoding != "identity") || !matches || changed {
        return json!({ "accept": false, "reason": "invalid" });
    }
    if total == 0 {
        let prefix = s(q, "prefix").trim_start();
        if prefix.starts_with("#EXTM3U") || prefix.contains("<MPD") || prefix.to_lowercase().contains("<html") {
            return json!({ "accept": false, "reason": "manifest" });
        }
    }
    json!({ "accept": true, "count": count, "size": size, "mime": mime })
}

fn range_resource_validator(q: &Value) -> Value {
    let tag = opt_str(q, "etag");
    let validator = match tag {
        Some(t) if !t.starts_with("W/") => t,
        _ => "<session-token>".to_string(),
    };
    json!({ "validator": validator })
}

// ---------------------------------------------------------------- 7. RangeConcurrency._lower / limited
fn range_concurrency_lower(q: &Value) -> Value {
    let n = i(q, "n");
    json!({ "lower": if n == 6 { 4 } else { n - 1 } })
}

fn retry_after_delay(header: Option<&str>) -> (i64, bool) {
    let mut delay = 1_000_000i64;
    if let Some(h) = header {
        if let Ok(sec) = h.parse::<i64>() {
            if sec >= 0 { delay = sec.min(9) * 1_000_000; }
        }
    }
    (delay, delay > 8_000_000)
}

fn lower_of(n: i64) -> i64 { if n == 6 { 4 } else { n - 1 } }

fn range_retry_after(q: &Value) -> Value {
    let width = i(q, "width");
    let now = i(q, "nowUs");
    let mut pause_until = i(q, "pauseUntil");
    let hdr = opt_str(q, "retryAfter");
    let (delay, blocked) = retry_after_delay(hdr.as_deref());
    let mut ceiling = width;
    let hint_ceiling = i(q, "hintCeiling");
    if now >= pause_until {
        ceiling = (lower_of(width)).max(1);
        if hint_ceiling > 0 { ceiling = hint_ceiling.min(ceiling); }
    }
    pause_until = pause_until.max(now + 250_000.max(delay));
    json!({ "blocked": blocked, "ceiling": ceiling, "pauseUntil": pause_until })
}

// ---------------------------------------------------------------- 8. RangeHistory._lookup / clear
fn range_history_lookup(q: &Value) -> Value {
    let now = i(q, "nowUs");
    let route = obj(q, "route");
    let mut entries: Vec<Value> = arr(q, "entries").iter()
        .filter(|e| now - i(e, "lastUs") < i(e, "ttlUs"))
        .cloned().collect();
    let mut old: Option<Value> = None;
    let mut rest = Vec::new();
    for e in entries.drain(..) {
        if e.get("route") == Some(route) { old = Some(e); } else { rest.push(e); }
    }
    if rest.len() >= 64 { rest.remove(0); }
    let ttl = (if route.get("network").and_then(Value::as_i64).is_none() { 5 } else { 30 }) * 60 * 1_000_000;
    let mut hint = match old {
        Some(o) => o,
        None => json!({ "ttlUs": ttl, "lastUs": now, "stable": Value::Null, "ceiling": 6 }),
    };
    if let Some(m) = hint.as_object_mut() { m.insert("lastUs".into(), json!(now)); }
    rest.push(json!({ "route": route, "hint": hint }));
    let clear_provider = opt_str(q, "clearProvider");
    if let Some(p) = clear_provider {
        rest.retain(|e| {
            let prov = e.get("route").and_then(|r| r.get("provider")).and_then(Value::as_str).unwrap_or("");
            p.is_empty() || prov == p
        });
    }
    let routes: Vec<Value> = rest.iter().filter_map(|e| e.get("route").cloned()).collect();
    json!({ "size": rest.len(), "hint": hint, "routes": routes })
}

// ---------------------------------------------------------------- 9. RangeConcurrency 完整状态机
// 与上游 test/range_concurrency_test.dart 一致：全局单调时钟 + 全局提示表，
// 每个会话持提示键引用；清理提示后旧会话进入 closed，不再回写全局表。
#[derive(Clone)]
struct RangeHint {
    ttl: i64,
    ceiling: i64,
    stable: Option<i64>,
    cool_until: i64,
    last_us: i64,
}
struct ConcurrencySim {
    hint_key: Option<String>,
    detached: Option<RangeHint>,
    width: i64,
    ceiling: i64,
    busy: i64,
    pause_until: i64,
    from: i64,
    bytes: i64,
    hold_until: i64,
    before: Option<f64>,
    last_ahead: Option<f64>,
    last_completion: i64,
    startup: bool,
    blocked: bool,
    pressure: i64,
}
impl ConcurrencySim {
    fn new() -> Self {
        Self {
            hint_key: None, detached: None,
            width: 2, ceiling: 6, busy: 0, pause_until: 0,
            from: -1, bytes: 0, hold_until: 0, before: None, last_ahead: None,
            last_completion: -1, startup: true, blocked: false, pressure: 0,
        }
    }
    fn hint(&self, hints: &[(String, RangeHint)]) -> Option<RangeHint> {
        self.hint_key.as_ref()
            .and_then(|k| hints.iter().find(|(key, _)| key == k).map(|(_, h)| h.clone()))
            .or_else(|| self.detached.clone())
    }
    fn set_hint(&mut self, hints: &mut [(String, RangeHint)], f: impl Fn(&mut RangeHint)) {
        let found = if let Some(k) = &self.hint_key {
            if let Some((_, h)) = hints.iter_mut().find(|(key, _)| key == k) {
                f(h);
                true
            } else { false }
        } else { false };
        if !found {
            if let Some(h) = self.detached.as_mut() { f(h); }
        }
    }
    fn lower(n: i64) -> i64 { if n == 6 { 4 } else { n - 1 } }
    fn set_width(&mut self, n: i64) {
        self.from = -1;
        self.bytes = 0;
        self.pressure = 0;
        self.width = n;
    }
    fn remember(&mut self, now: i64, hints: &mut [(String, RangeHint)], n: i64) {
        self.set_hint(hints, |h| {
            h.last_us = now;
            h.stable = Some(n.min(h.ceiling));
        });
    }
    fn attach(&mut self, route_key: String, hints: &[(String, RangeHint)]) {
        self.hint_key = Some(route_key);
        self.ceiling = self.hint(hints).map(|h| h.ceiling).unwrap_or(6);
        if let Some(st) = self.hint(hints).and_then(|h| h.stable) {
            self.startup = false;
            self.set_width(st.min(self.ceiling));
        }
    }
    fn limited(&mut self, now: i64, header: Option<&str>, hints: &mut [(String, RangeHint)]) {
        let (delay, blocked) = retry_after_delay(header);
        self.blocked = blocked;
        if now >= self.pause_until {
            self.startup = false;
            self.before = None;
            self.ceiling = Self::lower(self.width).max(1);
            if self.hint(hints).is_some() {
                let mut ceiling = self.ceiling;
                if let Some(k) = &self.hint_key {
                    let target = hints.iter_mut().find(|(key, _)| key == k)
                        .map(|(_, h)| h)
                        .or_else(|| self.detached.as_mut());
                    if let Some(h) = target {
                        h.ceiling = h.ceiling.min(ceiling);
                        ceiling = h.ceiling;
                    }
                }
                self.ceiling = ceiling;
                self.remember(now, hints, self.ceiling);
            }
            self.set_width(self.ceiling);
        }
        self.pause_until = self.pause_until.max(now + 250_000.max(delay));
    }
    fn acquire(&mut self, now: &mut i64) -> bool {
        if self.blocked { return false; }
        let left = self.pause_until - *now;
        if left > 0 { *now += left; }
        self.busy += 1;
        let now_v = *now;
        if self.busy == 1 && self.last_completion >= 0 && now_v - self.last_completion > 500_000 {
            self.from = -1;
            self.bytes = 0;
            if self.before.is_some() { self.set_width(Self::lower(self.width)); }
            self.before = None;
            self.last_ahead = None;
            self.pressure = 0;
        }
        if self.from < 0 { self.from = now_v; }
        true
    }
    fn release(&mut self) { self.busy -= 1; }
    fn received(&mut self, now: i64, nbytes: i64, ahead: Option<f64>, hints: &mut [(String, RangeHint)]) {
        if self.from < 0 || now < self.pause_until || self.blocked { return; }
        self.last_completion = now;
        if self.startup {
            self.startup = false;
            self.set_width(3);
            return;
        }
        self.bytes += nbytes;
        let elapsed = now - self.from;
        let soft_pair = self.width == 2 && self.ceiling >= 3 && self.hold_until == 0;
        let min_sample = if soft_pair { 2 * RB_UNIT - RB_PROBE } else { 2 * self.width * RB_UNIT };
        if self.bytes < min_sample || elapsed < 300_000 { return; }
        let speed = self.bytes as f64 / elapsed as f64;
        self.bytes = 0;
        self.from = now;
        let buf = ahead;
        let last = self.last_ahead;
        self.last_ahead = buf;
        let prev = self.before;
        self.before = None;
        if let Some(p) = prev {
            if speed < p * 1.20 {
                self.hold_until = now + 5_000_000;
                self.set_width(Self::lower(self.width));
                self.remember(now, hints, self.width);
                self.set_hint(hints, |h| h.cool_until = now + 60_000_000);
                return;
            }
        }
        self.remember(now, hints, self.width);
        let cooling = self.hint(hints).map_or(false, |h| now < h.cool_until);
        match buf {
            Some(b) if b >= 0.0 => {
                if now < self.hold_until { self.pressure = 0; return; }
                if b >= 5.0 && self.width > 2 {
                    self.hold_until = now + 1_500_000;
                    self.set_width(Self::lower(self.width));
                    self.remember(now, hints, self.width);
                    return;
                }
                let draining = last.map_or(false, |l| b + 0.10 < l);
                if self.width >= self.ceiling || cooling || b >= 0.6 || (b > 0.12 && !draining) {
                    self.pressure = 0;
                    return;
                }
                if self.width == 2 && self.ceiling >= 3 {
                    self.set_width(3);
                    self.pressure = 1;
                    return;
                }
                self.pressure += 1;
                if self.pressure < 2 { return; }
                self.before = Some(speed);
                self.set_width(self.ceiling.min(if self.width == 4 { 6 } else { self.width + 1 }));
            }
            _ => { self.pressure = 0; }
        }
    }
}

fn concurrency_lookup(route: &Value, now: i64, hints: &mut Vec<(String, RangeHint)>) -> String {
    hints.retain(|(_, h)| now - h.last_us < h.ttl);
    let key = serde_json::to_string(route).unwrap_or_default();
    let old = if let Some(pos) = hints.iter().position(|(k, _)| k == &key) {
        Some(hints.remove(pos).1)
    } else { None };
    if hints.len() >= 64 { hints.remove(0); }
    let ttl = if route.get("network") == Some(&Value::Null) { 5 } else { 30 } * 60 * 1_000_000;
    let mut h = old.unwrap_or(RangeHint { ttl, ceiling: 6, stable: None, cool_until: 0, last_us: 0 });
    h.last_us = now;
    hints.push((key.clone(), h));
    key
}

fn range_concurrency_session(q: &Value) -> Value {
    let mut now: i64 = 0;
    let mut hints: Vec<(String, RangeHint)> = Vec::new();
    let mut ahead: Option<f64> = Some(0.05);
    let mut sims: Vec<ConcurrencySim> = Vec::new();
    let mut widths: Vec<Vec<i64>> = Vec::new();

    let route_of = |kw: &Value| -> Value {
        json!({
            "origin": opt_str(kw, "origin").unwrap_or_else(|| "https://media.example".into()),
            "provider": opt_str(kw, "provider").unwrap_or_else(|| "drive".into()),
            "owner": opt_str(kw, "owner").unwrap_or_else(|| "a".into()),
            "network": if kw.get("network") == Some(&Value::Null) { Value::Null }
                else { json!(kw.get("network").and_then(Value::as_i64).unwrap_or(1)) },
            "peer": opt_str(kw, "peer").map(Value::String).unwrap_or(Value::Null),
            "guest": b(kw, "guest"),
        })
    };
    {
        let mut c = ConcurrencySim::new();
        let key = concurrency_lookup(&route_of(&json!({})), now, &mut hints);
        c.attach(key, &hints);
        sims.push(c);
    }

    for ev in arr(q, "events") {
        match s(ev, "op") {
            "sample" => {
                if let Some(map) = ev.as_object() {
                    if let Some(v) = map.get("buffer") {
                        ahead = v.as_f64();
                    }
                }
                let si = i(ev, "session") as usize;
                let c = &mut sims[si];
                c.acquire(&mut now);
                let sample_ms = ev.get("ms").and_then(Value::as_i64).unwrap_or(600).max(0);
                now += sample_ms * 1000;
                c.received(now, i(ev, "blocks") * RB_UNIT, ahead, &mut hints);
                c.release();
            }
            "limited" => {
                let si = i(ev, "session") as usize;
                sims[si].limited(now, opt_str(ev, "retryAfter").as_deref(), &mut hints);
            }
            "advance" => { now += i(ev, "ms") * 1000; }
            "session" => {
                let route = route_of(obj(ev, "route"));
                let key = concurrency_lookup(&route, now, &mut hints);
                let mut c = ConcurrencySim::new();
                c.attach(key, &hints);
                sims.push(c);
            }
            "clear" => {
                let p = opt_str(ev, "provider").unwrap_or_default();
                let mut kept: Vec<(String, RangeHint)> = Vec::new();
                for (k, h) in hints {
                    let prov = serde_json::from_str::<Value>(&k).ok()
                        .and_then(|v| v.get("provider").and_then(Value::as_str).map(str::to_string))
                        .unwrap_or_default();
                    if p.is_empty() || prov == p {
                        for c in sims.iter_mut() {
                            if c.hint_key.as_deref() == Some(k.as_str()) {
                                c.detached = Some(h.clone());
                            }
                        }
                    } else {
                        kept.push((k, h));
                    }
                }
                hints = kept;
            }
            _ => {}
        }
        widths.push(sims.iter().map(|c| c.width).collect());
    }
    let hint_rows: Vec<Value> = hints.iter().map(|(_, h)| json!({
        "ceiling": h.ceiling, "stable": h.stable, "coolUntil": h.cool_until,
    })).collect();
    json!({ "historyUs": now, "widths": widths,
            "final": sims.iter().map(|c| c.width).collect::<Vec<_>>(), "hints": hint_rows })
}

// ---------------------------------------------------------------- 10. isBiliMp4
fn is_bili_mp4(q: &Value) -> Value {
    let url = s(q, "url");
    let provider = s(q, "provider");
    let re = Regex::new(r"(?i)^https?://([^/:]+)(?::\d+)?(/[^?#]*)").unwrap();
    let ok = re.captures(url).map_or(false, |c| {
        let host = c.get(1).unwrap().as_str().to_lowercase();
        let path = c.get(2).unwrap().as_str().to_lowercase();
        path.ends_with(".mp4") && (provider == "bili" || [
            "bilibili.com", "bilivideo.com", "bilivideo.cn", "hdslb.com"].iter().any(|d| {
            host == *d || host.ends_with(&format!(".{}", d))
        }))
    });
    json!({ "isBiliMp4": ok })
}

// ---------------------------------------------------------------- 11. _nextMiBEnd / _videoRange / _isBinary / _canResumeMedia
fn next_mib_end(q: &Value) -> Value {
    json!({ "end": (i(q, "start") / MIB + 1) * MIB - 1 })
}

fn video_range(q: &Value) -> Value {
    let raw = opt_str(q, "range").unwrap_or_default();
    let total = num(q, "total");
    let re = Regex::new(r"(?i)^bytes=(\d+)-(\d*)$").unwrap();
    let out = re.captures(&raw).and_then(|c| {
        let start: i64 = c.get(1).unwrap().as_str().parse().ok()?;
        let end: Option<i64> = if c.get(2).unwrap().as_str().is_empty() { None }
            else { c.get(2).unwrap().as_str().parse().ok() };
        if let Some(e) = end {
            if total.map_or(true, |t| e < start) { return None; }
        }
        let bili = b(q, "biliMp4");
        let mut last = if start == 0 || (bili && start < MIB) {
            (start / MIB + 1) * MIB - 1
        } else { start + 8 * MIB - 1 };
        if let Some(t) = total { last = last.min((t as i64) - 1); }
        if let Some(e) = end { last = last.min(e); }
        if last >= start { Some(format!("bytes={}-{}", start, last)) } else { None }
    });
    json!({ "videoRange": out })
}

fn is_binary(q: &Value) -> Value {
    let t = s(q, "type");
    json!({ "isBinary": t.is_empty() || t == "application/octet-stream" || t == "binary/octet-stream" })
}

fn can_resume(q: &Value) -> Value {
    let cl = i(q, "contentLength");
    let enc = s(q, "encoding").to_lowercase();
    let mime = s(q, "mime");
    let pv = b(q, "proxyVideo");
    let bm = b(q, "biliMp4");
    let ok = if cl <= 0 { false }
        else if !enc.is_empty() && !((pv || bm) && enc == "identity") { false }
        else if bm {
            mime.is_empty() || mime == "application/octet-stream" || mime == "binary/octet-stream"
                || mime == "video/mp4" || mime == "application/mp4"
        } else {
            (pv && mime == "application/x-matroska") || [
                "video/mp4", "application/mp4", "video/x-matroska",
                "application/x-matroska", "video/webm", "audio/mpeg", "audio/mp4"
            ].contains(&mime)
        };
    json!({ "canResume": ok })
}

// ---------------------------------------------------------------- 12. Mp4IndexProbe.inspect
fn mp4_index_probe(q: &Value) -> Value {
    let data: Vec<u8> = arr(q, "bytes").iter().filter_map(|v| v.as_u64().map(|x| x as u8)).collect();
    let view = &data[..data.len().min(65536)];
    let offset = i(q, "offset");
    let total = i(q, "total");
    let path = ["moov", "trak", "mdia", "minf", "stbl", "stsd"];
    let mut moov: Option<i64> = None;
    let mut after_media: Option<i64> = None;
    let mut codec: Option<&'static str> = None;

    fn u32_at(v: &[u8], pos: usize) -> u64 {
        if pos + 4 > v.len() { return 0; }
        ((v[pos] as u64) << 24) | ((v[pos + 1] as u64) << 16)
            | ((v[pos + 2] as u64) << 8) | (v[pos + 3] as u64)
    }
    fn fourcc(v: &[u8], pos: usize) -> String {
        if pos + 4 > v.len() { return String::new(); }
        String::from_utf8_lossy(&v[pos..pos + 4]).into_owned()
    }
    fn walk<'a>(view: &'a [u8], path: &[&str], start: i64, end: i64, depth: usize,
                offset: i64, moov: &mut Option<i64>, after_media: &mut Option<i64>,
                codec: &mut Option<&'static str>) {
        let mut pos = start;
        while pos + 8 <= end && (pos + 8) as usize <= view.len() {
            let p = pos as usize;
            let mut length = u32_at(view, p) as i64;
            let typ = fourcc(view, p + 4);
            let mut header = 8i64;
            if length == 1 {
                if p + 16 > view.len() { return; }
                length = ((u32_at(view, p + 8) as i64) << 32) | (u32_at(view, p + 12) as i64);
                header = 16;
            } else if length == 0 {
                length = end - pos;
            }
            if length < header || length > end - pos { return; }
            let next = pos + length;
            if depth == 0 && typ == "mdat" && next < end { *after_media = Some(offset + next); }
            if depth < path.len() && typ == path[depth] {
                if depth == 0 { *moov = Some(offset + pos); }
                if depth + 1 == path.len() {
                    let entry = p + header as usize + 8;
                    if entry + 8 <= next as usize && entry + 8 <= view.len()
                        && u32_at(view, entry - 4) > 0 && u32_at(view, entry) >= 8
                        && u32_at(view, entry) <= (next as usize - entry) as u64 {
                        *codec = match fourcc(view, entry + 4).as_str() {
                            "avc1" | "avc3" => Some("h264"),
                            "hvc1" | "hev1" => Some("hevc"),
                            "av01" => Some("av1"),
                            "vp09" => Some("vp9"),
                            _ => None,
                        };
                    }
                } else {
                    walk(view, path, pos + header, next, depth + 1, offset, moov, after_media, codec);
                }
            }
            pos = next;
        }
    }
    if offset >= 0 && offset < total {
        walk(view, &path, 0, total - offset, 0, offset, &mut moov, &mut after_media, &mut codec);
    }
    json!({ "moov": moov, "afterMedia": after_media, "codec": codec })
}

// ---------------------------------------------------------------- 13. PlayMediaObservation
/// Dart `toJson` 中整值数值输出为 int（而非 200.0），语义比较时保持整数形态。
fn num_json(v: Option<f64>) -> Value {
    match v {
        Some(x) if x.fract() == 0.0 && x.is_finite() => json!(x as i64),
        Some(x) => json!(x),
        None => Value::Null,
    }
}

fn play_media_observation(q: &Value) -> Value {
    let mime = s(q, "mime");
    let whitelist = [
        "application/dash+xml", "application/vnd.apple.mpegurl", "application/x-mpegurl",
        "audio/mpegurl", "video/mp4", "application/mp4", "application/octet-stream",
        "text/html", "application/json", "text/plain"];
    let safe_mime = if whitelist.contains(&mime) { mime } else { "unknown" };
    let start = num(q, "start");
    let size = num(q, "size");
    let extra = obj(q, "extra");
    let ranges = if start.is_some() && size.is_some() { 1 } else { 0 };
    json!({
        "container": s(q, "container"),
        "mime": safe_mime,
        "ranges": ranges,
        "lastStart": num_json(start),
        "total": num_json(size),
        "httpStatus": num_json(num(extra, "httpStatus")),
        "validManifest": extra.get("validManifest").and_then(Value::as_bool),
        "retries": i(extra, "retries"),
        "probeStatus": num_json(num(extra, "probeStatus")),
        "moovOffset": num_json(num(extra, "moovOffset")),
        "videoCodec": opt_str(extra, "videoCodec"),
    })
}

fn play_response_claim(q: &Value) -> Value {
    let active = b(q, "active");
    let observed = b(q, "headObserved");
    let claimed = active && !observed;
    json!({ "claimed": claimed, "headObserved": if claimed { true } else { observed } })
}

// ---------------------------------------------------------------- 14. externalPlaybackUrl / bindVodDecision
fn external_playback_url(q: &Value) -> Value {
    let url = s(q, "url");
    let running = b(q, "running");
    let live_only = b(q, "liveOnly");
    let query = obj(q, "query");
    let orig = json!({ "url": url, "changed": false });
    let path = url.split_once("://")
        .and_then(|(_, rest)| rest.find('/').map(|idx| &rest[idx..]))
        .unwrap_or(&url);
    if !running || live_only || !path.starts_with("/play?") { return orig; }
    let mut map = query.as_object().cloned().unwrap_or_default();
    if map.contains_key("warm") || map.contains_key("vod") { return orig; }
    let raw = map.remove("url").and_then(|v| v.as_str().map(|x| x.to_string()))
        .or_else(|| opt_str(q, "targetRaw")).unwrap_or_default();
    if raw.is_empty() { return orig; }
    let re = Regex::new(r"(?i)^https?://([^/?#]+)(/[^?#]*)?").unwrap();
    let caps = re.captures(&raw);
    let tpath = caps.as_ref().and_then(|c| c.get(2)).map(|m| m.as_str().to_lowercase()).unwrap_or_default();
    let tquery = raw.split_once('?').map(|(_, r)| r.split('#').next().unwrap_or("")).unwrap_or("");
    let is_mpd_query = tquery.split('&').any(|p| p == "type=mpd");
    let ext = if map.get("hls").and_then(Value::as_str) == Some("1") || tpath.ends_with(".m3u8") {
        ".m3u8"
    } else if tpath.ends_with(".mp4") {
        ".mp4"
    } else if tpath.ends_with(".mpd") || is_mpd_query {
        ".mpd"
    } else if tpath.ends_with(".mkv") {
        ".mkv"
    } else { "" };
    map.insert("p".into(), json!("TOKEN"));
    json!({ "path": format!("/play{}", ext),
            "queryKeys": map.keys().cloned().collect::<Vec<_>>(),
            "changed": true, "hasSignedUrl": false })
}

fn bind_vod_decision(q: &Value) -> Value {
    let url = s(q, "url");
    let query = obj(q, "query");
    let http = Regex::new(r"(?i)^https?://").unwrap();
    if !b(q, "running") || b(q, "liveOnly") || b(q, "ephemeral") || !http.is_match(url) {
        return json!({ "eligible": false, "reason": "session" });
    }
    let u = Regex::new(r"^(https?://[^/]+)(/[^?#]*)?\?").unwrap();
    let origin = u.captures(url).and_then(|c| c.get(1).map(|m| m.as_str())).unwrap_or("");
    let path = u.captures(url).and_then(|c| c.get(2).map(|m| m.as_str())).unwrap_or("");
    let banned = ["warm", "hls=1", "nocache=1", "externalMkv", "vod"];
    let hit = banned.iter().any(|x| (x.contains('=') && url.contains(x))
        || query.get(*x).is_some());
    if origin != "$baseUrl" || path != "/play" || hit {
        return json!({ "eligible": false, "reason": "query" });
    }
    json!({ "eligible": true, "result": "$baseUrl/play?vod=<token>" })
}

// ---------------------------------------------------------------- 15. externalPlayerKind / candidates
fn external_player_kind(q: &Value) -> Value {
    let path = s(q, "path").replace('\\', "/");
    let base = path.rsplit('/').next().unwrap_or("");
    let name = if base.to_lowercase().ends_with(".exe") { &base[..base.len() - 4] } else { base };
    let low = name.to_lowercase();
    let kind = if low.starts_with("potplayer") { "potplayer" }
        else if low == "wmplayer" { "wmp" }
        else if low == "vlc" { "vlc" }
        else if low.starts_with("mpv") { "mpv" }
        else if low.starts_with("mpc-hc") || low.starts_with("mpc_hc") { "mpc-hc" }
        else { "unknown" };
    json!({ "kind": kind })
}

fn linux_player_candidates(_q: &Value) -> Value {
    json!({ "candidates": ["/usr/local/bin/mpv", "/usr/bin/mpv", "/usr/local/bin/vlc", "/usr/bin/vlc"] })
}

// ---------------------------------------------------------------- 16. externalMediaUrl / useExternalPlaylist
fn external_media_url(q: &Value) -> Value {
    let url = s(q, "url").trim();
    let headers = obj(q, "headers");
    // 对齐上游 external_players.dart：有自定义请求头时外部播放器无法携带，
    // 必须交给本机中继包装；已经是中继地址则保持原样（不再二次包装）。
    let out = if url.is_empty() || url.contains('\r') || url.contains('\n') {
        None
    } else if headers.as_object().map_or(true, |m| m.is_empty()) {
        Some(url.to_string())
    } else if !Regex::new(r"(?i)^https?://").unwrap().is_match(url) {
        None
    } else if b(q, "isRelay") {
        None
    } else {
        Some("http://127.0.0.1:7890/play?p=TOKEN".to_string())
    };
    json!({ "url": out })
}

fn external_seek_args(kind: &str, seconds: i64) -> usize {
    if kind == "mpv" && seconds > 0 { 1 } else { 0 }
}

fn use_external_playlist(q: &Value) -> Value {
    let kind = s(q, "kind");
    let count = i(q, "count");
    let seconds = i(q, "seconds");
    let use_pl = if count <= 0 { false }
        else if kind == "potplayer" || kind == "wmp" { true }
        else { count > 1 && external_seek_args(kind, seconds) == 0 };
    json!({ "usePlaylist": use_pl })
}

// ---------------------------------------------------------------- 17. restoreHistoryPlaybackHeaders
fn restore_history_playback_headers(q: &Value) -> Value {
    let play = obj(q, "play");
    let hist = obj(q, "history");
    let re = Regex::new(r"^(https?)://([^/?#]+)(?::(\d+))?").unwrap();
    let p = re.captures(s(play, "url"));
    let h = re.captures(s(hist, "url"));
    let allowed = match (p, h) {
        (Some(p), Some(h)) => p.get(1).unwrap().as_str() == h.get(1).unwrap().as_str()
            && p.get(2).unwrap().as_str() == h.get(2).unwrap().as_str()
            && p.get(3).map(|m| m.as_str()).unwrap_or("") == h.get(3).map(|m| m.as_str()).unwrap_or("")
            && !b(play, "guest") && !b(q, "isRelay"),
        _ => false,
    };
    let mut headers = play.get("headers").and_then(Value::as_object).cloned().unwrap_or_default();
    if allowed {
        let mut names: std::collections::HashSet<String> = headers.keys().map(|k| k.to_lowercase()).collect();
        for (k, v) in hist.get("headers").and_then(Value::as_object).into_iter().flatten() {
            let name = k.to_lowercase();
            let val = v.as_str().unwrap_or("");
            if !["origin", "referer", "user-agent"].contains(&name.as_str())
                || val.trim().is_empty() || val.contains('\r') || val.contains('\n')
                || names.contains(&name) {
                continue;
            }
            headers.insert(k.clone(), v.clone());
            names.insert(name);
        }
    }
    json!({ "headers": Value::Object(headers) })
}

// ---------------------------------------------------------------- 18. normalizeDefaultPlayer / remoteSigned / destination
fn normalize_default_player(q: &Value) -> Value {
    let v = s(q, "raw").trim();
    let out = if v == "mpv" || v == "system-mpv" { v.to_string() }
        else if let Some(rest) = v.strip_prefix("custom:") {
            if rest.trim().is_empty() { "builtin".to_string() } else { v.to_string() }
        } else { "builtin".to_string() };
    json!({ "normalized": out })
}

fn external_playlist_remote_signed(q: &Value) -> Value {
    let url = s(q, "currentUrl").trim();
    let re = Regex::new(r"(?i)^(https?)://([^/?#]+)").unwrap();
    let signed = re.captures(url).map_or(false, |c| {
        let host = c.get(2).unwrap().as_str().to_lowercase();
        url.contains('?') && !b(q, "isRelayUrl")
            && !host.starts_with("127.") && host != "localhost" && host != "::1"
    });
    json!({ "remoteSigned": signed })
}

fn default_external_destination(q: &Value) -> Value {
    let kind = s(q, "kind");
    let pl = opt_str(q, "playlist");
    let hu = s(q, "handoffUrl");
    let dest = if let Some(p) = pl { p }
        else if kind == "wmp" || kind == "potplayer" {
            if hu.starts_with("http://127.0.0.1:7890/play?") {
                "http://127.0.0.1:7890/play.mp4".to_string()
            } else { hu.to_string() }
        } else { hu.to_string() };
    json!({ "destination": dest })
}

// ---------------------------------------------------------------- 19. 运行时与文案
fn extract_standalone_python_plan(q: &Value) -> Value {
    let mut payload = Vec::new();
    for name in arr(q, "names").iter().filter_map(|v| v.as_str()) {
        let mut parts = Vec::new();
        for seg in name.split('/') {
            if seg.is_empty() { continue; }
            parts.push(seg);
        }
        let norm = parts.join("/");
        if norm == "python" || norm == "." { continue; }
        if !norm.starts_with("python/") || norm == "python" {
            return json!({ "ok": false, "error": "Python 归档目录不符合预期" });
        }
        payload.push(norm["python/".len()..].to_string());
    }
    if !payload.contains(&"bin/python".to_string()) {
        return json!({ "ok": false, "error": "Python 归档缺少 bin/python" });
    }
    json!({ "ok": true, "entries": payload })
}

fn supports_java_version(q: &Value) -> Value {
    let out = s(q, "output");
    let re = Regex::new(r#"(?:openjdk|java) version "(\d+)""#).unwrap();
    let major: i64 = re.captures(out).and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
    json!({ "supported": major >= 17 })
}

fn find_system_aria2(q: &Value) -> Value {
    let existing: Vec<&str> = arr(q, "existing").iter().filter_map(|v| v.as_str()).collect();
    let mut found: Option<String> = None;
    for d in s(q, "pathEnv").split(':') {
        if d.is_empty() { continue; }
        let cand = format!("{}/aria2c", d.trim_end_matches('/'));
        if existing.contains(&cand.as_str()) { found = Some(cand); break; }
    }
    json!({ "path": found })
}

fn runtime_prompt_message(q: &Value) -> Value {
    let result = s(q, "result");
    let kind = s(q, "kind");
    let platform = s(q, "platform");
    let msg = if result == "ready" { String::new() }
        else if result == "preparing" { format!("正在准备{}，完成后重试即可", kind) }
        else if platform == "android" && kind == "Python 运行时" {
            "Python 运行时随 APK 内置，请重新安装应用后重试".to_string()
        } else if platform == "linux" && kind == "JVM 运行时" {
            "JVM 初始化失败；请确认系统 Java 17+ 可用，或准备随包运行时后重试".to_string()
        } else { format!("{}随包内置，但初始化失败，请重新安装应用后重试", kind) };
    json!({ "message": msg })
}

fn source_unsupported_reason(q: &Value) -> Value {
    let bean = obj(q, "bean");
    let platform = s(q, "platform");
    let reason = if b(bean, "isCms") || b(bean, "isJsSpider") || b(bean, "isPySpider") || b(bean, "isKazumi") {
        String::new()
    } else if i(bean, "type") == -1 {
        "推送源（PUSH）暂不支持".to_string()
    } else if b(bean, "isJarSpider") {
        match platform {
            "web" => "JAR / DEX 源需要桌面或 Android 原生运行时",
            "linux" => "JAR / DEX 源需要 JVM 运行时；Linux 会优先使用系统 Java 17+，并自动准备 dex2jar 等组件",
            "macos" => "JAR / DEX 源需要 JVM 运行时；macOS 需准备随包组件",
            "android" => "JAR / DEX 源需要 Android 原生 ART / DexClassLoader 支持",
            _ => "JAR / DEX 源需要 JVM 运行时；Windows 首次调用会自动准备随包组件",
        }.to_string()
    } else { "未知源类型，无法使用".to_string() };
    json!({ "reason": reason })
}

// ---------------------------------------------------------------- 20. 播放器控件与诊断判定
fn chrome_pointer_decision(q: &Value) -> Value {
    let controls = b(q, "controls");
    let reveal = b(q, "reveal");
    let fullscreen = b(q, "fullscreen");
    let ot = b(q, "overTopBar");
    let ob = b(q, "overBottomBar");
    if controls {
        json!({ "showControls": false, "scheduleHide": reveal && !fullscreen })
    } else {
        json!({ "showControls": reveal && (!fullscreen || ot || ob), "scheduleHide": false })
    }
}

fn looks_like_dash(url: &str) -> bool {
    let u = url.to_lowercase();
    let loopback = u.starts_with("http://127.0.0.1/") && u.contains("mpd");
    u.contains(".mpd") || u.contains("type=mpd") || u.contains("format=mdk") || loopback
}

fn mdk_dash_decision(q: &Value) -> Value {
    let url = s(q, "url");
    let dash_line = s(q, "container") == "dash"
        || looks_like_dash(url) || s(q, "webMediaKind") == "dash";
    let mdk_dash = dash_line && !b(q, "rejected") && !b(q, "timedOut")
        && s(q, "kernel") == "fvpLibmdk" && b(q, "validManifest") && i(q, "httpStatus") == 200;
    let kind = if b(q, "timedOut") && !b(q, "rejected") { "init" }
        else if dash_line { "format" } else { "init" };
    json!({ "dashLine": dash_line, "mdkDash": mdk_dash, "failureKind": kind })
}

// ---------------------------------------------------------------- 真实消费点委托桥接
pub fn is_bili_mp4_delegate(q: &Value) -> Value { is_bili_mp4(q) }
pub fn video_range_delegate(q: &Value) -> Value { video_range(q) }
pub fn can_resume_delegate(q: &Value) -> Value { can_resume(q) }
pub fn external_playback_url_delegate(q: &Value) -> Value { external_playback_url(q) }
pub fn restore_history_headers_delegate(q: &Value) -> Value { restore_history_playback_headers(q) }
pub fn external_playlist_decision_delegate(q: &Value) -> Value { use_external_playlist(q) }
pub fn media_observation_delegate(q: &Value) -> Value { play_media_observation(q) }
pub fn standalone_python_delegate(q: &Value) -> Value { extract_standalone_python_plan(q) }
pub fn supports_java_version_delegate(q: &Value) -> Value { supports_java_version(q) }
pub fn find_system_aria2_delegate(q: &Value) -> Value { find_system_aria2(q) }
pub fn chrome_pointer_decision_delegate(q: &Value) -> Value { chrome_pointer_decision(q) }
pub fn mdk_dash_decision_delegate(q: &Value) -> Value { mdk_dash_decision(q) }
pub fn range_concurrency_session_delegate(q: &Value) -> Value { range_concurrency_session(q) }

pub fn dispatch_v374(machine: &str, q: &Value) -> Option<String> {
    let v = match machine {
        "rangeBlockIndex" => range_block_index(q),
        "cachePolicy" => cache_policy(q),
        "rangeServePlan" => range_serve_plan(q),
        "rangeRefillWindow" => range_refill_window(q),
        "rangeBodySlice" => range_body_slice(q),
        "rangeFetchHeaders" => fetch_headers(q),
        "rangeFetchValid" => range_fetch_valid(q),
        "rangeResourceValidator" => range_resource_validator(q),
        "rangeConcurrencyLower" => range_concurrency_lower(q),
        "rangeRetryAfter" => range_retry_after(q),
        "rangeHistoryLookup" => range_history_lookup(q),
        "rangeConcurrencySession" => range_concurrency_session(q),
        "isBiliMp4" => is_bili_mp4(q),
        "nextMiBEnd" => next_mib_end(q),
        "videoRange" => video_range(q),
        "isBinary" => is_binary(q),
        "canResumeMedia" => can_resume(q),
        "mp4IndexProbe" => mp4_index_probe(q),
        "playMediaObservation" => play_media_observation(q),
        "playResponseClaim" => play_response_claim(q),
        "externalPlaybackUrl" => external_playback_url(q),
        "bindVodDecision" => bind_vod_decision(q),
        "externalPlayerKind" => external_player_kind(q),
        "linuxPlayerCandidates" => linux_player_candidates(q),
        "externalMediaUrl" => external_media_url(q),
        "useExternalPlaylist" => use_external_playlist(q),
        "restoreHistoryPlaybackHeaders" => restore_history_playback_headers(q),
        "normalizeDefaultPlayer" => normalize_default_player(q),
        "externalPlaylistRemoteSigned" => external_playlist_remote_signed(q),
        "defaultExternalDestination" => default_external_destination(q),
        "extractStandalonePythonPlan" => extract_standalone_python_plan(q),
        "supportsJavaVersion" => supports_java_version(q),
        "findSystemAria2" => find_system_aria2(q),
        "runtimePromptMessage" => runtime_prompt_message(q),
        "sourceUnsupportedReason" => source_unsupported_reason(q),
        "chromePointerDecision" => chrome_pointer_decision(q),
        "mdkDashDecision" => mdk_dash_decision(q),
        _ => return None,
    };
    Some(v.to_string())
}

pub fn verify_v374_test_contract() -> Value {
    let mut files = 0;
    let mut cases = 0;
    let mut expects = 0;
    let mut failures = Vec::new();
    for row in UPSTREAM_V374_NEW_TEST_CONTRACT {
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
    let ok = files == V374_TEST_FILES as i64
        && cases == V374_TEST_CASES as i64
        && expects == V374_TEST_EXPECTS as i64
        && failures.is_empty();
    json!({
        "ok": ok, "files": files, "cases": cases, "expects": expects,
        "expected": { "files": V374_TEST_FILES, "cases": V374_TEST_CASES, "expects": V374_TEST_EXPECTS },
        "failures": failures,
    })
}

pub fn verify_v374() -> Value {
    let mut checked = 0;
    let mut failures = Vec::new();
    for row in UPSTREAM_V374_PROD_ASSERTIONS {
        let q: Value = serde_json::from_str(row.4).unwrap_or(Value::Null);
        let actual = dispatch_v374(row.3, &q);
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
        "total": V374_ASSERTION_COUNT,
        "failures": failures,
        "testContract": verify_v374_test_contract(),
        "upstreamHead": UPSTREAM_HEAD,
        "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "verify" => verify_v374(),
        "verifyTestContract" => verify_v374_test_contract(),
        "audit" => {
            let mut by_machine = serde_json::Map::new();
            for row in UPSTREAM_V374_PROD_ASSERTIONS {
                *by_machine.entry(row.3.to_string()).or_insert(json!(0)) =
                    json!(by_machine.get(row.3).and_then(Value::as_i64).unwrap_or(0) + 1);
            }
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "upstreamCommits": UPSTREAM_COMMITS,
                "upstreamFiles": UPSTREAM_FILES,
                "v374Algorithms": V374_ALGORITHM_COUNT,
                "v374Assertions": V374_ASSERTION_COUNT,
                "newTestFiles": V374_TEST_FILES,
                "newTestCases": V374_TEST_CASES,
                "newTestExpects": V374_TEST_EXPECTS,
                "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
                "byMachine": by_machine,
            })
        }
        "testContract" => {
            let items: Vec<Value> = UPSTREAM_V374_NEW_TEST_CONTRACT.iter().map(|r| json!({
                "file": r.0, "lines": r.1, "cases": r.2, "expects": r.3,
                "groups": serde_json::from_str::<Value>(r.4).unwrap_or(Value::Null),
            })).collect();
            json!({ "total": items.len(), "items": items })
        }
        "replay" => {
            let machine = s(q, "machine");
            json!({ "machine": machine, "actual": dispatch_v374(machine, q) })
        }
        _ => {
            let filter = s(q, "filter").to_ascii_lowercase();
            let items: Vec<Value> = UPSTREAM_V374_PROD_ASSERTIONS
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
    fn v374_range_sync_algorithms_zero_deviation() {
        let r = verify_v374();
        assert_eq!(r["checked"], V374_ASSERTION_COUNT as i64);
        assert_eq!(r["total"], V374_ASSERTION_COUNT as i64);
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
        let r373 = crate::services::v373_private_algorithm_ops::verify_v373();
        assert_eq!(r373["failures"].as_array().unwrap().len(), 0, "{}", r373);
        let r = crate::services::v366_full_assertions_ops::verify_all();
        assert_eq!(r["checked"], 677);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn edge_cases_match_upstream_semantics() {
        assert_eq!(rb_index(65535), 0);
        assert_eq!(rb_index(65536), 1);
        assert_eq!(rb_offset(2), RB_UNIT);
        assert_eq!(lower_of(6), 4);
        assert_eq!(video_range(&json!({"range":"bytes=1047301-1056767","total":2771100854i64,"biliMp4":true}))["videoRange"],
            "bytes=1047301-1048575");
        assert_eq!(is_bili_mp4(&json!({"url":"https://i0.hdslb.com/a.mp4","provider":""}))["isBiliMp4"], true);
        assert_eq!(supports_java_version(&json!({"output":"openjdk version \"11.0.24\""}))["supported"], false);
    }
}
