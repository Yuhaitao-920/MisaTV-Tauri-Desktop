//! v3.75 上游 c260d3b3..a59846e（4 个新提交 / 30 个变更文件）1:1 落地。
//! 一次落地 33 项确定性算法 / 242 条断言，覆盖夸父(=夸克)线路识别、
//! 绑定账号夸克直链、macOS/Android 缓存兼容层、账号请求头隔离与撤销、
//! VodTransfer 实时取流统计、RangeConcurrency 调整原因与并发记忆、
//! 播放诊断实时取流面板与 6 个新增/扩展测试文件契约。

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};

pub const UPSTREAM_HEAD: &str = "a59846e79418";
pub const UPSTREAM_COMMITS: usize = 4;
pub const UPSTREAM_FILES: usize = 30;
pub const V375_ALGORITHM_COUNT: usize = 33;
pub const V375_ASSERTION_COUNT: usize = 242;
pub const V375_TEST_FILES: usize = 6;
pub const V375_TEST_CASES: usize = 57;
pub const V375_TEST_EXPECTS: usize = 265;

// (file, line, fn, machine, input_json, expected_json)
pub const UPSTREAM_V375_PROD_ASSERTIONS:
    &[(&str, i64, &str, &str, &str, &str)] = &[
    ("lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"夸父原画\"}", "{\"match\":true}"),
    ("lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"夸克\"}", "{\"match\":true}"),
    ("lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"Quark\"}", "{\"match\":true}"),
    ("lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"QUARK\"}", "{\"match\":true}"),
    ("lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"夸父VIP\"}", "{\"match\":true}"),
    ("lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"UC智能\"}", "{\"match\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"百度\"}", "{\"match\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"普通\"}", "{\"match\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"\"}", "{\"match\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"夸父原画\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"夸克原画\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"夸父\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"Quark 原画\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"百度\"}", "{\"provider\":\"baidu\",\"name\":\"百度网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"baidu\"}", "{\"provider\":\"baidu\",\"name\":\"百度网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"UC\"}", "{\"provider\":\"uc\",\"name\":\"UC 网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"优视\"}", "{\"provider\":\"uc\",\"name\":\"UC 网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"quark-uc\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"B站\"}", "{\"provider\":\"bili\",\"name\":\"哔哩哔哩\",\"supported\":true,\"webLogin\":false,\"optional\":true,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"哔哩\"}", "{\"provider\":\"bili\",\"name\":\"哔哩哔哩\",\"supported\":true,\"webLogin\":false,\"optional\":true,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"115\"}", "{\"provider\":\"115\",\"name\":\"115 网盘\",\"supported\":true,\"webLogin\":false,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"普通\"}", "null"),
    ("lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"\"}", "null"),
    ("lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"夸父未扫码登录\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"夸克网盘 Cookie 失效\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"还没有配置百度网盘 Cookie\"}", "{\"provider\":\"baidu\",\"name\":\"百度网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"UC 电视端授权过期\"}", "{\"provider\":\"uc\",\"name\":\"UC 网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":true}"),
    ("lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"UC 未登录\"}", "{\"provider\":\"uc\",\"name\":\"UC 网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"请登录 B站 账号\"}", "null"),
    ("lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"阿里云盘未登录\"}", "{\"provider\":\"aliyun\",\"name\":\"阿里云盘\",\"supported\":false,\"webLogin\":false,\"optional\":false,\"needsToken\":false}"),
    ("lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"未知错误\"}", "null"),
    ("lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"夸父原1\",\"windows\":false,\"macOS\":true}", "{\"supported\":true}"),
    ("lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"夸父原1\",\"windows\":true,\"macOS\":false}", "{\"supported\":true}"),
    ("lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"夸父原1\",\"windows\":false,\"macOS\":false}", "{\"supported\":false}"),
    ("lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"夸克\",\"windows\":false,\"macOS\":true}", "{\"supported\":true}"),
    ("lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"Quark\",\"windows\":true,\"macOS\":false}", "{\"supported\":true}"),
    ("lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"Quark\",\"windows\":false,\"macOS\":false}", "{\"supported\":false}"),
    ("lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"UC智能\",\"windows\":false,\"macOS\":true}", "{\"supported\":false}"),
    ("lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"UC智能\",\"windows\":true,\"macOS\":false}", "{\"supported\":true}"),
    ("lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"优汐智能\",\"windows\":true,\"macOS\":false}", "{\"supported\":true}"),
    ("lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"UC\",\"windows\":true,\"macOS\":false}", "{\"supported\":false}"),
    ("lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"普通\",\"windows\":true,\"macOS\":false}", "{\"supported\":false}"),
    ("lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"普通\",\"windows\":false,\"macOS\":true}", "{\"supported\":false}"),
    ("lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"未扫码登录\",\"flag\":\"夸父\"}", "{\"provider\":\"quark\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"未扫码登录\",\"flag\":\"百度\"}", "{\"provider\":\"baidu\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"未扫码登录\",\"flag\":\"普通\"}", "{\"provider\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"https://example.org/movie\",\"message\":\"未扫码登录\",\"flag\":\"夸父\"}", "{\"provider\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"\",\"flag\":\"夸父\"}", "{\"provider\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"夸父 download HTTP 404\",\"flag\":\"普通\"}", "{\"provider\":\"quark\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"夸克下载 http 404\",\"flag\":\"普通\"}", "{\"provider\":\"quark\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"JSONObject[\\\"data\\\"] not found\",\"flag\":\"夸父\"}", "{\"provider\":\"quark\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"shareInfo 缺失\",\"flag\":\"UC智能\"}", "{\"provider\":\"uc\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"转存失败\",\"flag\":\"普通\"}", "{\"provider\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"账号未登录或 Cookie 已失效\",\"flag\":\"夸父原画\"}", "{\"provider\":\"quark\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"(auth) failed\",\"flag\":\"\"}", "{\"provider\":null}"),
    ("lib/services/drive/quark_native.dart", 100, "extractQuarkShare.otherDrive", "otherDrive", "{\"data\":{}}", "{\"other\":false}"),
    ("lib/services/drive/quark_native.dart", 100, "extractQuarkShare.otherDrive", "otherDrive", "{\"data\":{\"provider\":\"quark\"}}", "{\"other\":false}"),
    ("lib/services/drive/quark_native.dart", 100, "extractQuarkShare.otherDrive", "otherDrive", "{\"data\":{\"provider\":\"uc\"}}", "{\"other\":true}"),
    ("lib/services/drive/quark_native.dart", 100, "extractQuarkShare.otherDrive", "otherDrive", "{\"data\":{\"drive\":\"BAIDU\"}}", "{\"other\":true}"),
    ("lib/services/drive/quark_native.dart", 100, "extractQuarkShare.otherDrive", "otherDrive", "{\"data\":{\"site\":\"quark\",\"provider\":\"uc\"}}", "{\"other\":true}"),
    ("lib/services/drive/quark_native.dart", 100, "extractQuarkShare.otherDrive", "otherDrive", "{\"data\":{\"drive\":\"\"}}", "{\"other\":false}"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"aabbcc112233\\\", \\\"fid\\\": \\\"001122aabb\\\", \\\"sToken\\\": \\\"mock+token/test==\\\", \\\"share_fid_token\\\": \\\"share-A\\\", \\\"other\\\": \\\"privateDummy\\\"}\",\"flag\":\"夸父\"}", "{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\",\"dirFid\":\"\",\"name\":\"\",\"stoken\":\"mock+token/test==\",\"passcode\":\"\"}"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"pwd_id\\\": \\\"aabbcc112233\\\", \\\"fileId\\\": \\\"001122aabb\\\", \\\"shareFidToken\\\": \\\"share-B\\\"}\",\"flag\":\"夸克\"}", "{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-B\",\"dirFid\":\"\",\"name\":\"\",\"stoken\":\"\",\"passcode\":\"\"}"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"shareId\\\": \\\"abc\\\", \\\"fs_id\\\": \\\"f1\\\", \\\"fid_token\\\": \\\"share-C\\\"}\",\"flag\":\"Quark\"}", "{\"pwdId\":\"abc\",\"fileId\":\"f1\",\"fileToken\":\"share-C\",\"dirFid\":\"\",\"name\":\"\",\"stoken\":\"\",\"passcode\":\"\"}"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"pwdId\\\": \\\"abc\\\", \\\"fid\\\": \\\"f1\\\", \\\"fileToken\\\": \\\"share-D\\\"}\",\"flag\":\"\"}", "{\"pwdId\":\"abc\",\"fileId\":\"f1\",\"fileToken\":\"share-D\",\"dirFid\":\"\",\"name\":\"\",\"stoken\":\"\",\"passcode\":\"\"}"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"abc\\\", \\\"fid\\\": \\\"f1\\\"}\",\"flag\":\"UC\"}", "null"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"abc\\\", \\\"fid\\\": \\\"f1\\\", \\\"provider\\\": \\\"uc\\\"}\",\"flag\":\"夸父\"}", "null"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"123456789\\\", \\\"fid\\\": \\\"f1\\\", \\\"share_fid_token\\\": \\\"share-A\\\"}\",\"flag\":\"夸父\"}", "null"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"a/b:c?d\\\", \\\"fid\\\": \\\"f1\\\", \\\"share_fid_token\\\": \\\"share-A\\\"}\",\"flag\":\"夸父\"}", "null"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"aabbcc112233\\\", \\\"fid\\\": \\\"001122aabb\\\", \\\"share_fid_token\\\": \\\"\\\"}\",\"flag\":\"夸父\"}", "{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"\",\"dirFid\":\"\",\"name\":\"\",\"stoken\":\"\",\"passcode\":\"\"}"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"aabbcc112233\\\", \\\"fid\\\": \\\"001122aabb\\\", \\\"share_fid_token\\\": \\\"share-A\\\", \\\"pdir_fid\\\": \\\"0\\\", \\\"file_name\\\": \\\"movie.mp4\\\", \\\"stoken\\\": \\\"tk\\\", \\\"passcode\\\": \\\"42\\\"}\",\"flag\":\"夸父\"}", "{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\",\"dirFid\":\"0\",\"name\":\"movie.mp4\",\"stoken\":\"tk\",\"passcode\":\"42\"}"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"drive\\\": \\\"baidu\\\", \\\"sId\\\": \\\"abc\\\", \\\"fid\\\": \\\"f1\\\", \\\"share_fid_token\\\": \\\"share-A\\\"}\",\"flag\":\"夸父\"}", "null"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"not-json\",\"flag\":\"夸父\"}", "null"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"[1, 2, 3]\",\"flag\":\"夸父\"}", "null"),
    ("lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{}\",\"flag\":\"夸父\"}", "null"),
    ("lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":true,\"stage\":\"relay\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"UC\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"guard\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"guard\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":false,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"guard\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父原画\",\"ucCompound\":true,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"guard\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":null,\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"ref\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"ref\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"123456\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"ref\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":false,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"resolve\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":false}", "{\"eligible\":false,\"stage\":\"resolve\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.9.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":\"/tmp/android-cache/com/github/unidbg/linux/android/dvm\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.9.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":false}", "{\"dir\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.9.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":false,\"hasGuestCache\":true}", "{\"dir\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.9.jar\"],\"macOS\":false,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.10.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/other.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.9.jar\",\"/opt/runtime/x.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":\"/tmp/android-cache/com/github/unidbg/linux/android/dvm\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.9.jar\"],\"macOS\":true,\"cacheDir\":\"\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"unidbg-android-0.9.9.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/a\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":\"/tmp/a/com/github/unidbg/linux/android/dvm\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 3825, "_payloadBridge", "androidCacheClasspath", "{\"shim\":\"/tmp/android-cache\",\"baseShims\":[\"a.jar\"],\"uniJars\":[\"u.jar\"],\"systemTemp\":\"/var/folders/t\",\"linux\":false}", "{\"classpath\":[\"a.jar\",\"bridge.jar\",\"/tmp/android-cache\",\"u.jar\"],\"props\":[\"-Dmisatv.androidCache=/var/folders/t\",\"-Dtvbox.native.backend=dynarmic\"]}"),
    ("lib/services/jar_spider/jar_spider.dart", 3825, "_payloadBridge", "androidCacheClasspath", "{\"shim\":null,\"baseShims\":[\"a.jar\"],\"uniJars\":[\"u.jar\"],\"systemTemp\":\"/var/folders/t\",\"linux\":true}", "{\"classpath\":[\"a.jar\",\"bridge.jar\",\"u.jar\"],\"props\":[\"-Dtvbox.native.backend=unicorn2\"]}"),
    ("lib/services/jar_spider/jar_spider.dart", 4791, "nativeProps", "androidCacheClasspath", "{\"shim\":\"/tmp/android-cache\",\"baseShims\":[\"s.jar\"],\"uniJars\":[\"u1.jar\",\"u2.jar\"],\"systemTemp\":\"/tmp\",\"linux\":false}", "{\"classpath\":[\"s.jar\",\"bridge.jar\",\"/tmp/android-cache\",\"u1.jar\",\"u2.jar\"],\"props\":[\"-Dmisatv.androidCache=/tmp\",\"-Dtvbox.native.backend=dynarmic\"]}"),
    ("lib/main.dart", 382, "_bootstrap", "desktopLoginPlatform", "{\"platform\":\"windows\"}", "{\"install\":true}"),
    ("lib/main.dart", 382, "_bootstrap", "desktopLoginPlatform", "{\"platform\":\"macOS\"}", "{\"install\":true}"),
    ("lib/main.dart", 382, "_bootstrap", "desktopLoginPlatform", "{\"platform\":\"linux\"}", "{\"install\":false}"),
    ("lib/main.dart", 382, "_bootstrap", "desktopLoginPlatform", "{\"platform\":\"web\"}", "{\"install\":false}"),
    ("lib/main.dart", 382, "_bootstrap", "desktopLoginPlatform", "{\"platform\":\"android\"}", "{\"install\":false}"),
    ("lib/player_window_io.dart", 237, "initState", "desktopLoginPlatform", "{\"platform\":\"macOS\"}", "{\"install\":true}"),
    ("test/jar_configuration_dialog_test.dart", 15, "_startHost", "dartBinaryName", "{\"windows\":true}", "{\"binary\":\"dart.exe\"}"),
    ("test/jar_configuration_dialog_test.dart", 15, "_startHost", "dartBinaryName", "{\"windows\":false}", "{\"binary\":\"dart\"}"),
    ("lib/services/relay/local_relay_io.dart", 888, "_playAccount", "playAccount", "{\"provider\":\"quark\",\"credential\":\"test_session=local-fixture\",\"owner\":\"profile-a\"}", "{\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}}"),
    ("lib/services/relay/local_relay_io.dart", 888, "_playAccount", "playAccount", "{\"provider\":\"quark\",\"credential\":\"  test_session=abc  \",\"owner\":\"\"}", "{\"account\":{\"provider\":\"quark\",\"owner\":\"\",\"credential\":\"test_session=abc\"}}"),
    ("lib/services/relay/local_relay_io.dart", 888, "_playAccount", "playAccount", "{\"provider\":\"quark\",\"credential\":\"   \",\"owner\":\"profile-a\"}", "{\"account\":null}"),
    ("lib/services/relay/local_relay_io.dart", 888, "_playAccount", "playAccount", "{\"provider\":\"uc\",\"credential\":\"uc_token=1\",\"owner\":\"profile-a\"}", "{\"account\":null}"),
    ("lib/services/relay/local_relay_io.dart", 888, "_playAccount", "playAccount", "{\"provider\":\"baidu\",\"credential\":\"BAIDUID=1\",\"owner\":\"\"}", "{\"account\":null}"),
    ("lib/services/relay/local_relay_io.dart", 888, "_playAccount", "playAccount", "{\"provider\":\"\",\"credential\":\"x\",\"owner\":\"\"}", "{\"account\":null}"),
    ("lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{\"User-Agent\":\"AptvPlayer\"},\"account\":null,\"seq\":0,\"entries\":[]}", "{\"token\":\"h0\",\"reused\":false,\"evicted\":null,\"seq\":1}"),
    ("lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{\"User-Agent\":\"AptvPlayer\"},\"account\":null,\"seq\":3,\"entries\":[]}", "{\"token\":\"h3\",\"reused\":false,\"evicted\":null,\"seq\":4}"),
    ("lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{\"user-agent\":\"AptvPlayer\"},\"account\":null,\"seq\":3,\"entries\":[{\"key\":[null,\"user-agent\\u0001AptvPlayer\"],\"token\":\"h1\"}]}", "{\"token\":\"h1\",\"reused\":true,\"evicted\":null,\"seq\":3}"),
    ("lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{\"User-Agent\":\"AptvPlayer\"},\"account\":{\"provider\":\"quark\",\"owner\":\"a\",\"credential\":\"c\"},\"seq\":0,\"entries\":[]}", "{\"token\":\"atok0\",\"reused\":false,\"evicted\":null,\"seq\":0}"),
    ("lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{\"User-Agent\":\"AptvPlayer\"},\"account\":{\"provider\":\"quark\",\"owner\":\"a\",\"credential\":\"c\"},\"seq\":0,\"entries\":[{\"key\":[null,\"user-agent\\u0001AptvPlayer\"],\"token\":\"h1\"}]}", "{\"token\":\"atok0\",\"reused\":false,\"evicted\":null,\"seq\":0}"),
    ("lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{},\"account\":null,\"seq\":7,\"entries\":[]}", "{\"token\":\"h7\",\"reused\":false,\"evicted\":null,\"seq\":8}"),
    ("lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{},\"account\":{\"provider\":\"quark\",\"owner\":\"a\",\"credential\":\"c\"},\"seq\":7,\"entries\":[]}", "{\"token\":\"atok7\",\"reused\":false,\"evicted\":null,\"seq\":7}"),
    ("lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"aTOK1\",\"stored\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"provider\":\"quark\"}", "{\"ok\":true,\"status\":200,\"reason\":\"headers\"}"),
    ("lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"aTOK1\",\"stored\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-b\",\"credential\":\"test_session=other\"},\"provider\":\"quark\"}", "{\"ok\":false,\"status\":403,\"reason\":\"播放会话已失效\"}"),
    ("lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"aTOK1\",\"stored\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"currentAccount\":null,\"provider\":\"quark\"}", "{\"ok\":false,\"status\":403,\"reason\":\"播放会话已失效\"}"),
    ("lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"aTOK1\",\"stored\":null,\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"provider\":\"quark\"}", "{\"ok\":false,\"status\":403,\"reason\":\"播放会话已失效\"}"),
    ("lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"aTOK1\",\"stored\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"provider\":\"uc\"}", "{\"ok\":true,\"status\":200,\"reason\":\"headers\"}"),
    ("lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"h1\",\"stored\":null,\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"provider\":\"quark\"}", "{\"ok\":true,\"status\":200,\"reason\":\"legacy-missing\"}"),
    ("lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"h1\",\"stored\":{\"headers\":{\"UA\":\"x\"}},\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"provider\":\"quark\"}", "{\"ok\":true,\"status\":200,\"reason\":\"headers\"}"),
    ("lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"\",\"stored\":null,\"currentAccount\":null,\"provider\":\"quark\"}", "{\"ok\":true,\"status\":200,\"reason\":\"no-token\"}"),
    ("lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"aTOK2\",\"stored\":{\"provider\":\"quark\",\"owner\":\"profile-b\",\"credential\":\"test_session=other\"},\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"provider\":\"quark\"}", "{\"ok\":false,\"status\":403,\"reason\":\"播放会话已失效\"}"),
    ("lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"h2\",\"stored\":{\"headers\":{}},\"currentAccount\":null,\"provider\":\"\"}", "{\"ok\":true,\"status\":200,\"reason\":\"headers\"}"),
    ("lib/services/relay/local_relay_io.dart", 787, "clearPlaySession", "clearPlaySession", "{\"provider\":\"quark\",\"tokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"h1\",\"account\":null},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}],\"vods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=q1\",\"provider\":\"quark\"},{\"url\":\"http://127.0.0.1:9978/play?vod=u1\",\"provider\":\"uc\"}]}", "{\"removedTokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}}],\"removedVods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=q1\",\"provider\":\"quark\"}],\"keptTokens\":[{\"token\":\"h1\",\"account\":null},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}]}"),
    ("lib/services/relay/local_relay_io.dart", 787, "clearPlaySession", "clearPlaySession", "{\"provider\":\"uc\",\"tokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"h1\",\"account\":null},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}],\"vods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=q1\",\"provider\":\"quark\"},{\"url\":\"http://127.0.0.1:9978/play?vod=u1\",\"provider\":\"uc\"}]}", "{\"removedTokens\":[{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}],\"removedVods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=u1\",\"provider\":\"uc\"}],\"keptTokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"h1\",\"account\":null}]}"),
    ("lib/services/relay/local_relay_io.dart", 787, "clearPlaySession", "clearPlaySession", "{\"provider\":\"other\",\"tokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"h1\",\"account\":null},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}],\"vods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=q1\",\"provider\":\"quark\"},{\"url\":\"http://127.0.0.1:9978/play?vod=u1\",\"provider\":\"uc\"}]}", "{\"removedTokens\":[],\"removedVods\":[],\"keptTokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"h1\",\"account\":null},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}]}"),
    ("lib/services/relay/local_relay_io.dart", 787, "clearPlaySession", "clearPlaySession", "{\"provider\":\"\",\"tokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"h1\",\"account\":null},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}],\"vods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=q1\",\"provider\":\"quark\"},{\"url\":\"http://127.0.0.1:9978/play?vod=u1\",\"provider\":\"uc\"}]}", "{\"removedTokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}],\"removedVods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=q1\",\"provider\":\"quark\"},{\"url\":\"http://127.0.0.1:9978/play?vod=u1\",\"provider\":\"uc\"}],\"keptTokens\":[{\"token\":\"h1\",\"account\":null}]}"),
    ("lib/services/relay/http_range_buffer.dart", 84, "start", "vodTransferInit", "{\"ready\":true,\"cacheEnabled\":true}", "{\"mode\":\"HTTP Range 并发预读\",\"disk\":\"尚未写入\",\"parallel\":true}"),
    ("lib/services/relay/http_range_buffer.dart", 84, "start", "vodTransferInit", "{\"ready\":true,\"cacheEnabled\":false}", "{\"mode\":\"HTTP Range 并发预读\",\"disk\":\"未启用\",\"parallel\":true}"),
    ("lib/services/relay/http_range_buffer.dart", 84, "start", "vodTransferInit", "{\"ready\":false,\"cacheEnabled\":true}", "{\"mode\":\"等待 HTTP 响应\",\"disk\":\"尚未写入\",\"parallel\":false}"),
    ("lib/services/relay/http_range_buffer.dart", 84, "start", "vodTransferInit", "{\"ready\":false,\"cacheEnabled\":false}", "{\"mode\":\"等待 HTTP 响应\",\"disk\":\"尚未写入\",\"parallel\":false}"),
    ("lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":true,\"looksDash\":false,\"persist\":true,\"sequential\":false}", "{\"mode\":\"HLS 分片\",\"disk\":\"尚未写入\",\"sequentialHits\":0}"),
    ("lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":false,\"looksDash\":true,\"persist\":true,\"sequential\":false}", "{\"mode\":\"DASH 分片\",\"disk\":\"尚未写入\",\"sequentialHits\":0}"),
    ("lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":false,\"looksDash\":false,\"persist\":true,\"sequential\":false}", "{\"mode\":\"HTTP 顺序转发\",\"disk\":\"尚未写入\",\"sequentialHits\":0}"),
    ("lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":false,\"looksDash\":false,\"persist\":false,\"sequential\":false}", "{\"mode\":\"HTTP 顺序转发\",\"disk\":\"响应不允许缓存\",\"sequentialHits\":0}"),
    ("lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":true,\"looksDash\":false,\"persist\":true,\"sequential\":true}", "{\"mode\":\"HTTP 顺序转发\",\"disk\":\"尚未写入\",\"sequentialHits\":1}"),
    ("lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":true,\"looksM3u8\":true,\"looksDash\":false,\"persist\":true,\"sequential\":false}", "{\"mode\":\"HTTP Range 并发预读\",\"disk\":\"尚未写入\",\"sequentialHits\":0}"),
    ("lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":false,\"looksDash\":true,\"persist\":false,\"sequential\":true}", "{\"mode\":\"HTTP 顺序转发\",\"disk\":\"响应不允许缓存\",\"sequentialHits\":1}"),
    ("lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":false,\"looksDash\":false,\"persist\":false,\"sequential\":true}", "{\"mode\":\"HTTP 顺序转发\",\"disk\":\"响应不允许缓存\",\"sequentialHits\":1}"),
    ("lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[],\"nowBucket\":0,\"add\":1024}", "{\"bytesPerSecond\":512.0,\"samples\":[[0,1024]],\"networkBytes\":1024}"),
    ("lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[[0,1024]],\"nowBucket\":0,\"add\":512}", "{\"bytesPerSecond\":768.0,\"samples\":[[0,1536]],\"networkBytes\":1536}"),
    ("lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[[0,1024]],\"nowBucket\":1,\"add\":2048}", "{\"bytesPerSecond\":1536.0,\"samples\":[[0,1024],[1,2048]],\"networkBytes\":3072}"),
    ("lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[[0,100],[1,200],[2,300]],\"nowBucket\":3,\"add\":400}", "{\"bytesPerSecond\":500.0,\"samples\":[[0,100],[1,200],[2,300],[3,400]],\"networkBytes\":1000}"),
    ("lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[[0,10],[1,10],[2,10],[3,10],[4,10],[5,10],[6,10],[7,10]],\"nowBucket\":8,\"add\":20}", "{\"bytesPerSecond\":45.0,\"samples\":[[1,10],[2,10],[3,10],[4,10],[5,10],[6,10],[7,10],[8,20]],\"networkBytes\":100}"),
    ("lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[[0,10]],\"nowBucket\":10,\"add\":5}", "{\"bytesPerSecond\":2.5,\"samples\":[[0,10],[10,5]],\"networkBytes\":15}"),
    ("lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[[0,100],[1,100]],\"nowBucket\":1,\"add\":50}", "{\"bytesPerSecond\":125.0,\"samples\":[[0,100],[1,150]],\"networkBytes\":250}"),
    ("lib/services/relay/vod_transfer.dart", 34, "VodTransfer.hitRate", "vodTransferHitRate", "{\"diskHits\":0,\"memoryHits\":0,\"downloads\":0}", "{\"hitRate\":\"暂无采样\"}"),
    ("lib/services/relay/vod_transfer.dart", 34, "VodTransfer.hitRate", "vodTransferHitRate", "{\"diskHits\":1,\"memoryHits\":0,\"downloads\":3}", "{\"hitRate\":\"25.0%\"}"),
    ("lib/services/relay/vod_transfer.dart", 34, "VodTransfer.hitRate", "vodTransferHitRate", "{\"diskHits\":2,\"memoryHits\":1,\"downloads\":3}", "{\"hitRate\":\"50.0%\"}"),
    ("lib/services/relay/vod_transfer.dart", 34, "VodTransfer.hitRate", "vodTransferHitRate", "{\"diskHits\":0,\"memoryHits\":4,\"downloads\":0}", "{\"hitRate\":\"100.0%\"}"),
    ("lib/services/relay/vod_transfer.dart", 34, "VodTransfer.hitRate", "vodTransferHitRate", "{\"diskHits\":5,\"memoryHits\":5,\"downloads\":5}", "{\"hitRate\":\"66.7%\"}"),
    ("lib/services/relay/vod_transfer.dart", 34, "VodTransfer.hitRate", "vodTransferHitRate", "{\"diskHits\":1,\"memoryHits\":1,\"downloads\":17}", "{\"hitRate\":\"10.5%\"}"),
    ("lib/services/relay/local_relay_io.dart", 711, "vodTransfer", "vodTransferSnapshot", "{\"ready\":true,\"maxParallel\":3,\"remembered\":2,\"adjustment\":\"沿用上集并发\",\"stats\":{\"mode\":\"HTTP Range 并发预读\",\"active\":2,\"peak\":3,\"retries\":1,\"networkBytes\":1048576,\"storedBytes\":524288,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":1}}", "{\"mode\":\"HTTP Range 并发预读\",\"width\":3,\"remembered\":2,\"adjustment\":\"沿用上集并发\",\"active\":2,\"peak\":3,\"retries\":1,\"networkBytes\":1048576,\"storedBytes\":524288,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":1}"),
    ("lib/services/relay/local_relay_io.dart", 711, "vodTransfer", "vodTransferSnapshot", "{\"ready\":false,\"maxParallel\":3,\"remembered\":null,\"adjustment\":\"\",\"stats\":{\"mode\":\"HTTP Range 并发预读\",\"active\":2,\"peak\":3,\"retries\":1,\"networkBytes\":1048576,\"storedBytes\":524288,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":1}}", "null"),
    ("lib/services/relay/local_relay_io.dart", 711, "vodTransfer", "vodTransferSnapshot", "{\"ready\":true,\"maxParallel\":6,\"remembered\":null,\"adjustment\":\"HTTP 429 限流退避\",\"stats\":{\"mode\":\"HTTP Range 并发预读\",\"active\":2,\"peak\":3,\"retries\":1,\"networkBytes\":1048576,\"storedBytes\":524288,\"disk\":\"未启用\",\"memoryHits\":0,\"diskHits\":1}}", "{\"mode\":\"HTTP Range 并发预读\",\"width\":6,\"remembered\":null,\"adjustment\":\"HTTP 429 限流退避\",\"active\":2,\"peak\":3,\"retries\":1,\"networkBytes\":1048576,\"storedBytes\":524288,\"disk\":\"未启用\",\"memoryHits\":0,\"diskHits\":1}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"restoreHint\"}", "{\"adjustment\":\"沿用上集并发\"}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"resume\"}", "{\"adjustment\":\"暂停后恢复已验证并发\"}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"throttle\"}", "{\"adjustment\":\"HTTP 429 限流退避\"}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"startup\"}", "{\"adjustment\":\"常规预读\"}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"slowGrowth\"}", "{\"adjustment\":\"增速不足 20%，回退\"}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"bufferEnough\"}", "{\"adjustment\":\"缓冲充足，降低并发\"}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"bufferShortRecover\"}", "{\"adjustment\":\"缓冲不足，恢复常规预读\"}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"probeUp\"}", "{\"adjustment\":\"缓冲持续不足，试升并发\"}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_restore", "rangeConcurrencyRemembered", "{\"stable\":2,\"ceiling\":6}", "{\"remembered\":2}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_restore", "rangeConcurrencyRemembered", "{\"stable\":8,\"ceiling\":6}", "{\"remembered\":6}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_restore", "rangeConcurrencyRemembered", "{\"stable\":3,\"ceiling\":6}", "{\"remembered\":3}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_restore", "rangeConcurrencyRemembered", "{\"stable\":6,\"ceiling\":6}", "{\"remembered\":6}"),
    ("lib/services/relay/range_concurrency.dart", 97, "_restore", "rangeConcurrencyRemembered", "{\"stable\":1,\"ceiling\":6}", "{\"remembered\":1}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"HTTP Range 并发预读\",\"reason\":\"\",\"active\":3,\"width\":3,\"peak\":3,\"retries\":0,\"remembered\":null,\"adjustment\":\"常规预读\",\"bytesPerSecond\":1048576,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":0,\"downloads\":5,\"sequentialHits\":0,\"sequentialWriter\":false,\"ahead\":4.2,\"bitrate\":2000000}", "{\"lines\":[\"实时取流 · HTTP Range 并发预读\",\"在途请求 3 / 3  ·  峰值 3  ·  重试 0\",\"未沿用历史并发  ·  常规预读\",\"近 2 秒下载 1.00 MiB/s  ·  已收 2.00 MiB\",\"已缓冲 4.2 秒  ·  片源码率 2.00 Mb/s\",\"磁盘缓存  已写入  ·  累计写入 1.00 MiB\",\"块命中率 0.0%  ·  内存 0 次  ·  磁盘 0 次\"],\"parallel\":true}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"HTTP Range 并发预读\",\"reason\":\"\",\"active\":0,\"width\":2,\"peak\":3,\"retries\":0,\"remembered\":2,\"adjustment\":\"HTTP 429 限流退避\",\"bytesPerSecond\":1048576,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":2,\"downloads\":5,\"sequentialHits\":0,\"sequentialWriter\":false,\"ahead\":4.2,\"bitrate\":2000000}", "{\"lines\":[\"实时取流 · HTTP Range 并发预读\",\"在途请求 0 / 2  ·  峰值 3  ·  重试 0\",\"并发记忆 2 路  ·  HTTP 429 限流退避\",\"近 2 秒下载 1.00 MiB/s  ·  已收 2.00 MiB\",\"已缓冲 4.2 秒  ·  片源码率 2.00 Mb/s\",\"磁盘缓存  已写入  ·  累计写入 1.00 MiB\",\"块命中率 28.6%  ·  内存 0 次  ·  磁盘 2 次\"],\"parallel\":true}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"HTTP 顺序转发\",\"reason\":\"HTTP 200，服务器未按区间返回\",\"active\":3,\"width\":3,\"peak\":3,\"retries\":0,\"remembered\":null,\"adjustment\":\"常规预读\",\"bytesPerSecond\":1048576,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":0,\"downloads\":5,\"sequentialHits\":3,\"sequentialWriter\":true,\"ahead\":4.2,\"bitrate\":2000000}", "{\"lines\":[\"实时取流 · HTTP 顺序转发\",\"HTTP 200，服务器未按区间返回\",\"近 2 秒下载 1.00 MiB/s  ·  已收 2.00 MiB\",\"已缓冲 4.2 秒  ·  片源码率 2.00 Mb/s\",\"缓存  已启用顺序写入  ·  命中 3 次\"],\"parallel\":false}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"HLS 分片\",\"reason\":\"\",\"active\":3,\"width\":3,\"peak\":3,\"retries\":0,\"remembered\":null,\"adjustment\":\"常规预读\",\"bytesPerSecond\":1048576,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"尚未写入\",\"memoryHits\":0,\"diskHits\":0,\"downloads\":5,\"sequentialHits\":0,\"sequentialWriter\":false,\"ahead\":null,\"bitrate\":2000000}", "{\"lines\":[\"实时取流 · HLS 分片\",\"片源码率 2.00 Mb/s\"],\"parallel\":false}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"DASH 分片\",\"reason\":\"\",\"active\":3,\"width\":3,\"peak\":3,\"retries\":0,\"remembered\":null,\"adjustment\":\"常规预读\",\"bytesPerSecond\":1048576,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":0,\"downloads\":5,\"sequentialHits\":0,\"sequentialWriter\":false,\"ahead\":4.2,\"bitrate\":null}", "{\"lines\":[\"实时取流 · DASH 分片\",\"已缓冲 4.2 秒\"],\"parallel\":false}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"等待 HTTP 响应\",\"reason\":\"\",\"active\":3,\"width\":3,\"peak\":3,\"retries\":0,\"remembered\":null,\"adjustment\":\"常规预读\",\"bytesPerSecond\":0,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":0,\"downloads\":5,\"sequentialHits\":0,\"sequentialWriter\":false,\"ahead\":null,\"bitrate\":null}", "{\"lines\":[\"实时取流 · 等待 HTTP 响应\",\"近 2 秒下载 0.00 MiB/s  ·  已收 2.00 MiB\",\"缓存  已写入  ·  命中 0 次\"],\"parallel\":false}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"HTTP 顺序转发\",\"reason\":\"\",\"active\":3,\"width\":3,\"peak\":3,\"retries\":0,\"remembered\":null,\"adjustment\":\"常规预读\",\"bytesPerSecond\":1048576,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"响应不允许缓存\",\"memoryHits\":0,\"diskHits\":0,\"downloads\":5,\"sequentialHits\":0,\"sequentialWriter\":false,\"ahead\":12.5,\"bitrate\":0}", "{\"lines\":[\"实时取流 · HTTP 顺序转发\",\"近 2 秒下载 1.00 MiB/s  ·  已收 2.00 MiB\",\"已缓冲 12.5 秒\",\"缓存  响应不允许缓存  ·  命中 0 次\"],\"parallel\":false}"),
    ("lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":false,\"sameController\":true,\"ephemeral\":false,\"live\":false,\"sameTransfer\":true}", "{\"valid\":true}"),
    ("lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":false,\"exiting\":false,\"sameController\":true,\"ephemeral\":false,\"live\":false,\"sameTransfer\":true}", "{\"valid\":false}"),
    ("lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":true,\"sameController\":true,\"ephemeral\":false,\"live\":false,\"sameTransfer\":true}", "{\"valid\":false}"),
    ("lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":false,\"sameController\":false,\"ephemeral\":false,\"live\":false,\"sameTransfer\":true}", "{\"valid\":false}"),
    ("lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":false,\"sameController\":true,\"ephemeral\":true,\"live\":false,\"sameTransfer\":true}", "{\"valid\":false}"),
    ("lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":false,\"sameController\":true,\"ephemeral\":false,\"live\":true,\"sameTransfer\":true}", "{\"valid\":false}"),
    ("lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":false,\"sameController\":true,\"ephemeral\":false,\"live\":false,\"sameTransfer\":false}", "{\"valid\":false}"),
    ("lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":false,\"sameController\":true,\"ephemeral\":false,\"live\":false,\"sameTransfer\":true}", "{\"valid\":true}"),
    ("lib/services/relay/local_relay_io.dart", 583, "vodTransfer", "vodTransferLookup", "{\"url\":\"http://127.0.0.1:9978/play?vod=abc\",\"prefix\":\"http://127.0.0.1:9978/play?vod=\",\"found\":true,\"valid\":true}", "{\"stats\":{\"url\":\"http://127.0.0.1:9978/play?vod=abc\",\"valid\":true,\"prefix\":\"http://127.0.0.1:9978/play?vod=\"}}"),
    ("lib/services/relay/local_relay_io.dart", 583, "vodTransfer", "vodTransferLookup", "{\"url\":\"http://127.0.0.1:9978/play?vod=abc\",\"prefix\":\"http://127.0.0.1:9978/play?vod=\",\"found\":true,\"valid\":false}", "{\"stats\":null}"),
    ("lib/services/relay/local_relay_io.dart", 583, "vodTransfer", "vodTransferLookup", "{\"url\":\"http://127.0.0.1:9978/play?vod=abc\",\"prefix\":\"http://127.0.0.1:9978/play?vod=\",\"found\":false,\"valid\":true}", "{\"stats\":null}"),
    ("lib/services/relay/local_relay_io.dart", 583, "vodTransfer", "vodTransferLookup", "{\"url\":\"http://127.0.0.1:9978/play?url=x\",\"prefix\":\"http://127.0.0.1:9978/play?vod=\",\"found\":true,\"valid\":true}", "{\"stats\":null}"),
    ("lib/services/relay/local_relay_io.dart", 583, "vodTransfer", "vodTransferLookup", "{\"url\":\"https://cdn.invalid/a.mp4\",\"prefix\":\"http://127.0.0.1:9978/play?vod=\",\"found\":true,\"valid\":true}", "{\"stats\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 2176, "authProviderOf", "quarkDownload404", "{\"message\":\"夸克 download HTTP 404\"}", "{\"hit\":true}"),
    ("lib/services/jar_spider/jar_spider.dart", 2176, "authProviderOf", "quarkDownload404", "{\"message\":\"夸克下载 http 404\"}", "{\"hit\":true}"),
    ("lib/services/jar_spider/jar_spider.dart", 2176, "authProviderOf", "quarkDownload404", "{\"message\":\"Quark download 404\"}", "{\"hit\":false}"),
    ("lib/services/jar_spider/jar_spider.dart", 2176, "authProviderOf", "quarkDownload404", "{\"message\":\"夸克 download HTTP 403\"}", "{\"hit\":false}"),
    ("lib/services/jar_spider/jar_spider.dart", 2176, "authProviderOf", "quarkDownload404", "{\"message\":\"百度 download HTTP 404\"}", "{\"hit\":false}"),
    ("lib/services/jar_spider/jar_spider.dart", 2176, "authProviderOf", "quarkDownload404", "{\"message\":\"夸克分享失效\"}", "{\"hit\":false}"),
    ("lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"夸父原画\"}", "{\"provider\":\"quark\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"夸克\"}", "{\"provider\":\"quark\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"Quark\"}", "{\"provider\":\"quark\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"UC智能\"}", "{\"provider\":\"uc\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"UC\"}", "{\"provider\":\"uc\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"百度\"}", "{\"provider\":\"baidu\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"baidu\"}", "{\"provider\":\"baidu\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"B站\"}", "{\"provider\":\"bili\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"哔哩\"}", "{\"provider\":\"bili\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"bilibili\"}", "{\"provider\":\"bili\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"115\"}", "{\"provider\":\"115\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"普通\"}", "{\"provider\":null}"),
    ("lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"夸父未扫码登录\"}", "{\"provider\":\"quark\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"夸克 Cookie 失效\"}", "{\"provider\":\"quark\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"配置百度网盘\"}", "{\"provider\":\"baidu\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"账号 115 过期\"}", "{\"provider\":\"115\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"哔哩 VIP 过期\"}", "{\"provider\":\"bili\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"UC 未登录\"}", "{\"provider\":\"uc\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"ucpan 失效\"}", "{\"provider\":\"uc\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"[uc] 授权过期\"}", "{\"provider\":\"uc\"}"),
    ("lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"未知错误\"}", "{\"provider\":null}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":0,\"hz\":60}", "{\"uneven\":false}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":24,\"hz\":60}", "{\"uneven\":true}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":30,\"hz\":60}", "{\"uneven\":false}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":60,\"hz\":60}", "{\"uneven\":false}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":25,\"hz\":60}", "{\"uneven\":true}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":23.976,\"hz\":60}", "{\"uneven\":true}"),
    ("lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":29.97,\"hz\":59.94}", "{\"uneven\":false}"),
    ("lib/services/relay/http_range_buffer.dart", 87, "block", "memoryBlockDelivery", "{\"index\":0,\"delivered\":[],\"memoryHits\":0}", "{\"counted\":false,\"memoryHits\":0}"),
    ("lib/services/relay/http_range_buffer.dart", 87, "block", "memoryBlockDelivery", "{\"index\":0,\"delivered\":[0],\"memoryHits\":0}", "{\"counted\":true,\"memoryHits\":1}"),
    ("lib/services/relay/http_range_buffer.dart", 87, "block", "memoryBlockDelivery", "{\"index\":3,\"delivered\":[0,3],\"memoryHits\":2}", "{\"counted\":true,\"memoryHits\":3}"),
    ("lib/services/relay/http_range_buffer.dart", 87, "block", "memoryBlockDelivery", "{\"index\":5,\"delivered\":[0],\"memoryHits\":1}", "{\"counted\":false,\"memoryHits\":1}"),
    ("lib/services/relay/http_range_buffer.dart", 87, "block", "memoryBlockDelivery", "{\"index\":1,\"delivered\":[1],\"memoryHits\":4}", "{\"counted\":true,\"memoryHits\":5}"),
    ("lib/services/relay/http_range_buffer.dart", 169, "block", "cacheWriteStats", "{\"saved\":true,\"length\":1024,\"storedBytes\":0,\"disk\":\"尚未写入\"}", "{\"storedBytes\":1024,\"disk\":\"已写入\"}"),
    ("lib/services/relay/http_range_buffer.dart", 169, "block", "cacheWriteStats", "{\"saved\":false,\"length\":1024,\"storedBytes\":0,\"disk\":\"尚未写入\"}", "{\"storedBytes\":0,\"disk\":\"尚未写入\"}"),
    ("lib/services/relay/http_range_buffer.dart", 169, "block", "cacheWriteStats", "{\"saved\":true,\"length\":65536,\"storedBytes\":1024,\"disk\":\"已写入\"}", "{\"storedBytes\":66560,\"disk\":\"已写入\"}"),
    ("lib/services/relay/http_range_buffer.dart", 169, "block", "cacheWriteStats", "{\"saved\":false,\"length\":65536,\"storedBytes\":1024,\"disk\":\"已写入\"}", "{\"storedBytes\":1024,\"disk\":\"已写入\"}"),
    ("lib/services/relay/http_range_buffer.dart", 169, "block", "cacheWriteStats", "{\"saved\":true,\"length\":4096,\"storedBytes\":0,\"disk\":\"响应不允许缓存\"}", "{\"storedBytes\":4096,\"disk\":\"已写入\"}"),
    ("lib/services/relay/http_range_buffer.dart", 232, "_fetch", "diagnosisReason", "{\"httpStatus\":200}", "{\"reason\":\"HTTP 200，服务器未按区间返回\"}"),
    ("lib/services/relay/http_range_buffer.dart", 232, "_fetch", "diagnosisReason", "{\"httpStatus\":206}", "{\"reason\":\"\"}"),
    ("lib/services/relay/http_range_buffer.dart", 232, "_fetch", "diagnosisReason", "{\"httpStatus\":404}", "{\"reason\":\"\"}"),
    ("lib/services/relay/http_range_buffer.dart", 232, "_fetch", "diagnosisReason", "{\"httpStatus\":661}", "{\"reason\":\"\"}"),
];

// (testFile, lines, cases, expects, groupsJson)
pub const UPSTREAM_V375_NEW_TEST_CONTRACT: &[(&str, i64, i64, i64, &str)] = &[
    ("test/bundled_runtime_test.dart", 188, 12, 27, "[\"BundledRuntime\"]"),
    ("test/drive_line_hint_test.dart", 140, 12, 49, "[\"driveHintFromFlag\", \"driveHintFromMessage\"]"),
    ("test/http_range_buffer_test.dart", 476, 21, 92, "[\"adaptive\", \"fixed\"]"),
    ("test/jar_configuration_dialog_test.dart", 183, 5, 17, "[]"),
    ("test/play_diagnosis_ui_test.dart", 418, 5, 48, "[]"),
    ("test/quark_bound_account_test.dart", 245, 2, 32, "[]"),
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

// ---------------------------------------------------------------- 1. quarkLinePattern
fn quark_line_pattern(flag: &str) -> bool {
    static RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)夸父|夸克|quark").unwrap());
    RE.is_match(flag)
}
fn quark_line_pattern_op(q: &Value) -> Value {
    json!({ "match": quark_line_pattern(s(q, "flag")) })
}

// ---------------------------------------------------------------- 2/3. driveHintFromFlag / driveHintFromMessage
fn hint(provider: &str, name: &str, supported: bool, web_login: bool, optional: bool) -> Value {
    json!({ "provider": provider, "name": name, "supported": supported,
            "webLogin": web_login, "optional": optional, "needsToken": false })
}
fn match_rule(text: &str) -> Option<Value> {
    let v = text.trim();
    if v.is_empty() { return None; }
    static UC_WORD: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)(^|[^a-z])uc([^a-z]|$)").unwrap());
    static BILI_START: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^b\s*站").unwrap());
    static BILI_WORD: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)(^|[^a-z])bili([^a-z]|$)").unwrap());
    static N115: Lazy<Regex> = Lazy::new(|| Regex::new(r"(^|[^0-9])115([^0-9]|$)").unwrap());
    static ALI_WORD: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)(^|[^a-z])ali([^a-z]|$)").unwrap());
    static N123: Lazy<Regex> = Lazy::new(|| Regex::new(r"(^|[^0-9])123([^0-9]|$)").unwrap());
    static N139: Lazy<Regex> = Lazy::new(|| Regex::new(r"(^|[^0-9])139([^0-9]|$)").unwrap());
    static N189: Lazy<Regex> = Lazy::new(|| Regex::new(r"(^|[^0-9])189([^0-9]|$)").unwrap());
    let lower = v.to_lowercase();
    if quark_line_pattern(v) { return Some(hint("quark", "夸克网盘", true, true, false)); }
    if v.contains("百度") || lower.contains("baidu") { return Some(hint("baidu", "百度网盘", true, true, false)); }
    if UC_WORD.is_match(v) || v.contains("优视") { return Some(hint("uc", "UC 网盘", true, true, false)); }
    if BILI_START.is_match(v) || lower.contains("bilibili") || BILI_WORD.is_match(v) || v.contains("哔哩") {
        return Some(hint("bili", "哔哩哔哩", true, false, true));
    }
    if N115.is_match(v) { return Some(hint("115", "115 网盘", true, false, false)); }
    if v.contains("阿里") || lower.contains("aliyun") || ALI_WORD.is_match(v) {
        return Some(hint("aliyun", "阿里云盘", false, false, false));
    }
    if N123.is_match(v) || v.contains("123盘") { return Some(hint("pan123", "123 云盘", false, false, false)); }
    if N139.is_match(v) || v.contains("移动云") { return Some(hint("pan139", "移动云盘", false, false, false)); }
    if N189.is_match(v) || v.contains("天翼") { return Some(hint("pan189", "天翼云盘", false, false, false)); }
    if v.contains("光雅") || v.contains("光鸭") || lower.contains("guangya") {
        return Some(hint("guangya", "光鸭云盘", true, true, false));
    }
    if v.contains("迅雷") || lower.contains("thunder") || lower.contains("xunlei") {
        return Some(hint("thunder", "迅雷云盘", true, true, false));
    }
    if lower.contains("pikpak") { return Some(hint("pikpak", "PikPak", false, false, false)); }
    if v.contains("磁力") || lower.contains("magnet") { return Some(hint("magnet", "磁力链接", false, false, false)); }
    None
}
fn drive_hint_from_flag(q: &Value) -> Value {
    match_rule(s(q, "flag")).unwrap_or(Value::Null)
}
fn drive_hint_from_message(q: &Value) -> Value {
    let msg = s(q, "message");
    let Some(h) = match_rule(msg) else { return Value::Null; };
    if h["supported"] != true || h["provider"] != "uc" { return h; }
    static UC_TOKEN: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)token|高会|电视端|TV\s*授权").unwrap());
    if !UC_TOKEN.is_match(msg) { return h; }
    json!({ "provider": h["provider"], "name": h["name"], "supported": true,
            "webLogin": h["webLogin"], "optional": h["optional"], "needsToken": true })
}

