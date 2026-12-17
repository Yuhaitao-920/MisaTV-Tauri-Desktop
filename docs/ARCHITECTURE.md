# 架构

```
┌─────────────────────────────────────────────┐
│ 前端 TypeScript / Vite                      │
│  - 六 Tab 壳层、主题变量、页面组件           │
│  - 只通过 invoke() 调 Rust，不直接访问系统   │
└──────────────────┬──────────────────────────┘
                   │ Tauri IPC
┌──────────────────▼──────────────────────────┐
│ Rust 后端 (src-tauri)                       │
│  commands.rs   前端可见命令                  │
│  state.rs      AppState + 持久化             │
│  models.rs     影片 / 线路 / 直播模型         │
│  services/     CMS、搜索、播放解析、中继…     │
│  net/          reqwest / DoH                 │
└──────────────────┬──────────────────────────┘
                   │ plugin:mpv
┌──────────────────▼──────────────────────────┐
│ Tauri Android 插件 (Kotlin + libmpv AAR)    │
│  - SurfaceView 作为视频输出                  │
│  - 命令: create / loadfile / play / seek …   │
│  - 事件: file-loaded / end-file / property   │
└─────────────────────────────────────────────┘
```

## 为什么前端不用 React

上游是自绘 Flutter 组件，没有虚拟 DOM 心智负担。这里用原生 DOM + 少量组件函数即可复刻布局，同时减少移动端 WebView 里的 JS 体积与运行时开销。

## 为什么播放器走 Tauri 插件

Tauri 的 WebView 不能直接渲染 libmpv 的 `mpv_render_context` 帧，必须把 Android `Surface` 交给 libmpv。Tauri Android 插件的 Kotlin 侧可以拿到 `Activity`，从而创建 `SurfaceView` 并添加到视图树；Rust 侧只发送命令字符串，职责清晰。

## 状态同步

上游只有一个 `AppState : ChangeNotifier`。这里 Rust 侧持有一份 `AppState`，前端通过 `store.ts` 订阅 `app-state-changed` 事件做增量更新。所有写操作都走 Rust 命令，避免双份真相。
