//! v3.72 上游 17c20b07c0c2 余量确定性算法 1:1 落地。
//! 覆盖本机 MKV/MP4 续拼短片校验与单次回退重试、分段视频与代理头改写、
//! 播放目标查询与缓存判定、JVM 路由回退、僵尸播放地址状态机、Win32 可见窗口谓词、
//! MPV 启动失败文案、Windows/macOS 更新资产挑选、运行时资产名、首页筛选计数、
//! 家庭可见性、默认播放器回退文案与 Windows Job 收养判定。
//! 上游 677/677 在线断言与 v3.67 - v3.71 生产算法断言持续在线 0 偏差。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "17c20b07c0c2";
pub const N_PROD_FUNCTIONS: usize = 963;
pub const V372_UPGRADED_COUNT: usize = 17;
pub const V372_ASSERTION_COUNT: usize = 111;

// (file, line, fn, machine, input_json, expected_json)
pub const UPSTREAM_V372_PROD_ASSERTIONS:
    &[(&str, i64, &str, &str, &str, &str)] = &[
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-2097151/3623997212\",\"contentLength\":1048576,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "true"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":200,\"contentRange\":\"bytes 1048576-2097151/3623997212\",\"contentLength\":1048576,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-2097151/3623997212\",\"contentLength\":1048576,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "true"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-1572863/3623997212\",\"contentLength\":524288,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":false,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-1572863/3623997212\",\"contentLength\":524288,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":false,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-2097151/3623997212\",\"contentLength\":1048576,\"first\":1048575,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-2097151/3623997212\",\"contentLength\":1048576,\"first\":1048576,\"last\":2097150,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-2097151/100\",\"contentLength\":1048576,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-2097151/3623997212\",\"contentLength\":100,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-2097151/3623997212\",\"contentLength\":1048576,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"gzip\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-2097151/3623997212\",\"contentLength\":1048576,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"text/html\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-2097151/3623997212\",\"contentLength\":1048576,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":true,\"privateTarget\":true,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-2097151/3623997212\",\"contentLength\":1048576,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\",\"finalUrl\":\"https://cdn.example.net/other.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-2097151/3623997212\",\"contentLength\":1048576,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-2\\\"\",\"modified\":\"\",\"respModified\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 418, "_openNextVideoPiece", "relayValidateMkvPiece", "{\"status\":206,\"contentRange\":\"bytes 1048576-2097151/3623997212\",\"contentLength\":1048576,\"first\":1048576,\"last\":2097151,\"total\":3623997212,\"joined\":true,\"proxyVideo\":true,\"encoding\":\"identity\",\"contentType\":\"application/x-matroska\",\"guardPrivate\":false,\"privateTarget\":false,\"validator\":\"\\\"etag-1\\\"\",\"finalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"expectedFinalUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"etag\":\"\\\"etag-1\\\"\",\"respEtag\":\"\\\"etag-1\\\"\",\"modified\":\"Mon, 01 Jan 2026 00:00:00 GMT\",\"respModified\":\"Tue, 02 Jan 2026 00:00:00 GMT\"}", "false"),
    ("services/relay/local_relay_io.dart", 1101, "_handlePlay", "relayRetryReason", "{\"clamped\":\"bytes=100-\",\"range\":\"bytes=100-\",\"status\":206,\"contentRange\":\"bytes 100-199/1000\",\"contentLength\":100,\"externalMkv\":false,\"encoding\":\"\",\"contentType\":\"application/x-matroska\"}", "null"),
    ("services/relay/local_relay_io.dart", 1101, "_handlePlay", "relayRetryReason", "{\"clamped\":\"bytes=100-199\",\"range\":\"bytes=100-\",\"status\":416,\"contentRange\":\"bytes 100-199/1000\",\"contentLength\":100,\"externalMkv\":false,\"encoding\":\"\",\"contentType\":\"application/x-matroska\"}", "\"416\""),
    ("services/relay/local_relay_io.dart", 1101, "_handlePlay", "relayRetryReason", "{\"clamped\":\"bytes=100-199\",\"range\":\"bytes=100-\",\"status\":206,\"contentRange\":\"bytes 0-99/3623997212\",\"contentLength\":100,\"externalMkv\":false,\"encoding\":\"\",\"contentType\":\"application/x-matroska\"}", "\"区间不匹配\""),
    ("services/relay/local_relay_io.dart", 1101, "_handlePlay", "relayRetryReason", "{\"clamped\":\"bytes=100-199\",\"range\":\"bytes=100-\",\"status\":200,\"contentRange\":\"bytes 100-199/1000\",\"contentLength\":100,\"externalMkv\":false,\"encoding\":\"\",\"contentType\":\"application/x-matroska\"}", "\"区间不匹配\""),
    ("services/relay/local_relay_io.dart", 1101, "_handlePlay", "relayRetryReason", "{\"clamped\":\"bytes=0-99\",\"range\":\"bytes=0-\",\"status\":200,\"contentRange\":\"bytes 100-199/1000\",\"contentLength\":100,\"externalMkv\":false,\"encoding\":\"\",\"contentType\":\"application/x-matroska\"}", "null"),
    ("services/relay/local_relay_io.dart", 1101, "_handlePlay", "relayRetryReason", "{\"clamped\":\"bytes=3623997172-3623997211\",\"range\":null,\"status\":206,\"contentRange\":\"bytes 3623997172-3623997211/3623997212\",\"contentLength\":-1,\"externalMkv\":true,\"encoding\":\"chunked\",\"contentType\":\"application/x-matroska\"}", "\"分段无法续拼\""),
    ("services/relay/local_relay_io.dart", 1101, "_handlePlay", "relayRetryReason", "{\"clamped\":\"bytes=3623997172-3623997211\",\"range\":\"bytes=3623997172-\",\"status\":206,\"contentRange\":\"bytes 3623997172-3623997211/3623997212\",\"contentLength\":40,\"externalMkv\":true,\"encoding\":\"\",\"contentType\":\"application/x-matroska\"}", "null"),
    ("services/relay/local_relay_io.dart", 1101, "_handlePlay", "relayRetryReason", "{\"clamped\":\"bytes=100-199\",\"range\":\"bytes=100-\",\"status\":206,\"contentRange\":\"bytes 100-199/1000\",\"contentLength\":-1,\"externalMkv\":false,\"encoding\":\"chunked\",\"contentType\":\"application/x-matroska\"}", "null"),
    ("services/relay/local_relay_io.dart", 967, "_handlePlay", "relaySegmentedVideo", "{\"target\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"externalMkv\":\"1\",\"method\":\"GET\",\"hls\":\"\",\"ifRange\":false,\"biliLink\":false}", "{\"externalMkv\":true,\"proxyVideo\":true,\"biliMp4\":false,\"segmentedVideo\":true}"),
    ("services/relay/local_relay_io.dart", 967, "_handlePlay", "relaySegmentedVideo", "{\"target\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"externalMkv\":\"\",\"method\":\"GET\",\"hls\":\"\",\"ifRange\":false,\"biliLink\":false}", "{\"externalMkv\":false,\"proxyVideo\":false,\"biliMp4\":false,\"segmentedVideo\":false}"),
    ("services/relay/local_relay_io.dart", 967, "_handlePlay", "relaySegmentedVideo", "{\"target\":\"http://127.0.0.1:6677/proxy/play/show/E17.mp4\",\"externalMkv\":\"\",\"method\":\"GET\",\"hls\":\"\",\"ifRange\":false,\"biliLink\":false}", "{\"externalMkv\":false,\"proxyVideo\":true,\"biliMp4\":false,\"segmentedVideo\":true}"),
    ("services/relay/local_relay_io.dart", 967, "_handlePlay", "relaySegmentedVideo", "{\"target\":\"http://127.0.0.1:6677/proxy/play/show/E17.mp4\",\"externalMkv\":\"\",\"method\":\"HEAD\",\"hls\":\"\",\"ifRange\":false,\"biliLink\":false}", "{\"externalMkv\":false,\"proxyVideo\":true,\"biliMp4\":false,\"segmentedVideo\":false}"),
    ("services/relay/local_relay_io.dart", 967, "_handlePlay", "relaySegmentedVideo", "{\"target\":\"http://127.0.0.1:6677/proxy/play/show/E17.mp4\",\"externalMkv\":\"\",\"method\":\"GET\",\"hls\":\"1\",\"ifRange\":false,\"biliLink\":false}", "{\"externalMkv\":false,\"proxyVideo\":true,\"biliMp4\":false,\"segmentedVideo\":false}"),
    ("services/relay/local_relay_io.dart", 967, "_handlePlay", "relaySegmentedVideo", "{\"target\":\"http://127.0.0.1:6677/proxy/play/show/E17.mp4\",\"externalMkv\":\"\",\"method\":\"GET\",\"hls\":\"\",\"ifRange\":true,\"biliLink\":false}", "{\"externalMkv\":false,\"proxyVideo\":true,\"biliMp4\":false,\"segmentedVideo\":false}"),
    ("services/relay/local_relay_io.dart", 967, "_handlePlay", "relaySegmentedVideo", "{\"target\":\"https://upos-sz-mirrorcos.bilivideo.com/upgcxcode/1.mp4\",\"externalMkv\":\"\",\"method\":\"GET\",\"hls\":\"\",\"ifRange\":false,\"biliLink\":true}", "{\"externalMkv\":false,\"proxyVideo\":false,\"biliMp4\":true,\"segmentedVideo\":true}"),
    ("services/relay/local_relay_io.dart", 967, "_handlePlay", "relaySegmentedVideo", "{\"target\":\"https://upos-sz-mirrorcos.bilivideo.com/upgcxcode/1.m4s\",\"externalMkv\":\"\",\"method\":\"GET\",\"hls\":\"\",\"ifRange\":false,\"biliLink\":true}", "{\"externalMkv\":false,\"proxyVideo\":false,\"biliMp4\":false,\"segmentedVideo\":false}"),
    ("services/relay/local_relay_io.dart", 979, "_handlePlay", "relayProxyVideoHeaders", "{\"headers\":{\"Range\":\"bytes=0-\",\"If-Range\":\"\\\"old\\\"\",\"X-Player-Test\":\"keep\"},\"ifRange\":\"\\\"new\\\"\"}", "{\"If-Range\":\"\\\"new\\\"\",\"X-Player-Test\":\"keep\",\"Accept-Encoding\":\"identity\"}"),
    ("services/relay/local_relay_io.dart", 979, "_handlePlay", "relayProxyVideoHeaders", "{\"headers\":{\"range\":\"bytes=999-\",\"if-range\":\"\\\"old\\\"\",\"Authorization\":\"Bearer t\"},\"ifRange\":null}", "{\"Authorization\":\"Bearer t\",\"Accept-Encoding\":\"identity\"}"),
    ("services/relay/local_relay_io.dart", 979, "_handlePlay", "relayProxyVideoHeaders", "{\"headers\":{\"Accept-Encoding\":\"gzip\",\"Cookie\":\"a=b\"},\"ifRange\":\"\\\"v1\\\"\"}", "{\"Cookie\":\"a=b\",\"If-Range\":\"\\\"v1\\\"\",\"Accept-Encoding\":\"identity\"}"),
    ("services/relay/local_relay_io.dart", 859, "_handlePlay", "relayPlayTargetQuery", "{\"guardPrivate\":false,\"query\":{\"url\":\"https://cdn.example.com/a.mp4\"},\"playTargets\":{},\"requestedUri\":\"\",\"jvm\":null}", "{\"status\":200,\"target\":\"https://cdn.example.com/a.mp4\",\"sessionUrl\":\"https://cdn.example.com/a.mp4\",\"externalMkv\":false,\"proxyVideo\":false,\"guest\":false,\"provider\":\"\",\"headersSource\":\"query\"}"),
    ("services/relay/local_relay_io.dart", 859, "_handlePlay", "relayPlayTargetQuery", "{\"guardPrivate\":false,\"query\":{\"u\":\"  https://cdn.example.com/b.mkv  \",\"ck\":\" quark \",\"externalMkv\":\"1\"},\"playTargets\":{},\"requestedUri\":\"\",\"jvm\":null}", "{\"status\":200,\"target\":\"https://cdn.example.com/b.mkv\",\"sessionUrl\":\"https://cdn.example.com/b.mkv\",\"externalMkv\":false,\"proxyVideo\":false,\"guest\":false,\"provider\":\"quark\",\"headersSource\":\"query\"}"),
    ("services/relay/local_relay_io.dart", 859, "_handlePlay", "relayPlayTargetQuery", "{\"guardPrivate\":false,\"query\":{\"url\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"externalMkv\":\"1\",\"ck\":\"baidu\"},\"playTargets\":{},\"requestedUri\":\"\",\"jvm\":null}", "{\"status\":200,\"target\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"sessionUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"externalMkv\":true,\"proxyVideo\":true,\"guest\":false,\"provider\":\"baidu\",\"headersSource\":\"query\"}"),
    ("services/relay/local_relay_io.dart", 859, "_handlePlay", "relayPlayTargetQuery", "{\"guardPrivate\":false,\"query\":{\"url\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"ng\":\"1\",\"ck\":\"baidu\",\"externalMkv\":\"1\"},\"playTargets\":{},\"requestedUri\":\"\",\"jvm\":null}", "{\"status\":200,\"target\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"sessionUrl\":\"http://127.0.0.1:6677/proxy/play/show/E17.mkv\",\"externalMkv\":true,\"proxyVideo\":true,\"guest\":true,\"provider\":\"\",\"headersSource\":\"query\"}"),
    ("services/relay/local_relay_io.dart", 859, "_handlePlay", "relayPlayTargetQuery", "{\"guardPrivate\":false,\"query\":{\"ck\":\"uc\"},\"playTargets\":{},\"requestedUri\":\"http://127.0.0.1:9978/proxy/play?url=x\",\"jvm\":{\"target\":\"http://127.0.0.1:19972/proxy?do=play\",\"headers\":{\"Cookie\":\"jvm=1\"}}}", "{\"status\":200,\"target\":\"http://127.0.0.1:19972/proxy?do=play\",\"sessionUrl\":\"http://127.0.0.1:9978/proxy/play?url=x\",\"externalMkv\":false,\"proxyVideo\":false,\"guest\":false,\"provider\":\"uc\",\"headersSource\":\"jvm\"}"),
    ("services/relay/local_relay_io.dart", 859, "_handlePlay", "relayPlayTargetQuery", "{\"guardPrivate\":false,\"query\":{\"p\":\"tok-1\"},\"playTargets\":{\"tok-1\":\"https://cdn.example.com/c.mp4\"},\"requestedUri\":\"\",\"jvm\":null}", "{\"status\":200,\"target\":\"https://cdn.example.com/c.mp4\",\"sessionUrl\":\"https://cdn.example.com/c.mp4\",\"externalMkv\":false,\"proxyVideo\":false,\"guest\":false,\"provider\":\"\",\"headersSource\":\"query\"}"),
    ("services/relay/local_relay_io.dart", 859, "_handlePlay", "relayPlayTargetQuery", "{\"guardPrivate\":false,\"query\":{},\"playTargets\":{},\"requestedUri\":\"\",\"jvm\":null}", "{\"status\":400,\"message\":\"缺少 url\"}"),
    ("services/relay/local_relay_io.dart", 859, "_handlePlay", "relayPlayTargetQuery", "{\"guardPrivate\":false,\"query\":{\"url\":\"ftp://cdn.example.com/a.mp4\"},\"playTargets\":{},\"requestedUri\":\"\",\"jvm\":null}", "{\"status\":400,\"message\":\"只支持 http(s) 播放地址\"}"),
    ("services/relay/local_relay_io.dart", 859, "_handlePlay", "relayPlayTargetQuery", "{\"guardPrivate\":true,\"query\":{\"url\":\"http://192.168.1.10/a.mp4\"},\"playTargets\":{},\"requestedUri\":\"\",\"jvm\":null}", "{\"status\":403,\"message\":\"禁止访问本机/内网地址\"}"),
    ("services/relay/local_relay_io.dart", 859, "_handlePlay", "relayPlayTargetQuery", "{\"guardPrivate\":false,\"query\":{\"url\":\"http://192.168.1.10/a.mp4\"},\"playTargets\":{},\"requestedUri\":\"\",\"jvm\":null}", "{\"status\":200,\"target\":\"http://192.168.1.10/a.mp4\",\"sessionUrl\":\"http://192.168.1.10/a.mp4\",\"externalMkv\":false,\"proxyVideo\":false,\"guest\":false,\"provider\":\"\",\"headersSource\":\"query\"}"),
    ("services/relay/local_relay_io.dart", 991, "_handlePlay", "relayCacheDecision", "{\"cacheEnabled\":true,\"guardPrivate\":false,\"method\":\"GET\",\"ifRange\":false,\"nocache\":\"\",\"hls\":\"\",\"target\":\"https://cdn.example.com/a.mp4\"}", "true"),
    ("services/relay/local_relay_io.dart", 991, "_handlePlay", "relayCacheDecision", "{\"cacheEnabled\":false,\"guardPrivate\":false,\"method\":\"GET\",\"ifRange\":false,\"nocache\":\"\",\"hls\":\"\",\"target\":\"https://cdn.example.com/a.mp4\"}", "false"),
    ("services/relay/local_relay_io.dart", 991, "_handlePlay", "relayCacheDecision", "{\"cacheEnabled\":true,\"guardPrivate\":true,\"method\":\"GET\",\"ifRange\":false,\"nocache\":\"\",\"hls\":\"\",\"target\":\"https://cdn.example.com/a.mp4\"}", "false"),
    ("services/relay/local_relay_io.dart", 991, "_handlePlay", "relayCacheDecision", "{\"cacheEnabled\":true,\"guardPrivate\":false,\"method\":\"HEAD\",\"ifRange\":false,\"nocache\":\"\",\"hls\":\"\",\"target\":\"https://cdn.example.com/a.mp4\"}", "false"),
    ("services/relay/local_relay_io.dart", 991, "_handlePlay", "relayCacheDecision", "{\"cacheEnabled\":true,\"guardPrivate\":false,\"method\":\"GET\",\"ifRange\":true,\"nocache\":\"\",\"hls\":\"\",\"target\":\"https://cdn.example.com/a.mp4\"}", "false"),
    ("services/relay/local_relay_io.dart", 991, "_handlePlay", "relayCacheDecision", "{\"cacheEnabled\":true,\"guardPrivate\":false,\"method\":\"GET\",\"ifRange\":false,\"nocache\":\"1\",\"hls\":\"\",\"target\":\"https://cdn.example.com/a.mp4\"}", "false"),
    ("services/relay/local_relay_io.dart", 991, "_handlePlay", "relayCacheDecision", "{\"cacheEnabled\":true,\"guardPrivate\":false,\"method\":\"GET\",\"ifRange\":false,\"nocache\":\"\",\"hls\":\"1\",\"target\":\"https://cdn.example.com/a.mp4\"}", "false"),
    ("services/relay/local_relay_io.dart", 991, "_handlePlay", "relayCacheDecision", "{\"cacheEnabled\":true,\"guardPrivate\":false,\"method\":\"GET\",\"ifRange\":false,\"nocache\":\"\",\"hls\":\"\",\"target\":\"https://cdn.example.com/live/index.M3U8\"}", "false"),
    ("services/relay/local_relay_io.dart", 2487, "_tryForwardJvmProxy", "relayJvmFallback", "{\"acceptErrorStatus\":true,\"method\":\"GET\",\"jvmPort\":19972,\"reqPath\":\"/proxy/play/show/E17.mp4\",\"rawQuery\":\"url=https%3A%2F%2Fcdn.example.com%2Fa.mp4\"}", "true"),
    ("services/relay/local_relay_io.dart", 2487, "_tryForwardJvmProxy", "relayJvmFallback", "{\"acceptErrorStatus\":true,\"method\":\"GET\",\"jvmPort\":19972,\"reqPath\":\"/proxy/play/show/E17.MP4\",\"rawQuery\":\"url=x\"}", "true"),
    ("services/relay/local_relay_io.dart", 2487, "_tryForwardJvmProxy", "relayJvmFallback", "{\"acceptErrorStatus\":true,\"method\":\"GET\",\"jvmPort\":19972,\"reqPath\":\"/proxy/play/show/E17.mkv\",\"rawQuery\":\"url=x\"}", "false"),
    ("services/relay/local_relay_io.dart", 2487, "_tryForwardJvmProxy", "relayJvmFallback", "{\"acceptErrorStatus\":false,\"method\":\"GET\",\"jvmPort\":19972,\"reqPath\":\"/proxy/play/show/E17.mp4\",\"rawQuery\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 2487, "_tryForwardJvmProxy", "relayJvmFallback", "{\"acceptErrorStatus\":true,\"method\":\"POST\",\"jvmPort\":19972,\"reqPath\":\"/proxy/play/show/E17.mp4\",\"rawQuery\":\"\"}", "false"),
    ("services/relay/local_relay_io.dart", 2487, "_tryForwardJvmProxy", "relayJvmFallback", "{\"acceptErrorStatus\":true,\"method\":\"GET\",\"jvmPort\":19972,\"reqPath\":\"/proxy/19972?do=play\",\"rawQuery\":\"do=play\"}", "false"),
    ("services/relay/local_relay_io.dart", 2487, "_tryForwardJvmProxy", "relayJvmFallback", "{\"acceptErrorStatus\":true,\"method\":\"GET\",\"jvmPort\":19972,\"reqPath\":\"/proxy\",\"rawQuery\":\"url=http://127.0.0.1:6677/proxy/play/E17.mp4\"}", "false"),
    ("services/relay/local_relay_io.dart", 211, "isDeadPlayTarget", "relayDeadPlayTarget", "{\"op\":\"isDead\",\"url\":\"https://cdn.example.com/a.mp4\",\"nowMs\":1700000000000,\"preMarked\":[],\"sessions\":[],\"keepUrl\":\"\"}", "{\"dead\":false}"),
    ("services/relay/local_relay_io.dart", 211, "isDeadPlayTarget", "relayDeadPlayTarget", "{\"op\":\"markDead\",\"url\":\"https://cdn.example.com/a.mp4\",\"nowMs\":1700000000000,\"preMarked\":[],\"sessions\":[],\"keepUrl\":\"\"}", "{\"deadCount\":1}"),
    ("services/relay/local_relay_io.dart", 211, "isDeadPlayTarget", "relayDeadPlayTarget", "{\"op\":\"isDead\",\"url\":\"https://cdn.example.com/a.mp4\",\"nowMs\":1700000000000,\"preMarked\":[\"https://cdn.example.com/a.mp4\"],\"sessions\":[],\"keepUrl\":\"\"}", "{\"dead\":true}"),
    ("services/relay/local_relay_io.dart", 211, "isDeadPlayTarget", "relayDeadPlayTarget", "{\"op\":\"isDead\",\"url\":\"https://cdn.example.com/a.mp4\",\"nowMs\":1700000000000,\"preMarked\":[\"https://cdn.example.com/other.mp4\"],\"sessions\":[],\"keepUrl\":\"\"}", "{\"dead\":false}"),
    ("services/relay/local_relay_io.dart", 211, "isDeadPlayTarget", "relayDeadPlayTarget", "{\"op\":\"revive\",\"url\":\"https://cdn.example.com/a.mp4\",\"nowMs\":1700000000000,\"preMarked\":[\"https://cdn.example.com/a.mp4\"],\"sessions\":[],\"keepUrl\":\"\"}", "{\"revived\":true,\"dead\":false}"),
    ("services/relay/local_relay_io.dart", 211, "isDeadPlayTarget", "relayDeadPlayTarget", "{\"op\":\"revive\",\"url\":\"https://cdn.example.com/b.mp4\",\"nowMs\":1700000000000,\"preMarked\":[],\"sessions\":[],\"keepUrl\":\"\"}", "{\"revived\":false,\"dead\":false}"),
    ("services/relay/local_relay_io.dart", 211, "isDeadPlayTarget", "relayDeadPlayTarget", "{\"op\":\"release\",\"url\":\"\",\"nowMs\":1700000000000,\"preMarked\":[],\"sessions\":[\"https://cdn.example.com/a.mp4\",\"https://cdn.example.com/b.mp4\"],\"keepUrl\":\"https://cdn.example.com/b.mp4\"}", "{\"released\":1,\"deadCount\":1}"),
    ("services/relay/local_relay_io.dart", 211, "isDeadPlayTarget", "relayDeadPlayTarget", "{\"op\":\"release\",\"url\":\"\",\"nowMs\":1700000000000,\"preMarked\":[],\"sessions\":[\"https://cdn.example.com/a.mp4\",\"https://cdn.example.com/b.mp4\"],\"keepUrl\":\"\"}", "{\"released\":2,\"deadCount\":2}"),
    ("services/player/mpv_sessions.dart", 34, "mpvWindow", "mpvWindowPredicate", "{\"isWindows\":true,\"pid\":1234,\"visible\":1,\"threadPidOk\":true,\"ownerPid\":1234,\"close\":false}", "{\"found\":true,\"closeSent\":false}"),
    ("services/player/mpv_sessions.dart", 34, "mpvWindow", "mpvWindowPredicate", "{\"isWindows\":true,\"pid\":1234,\"visible\":1,\"threadPidOk\":true,\"ownerPid\":1234,\"close\":true}", "{\"found\":true,\"closeSent\":true}"),
    ("services/player/mpv_sessions.dart", 34, "mpvWindow", "mpvWindowPredicate", "{\"isWindows\":false,\"pid\":1234,\"visible\":1,\"threadPidOk\":true,\"ownerPid\":1234,\"close\":true}", "{\"found\":false,\"closeSent\":false}"),
    ("services/player/mpv_sessions.dart", 34, "mpvWindow", "mpvWindowPredicate", "{\"isWindows\":true,\"pid\":0,\"visible\":1,\"threadPidOk\":true,\"ownerPid\":0,\"close\":true}", "{\"found\":false,\"closeSent\":false}"),
    ("services/player/mpv_sessions.dart", 34, "mpvWindow", "mpvWindowPredicate", "{\"isWindows\":true,\"pid\":-1,\"visible\":1,\"threadPidOk\":true,\"ownerPid\":-1,\"close\":true}", "{\"found\":false,\"closeSent\":false}"),
    ("services/player/mpv_sessions.dart", 34, "mpvWindow", "mpvWindowPredicate", "{\"isWindows\":true,\"pid\":1234,\"visible\":0,\"threadPidOk\":true,\"ownerPid\":1234,\"close\":true}", "{\"found\":false,\"closeSent\":false}"),
    ("services/player/mpv_sessions.dart", 34, "mpvWindow", "mpvWindowPredicate", "{\"isWindows\":true,\"pid\":1234,\"visible\":1,\"threadPidOk\":false,\"ownerPid\":1234,\"close\":true}", "{\"found\":false,\"closeSent\":false}"),
    ("services/player/mpv_sessions.dart", 34, "mpvWindow", "mpvWindowPredicate", "{\"isWindows\":true,\"pid\":1234,\"visible\":1,\"threadPidOk\":true,\"ownerPid\":9999,\"close\":true}", "{\"found\":false,\"closeSent\":false}"),
    ("services/mpv_extension_io.dart", 134, "MpvExtension.open", "mpvStartupMessage", "{\"startup\":\"visible\"}", "null"),
    ("services/mpv_extension_io.dart", 134, "MpvExtension.open", "mpvStartupMessage", "{\"startup\":\"exited\"}", "\"Yaozhi MPV 在显示窗口前已退出\""),
    ("services/mpv_extension_io.dart", 134, "MpvExtension.open", "mpvStartupMessage", "{\"startup\":\"timedOut\"}", "\"等待 Yaozhi MPV 窗口超时，请检查片源或网络\""),
    ("services/mpv_extension_io.dart", 134, "MpvExtension.open", "mpvStartupMessage", "{\"startup\":\"cancelled\"}", "\"已取消启动 Yaozhi MPV\""),
    ("services/update/update_service.dart", 279, "_pickMacAsset", "updatePickMacAsset", "{\"assets\":[{\"name\":\"MisaTV-macos-arm64.zip\",\"url\":\"https://x/a.zip\",\"size\":11,\"digest\":\"sha256:1\"},{\"name\":\"MisaTV-macos-x86_64.zip\",\"url\":\"https://x/b.zip\",\"size\":12,\"digest\":\"sha256:2\"},{\"name\":\"MisaTV-macos-universal.dmg\",\"url\":\"https://x/c.dmg\",\"size\":13,\"digest\":\"sha256:3\"},{\"name\":\"MisaTV-windows-x64.zip\",\"url\":\"https://x/d.zip\",\"size\":14,\"digest\":\"sha256:4\"}],\"intel\":false}", "{\"name\":\"MisaTV-macos-universal.dmg\",\"url\":\"https://x/c.dmg\",\"size\":13,\"digest\":\"sha256:3\"}"),
    ("services/update/update_service.dart", 279, "_pickMacAsset", "updatePickMacAsset", "{\"assets\":[{\"name\":\"MisaTV-macos-arm64.zip\",\"url\":\"https://x/a.zip\",\"size\":11,\"digest\":\"sha256:1\"},{\"name\":\"MisaTV-macos-x86_64.zip\",\"url\":\"https://x/b.zip\",\"size\":12,\"digest\":\"sha256:2\"},{\"name\":\"MisaTV-macos-universal.dmg\",\"url\":\"https://x/c.dmg\",\"size\":13,\"digest\":\"sha256:3\"},{\"name\":\"MisaTV-windows-x64.zip\",\"url\":\"https://x/d.zip\",\"size\":14,\"digest\":\"sha256:4\"}],\"intel\":true}", "{\"name\":\"MisaTV-macos-universal.dmg\",\"url\":\"https://x/c.dmg\",\"size\":13,\"digest\":\"sha256:3\"}"),
    ("services/update/update_service.dart", 279, "_pickMacAsset", "updatePickMacAsset", "{\"assets\":[{\"name\":\"MisaTV-macos-arm64.zip\",\"url\":\"https://x/a.zip\",\"size\":11,\"digest\":\"sha256:1\"},{\"name\":\"MisaTV-macos-x86_64.zip\",\"url\":\"https://x/b.zip\",\"size\":12,\"digest\":\"sha256:2\"}],\"intel\":false}", "{\"name\":\"MisaTV-macos-arm64.zip\",\"url\":\"https://x/a.zip\",\"size\":11,\"digest\":\"sha256:1\"}"),
    ("services/update/update_service.dart", 279, "_pickMacAsset", "updatePickMacAsset", "{\"assets\":[{\"name\":\"MisaTV-macos-arm64.zip\",\"url\":\"https://x/a.zip\",\"size\":11,\"digest\":\"sha256:1\"},{\"name\":\"MisaTV-macos-x86_64.zip\",\"url\":\"https://x/b.zip\",\"size\":12,\"digest\":\"sha256:2\"}],\"intel\":true}", "{\"name\":\"MisaTV-macos-x86_64.zip\",\"url\":\"https://x/b.zip\",\"size\":12,\"digest\":\"sha256:2\"}"),
    ("services/update/update_service.dart", 279, "_pickMacAsset", "updatePickMacAsset", "{\"assets\":[{\"name\":\"MisaTV-macos-x86_64.zip\",\"url\":\"https://x/b.zip\",\"size\":12,\"digest\":\"sha256:2\"}],\"intel\":false}", "null"),
    ("services/update/update_service.dart", 279, "_pickMacAsset", "updatePickMacAsset", "{\"assets\":[{\"name\":\"MisaTV-macos-arm64.pkg\",\"url\":\"https://x/p.pkg\",\"size\":9,\"digest\":\"sha256:9\"},{\"name\":\"MisaTV-macos-arm64.zip\",\"url\":\"https://x/a.zip\",\"size\":11,\"digest\":\"sha256:1\"}],\"intel\":false}", "{\"name\":\"MisaTV-macos-arm64.pkg\",\"url\":\"https://x/p.pkg\",\"size\":9,\"digest\":\"sha256:9\"}"),
    ("services/update/update_service.dart", 279, "_pickMacAsset", "updatePickMacAsset", "{\"assets\":[{\"name\":\"MisaTV-macos.dmg\",\"url\":\"https://x/u.dmg\",\"size\":8,\"digest\":\"sha256:8\"}],\"intel\":true}", "null"),
    ("services/update/update_service.dart", 279, "_pickMacAsset", "updatePickMacAsset", "{\"assets\":[{\"name\":\"MisaTV-1.7.4.zip\",\"url\":\"https://x/g.zip\",\"size\":1,\"digest\":\"sha256:0\"}],\"intel\":false}", "null"),
    ("services/update/update_service.dart", 250, "_pickWindowsAsset", "updatePickWindowsAsset", "{\"assets\":[{\"name\":\"MisaTV-1.7.4-windows-x64.msi\",\"url\":\"https://x/w.msi\",\"size\":100,\"digest\":\"sha256:w\"},{\"name\":\"MisaTV-1.7.4-windows-x64.zip\",\"url\":\"https://x/w.zip\",\"size\":101,\"digest\":\"sha256:z\"},{\"name\":\"MisaTV-1.7.4-macos-arm64.zip\",\"url\":\"https://x/m.zip\",\"size\":102,\"digest\":\"sha256:m\"}]}", "{\"name\":\"MisaTV-1.7.4-windows-x64.zip\",\"url\":\"https://x/w.zip\",\"size\":101,\"digest\":\"sha256:z\"}"),
    ("services/update/update_service.dart", 250, "_pickWindowsAsset", "updatePickWindowsAsset", "{\"assets\":[{\"name\":\"MisaTV-1.7.4-windows-x64.msi\",\"url\":\"https://x/w.msi\",\"size\":100,\"digest\":\"sha256:w\"},{\"name\":\"MisaTV-1.7.4-macos-arm64.zip\",\"url\":\"https://x/m.zip\",\"size\":102,\"digest\":\"sha256:m\"}]}", "{\"name\":\"MisaTV-1.7.4-windows-x64.msi\",\"url\":\"https://x/w.msi\",\"size\":100,\"digest\":\"sha256:w\"}"),
    ("services/update/update_service.dart", 250, "_pickWindowsAsset", "updatePickWindowsAsset", "{\"assets\":[{\"name\":\"MisaTV-1.7.4-macos-arm64.zip\",\"url\":\"https://x/m.zip\",\"size\":102,\"digest\":\"sha256:m\"}]}", "null"),
    ("services/update/update_service.dart", 250, "_pickWindowsAsset", "updatePickWindowsAsset", "{\"assets\":[{\"name\":\"MisaTV-win64-setup.exe\",\"url\":\"https://x/e.exe\",\"size\":5,\"digest\":\"sha256:e\"},{\"name\":\"MisaTV-1.7.4-windows-x64.msi\",\"url\":\"https://x/w.msi\",\"size\":100,\"digest\":\"sha256:w\"}]}", "{\"name\":\"MisaTV-win64-setup.exe\",\"url\":\"https://x/e.exe\",\"size\":5,\"digest\":\"sha256:e\"}"),
    ("services/jvm/jvm_runtime.dart", 76, "JvmRuntime", "macRuntimeAssetNames", "{\"intel\":false}", "{\"jreAsset\":\"jdk-17.0.21.1%2B2/OpenJDK17U-jre_aarch64_mac_hotspot_17.0.21.1_2.tar.gz\",\"pythonAsset\":\"20261124/cpython-3.11.18%2B20261124-aarch64-apple-darwin-install_only_stripped.tar.gz\",\"wheel\":\"macosx_11_0_arm64\",\"supportSuffix\":\"3.11.18\"}"),
    ("services/jvm/jvm_runtime.dart", 76, "JvmRuntime", "macRuntimeAssetNames", "{\"intel\":true}", "{\"jreAsset\":\"jdk-17.0.21.1%2B2/OpenJDK17U-jre_x64_mac_hotspot_17.0.21.1_2.tar.gz\",\"pythonAsset\":\"20261124/cpython-3.11.18%2B20261124-x86_64-apple-darwin-install_only_stripped.tar.gz\",\"wheel\":\"macosx_10_9_x86_64\",\"supportSuffix\":\"3.11.18-x64\"}"),
    ("ui/pages/home_page.dart", 721, "_applyItems", "homeApplyItems", "{\"items\":[{\"id\":\"1\",\"verdict\":\"allowed\"},{\"id\":\"2\",\"verdict\":\"guardianApproved\"},{\"id\":\"3\",\"verdict\":\"blockedByFilter\"},{\"id\":\"4\",\"verdict\":\"unknownRating\"},{\"id\":\"5\",\"verdict\":\"blockedByFilter\"}],\"contentFilterActive\":false,\"familyRatingRestricted\":false}", "{\"visible\":[\"1\",\"2\",\"3\",\"4\",\"5\"],\"keywordHidden\":0,\"profileHidden\":0}"),
    ("ui/pages/home_page.dart", 721, "_applyItems", "homeApplyItems", "{\"items\":[{\"id\":\"1\",\"verdict\":\"allowed\"},{\"id\":\"2\",\"verdict\":\"guardianApproved\"},{\"id\":\"3\",\"verdict\":\"blockedByFilter\"},{\"id\":\"4\",\"verdict\":\"unknownRating\"},{\"id\":\"5\",\"verdict\":\"blockedByFilter\"}],\"contentFilterActive\":true,\"familyRatingRestricted\":false}", "{\"visible\":[\"1\",\"2\"],\"keywordHidden\":2,\"profileHidden\":1}"),
    ("ui/pages/home_page.dart", 721, "_applyItems", "homeApplyItems", "{\"items\":[{\"id\":\"1\",\"verdict\":\"allowed\"},{\"id\":\"2\",\"verdict\":\"guardianApproved\"},{\"id\":\"3\",\"verdict\":\"blockedByFilter\"},{\"id\":\"4\",\"verdict\":\"unknownRating\"},{\"id\":\"5\",\"verdict\":\"blockedByFilter\"}],\"contentFilterActive\":false,\"familyRatingRestricted\":true}", "{\"visible\":[\"1\",\"2\"],\"keywordHidden\":2,\"profileHidden\":1}"),
    ("ui/pages/home_page.dart", 721, "_applyItems", "homeApplyItems", "{\"items\":[{\"id\":\"9\",\"verdict\":\"unknownRating\"}],\"contentFilterActive\":true,\"familyRatingRestricted\":true}", "{\"visible\":[],\"keywordHidden\":0,\"profileHidden\":1}"),
    ("state/app_state.dart", 613, "familyAllowsVod", "familyVodAllowed", "{\"verdict\":\"allowed\"}", "true"),
    ("state/app_state.dart", 613, "familyAllowsVod", "familyVodAllowed", "{\"verdict\":\"guardianApproved\"}", "true"),
    ("state/app_state.dart", 613, "familyAllowsVod", "familyVodAllowed", "{\"verdict\":\"blockedByFilter\"}", "false"),
    ("state/app_state.dart", 613, "familyAllowsVod", "familyVodAllowed", "{\"verdict\":\"unknownRating\"}", "false"),
    ("state/app_state.dart", 613, "familyAllowsVod", "familyVodAllowed", "{\"verdict\":\"guardianDenied\"}", "false"),
    ("ui/default_external_player.dart", 667, "DefaultExternalPlayer.open", "defaultPlayerFallbackMessage", "{\"normalized\":\"yaozhi_mpv\",\"defaultYaozhiMpv\":\"yaozhi_mpv\",\"mpvExceptionMessage\":\"等待超时\",\"isAlive\":true}", "{\"isMpv\":true,\"message\":\"等待超时，已改用内置播放器\"}"),
    ("ui/default_external_player.dart", 667, "DefaultExternalPlayer.open", "defaultPlayerFallbackMessage", "{\"normalized\":\"yaozhi_mpv\",\"defaultYaozhiMpv\":\"yaozhi_mpv\",\"mpvExceptionMessage\":\"等待超时\",\"isAlive\":false}", "{\"isMpv\":true,\"message\":null}"),
    ("ui/default_external_player.dart", 667, "DefaultExternalPlayer.open", "defaultPlayerFallbackMessage", "{\"normalized\":\"fvp\",\"defaultYaozhiMpv\":\"yaozhi_mpv\",\"mpvExceptionMessage\":\"等待超时\",\"isAlive\":true}", "{\"isMpv\":false,\"message\":null}"),
    ("ui/default_external_player.dart", 667, "DefaultExternalPlayer.open", "defaultPlayerFallbackMessage", "{\"normalized\":\"yaozhi_mpv\",\"defaultYaozhiMpv\":\"yaozhi_mpv\",\"mpvExceptionMessage\":\"\",\"isAlive\":true}", "{\"isMpv\":true,\"message\":null}"),
    ("core/platform/process_job_io.dart", 18, "ProcessJob.adopt", "processJobAdopt", "{\"isWindows\":true,\"pid\":4321,\"isRuntime\":true,\"needsRelay\":false}", "{\"eligible\":true,\"adopt\":true}"),
    ("core/platform/process_job_io.dart", 18, "ProcessJob.adopt", "processJobAdopt", "{\"isWindows\":true,\"pid\":4321,\"isRuntime\":false,\"needsRelay\":true}", "{\"eligible\":true,\"adopt\":true}"),
    ("core/platform/process_job_io.dart", 18, "ProcessJob.adopt", "processJobAdopt", "{\"isWindows\":true,\"pid\":4321,\"isRuntime\":false,\"needsRelay\":false}", "{\"eligible\":true,\"adopt\":false}"),
    ("core/platform/process_job_io.dart", 18, "ProcessJob.adopt", "processJobAdopt", "{\"isWindows\":false,\"pid\":4321,\"isRuntime\":true,\"needsRelay\":true}", "{\"eligible\":false,\"adopt\":false}"),
    ("core/platform/process_job_io.dart", 18, "ProcessJob.adopt", "processJobAdopt", "{\"isWindows\":true,\"pid\":0,\"isRuntime\":true,\"needsRelay\":true}", "{\"eligible\":false,\"adopt\":false}"),
];
// ---------------------------------------------------------------- 通用读取
fn s<'a>(q: &'a Value, key: &str) -> &'a str {
    q.get(key).and_then(Value::as_str).unwrap_or("")
}
fn b(q: &Value, key: &str) -> bool {
    q.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn i(q: &Value, key: &str) -> i64 {
    q.get(key).and_then(Value::as_i64).or_else(|| q.get(key).and_then(Value::as_u64).map(|v| v as i64)).unwrap_or(0)
}
fn obj<'a>(q: &'a Value, key: &str) -> &'a Value {
    q.get(key).unwrap_or(&Value::Null)
}
fn arr<'a>(q: &'a Value, key: &str) -> &'a [Value] {
    q.get(key).and_then(Value::as_array).map(|v| v.as_slice()).unwrap_or(&[])
}