// ---------------------------------------------------------------- 4. supportsPlaybackScanLine
fn uc_smart(flag: &str) -> bool {
    static RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)(优汐|uc).*智").unwrap());
    RE.is_match(flag)
}
fn supports_playback_scan_line(q: &Value) -> Value {
    let flag = s(q, "flag");
    let windows = b(q, "windows");
    let macOS = b(q, "macOS");
    let supported = if windows || macOS {
        quark_line_pattern(flag) || (windows && uc_smart(flag))
    } else { false };
    json!({ "supported": supported })
}

// ---------------------------------------------------------------- 5. authProviderOf
fn looks_like_bili_flag(flag: &str) -> bool {
    static START: Lazy<Regex> = Lazy::new(|| Regex::new(r"[Bb]\s*站").unwrap());
    static WORD: Lazy<Regex> = Lazy::new(|| Regex::new(r"(^|[^a-z])bili([^a-z]|$)").unwrap());
    let lower = flag.to_lowercase();
    flag.contains("哔哩") || START.is_match(flag) || lower.contains("bilibili") || WORD.is_match(&lower)
}
fn drive_provider_from_flag(q: &Value) -> Value {
    let flag = s(q, "flag");
    let lower = flag.to_lowercase();
    let p = if quark_line_pattern(flag) { Some("quark") }
        else if flag.contains("UC") || lower.contains("uc") { Some("uc") }
        else if flag.contains("百度") || lower.contains("baidu") { Some("baidu") }
        else if looks_like_bili_flag(flag) { Some("bili") }
        else {
            static N115: Lazy<Regex> = Lazy::new(|| Regex::new(r"(^|[^0-9])115([^0-9]|$)").unwrap());
            if N115.is_match(flag) { Some("115") } else { None }
        };
    json!({ "provider": p })
}
fn drive_provider_from_message(q: &Value) -> Value {
    let msg = s(q, "message");
    let lower = msg.to_lowercase();
    let p = if quark_line_pattern(msg) { Some("quark") }
        else if msg.contains("百度") || lower.contains("baidu") { Some("baidu") }
        else if msg.contains("115") { Some("115") }
        else if looks_like_bili_flag(msg) { Some("bili") }
        else if msg.contains("UC") || lower.contains("ucpan") || lower.contains("[uc]") { Some("uc") }
        else { None };
    json!({ "provider": p })
}
fn looks_like_drive_api_error(msg: &str) -> bool {
    msg.contains("JSONObject[\"data\"] not found") || msg.contains("JSONException")
        || msg.contains("shareInfo") || msg.contains("转存失败")
}
fn quark_download_404(msg: &str) -> bool {
    let lower = msg.to_lowercase();
    quark_line_pattern(msg)
        && (msg.contains("HTTP 404") || lower.contains("http 404"))
        && (msg.contains("download") || msg.contains("下载"))
}
fn quark_download_404_op(q: &Value) -> Value {
    json!({ "hit": quark_download_404(s(q, "message")) })
}
fn auth_provider_of(q: &Value) -> Value {
    let url = s(q, "url");
    let msg = s(q, "message").trim();
    let flag = s(q, "flag");
    let mut p: Option<String> = None;
    if url.trim().is_empty() && !msg.is_empty() {
        let lower = msg.to_lowercase();
        if quark_download_404(msg) {
            p = Some("quark".into());
        } else if looks_like_drive_api_error(msg) {
            let a = drive_provider_from_flag(&json!({ "flag": flag }))["provider"].as_str().map(str::to_string);
            p = a.or_else(|| drive_provider_from_message(&json!({ "message": msg }))["provider"].as_str().map(str::to_string));
        } else {
            let auth_like = msg.contains("登录") || msg.contains("配置中心")
                || msg.contains("Cookie") || lower.contains("cookie") || lower.contains("(auth)");
            if auth_like {
                let a = drive_provider_from_message(&json!({ "message": msg }))["provider"].as_str().map(str::to_string);
                p = a.or_else(|| drive_provider_from_flag(&json!({ "flag": flag }))["provider"].as_str().map(str::to_string));
            }
        }
    }
    json!({ "provider": p })
}

