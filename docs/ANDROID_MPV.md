# Android libmpv 接入说明

## 依赖来源

CI 从 `sbenmeddour/libmpv-android` v0.0.2-alpha.4 下载 `libmpv-android-release.aar`，放到：

```
src-tauri/plugins/mpv/android/libs/libmpv-android-release.aar
```

该 AAR 内含 arm64 / armv7 / x86 / x86_64 的 `libmpv.so`、`libavcodec.so` 等，以及 Kotlin 包装类 `fr.nextv.libmpv.MpvPlayer` / `MpvPlayerJni`。AAR 不入库，由 CI 每次下载，避免仓库体积膨胀。

## 桥接路径

```
前端 invoke('plugin:mpv|xxx')
  → Rust commands.rs
  → PluginHandle::run_mobile_plugin("xxx")
  → Kotlin MpvPlugin.@Command
  → MpvPlayerJni 的 JNI native 方法
  → libmpv
```

视频输出：Kotlin 侧在 `Activity` 的 decor view 最底层插入一个 `SurfaceView`，`surfaceCreated` 时调用 `attachSurface(surface)`；WebView 背景设为透明，因此播放器页能透出底下的视频画面。

## 当前命令

| 前端命令 | Kotlin 实现 |
| --- | --- |
| `create` | 创建 `MpvPlayer`，挂 `SurfaceView`，注册事件监听 |
| `load_file` | `loadfile <url> replace`，可附 `http-header-fields` |
| `play` / `pause` | 设置 `pause` 属性 |
| `seek` | `seek <seconds> relative` |
| `set_rate` | 设置 `speed` 属性 |
| `set_volume` | 设置 `volume` 属性 |
| `destroy` | detach surface、release player |

事件通过 `trigger("event", JSObject)` 发到前端，前端目前尚未订阅。

## 已知待完善

- `MpvPlayer.nativePlayer` 在 AAR 中是 Kotlin `internal`，插件通过反射调用字节码里的公开 getter 与 JNI 方法。若上游 AAR 改版导致方法名变化，需要同步更新 `jni()` 帮助函数。
- 倍速 / 音量 / 进度属性尚未观察并回推前端 UI。
- 全屏、手势、弹幕叠加、多音轨、画面比例等尚未实现。
- `mediacodec_embed` 与 `gpu` 两种 VO 的实际表现需在真机验证；当前默认 `gpu`。
- AAR 的 `PlayerUtilsKt` 引用 `kotlinx.serialization`，插件 Gradle 必须额外引入 `kotlinx-serialization-json` 并加 keep 规则，否则 release 构建会被 R8 判为缺失类。
