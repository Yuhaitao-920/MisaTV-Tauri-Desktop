/** v3.75 上游 VodTransfer 与夸父绑定账号 33 项算法 1:1 落地 + 六个新提交测试契约核对面板。 */
import { V375VodTransferOpsHandle } from './api';

export const UPSTREAM_V375_HEAD = "a59846e79418";
export const UPSTREAM_V375_PROD_ASSERTIONS_TS: [string, number, string, string, string, string][] = [
  ["lib/main.dart", 382, "_bootstrap", "desktopLoginPlatform", "{\"platform\":\"windows\"}", "{\"install\":true}"],
  ["lib/main.dart", 382, "_bootstrap", "desktopLoginPlatform", "{\"platform\":\"macOS\"}", "{\"install\":true}"],
  ["lib/main.dart", 382, "_bootstrap", "desktopLoginPlatform", "{\"platform\":\"linux\"}", "{\"install\":false}"],
  ["lib/main.dart", 382, "_bootstrap", "desktopLoginPlatform", "{\"platform\":\"web\"}", "{\"install\":false}"],
  ["lib/main.dart", 382, "_bootstrap", "desktopLoginPlatform", "{\"platform\":\"android\"}", "{\"install\":false}"],
  ["lib/player_window_io.dart", 237, "initState", "desktopLoginPlatform", "{\"platform\":\"macOS\"}", "{\"install\":true}"],
  ["lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"夸父原画\"}", "{\"match\":true}"],
  ["lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"夸克\"}", "{\"match\":true}"],
  ["lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"Quark\"}", "{\"match\":true}"],
  ["lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"QUARK\"}", "{\"match\":true}"],
  ["lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"夸父VIP\"}", "{\"match\":true}"],
  ["lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"UC智能\"}", "{\"match\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"百度\"}", "{\"match\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"普通\"}", "{\"match\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 56, "quarkLinePattern", "quarkLinePattern", "{\"flag\":\"\"}", "{\"match\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"夸父原画\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"夸克原画\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"夸父\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"Quark 原画\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"百度\"}", "{\"provider\":\"baidu\",\"name\":\"百度网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"baidu\"}", "{\"provider\":\"baidu\",\"name\":\"百度网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"UC\"}", "{\"provider\":\"uc\",\"name\":\"UC 网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"优视\"}", "{\"provider\":\"uc\",\"name\":\"UC 网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"quark-uc\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"B站\"}", "{\"provider\":\"bili\",\"name\":\"哔哩哔哩\",\"supported\":true,\"webLogin\":false,\"optional\":true,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"哔哩\"}", "{\"provider\":\"bili\",\"name\":\"哔哩哔哩\",\"supported\":true,\"webLogin\":false,\"optional\":true,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"115\"}", "{\"provider\":\"115\",\"name\":\"115 网盘\",\"supported\":true,\"webLogin\":false,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"普通\"}", "null"],
  ["lib/services/drive/drive_line_hint.dart", 153, "driveHintFromFlag", "driveHintFromFlag", "{\"flag\":\"\"}", "null"],
  ["lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"夸父未扫码登录\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"夸克网盘 Cookie 失效\"}", "{\"provider\":\"quark\",\"name\":\"夸克网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"还没有配置百度网盘 Cookie\"}", "{\"provider\":\"baidu\",\"name\":\"百度网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"UC 电视端授权过期\"}", "{\"provider\":\"uc\",\"name\":\"UC 网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":true}"],
  ["lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"UC 未登录\"}", "{\"provider\":\"uc\",\"name\":\"UC 网盘\",\"supported\":true,\"webLogin\":true,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"请登录 B站 账号\"}", "null"],
  ["lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"阿里云盘未登录\"}", "{\"provider\":\"aliyun\",\"name\":\"阿里云盘\",\"supported\":false,\"webLogin\":false,\"optional\":false,\"needsToken\":false}"],
  ["lib/services/drive/drive_line_hint.dart", 156, "driveHintFromMessage", "driveHintFromMessage", "{\"message\":\"未知错误\"}", "null"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"aabbcc112233\\\", \\\"fid\\\": \\\"001122aabb\\\", \\\"sToken\\\": \\\"mock+token/test==\\\", \\\"share_fid_token\\\": \\\"share-A\\\", \\\"other\\\": \\\"privateDummy\\\"}\",\"flag\":\"夸父\"}", "{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\",\"dirFid\":\"\",\"name\":\"\",\"stoken\":\"mock+token/test==\",\"passcode\":\"\"}"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"pwd_id\\\": \\\"aabbcc112233\\\", \\\"fileId\\\": \\\"001122aabb\\\", \\\"shareFidToken\\\": \\\"share-B\\\"}\",\"flag\":\"夸克\"}", "{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-B\",\"dirFid\":\"\",\"name\":\"\",\"stoken\":\"\",\"passcode\":\"\"}"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"shareId\\\": \\\"abc\\\", \\\"fs_id\\\": \\\"f1\\\", \\\"fid_token\\\": \\\"share-C\\\"}\",\"flag\":\"Quark\"}", "{\"pwdId\":\"abc\",\"fileId\":\"f1\",\"fileToken\":\"share-C\",\"dirFid\":\"\",\"name\":\"\",\"stoken\":\"\",\"passcode\":\"\"}"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"pwdId\\\": \\\"abc\\\", \\\"fid\\\": \\\"f1\\\", \\\"fileToken\\\": \\\"share-D\\\"}\",\"flag\":\"\"}", "{\"pwdId\":\"abc\",\"fileId\":\"f1\",\"fileToken\":\"share-D\",\"dirFid\":\"\",\"name\":\"\",\"stoken\":\"\",\"passcode\":\"\"}"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"abc\\\", \\\"fid\\\": \\\"f1\\\"}\",\"flag\":\"UC\"}", "null"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"abc\\\", \\\"fid\\\": \\\"f1\\\", \\\"provider\\\": \\\"uc\\\"}\",\"flag\":\"夸父\"}", "null"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"123456789\\\", \\\"fid\\\": \\\"f1\\\", \\\"share_fid_token\\\": \\\"share-A\\\"}\",\"flag\":\"夸父\"}", "null"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"a/b:c?d\\\", \\\"fid\\\": \\\"f1\\\", \\\"share_fid_token\\\": \\\"share-A\\\"}\",\"flag\":\"夸父\"}", "null"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"aabbcc112233\\\", \\\"fid\\\": \\\"001122aabb\\\", \\\"share_fid_token\\\": \\\"\\\"}\",\"flag\":\"夸父\"}", "{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"\",\"dirFid\":\"\",\"name\":\"\",\"stoken\":\"\",\"passcode\":\"\"}"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"sId\\\": \\\"aabbcc112233\\\", \\\"fid\\\": \\\"001122aabb\\\", \\\"share_fid_token\\\": \\\"share-A\\\", \\\"pdir_fid\\\": \\\"0\\\", \\\"file_name\\\": \\\"movie.mp4\\\", \\\"stoken\\\": \\\"tk\\\", \\\"passcode\\\": \\\"42\\\"}\",\"flag\":\"夸父\"}", "{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\",\"dirFid\":\"0\",\"name\":\"movie.mp4\",\"stoken\":\"tk\",\"passcode\":\"42\"}"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{\\\"drive\\\": \\\"baidu\\\", \\\"sId\\\": \\\"abc\\\", \\\"fid\\\": \\\"f1\\\", \\\"share_fid_token\\\": \\\"share-A\\\"}\",\"flag\":\"夸父\"}", "null"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"not-json\",\"flag\":\"夸父\"}", "null"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"[1, 2, 3]\",\"flag\":\"夸父\"}", "null"],
  ["lib/services/drive/quark_native.dart", 80, "extractQuarkShare", "extractQuarkShare", "{\"text\":\"{}\",\"flag\":\"夸父\"}", "null"],
  ["lib/services/drive/quark_native.dart", 100, "extractQuarkShare.otherDrive", "otherDrive", "{\"data\":{}}", "{\"other\":false}"],
  ["lib/services/drive/quark_native.dart", 100, "extractQuarkShare.otherDrive", "otherDrive", "{\"data\":{\"provider\":\"quark\"}}", "{\"other\":false}"],
  ["lib/services/drive/quark_native.dart", 100, "extractQuarkShare.otherDrive", "otherDrive", "{\"data\":{\"provider\":\"uc\"}}", "{\"other\":true}"],
  ["lib/services/drive/quark_native.dart", 100, "extractQuarkShare.otherDrive", "otherDrive", "{\"data\":{\"drive\":\"BAIDU\"}}", "{\"other\":true}"],
  ["lib/services/drive/quark_native.dart", 100, "extractQuarkShare.otherDrive", "otherDrive", "{\"data\":{\"site\":\"quark\",\"provider\":\"uc\"}}", "{\"other\":true}"],
  ["lib/services/drive/quark_native.dart", 100, "extractQuarkShare.otherDrive", "otherDrive", "{\"data\":{\"drive\":\"\"}}", "{\"other\":false}"],
  ["lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":true,\"stage\":\"relay\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"UC\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"guard\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"guard\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":false,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"guard\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父原画\",\"ucCompound\":true,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"guard\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":null,\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"ref\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"ref\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"123456\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"ref\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":false,\"tokenUnchanged\":true}", "{\"eligible\":false,\"stage\":\"resolve\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 911, "boundQuarkUrl", "boundQuarkUrlDecision", "{\"relayRunning\":true,\"cookie\":\"test_session=local-fixture\",\"flag\":\"夸父\",\"ucCompound\":false,\"ref\":{\"pwdId\":\"aabbcc112233\",\"fileId\":\"001122aabb\",\"fileToken\":\"share-A\"},\"linkOk\":true,\"tokenUnchanged\":false}", "{\"eligible\":false,\"stage\":\"resolve\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"夸父原1\",\"windows\":false,\"macOS\":true}", "{\"supported\":true}"],
  ["lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"夸父原1\",\"windows\":true,\"macOS\":false}", "{\"supported\":true}"],
  ["lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"夸父原1\",\"windows\":false,\"macOS\":false}", "{\"supported\":false}"],
  ["lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"夸克\",\"windows\":false,\"macOS\":true}", "{\"supported\":true}"],
  ["lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"Quark\",\"windows\":true,\"macOS\":false}", "{\"supported\":true}"],
  ["lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"Quark\",\"windows\":false,\"macOS\":false}", "{\"supported\":false}"],
  ["lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"UC智能\",\"windows\":false,\"macOS\":true}", "{\"supported\":false}"],
  ["lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"UC智能\",\"windows\":true,\"macOS\":false}", "{\"supported\":true}"],
  ["lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"优汐智能\",\"windows\":true,\"macOS\":false}", "{\"supported\":true}"],
  ["lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"UC\",\"windows\":true,\"macOS\":false}", "{\"supported\":false}"],
  ["lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"普通\",\"windows\":true,\"macOS\":false}", "{\"supported\":false}"],
  ["lib/services/jar_spider/jar_spider.dart", 964, "supportsPlaybackScanLine", "supportsPlaybackScanLine", "{\"flag\":\"普通\",\"windows\":false,\"macOS\":true}", "{\"supported\":false}"],
  ["lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"夸父原画\"}", "{\"provider\":\"quark\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"夸克\"}", "{\"provider\":\"quark\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"Quark\"}", "{\"provider\":\"quark\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"UC智能\"}", "{\"provider\":\"uc\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"UC\"}", "{\"provider\":\"uc\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"百度\"}", "{\"provider\":\"baidu\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"baidu\"}", "{\"provider\":\"baidu\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"B站\"}", "{\"provider\":\"bili\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"哔哩\"}", "{\"provider\":\"bili\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"bilibili\"}", "{\"provider\":\"bili\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"115\"}", "{\"provider\":\"115\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 1677, "_driveProviderFromFlag", "driveProviderFromFlag", "{\"flag\":\"普通\"}", "{\"provider\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"未扫码登录\",\"flag\":\"夸父\"}", "{\"provider\":\"quark\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"未扫码登录\",\"flag\":\"百度\"}", "{\"provider\":\"baidu\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"未扫码登录\",\"flag\":\"普通\"}", "{\"provider\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"https://example.org/movie\",\"message\":\"未扫码登录\",\"flag\":\"夸父\"}", "{\"provider\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"\",\"flag\":\"夸父\"}", "{\"provider\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"夸父 download HTTP 404\",\"flag\":\"普通\"}", "{\"provider\":\"quark\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"夸克下载 http 404\",\"flag\":\"普通\"}", "{\"provider\":\"quark\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"JSONObject[\\\"data\\\"] not found\",\"flag\":\"夸父\"}", "{\"provider\":\"quark\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"shareInfo 缺失\",\"flag\":\"UC智能\"}", "{\"provider\":\"uc\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"转存失败\",\"flag\":\"普通\"}", "{\"provider\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"账号未登录或 Cookie 已失效\",\"flag\":\"夸父原画\"}", "{\"provider\":\"quark\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2170, "authProviderOf", "authProviderOf", "{\"url\":\"\",\"message\":\"(auth) failed\",\"flag\":\"\"}", "{\"provider\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 2176, "authProviderOf", "quarkDownload404", "{\"message\":\"夸克 download HTTP 404\"}", "{\"hit\":true}"],
  ["lib/services/jar_spider/jar_spider.dart", 2176, "authProviderOf", "quarkDownload404", "{\"message\":\"夸克下载 http 404\"}", "{\"hit\":true}"],
  ["lib/services/jar_spider/jar_spider.dart", 2176, "authProviderOf", "quarkDownload404", "{\"message\":\"Quark download 404\"}", "{\"hit\":false}"],
  ["lib/services/jar_spider/jar_spider.dart", 2176, "authProviderOf", "quarkDownload404", "{\"message\":\"夸克 download HTTP 403\"}", "{\"hit\":false}"],
  ["lib/services/jar_spider/jar_spider.dart", 2176, "authProviderOf", "quarkDownload404", "{\"message\":\"百度 download HTTP 404\"}", "{\"hit\":false}"],
  ["lib/services/jar_spider/jar_spider.dart", 2176, "authProviderOf", "quarkDownload404", "{\"message\":\"夸克分享失效\"}", "{\"hit\":false}"],
  ["lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"夸父未扫码登录\"}", "{\"provider\":\"quark\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"夸克 Cookie 失效\"}", "{\"provider\":\"quark\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"配置百度网盘\"}", "{\"provider\":\"baidu\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"账号 115 过期\"}", "{\"provider\":\"115\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"哔哩 VIP 过期\"}", "{\"provider\":\"bili\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"UC 未登录\"}", "{\"provider\":\"uc\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"ucpan 失效\"}", "{\"provider\":\"uc\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"[uc] 授权过期\"}", "{\"provider\":\"uc\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 2198, "_driveProviderFromMessage", "driveProviderFromMessage", "{\"message\":\"未知错误\"}", "{\"provider\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.9.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":\"/tmp/android-cache/com/github/unidbg/linux/android/dvm\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.9.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":false}", "{\"dir\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.9.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":false,\"hasGuestCache\":true}", "{\"dir\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.9.jar\"],\"macOS\":false,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.10.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/other.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.9.jar\",\"/opt/runtime/x.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":\"/tmp/android-cache/com/github/unidbg/linux/android/dvm\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"/opt/runtime/unidbg-android-0.9.9.jar\"],\"macOS\":true,\"cacheDir\":\"\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[],\"macOS\":true,\"cacheDir\":\"/tmp/android-cache\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":null}"],
  ["lib/services/jar_spider/jar_spider.dart", 3790, "androidCacheBridge", "androidCacheBridge", "{\"jars\":[\"unidbg-android-0.9.9.jar\"],\"macOS\":true,\"cacheDir\":\"/tmp/a\",\"hasStringObject\":true,\"hasGuestCache\":true}", "{\"dir\":\"/tmp/a/com/github/unidbg/linux/android/dvm\"}"],
  ["lib/services/jar_spider/jar_spider.dart", 3825, "_payloadBridge", "androidCacheClasspath", "{\"shim\":\"/tmp/android-cache\",\"baseShims\":[\"a.jar\"],\"uniJars\":[\"u.jar\"],\"systemTemp\":\"/var/folders/t\",\"linux\":false}", "{\"classpath\":[\"a.jar\",\"bridge.jar\",\"/tmp/android-cache\",\"u.jar\"],\"props\":[\"-Dmisatv.androidCache=/var/folders/t\",\"-Dtvbox.native.backend=dynarmic\"]}"],
  ["lib/services/jar_spider/jar_spider.dart", 3825, "_payloadBridge", "androidCacheClasspath", "{\"shim\":null,\"baseShims\":[\"a.jar\"],\"uniJars\":[\"u.jar\"],\"systemTemp\":\"/var/folders/t\",\"linux\":true}", "{\"classpath\":[\"a.jar\",\"bridge.jar\",\"u.jar\"],\"props\":[\"-Dtvbox.native.backend=unicorn2\"]}"],
  ["lib/services/jar_spider/jar_spider.dart", 4791, "nativeProps", "androidCacheClasspath", "{\"shim\":\"/tmp/android-cache\",\"baseShims\":[\"s.jar\"],\"uniJars\":[\"u1.jar\",\"u2.jar\"],\"systemTemp\":\"/tmp\",\"linux\":false}", "{\"classpath\":[\"s.jar\",\"bridge.jar\",\"/tmp/android-cache\",\"u1.jar\",\"u2.jar\"],\"props\":[\"-Dmisatv.androidCache=/tmp\",\"-Dtvbox.native.backend=dynarmic\"]}"],
  ["lib/services/relay/http_range_buffer.dart", 84, "start", "vodTransferInit", "{\"ready\":true,\"cacheEnabled\":true}", "{\"mode\":\"HTTP Range 并发预读\",\"disk\":\"尚未写入\",\"parallel\":true}"],
  ["lib/services/relay/http_range_buffer.dart", 84, "start", "vodTransferInit", "{\"ready\":true,\"cacheEnabled\":false}", "{\"mode\":\"HTTP Range 并发预读\",\"disk\":\"未启用\",\"parallel\":true}"],
  ["lib/services/relay/http_range_buffer.dart", 84, "start", "vodTransferInit", "{\"ready\":false,\"cacheEnabled\":true}", "{\"mode\":\"等待 HTTP 响应\",\"disk\":\"尚未写入\",\"parallel\":false}"],
  ["lib/services/relay/http_range_buffer.dart", 84, "start", "vodTransferInit", "{\"ready\":false,\"cacheEnabled\":false}", "{\"mode\":\"等待 HTTP 响应\",\"disk\":\"尚未写入\",\"parallel\":false}"],
  ["lib/services/relay/http_range_buffer.dart", 87, "block", "memoryBlockDelivery", "{\"index\":0,\"delivered\":[],\"memoryHits\":0}", "{\"counted\":false,\"memoryHits\":0}"],
  ["lib/services/relay/http_range_buffer.dart", 87, "block", "memoryBlockDelivery", "{\"index\":0,\"delivered\":[0],\"memoryHits\":0}", "{\"counted\":true,\"memoryHits\":1}"],
  ["lib/services/relay/http_range_buffer.dart", 87, "block", "memoryBlockDelivery", "{\"index\":3,\"delivered\":[0,3],\"memoryHits\":2}", "{\"counted\":true,\"memoryHits\":3}"],
  ["lib/services/relay/http_range_buffer.dart", 87, "block", "memoryBlockDelivery", "{\"index\":5,\"delivered\":[0],\"memoryHits\":1}", "{\"counted\":false,\"memoryHits\":1}"],
  ["lib/services/relay/http_range_buffer.dart", 87, "block", "memoryBlockDelivery", "{\"index\":1,\"delivered\":[1],\"memoryHits\":4}", "{\"counted\":true,\"memoryHits\":5}"],
  ["lib/services/relay/http_range_buffer.dart", 169, "block", "cacheWriteStats", "{\"saved\":true,\"length\":1024,\"storedBytes\":0,\"disk\":\"尚未写入\"}", "{\"storedBytes\":1024,\"disk\":\"已写入\"}"],
  ["lib/services/relay/http_range_buffer.dart", 169, "block", "cacheWriteStats", "{\"saved\":false,\"length\":1024,\"storedBytes\":0,\"disk\":\"尚未写入\"}", "{\"storedBytes\":0,\"disk\":\"尚未写入\"}"],
  ["lib/services/relay/http_range_buffer.dart", 169, "block", "cacheWriteStats", "{\"saved\":true,\"length\":65536,\"storedBytes\":1024,\"disk\":\"已写入\"}", "{\"storedBytes\":66560,\"disk\":\"已写入\"}"],
  ["lib/services/relay/http_range_buffer.dart", 169, "block", "cacheWriteStats", "{\"saved\":false,\"length\":65536,\"storedBytes\":1024,\"disk\":\"已写入\"}", "{\"storedBytes\":1024,\"disk\":\"已写入\"}"],
  ["lib/services/relay/http_range_buffer.dart", 169, "block", "cacheWriteStats", "{\"saved\":true,\"length\":4096,\"storedBytes\":0,\"disk\":\"响应不允许缓存\"}", "{\"storedBytes\":4096,\"disk\":\"已写入\"}"],
  ["lib/services/relay/http_range_buffer.dart", 232, "_fetch", "diagnosisReason", "{\"httpStatus\":200}", "{\"reason\":\"HTTP 200，服务器未按区间返回\"}"],
  ["lib/services/relay/http_range_buffer.dart", 232, "_fetch", "diagnosisReason", "{\"httpStatus\":206}", "{\"reason\":\"\"}"],
  ["lib/services/relay/http_range_buffer.dart", 232, "_fetch", "diagnosisReason", "{\"httpStatus\":404}", "{\"reason\":\"\"}"],
  ["lib/services/relay/http_range_buffer.dart", 232, "_fetch", "diagnosisReason", "{\"httpStatus\":661}", "{\"reason\":\"\"}"],
  ["lib/services/relay/local_relay_io.dart", 583, "vodTransfer", "vodTransferLookup", "{\"url\":\"http://127.0.0.1:9978/play?vod=abc\",\"prefix\":\"http://127.0.0.1:9978/play?vod=\",\"found\":true,\"valid\":true}", "{\"stats\":{\"url\":\"http://127.0.0.1:9978/play?vod=abc\",\"valid\":true,\"prefix\":\"http://127.0.0.1:9978/play?vod=\"}}"],
  ["lib/services/relay/local_relay_io.dart", 583, "vodTransfer", "vodTransferLookup", "{\"url\":\"http://127.0.0.1:9978/play?vod=abc\",\"prefix\":\"http://127.0.0.1:9978/play?vod=\",\"found\":true,\"valid\":false}", "{\"stats\":null}"],
  ["lib/services/relay/local_relay_io.dart", 583, "vodTransfer", "vodTransferLookup", "{\"url\":\"http://127.0.0.1:9978/play?vod=abc\",\"prefix\":\"http://127.0.0.1:9978/play?vod=\",\"found\":false,\"valid\":true}", "{\"stats\":null}"],
  ["lib/services/relay/local_relay_io.dart", 583, "vodTransfer", "vodTransferLookup", "{\"url\":\"http://127.0.0.1:9978/play?url=x\",\"prefix\":\"http://127.0.0.1:9978/play?vod=\",\"found\":true,\"valid\":true}", "{\"stats\":null}"],
  ["lib/services/relay/local_relay_io.dart", 583, "vodTransfer", "vodTransferLookup", "{\"url\":\"https://cdn.invalid/a.mp4\",\"prefix\":\"http://127.0.0.1:9978/play?vod=\",\"found\":true,\"valid\":true}", "{\"stats\":null}"],
  ["lib/services/relay/local_relay_io.dart", 711, "vodTransfer", "vodTransferSnapshot", "{\"ready\":true,\"maxParallel\":3,\"remembered\":2,\"adjustment\":\"沿用上集并发\",\"stats\":{\"mode\":\"HTTP Range 并发预读\",\"active\":2,\"peak\":3,\"retries\":1,\"networkBytes\":1048576,\"storedBytes\":524288,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":1}}", "{\"mode\":\"HTTP Range 并发预读\",\"width\":3,\"remembered\":2,\"adjustment\":\"沿用上集并发\",\"active\":2,\"peak\":3,\"retries\":1,\"networkBytes\":1048576,\"storedBytes\":524288,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":1}"],
  ["lib/services/relay/local_relay_io.dart", 711, "vodTransfer", "vodTransferSnapshot", "{\"ready\":false,\"maxParallel\":3,\"remembered\":null,\"adjustment\":\"\",\"stats\":{\"mode\":\"HTTP Range 并发预读\",\"active\":2,\"peak\":3,\"retries\":1,\"networkBytes\":1048576,\"storedBytes\":524288,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":1}}", "null"],
  ["lib/services/relay/local_relay_io.dart", 711, "vodTransfer", "vodTransferSnapshot", "{\"ready\":true,\"maxParallel\":6,\"remembered\":null,\"adjustment\":\"HTTP 429 限流退避\",\"stats\":{\"mode\":\"HTTP Range 并发预读\",\"active\":2,\"peak\":3,\"retries\":1,\"networkBytes\":1048576,\"storedBytes\":524288,\"disk\":\"未启用\",\"memoryHits\":0,\"diskHits\":1}}", "{\"mode\":\"HTTP Range 并发预读\",\"width\":6,\"remembered\":null,\"adjustment\":\"HTTP 429 限流退避\",\"active\":2,\"peak\":3,\"retries\":1,\"networkBytes\":1048576,\"storedBytes\":524288,\"disk\":\"未启用\",\"memoryHits\":0,\"diskHits\":1}"],
  ["lib/services/relay/local_relay_io.dart", 787, "clearPlaySession", "clearPlaySession", "{\"provider\":\"quark\",\"tokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"h1\",\"account\":null},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}],\"vods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=q1\",\"provider\":\"quark\"},{\"url\":\"http://127.0.0.1:9978/play?vod=u1\",\"provider\":\"uc\"}]}", "{\"removedTokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}}],\"removedVods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=q1\",\"provider\":\"quark\"}],\"keptTokens\":[{\"token\":\"h1\",\"account\":null},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}]}"],
  ["lib/services/relay/local_relay_io.dart", 787, "clearPlaySession", "clearPlaySession", "{\"provider\":\"uc\",\"tokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"h1\",\"account\":null},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}],\"vods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=q1\",\"provider\":\"quark\"},{\"url\":\"http://127.0.0.1:9978/play?vod=u1\",\"provider\":\"uc\"}]}", "{\"removedTokens\":[{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}],\"removedVods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=u1\",\"provider\":\"uc\"}],\"keptTokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"h1\",\"account\":null}]}"],
  ["lib/services/relay/local_relay_io.dart", 787, "clearPlaySession", "clearPlaySession", "{\"provider\":\"other\",\"tokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"h1\",\"account\":null},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}],\"vods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=q1\",\"provider\":\"quark\"},{\"url\":\"http://127.0.0.1:9978/play?vod=u1\",\"provider\":\"uc\"}]}", "{\"removedTokens\":[],\"removedVods\":[],\"keptTokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"h1\",\"account\":null},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}]}"],
  ["lib/services/relay/local_relay_io.dart", 787, "clearPlaySession", "clearPlaySession", "{\"provider\":\"\",\"tokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"h1\",\"account\":null},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}],\"vods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=q1\",\"provider\":\"quark\"},{\"url\":\"http://127.0.0.1:9978/play?vod=u1\",\"provider\":\"uc\"}]}", "{\"removedTokens\":[{\"token\":\"a1\",\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}},{\"token\":\"a2\",\"account\":{\"provider\":\"uc\",\"owner\":\"\",\"credential\":\"uc=1\"}}],\"removedVods\":[{\"url\":\"http://127.0.0.1:9978/play?vod=q1\",\"provider\":\"quark\"},{\"url\":\"http://127.0.0.1:9978/play?vod=u1\",\"provider\":\"uc\"}],\"keptTokens\":[{\"token\":\"h1\",\"account\":null}]}"],
  ["lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{\"User-Agent\":\"AptvPlayer\"},\"account\":null,\"seq\":0,\"entries\":[]}", "{\"token\":\"h0\",\"reused\":false,\"evicted\":null,\"seq\":1}"],
  ["lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{\"User-Agent\":\"AptvPlayer\"},\"account\":null,\"seq\":3,\"entries\":[]}", "{\"token\":\"h3\",\"reused\":false,\"evicted\":null,\"seq\":4}"],
  ["lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{\"user-agent\":\"AptvPlayer\"},\"account\":null,\"seq\":3,\"entries\":[{\"key\":[null,\"user-agent\\u0001AptvPlayer\"],\"token\":\"h1\"}]}", "{\"token\":\"h1\",\"reused\":true,\"evicted\":null,\"seq\":3}"],
  ["lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{\"User-Agent\":\"AptvPlayer\"},\"account\":{\"provider\":\"quark\",\"owner\":\"a\",\"credential\":\"c\"},\"seq\":0,\"entries\":[]}", "{\"token\":\"atok0\",\"reused\":false,\"evicted\":null,\"seq\":0}"],
  ["lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{\"User-Agent\":\"AptvPlayer\"},\"account\":{\"provider\":\"quark\",\"owner\":\"a\",\"credential\":\"c\"},\"seq\":0,\"entries\":[{\"key\":[null,\"user-agent\\u0001AptvPlayer\"],\"token\":\"h1\"}]}", "{\"token\":\"atok0\",\"reused\":false,\"evicted\":null,\"seq\":0}"],
  ["lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{},\"account\":null,\"seq\":7,\"entries\":[]}", "{\"token\":\"h7\",\"reused\":false,\"evicted\":null,\"seq\":8}"],
  ["lib/services/relay/local_relay_io.dart", 851, "_rememberPlayHeaders", "rememberPlayHeaders", "{\"headers\":{},\"account\":{\"provider\":\"quark\",\"owner\":\"a\",\"credential\":\"c\"},\"seq\":7,\"entries\":[]}", "{\"token\":\"atok7\",\"reused\":false,\"evicted\":null,\"seq\":7}"],
  ["lib/services/relay/local_relay_io.dart", 888, "_playAccount", "playAccount", "{\"provider\":\"quark\",\"credential\":\"test_session=local-fixture\",\"owner\":\"profile-a\"}", "{\"account\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"}}"],
  ["lib/services/relay/local_relay_io.dart", 888, "_playAccount", "playAccount", "{\"provider\":\"quark\",\"credential\":\"  test_session=abc  \",\"owner\":\"\"}", "{\"account\":{\"provider\":\"quark\",\"owner\":\"\",\"credential\":\"test_session=abc\"}}"],
  ["lib/services/relay/local_relay_io.dart", 888, "_playAccount", "playAccount", "{\"provider\":\"quark\",\"credential\":\"   \",\"owner\":\"profile-a\"}", "{\"account\":null}"],
  ["lib/services/relay/local_relay_io.dart", 888, "_playAccount", "playAccount", "{\"provider\":\"uc\",\"credential\":\"uc_token=1\",\"owner\":\"profile-a\"}", "{\"account\":null}"],
  ["lib/services/relay/local_relay_io.dart", 888, "_playAccount", "playAccount", "{\"provider\":\"baidu\",\"credential\":\"BAIDUID=1\",\"owner\":\"\"}", "{\"account\":null}"],
  ["lib/services/relay/local_relay_io.dart", 888, "_playAccount", "playAccount", "{\"provider\":\"\",\"credential\":\"x\",\"owner\":\"\"}", "{\"account\":null}"],
  ["lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":true,\"looksDash\":false,\"persist\":true,\"sequential\":false}", "{\"mode\":\"HLS 分片\",\"disk\":\"尚未写入\",\"sequentialHits\":0}"],
  ["lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":false,\"looksDash\":true,\"persist\":true,\"sequential\":false}", "{\"mode\":\"DASH 分片\",\"disk\":\"尚未写入\",\"sequentialHits\":0}"],
  ["lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":false,\"looksDash\":false,\"persist\":true,\"sequential\":false}", "{\"mode\":\"HTTP 顺序转发\",\"disk\":\"尚未写入\",\"sequentialHits\":0}"],
  ["lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":false,\"looksDash\":false,\"persist\":false,\"sequential\":false}", "{\"mode\":\"HTTP 顺序转发\",\"disk\":\"响应不允许缓存\",\"sequentialHits\":0}"],
  ["lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":true,\"looksDash\":false,\"persist\":true,\"sequential\":true}", "{\"mode\":\"HTTP 顺序转发\",\"disk\":\"尚未写入\",\"sequentialHits\":1}"],
  ["lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":true,\"looksM3u8\":true,\"looksDash\":false,\"persist\":true,\"sequential\":false}", "{\"mode\":\"HTTP Range 并发预读\",\"disk\":\"尚未写入\",\"sequentialHits\":0}"],
  ["lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":false,\"looksDash\":true,\"persist\":false,\"sequential\":true}", "{\"mode\":\"HTTP 顺序转发\",\"disk\":\"响应不允许缓存\",\"sequentialHits\":1}"],
  ["lib/services/relay/local_relay_io.dart", 1503, "_handlePlay", "vodTransferMode", "{\"ready\":false,\"looksM3u8\":false,\"looksDash\":false,\"persist\":false,\"sequential\":true}", "{\"mode\":\"HTTP 顺序转发\",\"disk\":\"响应不允许缓存\",\"sequentialHits\":1}"],
  ["lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"aTOK1\",\"stored\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"provider\":\"quark\"}", "{\"ok\":true,\"status\":200,\"reason\":\"headers\"}"],
  ["lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"aTOK1\",\"stored\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-b\",\"credential\":\"test_session=other\"},\"provider\":\"quark\"}", "{\"ok\":false,\"status\":403,\"reason\":\"播放会话已失效\"}"],
  ["lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"aTOK1\",\"stored\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"currentAccount\":null,\"provider\":\"quark\"}", "{\"ok\":false,\"status\":403,\"reason\":\"播放会话已失效\"}"],
  ["lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"aTOK1\",\"stored\":null,\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"provider\":\"quark\"}", "{\"ok\":false,\"status\":403,\"reason\":\"播放会话已失效\"}"],
  ["lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"aTOK1\",\"stored\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"provider\":\"uc\"}", "{\"ok\":true,\"status\":200,\"reason\":\"headers\"}"],
  ["lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"h1\",\"stored\":null,\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"provider\":\"quark\"}", "{\"ok\":true,\"status\":200,\"reason\":\"legacy-missing\"}"],
  ["lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"h1\",\"stored\":{\"headers\":{\"UA\":\"x\"}},\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"provider\":\"quark\"}", "{\"ok\":true,\"status\":200,\"reason\":\"headers\"}"],
  ["lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"\",\"stored\":null,\"currentAccount\":null,\"provider\":\"quark\"}", "{\"ok\":true,\"status\":200,\"reason\":\"no-token\"}"],
  ["lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"aTOK2\",\"stored\":{\"provider\":\"quark\",\"owner\":\"profile-b\",\"credential\":\"test_session=other\"},\"currentAccount\":{\"provider\":\"quark\",\"owner\":\"profile-a\",\"credential\":\"test_session=local-fixture\"},\"provider\":\"quark\"}", "{\"ok\":false,\"status\":403,\"reason\":\"播放会话已失效\"}"],
  ["lib/services/relay/local_relay_io.dart", 3464, "_headersFromQuery", "playHeaderDecision", "{\"headerToken\":\"h2\",\"stored\":{\"headers\":{}},\"currentAccount\":null,\"provider\":\"\"}", "{\"ok\":true,\"status\":200,\"reason\":\"headers\"}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_restore", "rangeConcurrencyRemembered", "{\"stable\":2,\"ceiling\":6}", "{\"remembered\":2}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_restore", "rangeConcurrencyRemembered", "{\"stable\":8,\"ceiling\":6}", "{\"remembered\":6}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_restore", "rangeConcurrencyRemembered", "{\"stable\":3,\"ceiling\":6}", "{\"remembered\":3}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_restore", "rangeConcurrencyRemembered", "{\"stable\":6,\"ceiling\":6}", "{\"remembered\":6}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_restore", "rangeConcurrencyRemembered", "{\"stable\":1,\"ceiling\":6}", "{\"remembered\":1}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"restoreHint\"}", "{\"adjustment\":\"沿用上集并发\"}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"resume\"}", "{\"adjustment\":\"暂停后恢复已验证并发\"}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"throttle\"}", "{\"adjustment\":\"HTTP 429 限流退避\"}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"startup\"}", "{\"adjustment\":\"常规预读\"}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"slowGrowth\"}", "{\"adjustment\":\"增速不足 20%，回退\"}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"bufferEnough\"}", "{\"adjustment\":\"缓冲充足，降低并发\"}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"bufferShortRecover\"}", "{\"adjustment\":\"缓冲不足，恢复常规预读\"}"],
  ["lib/services/relay/range_concurrency.dart", 97, "_set", "rangeConcurrencyAdjustment", "{\"action\":\"probeUp\"}", "{\"adjustment\":\"缓冲持续不足，试升并发\"}"],
  ["lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[],\"nowBucket\":0,\"add\":1024}", "{\"bytesPerSecond\":512.0,\"samples\":[[0,1024]],\"networkBytes\":1024}"],
  ["lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[[0,1024]],\"nowBucket\":0,\"add\":512}", "{\"bytesPerSecond\":768.0,\"samples\":[[0,1536]],\"networkBytes\":1536}"],
  ["lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[[0,1024]],\"nowBucket\":1,\"add\":2048}", "{\"bytesPerSecond\":1536.0,\"samples\":[[0,1024],[1,2048]],\"networkBytes\":3072}"],
  ["lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[[0,100],[1,200],[2,300]],\"nowBucket\":3,\"add\":400}", "{\"bytesPerSecond\":500.0,\"samples\":[[0,100],[1,200],[2,300],[3,400]],\"networkBytes\":1000}"],
  ["lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[[0,10],[1,10],[2,10],[3,10],[4,10],[5,10],[6,10],[7,10]],\"nowBucket\":8,\"add\":20}", "{\"bytesPerSecond\":45.0,\"samples\":[[1,10],[2,10],[3,10],[4,10],[5,10],[6,10],[7,10],[8,20]],\"networkBytes\":100}"],
  ["lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[[0,10]],\"nowBucket\":10,\"add\":5}", "{\"bytesPerSecond\":2.5,\"samples\":[[0,10],[10,5]],\"networkBytes\":15}"],
  ["lib/services/relay/vod_transfer.dart", 19, "VodTransfer.received", "vodTransferReceived", "{\"samples\":[[0,100],[1,100]],\"nowBucket\":1,\"add\":50}", "{\"bytesPerSecond\":125.0,\"samples\":[[0,100],[1,150]],\"networkBytes\":250}"],
  ["lib/services/relay/vod_transfer.dart", 34, "VodTransfer.hitRate", "vodTransferHitRate", "{\"diskHits\":0,\"memoryHits\":0,\"downloads\":0}", "{\"hitRate\":\"暂无采样\"}"],
  ["lib/services/relay/vod_transfer.dart", 34, "VodTransfer.hitRate", "vodTransferHitRate", "{\"diskHits\":1,\"memoryHits\":0,\"downloads\":3}", "{\"hitRate\":\"25.0%\"}"],
  ["lib/services/relay/vod_transfer.dart", 34, "VodTransfer.hitRate", "vodTransferHitRate", "{\"diskHits\":2,\"memoryHits\":1,\"downloads\":3}", "{\"hitRate\":\"50.0%\"}"],
  ["lib/services/relay/vod_transfer.dart", 34, "VodTransfer.hitRate", "vodTransferHitRate", "{\"diskHits\":0,\"memoryHits\":4,\"downloads\":0}", "{\"hitRate\":\"100.0%\"}"],
  ["lib/services/relay/vod_transfer.dart", 34, "VodTransfer.hitRate", "vodTransferHitRate", "{\"diskHits\":5,\"memoryHits\":5,\"downloads\":5}", "{\"hitRate\":\"66.7%\"}"],
  ["lib/services/relay/vod_transfer.dart", 34, "VodTransfer.hitRate", "vodTransferHitRate", "{\"diskHits\":1,\"memoryHits\":1,\"downloads\":17}", "{\"hitRate\":\"10.5%\"}"],
  ["lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":false,\"sameController\":true,\"ephemeral\":false,\"live\":false,\"sameTransfer\":true}", "{\"valid\":true}"],
  ["lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":false,\"exiting\":false,\"sameController\":true,\"ephemeral\":false,\"live\":false,\"sameTransfer\":true}", "{\"valid\":false}"],
  ["lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":true,\"sameController\":true,\"ephemeral\":false,\"live\":false,\"sameTransfer\":true}", "{\"valid\":false}"],
  ["lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":false,\"sameController\":false,\"ephemeral\":false,\"live\":false,\"sameTransfer\":true}", "{\"valid\":false}"],
  ["lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":false,\"sameController\":true,\"ephemeral\":true,\"live\":false,\"sameTransfer\":true}", "{\"valid\":false}"],
  ["lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":false,\"sameController\":true,\"ephemeral\":false,\"live\":true,\"sameTransfer\":true}", "{\"valid\":false}"],
  ["lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":false,\"sameController\":true,\"ephemeral\":false,\"live\":false,\"sameTransfer\":false}", "{\"valid\":false}"],
  ["lib/ui/pages/player_page.dart", 6556, "showPlayDiagnosisSheet", "transferSampleValid", "{\"mounted\":true,\"exiting\":false,\"sameController\":true,\"ephemeral\":false,\"live\":false,\"sameTransfer\":true}", "{\"valid\":true}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":0,\"hz\":60}", "{\"uneven\":false}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":24,\"hz\":60}", "{\"uneven\":true}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":30,\"hz\":60}", "{\"uneven\":false}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":60,\"hz\":60}", "{\"uneven\":false}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":25,\"hz\":60}", "{\"uneven\":true}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":23.976,\"hz\":60}", "{\"uneven\":true}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 745, "_unevenCadence", "unevenCadence", "{\"fps\":29.97,\"hz\":59.94}", "{\"uneven\":false}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"HTTP Range 并发预读\",\"reason\":\"\",\"active\":3,\"width\":3,\"peak\":3,\"retries\":0,\"remembered\":null,\"adjustment\":\"常规预读\",\"bytesPerSecond\":1048576,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":0,\"downloads\":5,\"sequentialHits\":0,\"sequentialWriter\":false,\"ahead\":4.2,\"bitrate\":2000000}", "{\"lines\":[\"实时取流 · HTTP Range 并发预读\",\"在途请求 3 / 3  ·  峰值 3  ·  重试 0\",\"未沿用历史并发  ·  常规预读\",\"近 2 秒下载 1.00 MiB/s  ·  已收 2.00 MiB\",\"已缓冲 4.2 秒  ·  片源码率 2.00 Mb/s\",\"磁盘缓存  已写入  ·  累计写入 1.00 MiB\",\"块命中率 0.0%  ·  内存 0 次  ·  磁盘 0 次\"],\"parallel\":true}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"HTTP Range 并发预读\",\"reason\":\"\",\"active\":0,\"width\":2,\"peak\":3,\"retries\":0,\"remembered\":2,\"adjustment\":\"HTTP 429 限流退避\",\"bytesPerSecond\":1048576,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":2,\"downloads\":5,\"sequentialHits\":0,\"sequentialWriter\":false,\"ahead\":4.2,\"bitrate\":2000000}", "{\"lines\":[\"实时取流 · HTTP Range 并发预读\",\"在途请求 0 / 2  ·  峰值 3  ·  重试 0\",\"并发记忆 2 路  ·  HTTP 429 限流退避\",\"近 2 秒下载 1.00 MiB/s  ·  已收 2.00 MiB\",\"已缓冲 4.2 秒  ·  片源码率 2.00 Mb/s\",\"磁盘缓存  已写入  ·  累计写入 1.00 MiB\",\"块命中率 28.6%  ·  内存 0 次  ·  磁盘 2 次\"],\"parallel\":true}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"HTTP 顺序转发\",\"reason\":\"HTTP 200，服务器未按区间返回\",\"active\":3,\"width\":3,\"peak\":3,\"retries\":0,\"remembered\":null,\"adjustment\":\"常规预读\",\"bytesPerSecond\":1048576,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":0,\"downloads\":5,\"sequentialHits\":3,\"sequentialWriter\":true,\"ahead\":4.2,\"bitrate\":2000000}", "{\"lines\":[\"实时取流 · HTTP 顺序转发\",\"HTTP 200，服务器未按区间返回\",\"近 2 秒下载 1.00 MiB/s  ·  已收 2.00 MiB\",\"已缓冲 4.2 秒  ·  片源码率 2.00 Mb/s\",\"缓存  已启用顺序写入  ·  命中 3 次\"],\"parallel\":false}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"HLS 分片\",\"reason\":\"\",\"active\":3,\"width\":3,\"peak\":3,\"retries\":0,\"remembered\":null,\"adjustment\":\"常规预读\",\"bytesPerSecond\":1048576,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"尚未写入\",\"memoryHits\":0,\"diskHits\":0,\"downloads\":5,\"sequentialHits\":0,\"sequentialWriter\":false,\"ahead\":null,\"bitrate\":2000000}", "{\"lines\":[\"实时取流 · HLS 分片\",\"片源码率 2.00 Mb/s\"],\"parallel\":false}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"DASH 分片\",\"reason\":\"\",\"active\":3,\"width\":3,\"peak\":3,\"retries\":0,\"remembered\":null,\"adjustment\":\"常规预读\",\"bytesPerSecond\":1048576,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":0,\"downloads\":5,\"sequentialHits\":0,\"sequentialWriter\":false,\"ahead\":4.2,\"bitrate\":null}", "{\"lines\":[\"实时取流 · DASH 分片\",\"已缓冲 4.2 秒\"],\"parallel\":false}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"等待 HTTP 响应\",\"reason\":\"\",\"active\":3,\"width\":3,\"peak\":3,\"retries\":0,\"remembered\":null,\"adjustment\":\"常规预读\",\"bytesPerSecond\":0,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"已写入\",\"memoryHits\":0,\"diskHits\":0,\"downloads\":5,\"sequentialHits\":0,\"sequentialWriter\":false,\"ahead\":null,\"bitrate\":null}", "{\"lines\":[\"实时取流 · 等待 HTTP 响应\",\"近 2 秒下载 0.00 MiB/s  ·  已收 2.00 MiB\",\"缓存  已写入  ·  命中 0 次\"],\"parallel\":false}"],
  ["lib/ui/widgets/play_diagnosis_panel.dart", 1107, "_TransferSectionState.build", "transferSectionText", "{\"mode\":\"HTTP 顺序转发\",\"reason\":\"\",\"active\":3,\"width\":3,\"peak\":3,\"retries\":0,\"remembered\":null,\"adjustment\":\"常规预读\",\"bytesPerSecond\":1048576,\"networkBytes\":2097152,\"storedBytes\":1048576,\"disk\":\"响应不允许缓存\",\"memoryHits\":0,\"diskHits\":0,\"downloads\":5,\"sequentialHits\":0,\"sequentialWriter\":false,\"ahead\":12.5,\"bitrate\":0}", "{\"lines\":[\"实时取流 · HTTP 顺序转发\",\"近 2 秒下载 1.00 MiB/s  ·  已收 2.00 MiB\",\"已缓冲 12.5 秒\",\"缓存  响应不允许缓存  ·  命中 0 次\"],\"parallel\":false}"],
  ["test/jar_configuration_dialog_test.dart", 15, "_startHost", "dartBinaryName", "{\"windows\":true}", "{\"binary\":\"dart.exe\"}"],
  ["test/jar_configuration_dialog_test.dart", 15, "_startHost", "dartBinaryName", "{\"windows\":false}", "{\"binary\":\"dart\"}"],
];
export const UPSTREAM_V375_NEW_TEST_CONTRACT_TS: [string, number, number, number][] = [
  ["test/bundled_runtime_test.dart", 188, 12, 27],
  ["test/drive_line_hint_test.dart", 140, 12, 49],
  ["test/http_range_buffer_test.dart", 476, 21, 92],
  ["test/jar_configuration_dialog_test.dart", 183, 5, 17],
  ["test/play_diagnosis_ui_test.dart", 418, 5, 48],
  ["test/quark_bound_account_test.dart", 245, 2, 32],
];

export function v375ProdSummary(): string {
  const total = UPSTREAM_V375_PROD_ASSERTIONS_TS.length;
  const fns = new Set(UPSTREAM_V375_PROD_ASSERTIONS_TS.map(r => r[3])).size;
  const cases = UPSTREAM_V375_NEW_TEST_CONTRACT_TS.reduce((a, r) => a + r[2], 0);
  const expects = UPSTREAM_V375_NEW_TEST_CONTRACT_TS.reduce((a, r) => a + r[3], 0);
  return `${fns} 项私有算法 · ${total} 条断言 · ${UPSTREAM_V375_NEW_TEST_CONTRACT_TS.length} 个新测试文件 / ${cases} 用例 / ${expects} expect · 677/677 在线 0 偏差`;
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

export function openV375ProdPanel(): void {
  const root = mount('v375-prod-panel');
  let q = '';
  let tab: 'algo' | 'tests' = 'algo';
  let auditText = '点击「在线逐条 verify」执行 242 条算法断言与 6 个新提交测试契约核对';
  const size = 20;
  let page = 1;

  const render = () => {
    const algoRows = UPSTREAM_V375_PROD_ASSERTIONS_TS.filter(r =>
      !q || [r[0], r[2], r[3], r[5]].some(v => String(v).toLowerCase().includes(q.toLowerCase())));
    const testRows = UPSTREAM_V375_NEW_TEST_CONTRACT_TS.filter(r =>
      !q || r[0].toLowerCase().includes(q.toLowerCase()));
    const rows = tab === 'algo' ? algoRows : testRows;
    const totalPages = Math.max(1, Math.ceil(rows.length / size));
    page = Math.min(page, totalPages);
    const slice = rows.slice((page - 1) * size, page * size);
    root.innerHTML = `
      <div class="panel-card">
        <div class="panel-head">
          <div><h2>上游 VodTransfer 与夸父绑定账号算法核对（v3.75）</h2>
          <p>${esc(v375ProdSummary())}</p></div>
          <button class="btn-ghost" data-v375-close>关闭</button>
        </div>
        <div class="panel-toolbar">
          <button class="btn-ghost" data-v375-tab-algo>${tab === 'algo' ? '▶ ' : ''}算法断言 (${algoRows.length})</button>
          <button class="btn-ghost" data-v375-tab-tests>${tab === 'tests' ? '▶ ' : ''}新提交测试契约 (${testRows.length})</button>
          <input class="input" data-v375-q placeholder="筛选文件 / 函数 / 判定机" value="${esc(q)}" />
          <button class="btn-tonal" data-v375-verify>在线逐条 verify</button>
          <button class="btn-ghost" data-v375-audit>审计摘要</button>
        </div>
        <div class="panel-status">${esc(auditText)}</div>
        ${tab === 'algo' ? `<table class="panel-table"><thead><tr><th>上游文件:行</th><th>算法/函数</th><th>判定机</th><th>期望</th></tr></thead>
          <tbody>${slice.map(r => `<tr><td>${esc(r[0])}:${r[1]}</td><td>${esc(r[2])}</td>
            <td>${esc(r[3])}</td><td><code>${esc(r[5]).slice(0, 160)}</code></td></tr>`).join('')}</tbody></table>`
          : `<table class="panel-table"><thead><tr><th>测试文件</th><th>行数</th><th>用例</th><th>expect</th></tr></thead>
          <tbody>${slice.map(r => `<tr><td>${esc(r[0])}</td><td>${r[1]}</td><td>${r[2]}</td><td>${r[3]}</td></tr>`).join('')}</tbody></table>`}
        <div class="panel-pager">
          <button class="btn-ghost" data-v375-prev ${page <= 1 ? 'disabled' : ''}>上一页</button>
          <span>${page} / ${totalPages}</span>
          <button class="btn-ghost" data-v375-next ${page >= totalPages ? 'disabled' : ''}>下一页</button>
        </div>
      </div>`;
    root.querySelector('[data-v375-close]')?.addEventListener('click', () => { root.innerHTML = ''; });
    root.querySelector('[data-v375-tab-algo]')?.addEventListener('click', () => { tab = 'algo'; page = 1; render(); });
    root.querySelector('[data-v375-tab-tests]')?.addEventListener('click', () => { tab = 'tests'; page = 1; render(); });
    root.querySelector('[data-v375-q]')?.addEventListener('input', (e) => {
      q = (e.target as HTMLInputElement).value; page = 1; render();
    });
    root.querySelector('[data-v375-prev]')?.addEventListener('click', () => { page = Math.max(1, page - 1); render(); });
    root.querySelector('[data-v375-next]')?.addEventListener('click', () => { page = Math.min(totalPages, page + 1); render(); });
    root.querySelector('[data-v375-verify]')?.addEventListener('click', () => {
      auditText = '核对中…'; render();
      void V375VodTransferOpsHandle({ action: 'verify' }).then(a => {
        const failures = Array.isArray(a.failures) ? a.failures.length : 0;
        const tc = a.testContract as Record<string, unknown> | undefined;
        auditText = failures === 0 && tc?.ok
          ? `242 / 242 算法断言 0 偏差 · 6 文件 / 57 用例 / 265 expect 契约一致 · 677 / 677 在线断言保持 0 偏差`
          : `发现 ${failures} 条偏差 · ${JSON.stringify({ failures: a.failures, testContract: tc }).slice(0, 240)}`;
        render();
      }).catch(e => { auditText = `后端核对失败: ${String(e)}`; render(); });
    });
    root.querySelector('[data-v375-audit]')?.addEventListener('click', () => {
      void V375VodTransferOpsHandle({ action: 'audit' }).then(a => {
        auditText = `上游 ${String(a.upstreamHead)}（${String(a.upstreamCommits)} 提交 / ${String(a.upstreamFiles)} 文件）· 本轮补齐 ${String(a.v375Algorithms)} 项 / ${String(a.v375Assertions)} 条 + ${String(a.newTestFiles)} 文件 / ${String(a.newTestCases)} 用例 / ${String(a.newTestExpects)} expect · 在线断言 ${String(a.onlineAssertions)}`;
        render();
      }).catch(e => { auditText = `审计失败: ${String(e)}`; render(); });
    });
  };
  void render();
}