// ---------------------------------------------------------------- 6/7. otherDrive / extractQuarkShare
fn str_field(data: &Value, keys: &[&str]) -> String {
    for k in keys {
        if let Some(v) = data.get(*k) {
            let out = match v {
                Value::String(x) => x.trim().to_string(),
                Value::Null => String::new(),
                _ => v.to_string().trim().trim_matches('"').to_string(),
            };
            if !out.is_empty() { return out; }
        }
    }
    String::new()
}
fn other_drive(data: &Value) -> bool {
    for k in ["drive", "provider", "site"] {
        let v = str_field(data, &[k]).to_lowercase();
        if !v.is_empty() && v != "quark" { return true; }
    }
    false
}
fn other_drive_op(q: &Value) -> Value {
    json!({ "other": other_drive(obj(q, "data")) })
}
fn extract_quark_share(q: &Value) -> Value {
    let text = s(q, "text");
    let flag = s(q, "flag");
    let Ok(d) = serde_json::from_str::<Value>(text) else { return Value::Null; };
    if !d.is_object() || other_drive(&d) { return Value::Null; }
    if !flag.is_empty() && !quark_line_pattern(flag) { return Value::Null; }
    let sid = str_field(&d, &["sId", "pwd_id", "shareId", "pwdId"]);
    let fid = str_field(&d, &["fid", "fileId", "fs_id"]);
    static DIGITS: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\d+$").unwrap());
    static BAD: Lazy<Regex> = Lazy::new(|| Regex::new(r"[/:?]").unwrap());
    if sid.is_empty() || DIGITS.is_match(&sid) || BAD.is_match(&sid) { return Value::Null; }
    json!({
        "pwdId": sid,
        "fileId": fid,
        "fileToken": str_field(&d, &["share_fid_token", "shareFidToken", "fileToken", "fid_token"]),
        "dirFid": str_field(&d, &["pdir_fid", "pdirFid"]),
        "name": str_field(&d, &["name", "file_name", "vodName", "fileName"]),
        "stoken": str_field(&d, &["sToken", "stoken"]),
        "passcode": str_field(&d, &["passcode", "code", "pwd"]),
    })
}