// ---------------------------------------------------------------- 字节区间解析
static RE_CONTENT_RANGE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)^bytes\s+(\d+)-(\d+)/(\d+)$").unwrap());
static RE_BYTE_RANGE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)^bytes=(\d*)-(\d*)$").unwrap());

fn parse_content_range(raw: &str) -> Option<(i64, i64, i64)> {
    let m = RE_CONTENT_RANGE.captures(raw)?;
    Some((
        m.get(1)?.as_str().parse::<i64>().ok()?,
        m.get(2)?.as_str().parse::<i64>().ok()?,
        m.get(3)?.as_str().parse::<i64>().ok()?,
    ))
}

fn parse_byte_range(raw: &str, total: i64) -> Option<(i64, i64)> {
    let m = RE_BYTE_RANGE.captures(raw)?;
    let left = m.get(1)?.as_str();
    let right = m.get(2)?.as_str();
    if left.is_empty() {
        let suffix = right.parse::<i64>().ok()?;
        if suffix <= 0 || total <= 0 {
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

fn is_private_target(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("http://").or_else(|| lower.strip_prefix("https://")) else {
        return true;
    };
    let host = rest.split(&['/', ':', '?'][..]).next().unwrap_or("");
    host == "localhost" || host == "::1" || host.starts_with("127.")
        || host.starts_with("10.") || host.starts_with("192.168.")
        || host.starts_with("169.254.") || host.ends_with(".local")
}

fn uri_path_lower(url: &str) -> String {
    let Some(rest) = url.strip_prefix("http://").or_else(|| url.strip_prefix("https://")) else {
        return String::new();
    };
    let after_host = match rest.find(&['/', '?'][..]) {
        Some(pos) => &rest[pos..],
        None => "",
    };
    after_host.split('?').next().unwrap_or("").to_ascii_lowercase()
}

fn has_platform_token(name: &str, tokens: &[&str]) -> bool {
    let lower = name.to_ascii_lowercase();
    for tok in tokens {
        let t = tok.to_ascii_lowercase();
        let re = Regex::new(&format!(r"(^|[-_.])({})(?:[-_.]|$)", regex::escape(&t))).unwrap();
        if re.is_match(&lower) {
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------- 1. relayValidateMkvPiece
fn relay_validate_mkv_piece(q: &Value) -> bool {
    let first = i(q, "first");
    let last = i(q, "last");
    let total = i(q, "total");
    let joined = b(q, "joined");
    let proxy_video = b(q, "proxyVideo");
    let m = parse_content_range(s(q, "contentRange"));
    let returned_last = m.as_ref().map(|v| v.1).unwrap_or(-1);
    let allow_short = joined && proxy_video;
    let validator = s(q, "validator");
    let cl = i(q, "contentLength");
    if i(q, "status") != 206
        || (b(q, "guardPrivate") && b(q, "privateTarget"))
        || (validator.is_empty() && s(q, "finalUrl") != s(q, "expectedFinalUrl"))
        || m.is_none()
        || m.as_ref().map(|v| v.0).unwrap_or(-1) != first
        || returned_last < first
        || returned_last > last
        || (!allow_short && returned_last != last)
        || m.as_ref().map(|v| v.2).unwrap_or(-1) != total
        || cl != returned_last - first + 1
        || !super::v371_upstream_sync_ops::can_resume_media(cl, s(q, "encoding"), s(q, "contentType"), proxy_video)
        || (!s(q, "etag").is_empty() && s(q, "etag") != s(q, "respEtag"))
        || (!s(q, "modified").is_empty() && s(q, "modified") != s(q, "respModified"))
    {
        return false;
    }
    true
}

// ---------------------------------------------------------------- 2. relayRetryReason
fn relay_retry_reason(q: &Value) -> Option<String> {
    let clamped = s(q, "clamped");
    let rng = s(q, "range");
    if clamped == rng {
        return None;
    }
    let status = i(q, "status");
    let cr = s(q, "contentRange");
    let cl = i(q, "contentLength");
    if status == 416 {
        return Some("416".to_string());
    }
    if super::v371_upstream_sync_ops::wrong_proxy_range(status, cr, cl, Some(clamped)) {
        return Some("区间不匹配".to_string());
    }
    if b(q, "externalMkv") && status == 206
        && !super::v371_upstream_sync_ops::can_resume_media(cl, s(q, "encoding"), s(q, "contentType"), true)
    {
        let m = parse_content_range(cr);
        let total = m.as_ref().map(|v| v.2).unwrap_or(0);
        let requested = parse_byte_range(if rng.is_empty() { "bytes=0-" } else { rng }, total);
        if rng.is_empty() || requested.is_none() || m.as_ref().map(|v| v.1) != requested.map(|v| v.1) {
            return Some("分段无法续拼".to_string());
        }
    }
    None
}

// ---------------------------------------------------------------- 3. relaySegmentedVideo
fn relay_segmented_video(q: &Value) -> Value {
    let target = s(q, "target");
    let external_mkv = q.get("externalMkv").and_then(Value::as_str).unwrap_or("") == "1"
        && super::v371_upstream_sync_ops::is_local_proxy_file(target, ".mkv");
    let proxy_video = external_mkv || super::v371_upstream_sync_ops::is_local_proxy_file(target, ".mp4");
    let bili_mp4 = b(q, "biliLink") && uri_path_lower(target).ends_with(".mp4");
    let hls = q.get("hls").and_then(Value::as_str).unwrap_or("") == "1";
    let segmented = (proxy_video || bili_mp4) && s(q, "method") == "GET" && !hls && !b(q, "ifRange");
    json!({
        "externalMkv": external_mkv,
        "proxyVideo": proxy_video,
        "biliMp4": bili_mp4,
        "segmentedVideo": segmented,
    })
}

// ---------------------------------------------------------------- 4. relayProxyVideoHeaders
fn relay_proxy_video_headers(q: &Value) -> Value {
    let mut out = serde_json::Map::new();
    if let Some(map) = obj(q, "headers").as_object() {
        for (k, v) in map {
            let lower = k.to_ascii_lowercase();
            if lower == "range" || lower == "if-range" {
                continue;
            }
            out.insert(k.clone(), v.clone());
        }
    }
    if let Some(v) = q.get("ifRange").and_then(Value::as_str) {
        out.insert("If-Range".to_string(), json!(v));
    }
    out.insert("Accept-Encoding".to_string(), json!("identity"));
    Value::Object(out)
}

// ---------------------------------------------------------------- 5. relayPlayTargetQuery
fn relay_play_target_query(q: &Value) -> Value {
    let jvm = obj(q, "jvm");
    let query = obj(q, "query");
    let has_jvm = jvm.is_object();
    let qmap = query.as_object();
    let get_q = |k: &str| qmap.and_then(|m| m.get(k)).and_then(Value::as_str).unwrap_or("");
    let mut target = if has_jvm {
        s(jvm, "target").to_string()
    } else {
        let raw = get_q("url");
        let raw = if raw.is_empty() { get_q("u") } else { raw };
        raw.trim().to_string()
    };
    if target.is_empty() {
        let token = get_q("p").trim();
        if !token.is_empty() {
            target = obj(q, "playTargets").get(token).and_then(Value::as_str).unwrap_or("").to_string();
        }
    }
    let session_url = if has_jvm { s(q, "requestedUri").to_string() } else { target.clone() };
    if target.is_empty() {
        return json!({ "status": 400, "message": "缺少 url" });
    }
    let lower = target.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return json!({ "status": 400, "message": "只支持 http(s) 播放地址" });
    }
    if b(q, "guardPrivate") && is_private_target(&target) {
        return json!({ "status": 403, "message": "禁止访问本机/内网地址" });
    }
    let external_mkv = get_q("externalMkv") == "1"
        && super::v371_upstream_sync_ops::is_local_proxy_file(&target, ".mkv");
    let proxy_video = external_mkv || super::v371_upstream_sync_ops::is_local_proxy_file(&target, ".mp4");
    let guest = get_q("ng") == "1";
    let provider = if guest { "" } else { get_q("ck").trim() };
    json!({
        "status": 200,
        "target": target,
        "sessionUrl": session_url,
        "externalMkv": external_mkv,
        "proxyVideo": proxy_video,
        "guest": guest,
        "provider": provider,
        "headersSource": if has_jvm { "jvm" } else { "query" },
    })
}

// ---------------------------------------------------------------- 6. relayCacheDecision
fn relay_cache_decision(q: &Value) -> bool {
    b(q, "cacheEnabled") && !b(q, "guardPrivate") && s(q, "method") == "GET"
        && !b(q, "ifRange") && s(q, "nocache") != "1" && s(q, "hls") != "1"
        && !s(q, "target").to_ascii_lowercase().contains(".m3u8")
}

// ---------------------------------------------------------------- 7. relayJvmFallback
fn relay_jvm_fallback(q: &Value) -> bool {
    let req_path = s(q, "reqPath");
    let raw_query = s(q, "rawQuery");
    let port = i(q, "jvmPort");
    let target_path = if req_path.starts_with("/proxy/") && req_path[7..].parse::<i64>().is_err() {
        req_path
    } else {
        "/proxy"
    };
    let target = format!("http://127.0.0.1:{}{}{}", port, target_path,
        if raw_query.is_empty() { String::new() } else { format!("?{}", raw_query) });
    b(q, "acceptErrorStatus") && s(q, "method") == "GET"
        && super::v371_upstream_sync_ops::is_local_proxy_file(&target, ".mp4")
}

// ---------------------------------------------------------------- 8. relayDeadPlayTarget
fn relay_dead_play_target(q: &Value) -> Value {
    let now = i(q, "nowMs");
    let ttl = 120000;
    let mut dead: Vec<(String, i64)> = Vec::new();
    let mut mark = |url: &str| {
        let key = url.trim();
        if key.is_empty() { return; }
        if let Some(item) = dead.iter_mut().find(|(k, _)| k == key) {
            item.1 = now + ttl;
        } else {
            dead.push((key.to_string(), now + ttl));
        }
    };
    for u in arr(q, "preMarked") {
        if let Some(u) = u.as_str() { mark(u); }
    }
    match s(q, "op") {
        "release" => {
            let keep = s(q, "keepUrl").trim().to_string();
            let mut released = 0;
            for u in arr(q, "sessions") {
                if let Some(u) = u.as_str() {
                    if !keep.is_empty() && u == keep { continue; }
                    mark(u);
                    released += 1;
                }
            }
            json!({ "released": released, "deadCount": dead.len().min(64) })
        }
        "markDead" => {
            mark(s(q, "url"));
            dead.retain(|(_, exp)| *exp >= now);
            if dead.len() > 64 { dead.drain(0..dead.len() - 64); }
            json!({ "deadCount": dead.len() })
        }
        "revive" => {
            let url = s(q, "url").trim();
            let before = dead.len();
            dead.retain(|(k, _)| k != url);
            let revived = dead.len() < before;
            let is_dead = dead.iter().any(|(k, exp)| k == url && *exp >= now);
            json!({ "revived": revived, "dead": is_dead })
        }
        _ => {
            let url = s(q, "url").trim();
            let is_dead = dead.iter().any(|(k, exp)| k == url && *exp >= now);
            json!({ "dead": is_dead })
        }
    }
}

// ---------------------------------------------------------------- 9. mpvWindowPredicate
fn mpv_window_predicate(q: &Value) -> Value {
    let pid = i(q, "pid");
    let found = b(q, "isWindows") && pid > 0 && i(q, "visible") != 0
        && b(q, "threadPidOk") && i(q, "ownerPid") == pid;
    json!({ "found": found, "closeSent": found && b(q, "close") })
}

// ---------------------------------------------------------------- 10. mpvStartupMessage
fn mpv_startup_message(q: &Value) -> Option<String> {
    match s(q, "startup") {
        "visible" => None,
        "exited" => Some("Yaozhi MPV 在显示窗口前已退出".to_string()),
        "timedOut" => Some("等待 Yaozhi MPV 窗口超时，请检查片源或网络".to_string()),
        _ => Some("已取消启动 Yaozhi MPV".to_string()),
    }
}

// ---------------------------------------------------------------- 11. updatePickMacAsset
fn pick_mac_asset(q: &Value) -> Option<Value> {
    let intel = b(q, "intel");
    let assets = arr(q, "assets");
    let mut matches: Vec<&Value> = Vec::new();
    for asset in assets {
        let name = s(asset, "name");
        let lower = name.to_ascii_lowercase();
        let compatible = super::v371_upstream_sync_ops::mac_asset_compatible(name, intel);
        let ext_ok = lower.ends_with(".dmg") || lower.ends_with(".pkg")
            || (lower.ends_with(".zip") && has_platform_token(name, &["mac", "macos", "osx", "darwin"]));
        if compatible && ext_ok {
            matches.push(asset);
        }
    }
    for asset in &matches {
        let lower = s(asset, "name").to_ascii_lowercase();
        if lower.ends_with(".dmg") || lower.ends_with(".pkg") {
            return Some((*asset).clone());
        }
    }
    matches.first().map(|v| (*v).clone())
}

// ---------------------------------------------------------------- 12. updatePickWindowsAsset
fn pick_windows_asset(q: &Value) -> Option<Value> {
    let assets = arr(q, "assets");
    let mut matches: Vec<&Value> = Vec::new();
    for asset in assets {
        let name = s(asset, "name");
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".exe") || lower.ends_with(".msi")
            || (lower.ends_with(".zip") && has_platform_token(name, &["windows", "win", "win32", "win64"]))
        {
            matches.push(asset);
        }
    }
    for asset in &matches {
        if s(asset, "name").to_ascii_lowercase().ends_with(".zip") {
            return Some((*asset).clone());
        }
    }
    for asset in &matches {
        let lower = s(asset, "name").to_ascii_lowercase();
        if lower.ends_with(".exe") || lower.ends_with(".msi") {
            return Some((*asset).clone());
        }
    }
    None
}

// ---------------------------------------------------------------- 13. macRuntimeAssetNames
fn mac_runtime_asset_names(q: &Value) -> Value {
    let intel = b(q, "intel");
    let jre_arch = if intel { "x64" } else { "aarch64" };
    let py_arch = if intel { "x86_64" } else { "aarch64" };
    json!({
        "jreAsset": format!("jdk-17.0.21.1%2B2/OpenJDK17U-jre_{}_mac_hotspot_17.0.21.1_2.tar.gz", jre_arch),
        "pythonAsset": format!("20261124/cpython-3.11.18%2B20261124-{}-apple-darwin-install_only_stripped.tar.gz", py_arch),
        "wheel": if intel { "macosx_10_9_x86_64" } else { "macosx_11_0_arm64" },
        "supportSuffix": if intel { "3.11.18-x64" } else { "3.11.18" },
    })
}

// ---------------------------------------------------------------- 14. homeApplyItems
fn home_apply_items(q: &Value) -> Value {
    let items = arr(q, "items");
    if !b(q, "contentFilterActive") && !b(q, "familyRatingRestricted") {
        let ids: Vec<&str> = items.iter().map(|x| s(x, "id")).collect();
        return json!({ "visible": ids, "keywordHidden": 0, "profileHidden": 0 });
    }
    let mut visible = Vec::new();
    let mut kw = 0;
    let mut prof = 0;
    for item in items {
        match s(item, "verdict") {
            "allowed" | "guardianApproved" => visible.push(s(item, "id")),
            "blockedByFilter" => kw += 1,
            _ => prof += 1,
        }
    }
    json!({ "visible": visible, "keywordHidden": kw, "profileHidden": prof })
}

// ---------------------------------------------------------------- 15. familyVodAllowed
fn family_vod_allowed(q: &Value) -> bool {
    matches!(s(q, "verdict"), "allowed" | "guardianApproved")
}

// ---------------------------------------------------------------- 16. defaultPlayerFallbackMessage
fn default_player_fallback_message(q: &Value) -> Value {
    let is_mpv = s(q, "normalized") == s(q, "defaultYaozhiMpv");
    let msg = if is_mpv && !s(q, "mpvExceptionMessage").is_empty() && b(q, "isAlive") {
        Some(format!("{}，已改用内置播放器", s(q, "mpvExceptionMessage")))
    } else {
        None
    };
    json!({ "isMpv": is_mpv, "message": msg })
}

// ---------------------------------------------------------------- 17. processJobAdopt
fn process_job_adopt(q: &Value) -> Value {
    let pid = i(q, "pid");
    let eligible = b(q, "isWindows") && pid > 0;
    json!({
        "eligible": eligible,
        "adopt": eligible && (b(q, "isRuntime") || b(q, "needsRelay")),
    })
}

// ---------------------------------------------------------------- 分发
// ---------------------------------------------------------------- 真实消费点委托桥接
pub fn pick_mac_asset_delegate(q: &Value) -> Option<Value> { pick_mac_asset(q) }
pub fn pick_windows_asset_delegate(q: &Value) -> Option<Value> { pick_windows_asset(q) }
pub fn relay_segmented_video_delegate(q: &Value) -> Value { relay_segmented_video(q) }
pub fn relay_proxy_video_headers_delegate(q: &Value) -> Value { relay_proxy_video_headers(q) }
pub fn relay_cache_decision_delegate(q: &Value) -> bool { relay_cache_decision(q) }
pub fn relay_validate_mkv_piece_delegate(q: &Value) -> bool { relay_validate_mkv_piece(q) }
pub fn relay_retry_reason_delegate(q: &Value) -> Option<String> { relay_retry_reason(q) }
pub fn mpv_startup_message_delegate(startup: &str) -> Option<String> {
    mpv_startup_message(&json!({ "startup": startup }))
}
pub fn process_job_adopt_delegate(is_windows: bool, pid: i64, is_runtime: bool, needs_relay: bool) -> bool {
    process_job_adopt(&json!({
        "isWindows": is_windows, "pid": pid, "isRuntime": is_runtime, "needsRelay": needs_relay
    }))["adopt"].as_bool().unwrap_or(false)
}
pub fn default_player_fallback_message_delegate(q: &Value) -> Value { default_player_fallback_message(q) }
pub fn home_apply_items_delegate(q: &Value) -> Value { home_apply_items(q) }
pub fn family_vod_allowed_delegate(q: &Value) -> bool { family_vod_allowed(q) }

fn dispatch_v372(machine: &str, q: &Value) -> Option<String> {
    let v = match machine {
        "relayValidateMkvPiece" => json!(relay_validate_mkv_piece(q)),
        "relayRetryReason" => json!(relay_retry_reason(q)),
        "relaySegmentedVideo" => relay_segmented_video(q),
        "relayProxyVideoHeaders" => relay_proxy_video_headers(q),
        "relayPlayTargetQuery" => relay_play_target_query(q),
        "relayCacheDecision" => json!(relay_cache_decision(q)),
        "relayJvmFallback" => json!(relay_jvm_fallback(q)),
        "relayDeadPlayTarget" => relay_dead_play_target(q),
        "mpvWindowPredicate" => mpv_window_predicate(q),
        "mpvStartupMessage" => json!(mpv_startup_message(q)),
        "updatePickMacAsset" => json!(pick_mac_asset(q)),
        "updatePickWindowsAsset" => json!(pick_windows_asset(q)),
        "macRuntimeAssetNames" => mac_runtime_asset_names(q),
        "homeApplyItems" => home_apply_items(q),
        "familyVodAllowed" => json!(family_vod_allowed(q)),
        "defaultPlayerFallbackMessage" => default_player_fallback_message(q),
        "processJobAdopt" => process_job_adopt(q),
        _ => return None,
    };
    Some(v.to_string())
}

pub fn verify_v372() -> Value {
    let mut checked = 0;
    let mut failures = Vec::new();
    for row in UPSTREAM_V372_PROD_ASSERTIONS {
        let q: Value = serde_json::from_str(row.4).unwrap_or(Value::Null);
        let actual = dispatch_v372(row.3, &q);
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
        "total": V372_ASSERTION_COUNT,
        "failures": failures,
        "upstreamHead": UPSTREAM_HEAD,
        "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "verify" => verify_v372(),
        "audit" => {
            let mut by_machine = serde_json::Map::new();
            for row in UPSTREAM_V372_PROD_ASSERTIONS {
                *by_machine.entry(row.3.to_string()).or_insert(json!(0)) =
                    json!(by_machine.get(row.3).and_then(Value::as_i64).unwrap_or(0) + 1);
            }
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "nontrivialProdFunctions": N_PROD_FUNCTIONS,
                "v372Upgraded": V372_UPGRADED_COUNT,
                "v372Assertions": V372_ASSERTION_COUNT,
                "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
                "byMachine": by_machine,
            })
        }
        "replay" => {
            let machine = s(q, "machine");
            json!({ "machine": machine, "actual": dispatch_v372(machine, q) })
        }
        _ => {
            let filter = s(q, "filter").to_ascii_lowercase();
            let items: Vec<Value> = UPSTREAM_V372_PROD_ASSERTIONS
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
    fn v372_upstream_remaining_zero_deviation() {
        let r = verify_v372();
        assert_eq!(r["checked"], V372_ASSERTION_COUNT as i64);
        assert_eq!(r["total"], V372_ASSERTION_COUNT as i64);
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
        let r371 = crate::services::v371_upstream_sync_ops::verify_v371();
        assert_eq!(r371["failures"].as_array().unwrap().len(), 0, "{}", r371);
        let r = crate::services::v366_full_assertions_ops::verify_all();
        assert_eq!(r["checked"], 677);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn edge_cases_match_upstream_semantics() {
        assert_eq!(parse_content_range("bytes 100-199/1000"), Some((100, 199, 1000)));
        assert_eq!(parse_content_range("hidden"), None);
        assert_eq!(parse_byte_range("bytes=-100", 1000), Some((900, 999)));
        assert_eq!(parse_byte_range("bytes=500-", 1000), Some((500, 999)));
        assert_eq!(is_private_target("http://192.168.1.10/a.mp4"), true);
        assert_eq!(is_private_target("https://cdn.example.com/a.mp4"), false);
        assert_eq!(has_platform_token("MisaTV-macos-x86_64.dmg", &["x86_64", "x64"]), true);
        assert_eq!(has_platform_token("MisaTV-arm64x.zip", &["x64"]), false);
        assert_eq!(relay_cache_decision(&json!({"cacheEnabled": true, "guardPrivate": false, "method": "GET", "ifRange": false, "nocache": "", "hls": "", "target": "https://cdn/a.mp4"})), true);
        assert_eq!(family_vod_allowed(&json!({"verdict": "guardianApproved"})), true);
        assert_eq!(mpv_startup_message(&json!({"startup": "visible"})), None);
    }
}