// ---------------------------------------------------------------- 8. boundQuarkUrlDecision
fn bound_quark_url_decision(q: &Value) -> Value {
    let cookie = s(q, "cookie");
    let flag = s(q, "flag");
    let ref_ = obj(q, "ref");
    let digits = Regex::new(r"^\d+$").unwrap();
    let stage = if !b(q, "relayRunning") || cookie.trim().is_empty()
        || !quark_line_pattern(flag) || b(q, "ucCompound") {
        "guard"
    } else if ref_.is_null()
        || str_field(ref_, &["fileId"]).is_empty()
        || str_field(ref_, &["fileToken"]).is_empty()
        || digits.is_match(&str_field(ref_, &["pwdId"])) {
        "ref"
    } else if !b(q, "linkOk") || !b(q, "relayRunning") || !b(q, "tokenUnchanged") {
        "resolve"
    } else {
        return json!({ "eligible": true, "stage": "relay" });
    };
    json!({ "eligible": false, "stage": stage })
}

// ---------------------------------------------------------------- 9. androidCacheBridge
fn android_cache_bridge(q: &Value) -> Value {
    let jars = arr(q, "jars").iter().filter_map(|v| v.as_str()).collect::<Vec<_>>();
    let macOS = b(q, "macOS");
    let cache_dir = s(q, "cacheDir");
    let has_so = b(q, "hasStringObject");
    let has_gc = b(q, "hasGuestCache");
    let ok = macOS && jars.iter().any(|p| p.split('/').last() == Some("unidbg-android-0.9.9.jar"))
        && !cache_dir.is_empty() && has_so && has_gc;
    let dir = if ok {
        Some(format!("{}/com/github/unidbg/linux/android/dvm", cache_dir))
    } else { None };
    json!({ "dir": dir })
}

// ---------------------------------------------------------------- 10. androidCacheClasspath
fn android_cache_classpath(q: &Value) -> Value {
    let shim = opt_str(q, "shim");
    let mut cp: Vec<Value> = arr(q, "baseShims").to_vec();
    cp.push(json!("bridge.jar"));
    if let Some(ref shim_dir) = shim { cp.push(json!(shim_dir)); }
    for v in arr(q, "uniJars") { cp.push(v.clone()); }
    let mut props: Vec<String> = Vec::new();
    if shim.is_some() { props.push(format!("-Dmisatv.androidCache={}", s(q, "systemTemp"))); }
    props.push(format!("-Dtvbox.native.backend={}",
        if b(q, "linux") { "unicorn2" } else { "dynarmic" }));
    json!({ "classpath": cp, "props": props })
}

// ---------------------------------------------------------------- 11. desktopLoginPlatform
fn desktop_login_platform(q: &Value) -> Value {
    let plat = s(q, "platform").to_lowercase();
    json!({ "install": plat == "windows" || plat == "macos" })
}

// ---------------------------------------------------------------- 12. dartBinaryName
fn dart_binary_name(q: &Value) -> Value {
    json!({ "binary": if b(q, "windows") { "dart.exe" } else { "dart" } })
}

// ---------------------------------------------------------------- 13. playAccount
fn play_account(q: &Value) -> Value {
    let provider = s(q, "provider");
    let credential = s(q, "credential").trim();
    let acc = if provider == "quark" && !credential.is_empty() {
        Some(json!({ "provider": "quark", "owner": s(q, "owner"), "credential": credential }))
    } else { None };
    json!({ "account": acc })
}

// ---------------------------------------------------------------- 14. rememberPlayHeaders
fn header_signature(headers: &Value) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(m) = headers.as_object() {
        let mut keys: Vec<&String> = m.keys().collect();
        keys.sort();
        for k in keys {
            let v = m.get(k).and_then(Value::as_str).unwrap_or("");
            parts.push(format!("{}\u{1}{}", k.to_lowercase(), v));
        }
    }
    parts.join("\u{2}")
}
fn account_eq(a: &Value, b: &Value) -> bool {
    if a.is_null() || b.is_null() { return a.is_null() && b.is_null(); }
    a["provider"] == b["provider"] && a["owner"] == b["owner"] && a["credential"] == b["credential"]
}
fn remember_play_headers(q: &Value) -> Value {
    let headers = obj(q, "headers");
    let account = obj(q, "account");
    let mut seq = i(q, "seq");
    let entries = arr(q, "entries");
    let sig = header_signature(headers);
    for e in entries {
        let key = obj(e, "key");
        if key.get(0).unwrap_or(&Value::Null) == account && key.get(1).and_then(Value::as_str) == Some(sig.as_str()) {
            return json!({ "token": s(e, "token"), "reused": true, "evicted": Value::Null, "seq": seq });
        }
    }
    let token = if account.is_null() {
        let t = format!("h{}", seq);
        seq += 1;
        t
    } else {
        format!("a{}", format!("tok{}", seq))
    };
    let evicted = if entries.len() + 1 > 400 {
        entries.first().and_then(|v| v.get("token")).and_then(Value::as_str)
    } else { None };
    json!({ "token": token, "reused": false, "evicted": evicted, "seq": seq })
}

// ---------------------------------------------------------------- 15. playHeaderDecision
fn play_header_decision(q: &Value) -> Value {
    let token = s(q, "headerToken");
    let stored = obj(q, "stored");
    let current = obj(q, "currentAccount");
    if !token.is_empty() && token.starts_with('a') && !account_eq(stored, current) {
        return json!({ "ok": false, "status": 403, "reason": "播放会话已失效" });
    }
    let reason = if token.is_empty() { "no-token" }
        else if stored.is_null() { "legacy-missing" } else { "headers" };
    json!({ "ok": true, "status": 200, "reason": reason })
}

// ---------------------------------------------------------------- 16. clearPlaySession
fn clear_play_session(q: &Value) -> Value {
    let provider = s(q, "provider");
    let mut rm_tokens = Vec::new();
    let mut kept_tokens = Vec::new();
    for t in arr(q, "tokens") {
        let acc = obj(t, "account");
        let matched = !acc.is_null() && (provider.is_empty()
            || acc.get("provider").and_then(Value::as_str) == Some(provider));
        if matched { rm_tokens.push(t.clone()); } else { kept_tokens.push(t.clone()); }
    }
    let mut rm_vods = Vec::new();
    for v in arr(q, "vods") {
        let p = s(v, "provider");
        if provider.is_empty() || p == provider { rm_vods.push(v.clone()); }
    }
    json!({ "removedTokens": rm_tokens, "removedVods": rm_vods, "keptTokens": kept_tokens })
}

// ---------------------------------------------------------------- 17. vodTransferInit
fn vod_transfer_init(q: &Value) -> Value {
    let ready = b(q, "ready");
    let mode = if ready { "HTTP Range 并发预读" } else { "等待 HTTP 响应" };
    let disk = if ready && !b(q, "cacheEnabled") { "未启用" } else { "尚未写入" };
    json!({ "mode": mode, "disk": disk, "parallel": ready })
}

// ---------------------------------------------------------------- 18. vodTransferMode
fn vod_transfer_mode(q: &Value) -> Value {
    let ready = b(q, "ready");
    let m3u8 = b(q, "looksM3u8");
    let dash = b(q, "looksDash");
    let persist = b(q, "persist");
    let seq = b(q, "sequential");
    if ready {
        return json!({ "mode": "HTTP Range 并发预读", "disk": "尚未写入", "sequentialHits": 0 });
    }
    let mut mode = if m3u8 { "HLS 分片" } else if dash { "DASH 分片" } else { "HTTP 顺序转发" };
    if seq { mode = "HTTP 顺序转发"; }
    let disk = if !persist { "响应不允许缓存" } else { "尚未写入" };
    json!({ "mode": mode, "disk": disk, "sequentialHits": if seq { 1 } else { 0 } })
}

// ---------------------------------------------------------------- 19. vodTransferReceived
fn vod_transfer_received(q: &Value) -> Value {
    let mut samples: Vec<(i64, i64)> = arr(q, "samples").iter()
        .filter_map(|v| v.as_array().and_then(|a| Some((a.first()?.as_i64()?, a.get(1)?.as_i64()?))))
        .collect();
    let now = i(q, "nowBucket");
    let mut delta = i(q, "add");
    if let Some(last) = samples.last() {
        if last.0 == now {
            delta += last.1;
            samples.pop();
        }
    }
    samples.push((now, delta));
    if samples.len() > 8 { samples.remove(0); }
    let total: i64 = samples.iter().filter(|(bucket, _)| now - bucket < 8).map(|(_, c)| c).sum();
    let prev: i64 = arr(q, "samples").iter().filter_map(|v| v.as_array().and_then(|a| a.get(1)?.as_i64())).sum();
    json!({
        "networkBytes": prev + i(q, "add"),
        "bytesPerSecond": total as f64 / 2.0,
        "samples": samples.iter().map(|(b, c)| json!([b, c])).collect::<Vec<_>>(),
    })
}

// ---------------------------------------------------------------- 20. vodTransferHitRate
fn hit_rate_str(disk_hits: i64, memory_hits: i64, downloads: i64) -> String {
    let hits = disk_hits + memory_hits;
    let all = downloads + hits;
    if all == 0 { "暂无采样".into() } else { format!("{:.1}%", 100.0 * hits as f64 / all as f64) }
}
fn vod_transfer_hit_rate(q: &Value) -> Value {
    json!({ "hitRate": hit_rate_str(i(q, "diskHits"), i(q, "memoryHits"), i(q, "downloads")) })
}

// ---------------------------------------------------------------- 21. vodTransferSnapshot
fn vod_transfer_snapshot(q: &Value) -> Value {
    if !b(q, "ready") { return Value::Null; }
    let st = obj(q, "stats");
    json!({
        "mode": s(st, "mode"),
        "width": i(q, "maxParallel"),
        "remembered": obj(q, "remembered"),
        "adjustment": s(q, "adjustment"),
        "active": i(st, "active"),
        "peak": i(st, "peak"),
        "retries": i(st, "retries"),
        "networkBytes": i(st, "networkBytes"),
        "storedBytes": i(st, "storedBytes"),
        "disk": s(st, "disk"),
        "memoryHits": i(st, "memoryHits"),
        "diskHits": i(st, "diskHits"),
    })
}

// ---------------------------------------------------------------- 22/23. rangeConcurrencyAdjustment / Remembered
const ADJUST_REASONS: &[(&str, &str)] = &[
    ("restoreHint", "沿用上集并发"),
    ("resume", "暂停后恢复已验证并发"),
    ("throttle", "HTTP 429 限流退避"),
    ("startup", "常规预读"),
    ("slowGrowth", "增速不足 20%，回退"),
    ("bufferEnough", "缓冲充足，降低并发"),
    ("bufferShortRecover", "缓冲不足，恢复常规预读"),
    ("probeUp", "缓冲持续不足，试升并发"),
];
fn range_concurrency_adjustment(q: &Value) -> Value {
    let reason = ADJUST_REASONS.iter().find(|(k, _)| *k == s(q, "action"))
        .map(|(_, v)| *v).unwrap_or("");
    json!({ "adjustment": reason })
}
fn range_concurrency_remembered(q: &Value) -> Value {
    json!({ "remembered": i(q, "stable").min(i(q, "ceiling")) })
}

// ---------------------------------------------------------------- 24. transferSectionText
fn mib(n: f64) -> String {
    format!("{:.2}", n / 1048576.0)
}
fn transfer_section_text(q: &Value) -> Value {
    let mode = s(q, "mode");
    let parallel = mode == "HTTP Range 并发预读";
    let non_segment = !mode.starts_with("HLS") && !mode.starts_with("DASH");
    let mut lines: Vec<String> = vec![format!("实时取流 · {}", mode)];
    if !s(q, "reason").is_empty() { lines.push(s(q, "reason").into()); }
    if parallel {
        lines.push(format!("在途请求 {} / {}  ·  峰值 {}  ·  重试 {}",
            i(q, "active"), i(q, "width"), i(q, "peak"), i(q, "retries")));
        let rem = match q.get("remembered").and_then(Value::as_i64) {
            Some(n) => format!("并发记忆 {} 路", n),
            None => "未沿用历史并发".into(),
        };
        lines.push(format!("{}  ·  {}", rem, s(q, "adjustment")));
    }
    if non_segment {
        lines.push(format!("近 2 秒下载 {} MiB/s  ·  已收 {} MiB",
            mib(num(q, "bytesPerSecond").unwrap_or(0.0)), mib(num(q, "networkBytes").unwrap_or(0.0))));
    }
    let mut buf = Vec::new();
    if let Some(ahead) = num(q, "ahead") { buf.push(format!("已缓冲 {:.1} 秒", ahead)); }
    if let Some(bitrate) = num(q, "bitrate") {
        if bitrate > 0.0 { buf.push(format!("片源码率 {:.2} Mb/s", bitrate / 1000000.0)); }
    }
    if !buf.is_empty() { lines.push(buf.join("  ·  ")); }
    if parallel {
        lines.push(format!("磁盘缓存  {}  ·  累计写入 {} MiB", s(q, "disk"), mib(num(q, "storedBytes").unwrap_or(0.0))));
        lines.push(format!("块命中率 {}  ·  内存 {} 次  ·  磁盘 {} 次",
            hit_rate_str(i(q, "diskHits"), i(q, "memoryHits"), i(q, "downloads")),
            i(q, "memoryHits"), i(q, "diskHits")));
    } else if non_segment {
        let cache = if b(q, "sequentialWriter") { "已启用顺序写入" } else { s(q, "disk") };
        lines.push(format!("缓存  {}  ·  命中 {} 次", cache, i(q, "sequentialHits")));
    }
    json!({ "lines": lines, "parallel": parallel })
}

// ---------------------------------------------------------------- 25. transferSampleValid
fn transfer_sample_valid(q: &Value) -> Value {
    let valid = b(q, "mounted") && !b(q, "exiting") && b(q, "sameController")
        && !b(q, "ephemeral") && !b(q, "live") && b(q, "sameTransfer");
    json!({ "valid": valid })
}

// ---------------------------------------------------------------- 26. vodTransferLookup
fn vod_transfer_lookup(q: &Value) -> Value {
    let url = s(q, "url");
    let prefix = s(q, "prefix");
    let stats = if url.starts_with(prefix) && b(q, "found") && b(q, "valid") {
        Some(json!({ "url": url, "valid": true, "prefix": prefix }))
    } else { None };
    json!({ "stats": stats })
}

// ---------------------------------------------------------------- 30/29. unevenCadence
fn uneven_cadence(q: &Value) -> Value {
    let fps = num(q, "fps").unwrap_or(0.0);
    let hz = num(q, "hz").unwrap_or(0.0);
    let uneven = if fps <= 0.0 { false } else {
        let ratio = hz / fps;
        (ratio - ratio.round()).abs() > 0.01
    };
    json!({ "uneven": uneven })
}

// ---------------------------------------------------------------- 31. memoryBlockDelivery
fn memory_block_delivery(q: &Value) -> Value {
    let idx = i(q, "index");
    let delivered = arr(q, "delivered").iter().any(|v| v.as_i64() == Some(idx));
    json!({ "counted": delivered, "memoryHits": i(q, "memoryHits") + if delivered { 1 } else { 0 } })
}

// ---------------------------------------------------------------- 32. cacheWriteStats
fn cache_write_stats(q: &Value) -> Value {
    let saved = b(q, "saved");
    let stored = i(q, "storedBytes") + if saved { i(q, "length") } else { 0 };
    let disk = if saved { "已写入" } else { s(q, "disk") };
    json!({ "storedBytes": stored, "disk": disk })
}

// ---------------------------------------------------------------- 33. diagnosisReason
fn diagnosis_reason(q: &Value) -> Value {
    let reason = if i(q, "httpStatus") == 200 { "HTTP 200，服务器未按区间返回" } else { "" };
    json!({ "reason": reason })
}

fn num<'a>(q: &'a Value, key: &str) -> Option<f64> {
    q.get(key).and_then(Value::as_f64)
        .or_else(|| q.get(key).and_then(Value::as_i64).map(|v| v as f64))
}

// ---------------------------------------------------------------- 分派
pub fn dispatch_v375(machine: &str, q: &Value) -> Option<String> {
    let out = match machine {
        "quarkLinePattern" => quark_line_pattern_op(q),
        "driveHintFromFlag" => drive_hint_from_flag(q),
        "driveHintFromMessage" => drive_hint_from_message(q),
        "supportsPlaybackScanLine" => supports_playback_scan_line(q),
        "authProviderOf" => auth_provider_of(q),
        "otherDrive" => other_drive_op(q),
        "extractQuarkShare" => extract_quark_share(q),
        "boundQuarkUrlDecision" => bound_quark_url_decision(q),
        "androidCacheBridge" => android_cache_bridge(q),
        "androidCacheClasspath" => android_cache_classpath(q),
        "desktopLoginPlatform" => desktop_login_platform(q),
        "dartBinaryName" => dart_binary_name(q),
        "playAccount" => play_account(q),
        "rememberPlayHeaders" => remember_play_headers(q),
        "playHeaderDecision" => play_header_decision(q),
        "clearPlaySession" => clear_play_session(q),
        "vodTransferInit" => vod_transfer_init(q),
        "vodTransferMode" => vod_transfer_mode(q),
        "vodTransferReceived" => vod_transfer_received(q),
        "vodTransferHitRate" => vod_transfer_hit_rate(q),
        "vodTransferSnapshot" => vod_transfer_snapshot(q),
        "rangeConcurrencyAdjustment" => range_concurrency_adjustment(q),
        "rangeConcurrencyRemembered" => range_concurrency_remembered(q),
        "transferSectionText" => transfer_section_text(q),
        "transferSampleValid" => transfer_sample_valid(q),
        "vodTransferLookup" => vod_transfer_lookup(q),
        "quarkDownload404" => quark_download_404_op(q),
        "driveProviderFromFlag" => drive_provider_from_flag(q),
        "driveProviderFromMessage" => drive_provider_from_message(q),
        "unevenCadence" => uneven_cadence(q),
        "memoryBlockDelivery" => memory_block_delivery(q),
        "cacheWriteStats" => cache_write_stats(q),
        "diagnosisReason" => diagnosis_reason(q),
        _ => return None,
    };
    Some(out.to_string())
}

pub fn verify_v375_test_contract() -> Value {
    let mut files = 0;
    let mut cases = 0;
    let mut expects = 0;
    let mut failures = Vec::new();
    for row in UPSTREAM_V375_NEW_TEST_CONTRACT {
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
    let ok = files == V375_TEST_FILES as i64
        && cases == V375_TEST_CASES as i64
        && expects == V375_TEST_EXPECTS as i64
        && failures.is_empty();
    json!({
        "ok": ok, "files": files, "cases": cases, "expects": expects,
        "expected": { "files": V375_TEST_FILES, "cases": V375_TEST_CASES, "expects": V375_TEST_EXPECTS },
        "failures": failures,
    })
}

pub fn verify_v375() -> Value {
    let mut checked = 0;
    let mut failures = Vec::new();
    for row in UPSTREAM_V375_PROD_ASSERTIONS {
        let q: Value = serde_json::from_str(row.4).unwrap_or(Value::Null);
        let actual = dispatch_v375(row.3, &q);
        checked += 1;
        let matches = match actual.as_deref() {
            None => false,
            Some(a) => {
                if a == row.5 { true } else {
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
        "total": V375_ASSERTION_COUNT,
        "failures": failures,
        "testContract": verify_v375_test_contract(),
        "upstreamHead": UPSTREAM_HEAD,
        "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
    })
}

pub fn handle(q: &Value) -> Value {
    match s(q, "action") {
        "verify" => verify_v375(),
        "verifyTestContract" => verify_v375_test_contract(),
        "audit" => {
            let mut by_machine = serde_json::Map::new();
            for row in UPSTREAM_V375_PROD_ASSERTIONS {
                *by_machine.entry(row.3.to_string()).or_insert(json!(0)) =
                    json!(by_machine.get(row.3).and_then(Value::as_i64).unwrap_or(0) + 1);
            }
            json!({
                "upstreamHead": UPSTREAM_HEAD,
                "upstreamCommits": UPSTREAM_COMMITS,
                "upstreamFiles": UPSTREAM_FILES,
                "v375Algorithms": V375_ALGORITHM_COUNT,
                "v375Assertions": V375_ASSERTION_COUNT,
                "newTestFiles": V375_TEST_FILES,
                "newTestCases": V375_TEST_CASES,
                "newTestExpects": V375_TEST_EXPECTS,
                "onlineAssertions": crate::services::v366_full_assertions_ops::V366_ONLINE_TOTAL,
                "byMachine": by_machine,
            })
        }
        "testContract" => {
            let items: Vec<Value> = UPSTREAM_V375_NEW_TEST_CONTRACT.iter().map(|r| json!({
                "file": r.0, "lines": r.1, "cases": r.2, "expects": r.3,
                "groups": serde_json::from_str::<Value>(r.4).unwrap_or(Value::Null),
            })).collect();
            json!({ "total": items.len(), "items": items })
        }
        "replay" => {
            let machine = s(q, "machine");
            json!({ "machine": machine, "actual": dispatch_v375(machine, q) })
        }
        _ => {
            let filter = s(q, "filter").to_ascii_lowercase();
            let items: Vec<Value> = UPSTREAM_V375_PROD_ASSERTIONS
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
    fn v375_vod_transfer_algorithms_zero_deviation() {
        let r = verify_v375();
        assert_eq!(r["checked"], V375_ASSERTION_COUNT as i64);
        assert_eq!(r["total"], V375_ASSERTION_COUNT as i64);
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
        let r374 = crate::services::v374_upstream_range_sync_ops::verify_v374();
        assert_eq!(r374["failures"].as_array().unwrap().len(), 0, "{}", r374);
        let r = crate::services::v366_full_assertions_ops::verify_all();
        assert_eq!(r["checked"], 677);
        assert_eq!(r["failures"].as_array().unwrap().len(), 0, "{}", r);
    }

    #[test]
    fn edge_cases_match_upstream_semantics() {
        assert_eq!(quark_line_pattern("夸父原画"), true);
        assert_eq!(quark_line_pattern("Quark"), true);
        assert_eq!(quark_line_pattern("UC智能"), false);
        assert_eq!(supports_playback_scan_line(&json!({"flag":"UC智能","windows":false,"macOS":true}))["supported"], false);
        assert_eq!(supports_playback_scan_line(&json!({"flag":"UC智能","windows":true,"macOS":false}))["supported"], true);
        assert_eq!(hit_rate_str(0, 0, 0), "暂无采样");
        assert_eq!(uneven_cadence(&json!({"fps":30,"hz":60}))["uneven"], false);
        assert_eq!(uneven_cadence(&json!({"fps":25,"hz":60}))["uneven"], true);
    }
}
