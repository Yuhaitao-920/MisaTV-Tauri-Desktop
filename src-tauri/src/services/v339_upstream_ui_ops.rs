//! v3.39 上游动态插值 UI 文案与 Material Icons 符号对齐。
//! 数据来源：上游 yagami-hue/MisaTV 的 ui/** 与 main.dart 全量字面量审计。
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// 上游动态模板（含 Dart $var / ${expr}）与英文 UI 文案 -> 上游文件列表。
pub const UPSTREAM_DYNAMIC_COPY: &[(&str, &[&str])] = &[
    ("$_subtitleStatus · 偏移 $sign${_subtitleOffsetMs}ms", &["ui/pages/player/subtitle_part.dart"]),
    ("$episodeName · 书签 ${items.length} 个", &["ui/pages/player/assistant_part.dart"]),
    ("$hours 小时", &["ui/widgets/sleep_timer_sheet.dart"]),
    ("$hours 小时 $minutes 分", &["ui/widgets/viewing_stats/viewing_stats_page.dart"]),
    ("$hours 小时 $rest 分", &["ui/widgets/sleep_timer_sheet.dart"]),
    ("$label开关，$status", &["ui/pages/player/assistant_part.dart"]),
    ("$limitsLine · 设备更严", &["ui/widgets/family_profiles/family_profiles_panel.dart"]),
    ("$message\\n\\n只从当前配置里移除，并记录为「已删除」；订阅刷新时不会自动恢复。", &["ui/pages/settings/source_widgets.dart"]),
    ("$minutes 分 $rest 秒", &["ui/widgets/viewing_stats/viewing_stats_page.dart"]),
    ("$minutes 分钟", &["ui/widgets/sleep_timer_sheet.dart"]),
    ("$playerName 启动失败：$e", &["ui/default_external_player.dart"]),
    ("$playerName 启动指令已发出", &["ui/default_external_player.dart"]),
    ("$total 个源", &["ui/pages/search_page.dart"]),
    ("$updateCount 部有更新", &["ui/pages/favorites_page.dart"]),
    ("$visibleCount 条结果", &["ui/pages/search_page.dart"]),
    ("${AudioLoudnessProcessor.targetLabel}，默认关闭；", &["ui/pages/settings_page.dart"]),
    ("${_lines.length} 条线路", &["ui/pages/live_player_page.dart"]),
    ("${_list.length} 台设备", &["ui/pages/player/flow_part.dart"]),
    ("${_visibleItems.length} 条结果", &["ui/immersive/immersive_search_page.dart"]),
    ("${app.coolingSources.length} 个冷却中", &["ui/pages/settings_page.dart"]),
    ("${app.davService.servers.length} 个服务器", &["ui/pages/settings_page.dart"]),
    ("${app.favorites.length} 条收藏", &["ui/pages/settings_page.dart"]),
    ("${app.history.length} 条记录", &["ui/pages/settings_page.dart"]),
    ("${app.searchHistory.length} 条关键词", &["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"]),
    ("${app.skipSegments.length} 条记录", &["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"]),
    ("${app.skipSegments.length} 条记录（JSON，可分享给其他设备）", &["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"]),
    ("${app.usableSites.length} 个可用源", &["ui/pages/settings_page.dart"]),
    ("${app.usableSites.length} 个可用站点", &["ui/pages/home_page.dart"]),
    ("${app.vodProfiles.length} 个点播", &["ui/pages/settings/source_widgets.dart"]),
    ("${app.xunleiAccount.displayName} · 磁力优先走云端离线下载", &["ui/immersive/settings/group_data.dart"]),
    ("${channel.name} · 节目单", &["ui/widgets/live_catchup_sheet.dart"]),
    ("${channel.urls.length} 条线路", &["ui/pages/live_player_page.dart"]),
    ("${diff ~/ 3600000} 小时前", &["ui/pages/history_page.dart"]),
    ("${diff ~/ 60000} 分钟前", &["ui/pages/history_page.dart"]),
    ("${filtered.length} / ${all.length} 条记录", &["ui/pages/history_page.dart"]),
    ("${group.children.length} 个子仓 · ${group.loadedCount} 已加载", &["ui/pages/settings/source_widgets.dart", "ui/widgets/repo_picker.dart"]),
    ("${groups.length} 个分组 · $total 个台", &["ui/pages/live_player_page.dart"]),
    ("${hint.name}线路暂不支持扫码", &["ui/widgets/drive_login_prompt.dart"]),
    ("${hint.name}还没有登录", &["ui/widgets/drive_login_prompt.dart"]),
    ("${hitSources.length} 个站点命中", &["ui/pages/search_page.dart"]),
    ("${item.undatedUnwatchedCount} 集未定档 · 暂无排期", &["ui/widgets/follow_center/follow_calendar_view.dart"]),
    ("${outcome.depotChildCount} 个子仓，当前「${outcome.profile.name}」", &["ui/widgets/import_sheet.dart"]),
    ("${outcome.depotChildCount} 个子仓，正在后台加载「${outcome.profile.name}」", &["ui/widgets/import_sheet.dart"]),
    ("${pack.title} 已删除，重启后彻底释放", &["ui/pages/settings/font_packs_dialog.dart"]),
    ("${pack.title} 已安装", &["ui/pages/settings/font_packs_dialog.dart"]),
    ("${payload.fromDevice} 想把《${payload.vodName}》", &["ui/flow_receiver.dart"]),
    ("${play.message}；解析接口与网页嗅探都没有找到可播放地址", &["ui/parse_play.dart"]),
    ("${profile.liveCount} 个直播源 · 只切换直播，不影响点播", &["ui/pages/settings/source_widgets.dart"]),
    ("${profile.name}（${profile.siteCount} 个站点）", &["ui/widgets/name_input_dialog.dart"]),
    ("${profile.name}（未加载）", &["ui/pages/settings/source_widgets.dart"]),
    ("${profile.siteCount} 站点 · ${profile.liveCount} 直播", &["ui/pages/settings/dialogs.dart", "ui/widgets/repo_picker.dart"]),
    ("${profile.siteCount} 站点 · ${profile.liveCount} 直播 ·", &["ui/pages/settings/source_widgets.dart"]),
    ("${s.month}月${s.day}日 – ${e.month}月${e.day}日", &["ui/widgets/follow_center/follow_format.dart"]),
    ("${s.year}年${s.month}月${s.day}日 – ${e.year}年${e.month}月${e.day}日", &["ui/widgets/follow_center/follow_format.dart"]),
    ("${snapshot.name} · ${snapshot.siteCount} 站点", &["ui/immersive/settings/group_content.dart"]),
    ("${snapshot.siteCount} 源 / ${snapshot.liveCount} 直播", &["ui/pages/settings_page.dart"]),
    ("${summary.excludedInvalid} 条记录因数据不完整未计入。", &["ui/widgets/viewing_stats/viewing_stats_page.dart"]),
    ("(已切走)", &["ui/pages/player_page.dart"]),
    ("-预告　排除关键词\\n\\n", &["ui/pages/search_page.dart"]),
    ("Emby / Jellyfin · 本地视频", &["ui/immersive/settings/group_data.dart"]),
    ("HTTP / SOCKS5 上联；本机 127.0.0.1 始终直连", &["ui/pages/settings/dialogs.dart"]),
    ("MPV 可执行文件=$exe", &["ui/default_external_player.dart"]),
    ("area:大陆　限定地区\\n", &["ui/pages/search_page.dart"]),
    ("launchExternalPlayer 返回 false（$playerName），回退内置播放器", &["ui/default_external_player.dart"]),
    ("type:电影　限定类型\\n", &["ui/pages/search_page.dart"]),
    ("year:2024　限定年份\\n", &["ui/pages/search_page.dart"]),
    ("· 下载 ${app.videoDownloads.records.length} 个", &["ui/pages/settings_page.dart"]),
    ("· 屏蔽 ${app.danmakuSettings.blockWords.length} 词", &["ui/pages/settings_page.dart"]),
    ("· 已缓存 ${cached.length} 条", &["ui/widgets/subtitle_panel.dart"]),
    ("· 已计入 ${summary.countedEvents} 段有效播放", &["ui/widgets/viewing_stats/viewing_stats_page.dart"]),
    ("· 更新未看 ${calendar.todayUnwatched.length}", &["ui/widgets/follow_center/follow_center.dart"]),
    ("· 第${item.episodeHint}集", &["ui/widgets/subtitle_panel.dart"]),
    ("「$keyword」 · $visibleCount 条结果", &["ui/pages/search_page.dart"]),
    ("「${item.name}」从哪里继续？", &["ui/pages/media_library_page.dart"]),
    ("「${profile.name}」正在使用中。保存后会立即按新地址重新拉取内容；", &["ui/pages/settings/source_widgets.dart"]),
    ("「${site.displayName}」已参与搜索", &["ui/pages/settings/source_widgets.dart"]),
    ("「${site.displayName}」已退出搜索", &["ui/pages/settings/source_widgets.dart"]),
    ("「${site.displayName}」首次加载超时：正在后台转换 / 解包 JAR 蜘蛛，可能需要几分钟；稍后点重试即可", &["ui/pages/home_page.dart"]),
    ("一起看 · ${party.roomCode}", &["ui/widgets/watch_party_panel.dart"]),
    ("下载 ${pack.sizeLabel}", &["ui/pages/settings/font_packs_dialog.dart"]),
    ("不参与搜索 · ${site.key}", &["ui/pages/settings/source_widgets.dart"]),
    ("不支持的直播类型：${live.type}", &["ui/pages/settings/source_widgets.dart"]),
    ("不需要打开播放器。\\n", &["ui/pages/player/flow_part.dart"]),
    ("也可以放在 data / results / subtitles / list 下。", &["ui/pages/settings/dialogs.dart"]),
    ("书签 ${items.length + 1}", &["ui/pages/player/assistant_part.dart"]),
    ("仅内置播放器：统一到 ${AudioLoudnessProcessor.targetLabel}，默认关闭；", &["ui/immersive/settings/group_playback.dart"]),
    ("仅搜索「$siteName」", &["ui/pages/home_page.dart"]),
    ("从该线路第 ${fallback + 1} 集从头播放", &["ui/pages/player_page.dart"]),
    ("优先 1080P+", &["ui/widgets/play_diagnosis_panel.dart"]),
    ("体检完成：$ok 可用 · $need 需补 ext · $bad 不可用", &["ui/pages/settings/source_widgets.dart"]),
    ("作品标识 ${candidate.workId}", &["ui/widgets/family_profiles/family_allowed_works_panel.dart"]),
    ("作品标识 ${entry.workId}", &["ui/widgets/family_profiles/family_allowed_works_panel.dart"]),
    ("例如 XYJ 或 XIYOUJI", &["ui/immersive/tv_pinyin_keyboard.dart"]),
    ("保存失败，已恢复", &["ui/widgets/follow_center/follow_center.dart"]),
    ("保存失败，已恢复原状态", &["ui/widgets/follow_center/follow_center.dart"]),
    ("候选源线路均被屏蔽 ${candidate.site.key}", &["ui/pages/player_page.dart"]),
    ("全部 ${_items.length}", &["ui/immersive/immersive_search_page.dart"]),
    ("全部 ${progress.aggregatedItems.length}", &["ui/pages/search_page.dart"]),
    ("共 ${app.profileHistory.length} 条快照，清空后无法恢复。", &["ui/immersive/settings/group_content.dart"]),
    ("共 ${health.entries} 条），画面与文字可能不同步", &["ui/pages/player/subtitle_part.dart"]),
    ("共 ${widget.works.length} 部 · 今日更新 ${calendar.todayUpdates.length}", &["ui/widgets/follow_center/follow_center.dart"]),
    ("共${a.episodeCount}集", &["ui/pages/player/danmaku_search_dialog.dart"]),
    ("内嵌字幕 ${_subtitleTracks.length} 条：", &["ui/pages/player/subtitle_part.dart"]),
    ("分级 ≤${limits.maxRating}", &["ui/widgets/family_profiles/family_profiles_panel.dart"]),
    ("分级 ≤${member.maxRating}", &["ui/widgets/family_profiles/family_backup_picker.dart"]),
    ("分组名称最多 $kFollowGroupNameMaxLength 个字", &["ui/widgets/follow_center/follow_center.dart"]),
    ("刚刚", &["ui/pages/history_page.dart"]),
    ("刚同步过，${party.syncCooldownLeft} 秒后可再次同步", &["ui/pages/player/party_part.dart"]),
    ("删除 ${failed.length} 个体检失败的站点？", &["ui/pages/settings/source_widgets.dart"]),
    ("删除「${profile.name}」？", &["ui/pages/settings/source_widgets.dart"]),
    ("删除「${rule.name}」后需要重新导入才能使用。", &["ui/immersive/settings/group_content.dart"]),
    ("删除多仓「${group.name}」？", &["ui/pages/settings/source_widgets.dart"]),
    ("删除失败源（$_failedCount）", &["ui/pages/settings/source_widgets.dart"]),
    ("删除所选（${_picked.length}）", &["ui/pages/settings/source_widgets.dart"]),
    ("删除直播源「${live.displayName}」？", &["ui/pages/settings/source_widgets.dart"]),
    ("删除站点「${site.displayName}」？", &["ui/pages/settings/source_widgets.dart"]),
    ("删除选中的 ${_picked.length} 个站点？", &["ui/pages/settings/source_widgets.dart"]),
    ("剩余 $_remainingText", &["ui/tv_assist/tv_assist_panel.dart"]),
    ("历史 ${app.history.length} · 收藏 ${app.favorites.length} · 搜索 ${app.searchHistory.length}", &["ui/pages/settings/source_widgets.dart"]),
    ("发现新版本 v${_release.version}", &["ui/widgets/update_dialog.dart"]),
    ("发送 ${outcome.sent}，失败 ${outcome.failed}，待发 ${outcome.remaining}", &["ui/pages/media_library_page.dart"]),
    ("取流地址准备失败，已改用内置播放器", &["ui/default_external_player.dart"]),
    ("取流进程未就绪，正在重新取链", &["ui/pages/player_page.dart"]),
    ("另有 ${summary.workTotals.length - 8} 部作品", &["ui/widgets/viewing_stats/viewing_stats_page.dart"]),
    ("可用 ${_danmaku.length} 条", &["ui/pages/player/danmaku_part.dart"]),
    ("启动 $playerName 失败，已改用内置播放器", &["ui/default_external_player.dart"]),
    ("启动 $playerName 失败：$e", &["ui/default_external_player.dart"]),
    ("启动 $playerName 抛异常", &["ui/default_external_player.dart"]),
    ("启动 ${player.name} 失败", &["ui/pages/dav_browse_page.dart", "ui/pages/player/cast_part.dart"]),
    ("在 ${pinnedSite.displayName} 中搜索", &["ui/pages/search_page.dart"]),
    ("在片名后加空格，再输入筛选条件。\\n\\n", &["ui/pages/search_page.dart"]),
    ("多个词用换行 / 逗号分隔；`/正则/` 会被当成正则", &["ui/immersive/settings/group_subtitle.dart"]),
    ("多仓 · ${preview.depotEntries.length} 个子仓", &["ui/widgets/import_sheet.dart"]),
    ("字体包下载完成，$failed 个失败", &["ui/pages/settings/font_packs_dialog.dart"]),
    ("字幕已载入：$_subtitleStatus", &["ui/pages/player/subtitle_part.dart"]),
    ("导入 ${_picked.length} 条", &["ui/immersive/settings/group_content.dart"]),
    ("导入 M3U / TXT 直播订阅，或使用含 lives 的 JSON 订阅", &["ui/pages/settings_page.dart"]),
    ("导入 TVBox JSON 订阅开始使用", &["ui/pages/settings_page.dart"]),
    ("导入本地 JSON", &["ui/widgets/import_sheet.dart"]),
    ("将删除本机保存的 ${group.children.length} 个子仓档案，不影响源站。", &["ui/pages/settings/source_widgets.dart"]),
    ("将选中的 ${widget.count} 个站点移动到：", &["ui/widgets/name_input_dialog.dart"]),
    ("小雅|xiaoya|alist|openlist", &["ui/pages/player/subtitle_part.dart"]),
    ("尝试 ${attempt.index + 1}", &["ui/widgets/play_diagnosis_panel.dart"]),
    ("屏蔽 ${settings.blockWords.length} 词", &["ui/pages/player/danmaku_part.dart"]),
    ("已上传 ${picked.length} 条订阅链接", &["ui/pages/sync_page.dart"]),
    ("已保存 ${edited.displayName}", &["ui/pages/settings/source_widgets.dart"]),
    ("已保存 · 已更新 ${ids.length} 部作品的状态", &["ui/widgets/follow_center/follow_center.dart"]),
    ("已保存 · 已标记 ${ids.length} 集为已看", &["ui/widgets/follow_center/follow_center.dart"]),
    ("已保存 · 已标记 ${ids.length} 集为未看", &["ui/widgets/follow_center/follow_center.dart"]),
    ("已保存 · 已移动 ${ids.length} 部作品的分组", &["ui/widgets/follow_center/follow_center.dart"]),
    ("已保存「${result.name}」", &["ui/pages/settings/source_widgets.dart"]),
    ("已允许「${candidate.title}」；仅在当前订阅与档案生效。", &["ui/widgets/family_profiles/family_allowed_works_panel.dart"]),
    ("已切换到 ${live.displayName}", &["ui/pages/settings/source_widgets.dart"]),
    ("已切换到 ${site.displayName}", &["ui/pages/settings/source_widgets.dart"]),
    ("已删除 ${live.displayName}", &["ui/pages/settings/source_widgets.dart"]),
    ("已删除 ${site.displayName}", &["ui/pages/settings/source_widgets.dart"]),
    ("已刷新「${outcome.profile.name}」：${outcome.profile.liveCount} 路直播", &["ui/pages/settings/source_widgets.dart"]),
    ("已刷新「${outcome.profile.name}」：${outcome.profile.siteCount} 个站点", &["ui/pages/settings/source_widgets.dart"]),
    ("已刷新多仓「${group.name}」", &["ui/widgets/repo_picker.dart"]),
    ("已刷新多仓「${group.name}」：当前子仓 ${outcome.profile.name}", &["ui/pages/settings/source_widgets.dart"]),
    ("已刷新多仓「${group.name}」：正在后台加载「${outcome.profile.name}」", &["ui/pages/settings/source_widgets.dart"]),
    ("已同步 ${flush.sent} 条观看进度", &["ui/pages/media_library_page.dart"]),
    ("已在 ${device.name} 上开始播放", &["ui/pages/player/flow_part.dart"]),
    ("已在 ${outcome.player} 中打开（${outcome.title}）", &["ui/pages/detail_page.dart"]),
    ("已在 ${player.name} 中打开", &["ui/pages/player/cast_part.dart"]),
    ("已在 ${player.name} 中打开（共 ${_episodes.length} 集选集）", &["ui/pages/player/cast_part.dart"]),
    ("已在 ${player.name} 中打开（服务器不支持拖动，可能受限）", &["ui/pages/dav_browse_page.dart"]),
    ("已处理 ${progress.done}/${progress.total} 站", &["ui/pages/search_page.dart"]),
    ("已导入 $added 条新规则，$failed 条下载失败", &["ui/immersive/settings/group_content.dart"]),
    ("已导入 ${outcome.profile.name} · ${outcome.report.ok} 个可用站点", &["ui/widgets/import_sheet.dart"]),
    ("已导入到「${pack.title}」槽位", &["ui/pages/settings/font_packs_dialog.dart"]),
    ("已导入多仓「${outcome.profile.depotName}」·", &["ui/widgets/import_sheet.dart"]),
    ("已屏蔽 ${_allDanmaku.length - _danmaku.length} 条", &["ui/pages/player/danmaku_part.dart"]),
    ("已延长 ${extra.inSeconds} 秒，继续嗅探…", &["ui/widgets/web_sniffer.dart"]),
    ("已把 ${sites.length} 个 $script 源加入订阅「${target.name}」", &["ui/widgets/import_sheet.dart"]),
    ("已按新地址刷新「${outcome.profile.name}」：${outcome.profile.liveCount} 路直播", &["ui/pages/settings/source_widgets.dart"]),
    ("已按新地址刷新「${outcome.profile.name}」：${outcome.profile.siteCount} 个站点", &["ui/pages/settings/source_widgets.dart"]),
    ("已排除 ${summary.excludedIncognito} 段无痕播放；", &["ui/widgets/viewing_stats/viewing_stats_page.dart"]),
    ("已暂停 · ${_detail.name}", &["ui/pages/player/assistant_part.dart"]),
    ("已添加 ${app.playerSettings.externalPlayers.length} 个播放器", &["ui/pages/settings_page.dart"]),
    ("已添加书签「${bm.label}」", &["ui/pages/player/assistant_part.dart"]),
    ("已看 ${summary.watchedCount}/$totalText", &["ui/widgets/follow_center/follow_work_card.dart"]),
    ("已移动 $moved 个站点到「${target.name}」", &["ui/pages/settings/source_widgets.dart"]),
    ("已过滤 ${widget.hidden} 条", &["ui/pages/home_page.dart"]),
    ("已选 ${_picked.length} / ${widget.sites.length}", &["ui/pages/settings/source_widgets.dart"]),
    ("已选 ${_selectedWorkIds.length} 项", &["ui/widgets/follow_center/follow_center.dart"]),
    ("已选 ${selectedEpisodeIds.length} 集", &["ui/widgets/follow_center/follow_panels.dart"]),
    ("已选 ${workIds.length} 部作品", &["ui/widgets/follow_center/follow_panels.dart"]),
    ("常驻时为导航栏预留空间。自动隐藏时，鼠标靠近窗口${app.navBarPosition.effective.label}边缘即可唤出。", &["ui/pages/settings_page.dart"]),
    ("延长超时 ${extra.inSeconds}s", &["ui/widgets/web_sniffer.dart"]),
    ("弹幕已加载 ${all.length} 条（${hit.candidate.sourceName}）", &["ui/pages/player/danmaku_part.dart"]),
    ("弹幕接口 · ${app.danmakuSettings.endpoints[i].name}", &["ui/immersive/settings/group_subtitle.dart"]),
    ("当前使用默认目录：应用数据目录/bt。\\n\\n", &["ui/pages/settings/dialogs.dart"]),
    ("当前内核：${report.kernel.name}", &["ui/widgets/play_diagnosis_panel.dart"]),
    ("当前版本 v$kAppVersion  ·  最新 v${_release.version}", &["ui/widgets/update_dialog.dart"]),
    ("当前页面已读取 ${entries.length} 个视频", &["ui/pages/drive_share_page.dart"]),
    ("待发提醒：${pending.length} 条 · 已送达：$deliveredCount 条", &["ui/widgets/follow_reminders/follow_reminder_panel.dart"]),
    ("恢复失败，已回滚", &["ui/pages/family_profiles_page.dart"]),
    ("成员标识：${widget.preview.memberId}", &["ui/widgets/family_profiles/family_member_backup_preview.dart"]),
    ("房间已创建：${party.roomCode}（服务器 ${party.endPointText}）", &["ui/widgets/watch_party_panel.dart"]),
    ("手动输入 Cookie · $_name", &["ui/widgets/drive_cookie_dialog.dart"]),
    ("手动输入 Token · $_name", &["ui/widgets/drive_cookie_dialog.dart"]),
    ("批量下载 ${pack.title} 失败：$e", &["ui/pages/settings/font_packs_dialog.dart"]),
    ("找不到 ${player.name}；请在 设置 → 播放 → 自定义第三方播放器 重新选择", &["ui/pages/player/cast_part.dart"]),
    ("拉取贡献者失败（$candidate）：$e", &["ui/widgets/special_thanks.dart"]),
    ("按集数或标题筛选（正在播放第${widget.episode}集）", &["ui/pages/player/danmaku_search_dialog.dart"]),
    ("授权码：$_guangyaUserCode", &["ui/widgets/drive_web_login_dialog.dart"]),
    ("接口可返回 JSON 候选列表，或直接返回 srt / ass / vtt / zip。", &["ui/pages/settings/dialogs.dart"]),
    ("推荐 ${i + 1}", &["ui/immersive/immersive_widgets.dart"]),
    ("推送到本机播放。\\n\\n", &["ui/flow_receiver.dart"]),
    ("提示更新到 v${release.version}", &["ui/widgets/update_gate.dart"]),
    ("搜索中 ${progress.done}/${progress.total} 站", &["ui/pages/search_page.dart"]),
    ("播放中缓冲：${attempt.bufferingCount} 次 / ${attempt.bufferingTotalMs} ms", &["ui/widgets/play_diagnosis_panel.dart"]),
    ("播放中缓冲：${report.bufferingCount} 次，共 ${report.bufferingTotalMs} ms", &["ui/widgets/play_diagnosis_panel.dart"]),
    ("支持 HTTP(S) 视频直链、夸克 / UC / 百度网盘分享；", &["ui/immersive/settings/group_features.dart"]),
    ("支持 HTTP(S) 视频直链及夸克、UC、百度、光鸭、迅雷分享。", &["ui/pages/features_page.dart"]),
    ("支持返回 JSON 列表或字幕文件的 URL 模板，多个用换行分隔", &["ui/immersive/settings/group_subtitle.dart"]),
    ("文件不存在 · ${player.path}", &["ui/pages/player/cast_part.dart"]),
    ("更新 Cookie", &["ui/widgets/drive_config_sheet.dart"]),
    ("有 ${summary.regularUntrusted.length} 集身份待确认", &["ui/widgets/follow_center/follow_work_card.dart"]),
    ("未登录${hint.name}，已取消播放", &["ui/pages/detail_page.dart"]),
    ("未看 ${summary.unwatchedCount} 集", &["ui/widgets/follow_center/follow_panels.dart"]),
    ("本机不内置 ${hint.name} 的网页扫码登录。", &["ui/widgets/drive_login_prompt.dart"]),
    ("本机界面尚未就绪，请稍后重试", &["ui/flow_receiver.dart"]),
    ("本源线路不可用，正在搜索其他源的《${origin.detail.name}》…", &["ui/pages/player_page.dart"]),
    ("条目 #${a.bangumiId}", &["ui/pages/player/danmaku_search_dialog.dart"]),
    ("档案数据异常：存在重复的档案标识，已停用切换与编辑。", &["ui/widgets/family_profiles/family_profiles_panel.dart"]),
    ("正在下载 ${picked.length} 条规则…", &["ui/immersive/settings/group_content.dart"]),
    ("正在推送到 ${device.name}…", &["ui/pages/player/flow_part.dart"]),
    ("正在读取${widget.label}分享…", &["ui/pages/drive_share_page.dart"]),
    ("正片 · ${summary.trustedRegular.length} 集", &["ui/widgets/follow_center/follow_panels.dart"]),
    ("每行：名称@https:\n                  helperText:", &["ui/pages/settings/dialogs.dart"]),
    ("沉浸模式字号：${item.$2}", &["ui/pages/settings_page.dart"]),
    ("没有可上传的 HTTP(S) 订阅，已排除含账号密码的地址", &["ui/pages/sync_page.dart"]),
    ("流转已送达 ${device.name}，退出本机播放器", &["ui/pages/player/flow_part.dart"]),
    ("源体检 $_done/${widget.sites.length}", &["ui/pages/settings/source_widgets.dart"]),
    ("点击搜索《${quote.title}》", &["ui/pages/home_page.dart"]),
    ("点播源 ${preview.siteCount} 个 · 直播源 ${preview.liveCount} 条", &["ui/widgets/import_sheet.dart"]),
    ("片头 $_skipIntro 秒", &["ui/pages/player/playback_part.dart"]),
    ("片尾 $_skipOutro 秒", &["ui/pages/player/playback_part.dart"]),
    ("片尾 = 距结尾还剩这么多秒时自动跳下一集。\\n", &["ui/pages/player/playback_part.dart"]),
    ("版本 ${record.versionId}", &["ui/widgets/offline_download/offline_record_tile.dart"]),
    ("特别篇 · ${summary.specials.length} 集", &["ui/widgets/follow_center/follow_panels.dart"]),
    ("用时=${_elapsed.elapsedMilliseconds}ms", &["ui/widgets/web_sniffer.dart"]),
    ("疑似移动 ${scanReport.moveCandidates.length}，", &["ui/widgets/media_library/media_library_panel.dart"]),
    ("登录 ${_config.name}", &["ui/widgets/drive_web_login_dialog.dart"]),
    ("目录 ${issue.rootKey}：${issue.message}", &["ui/widgets/media_library/media_library_panel.dart"]),
    ("目标订阅无法添加站点（可能不是 JSON 配置）", &["ui/widgets/import_sheet.dart"]),
    ("直播回看 · ${selected.range}", &["ui/widgets/live_catchup_sheet.dart"]),
    ("确定删除「${server.name}」？只影响本机保存的地址与凭据。", &["ui/pages/settings/dialogs.dart"]),
    ("磁力 · $provider", &["ui/pages/detail_page.dart"]),
    ("移动失败：目标订阅可能不是 JSON 配置", &["ui/pages/settings/source_widgets.dart"]),
    ("第 $_page 页", &["ui/immersive/immersive_category_page.dart"]),
    ("第 ${app.accentIndex + 1} / ${AppState.accentPalette.length} 种", &["ui/pages/settings/source_widgets.dart"]),
    ("第 ${index + 1} 集", &["ui/tv_detail_page.dart"]),
    ("第${_index + 1}集", &["ui/pages/player/playback_part.dart"]),
    ("第${index + 1}集", &["ui/default_external_player.dart"]),
    ("筛选 $filterCount", &["ui/pages/home_page.dart"]),
    ("线路匿名引用：${attempt.safeLineRef}", &["ui/widgets/play_diagnosis_panel.dart"]),
    ("线路尝试（${report.attempts.length} 次）", &["ui/widgets/play_diagnosis_panel.dart"]),
    ("结束($reason) ${_elapsed.elapsedMilliseconds}ms", &["ui/widgets/web_sniffer.dart"]),
    ("编辑「${member.name}」", &["ui/widgets/family_profiles/family_profiles_panel.dart"]),
    ("编辑「${widget.initial.name}」", &["ui/widgets/family_profiles/family_member_editor.dart"]),
    ("耗时 ${report.elapsedMs} ms", &["ui/widgets/play_diagnosis_panel.dart"]),
    ("自动换源搜索 $keyword（资源名 ${origin.detail.name}）", &["ui/pages/player_page.dart"]),
    ("自定义 · ${player.path}", &["ui/pages/player/cast_part.dart"]),
    ("自定义路径=${app.playerSettings.defaultCustomPlayerPathValue}", &["ui/default_external_player.dart"]),
    ("获取光鸭授权码失败（HTTP ${resp.statusCode}）", &["ui/widgets/drive_web_login_dialog.dart"]),
    ("观众操作未上报：房间片名「$file」与本地「$_detail.name · $_episodeName」不是同一集", &["ui/pages/player/party_part.dart"]),
    ("解析 ${scanReport.parsed}，删除 ${scanReport.removed}，", &["ui/widgets/media_library/media_library_panel.dart"]),
    ("订阅历史（${app.profileHistory.length}）", &["ui/pages/settings_page.dart"]),
    ("订阅历史（${snapshots.length}）", &["ui/pages/settings_page.dart"]),
    ("设备上限为 ≤${widget.deviceLimits.maxRating}，实际生效以设备为准。", &["ui/widgets/family_profiles/family_member_editor.dart"]),
    ("设备名 ${widget.app.syncDeviceName}\\n", &["ui/pages/features_page.dart"]),
    ("请使用「光鸭云盘 App」扫码确认登录\\n（同一台手机可先截屏，再在光鸭 App 扫一扫 → 相册选择截屏）", &["ui/widgets/drive_web_login_dialog.dart"]),
    ("请粘贴 refresh_token", &["ui/widgets/xunlei_login_dialog.dart"]),
    ("读取${widget.label}分享失败，请检查网络后重试", &["ui/pages/drive_share_page.dart"]),
    ("超时 ${safe.inSeconds}s", &["ui/widgets/web_sniffer.dart"]),
    ("跳过 ${progress.skipped} 站", &["ui/pages/search_page.dart"]),
    ("身份待确认 · ${summary.regularUntrusted.length} 集", &["ui/widgets/follow_center/follow_panels.dart"]),
    ("轨道 ${track.index + 1}", &["ui/pages/player/subtitle_menu.dart"]),
    ("输入订阅地址、粘贴 JSON 或导入本地配置", &["ui/immersive/settings/group_content.dart"]),
    ("这份配置不是 JSON 订阅，改不了直播源", &["ui/pages/settings/source_widgets.dart"]),
    ("这份配置不是 JSON 订阅，改不了站点", &["ui/pages/settings/source_widgets.dart"]),
    ("远端已看完「${target.name}」", &["ui/pages/media_library_page.dart"]),
    ("退出 $name？", &["ui/pages/settings/common_tiles.dart"]),
    ("退格", &["ui/immersive/tv_pinyin_keyboard.dart"]),
    ("重登", &["ui/pages/settings/common_tiles.dart"]),
    ("音轨 $index", &["ui/pages/player/cast_part.dart"]),
    ("音轨 ${option.index + 1}", &["ui/pages/player/cast_part.dart"]),
    ("（$failed 条下载失败）", &["ui/pages/settings/runtime_tiles.dart"]),
    ("（跳过：$skipText）", &["ui/pages/video_downloads_page.dart"]),
];

/// 上游英文 UI 文案 -> 上游文件列表。
pub const UPSTREAM_EN_COPY: &[(&str, &[&str])] = &[
    ("no address", &["ui/pages/player_page.dart"]),
];

/// 上游 Material Icons 符号 -> 上游文件列表。
pub const UPSTREAM_ICON_FILES: &[(&str, &[&str])] = &[
    ("account_tree_rounded", &["ui/immersive/immersive_home_page.dart", "ui/pages/settings/source_widgets.dart", "ui/widgets/repo_picker.dart"]),
    ("add_circle_outline_rounded", &["ui/pages/home_page.dart"]),
    ("add_rounded", &["ui/immersive/settings/group_content.dart", "ui/pages/downloads_page.dart", "ui/pages/home_page.dart", "ui/pages/media_library_page.dart", "ui/pages/player/playback_part.dart", "ui/pages/search_page.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings_page.dart", "ui/widgets/watch_party_panel.dart"]),
    ("all_inbox_rounded", &["ui/pages/history_page.dart"]),
    ("analytics_outlined", &["ui/pages/live_player_page.dart", "ui/pages/player/assistant_part.dart"]),
    ("apps_rounded", &["ui/pages/search_page.dart"]),
    ("arrow_back_rounded", &["ui/immersive/immersive_category_page.dart", "ui/immersive/immersive_detail.dart", "ui/pages/detail_page.dart", "ui/pages/folder_page.dart", "ui/pages/home_page.dart", "ui/pages/live_player_page.dart", "ui/pages/player/danmaku_search_dialog.dart", "ui/pages/player_page.dart", "ui/pages/search_page.dart", "ui/tv_detail_page.dart"]),
    ("arrow_downward_rounded", &["ui/pages/player/assistant_part.dart"]),
    ("arrow_forward_rounded", &["ui/pages/home_page.dart"]),
    ("arrow_upward_rounded", &["ui/pages/dav_browse_page.dart", "ui/pages/player/assistant_part.dart"]),
    ("article_outlined", &["ui/immersive/settings/group_about.dart", "ui/pages/settings/source_widgets.dart", "ui/pages/settings_page.dart"]),
    ("aspect_ratio_rounded", &["ui/immersive/settings/group_picture.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart"]),
    ("audiotrack_rounded", &["ui/pages/player/playback_part.dart", "ui/pages/player_page.dart"]),
    ("auto_awesome_motion_outlined", &["ui/pages/media_library_page.dart"]),
    ("auto_awesome_outlined", &["ui/immersive/settings/group_content.dart", "ui/pages/player/subtitle_menu.dart", "ui/pages/settings_page.dart"]),
    ("auto_awesome_rounded", &["ui/immersive/settings/group_content.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings_page.dart", "ui/widgets/special_thanks.dart"]),
    ("backup_outlined", &["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"]),
    ("backup_rounded", &["ui/widgets/family_profiles/family_backup_picker.dart", "ui/widgets/family_profiles/family_member_backup_preview.dart"]),
    ("badge_outlined", &["ui/pages/settings_page.dart"]),
    ("badge_rounded", &["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart"]),
    ("bedtime_outlined", &["ui/pages/player_page.dart"]),
    ("bedtime_rounded", &["ui/pages/player_page.dart"]),
    ("block_outlined", &["ui/pages/player_page.dart"]),
    ("block_rounded", &["ui/immersive/settings/group_subtitle.dart", "ui/pages/player_page.dart", "ui/pages/settings/source_widgets.dart", "ui/tv_assist/tv_assist_panel.dart", "ui/widgets/family_profiles/family_backup_picker.dart", "ui/widgets/source_picker.dart"]),
    ("bolt_outlined", &["ui/immersive/settings/group_data.dart"]),
    ("bolt_rounded", &["ui/pages/settings/common_tiles.dart", "ui/widgets/family_profiles/family_avatar.dart"]),
    ("bookmark_add_outlined", &["ui/pages/player/assistant_part.dart", "ui/widgets/offline_download/cache_entry_tile.dart"]),
    ("bookmark_outline_rounded", &["ui/immersive/settings/group_content.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart"]),
    ("bookmark_remove_outlined", &["ui/widgets/offline_download/cache_entry_tile.dart"]),
    ("bookmark_rounded", &["ui/pages/player/assistant_part.dart"]),
    ("border_bottom_rounded", &["ui/pages/settings_page.dart"]),
    ("border_left_rounded", &["ui/pages/settings_page.dart"]),
    ("border_right_rounded", &["ui/pages/settings_page.dart"]),
    ("brightness_auto_rounded", &["ui/immersive/settings/group_appearance.dart", "ui/pages/settings/common_tiles.dart"]),
    ("brightness_high_rounded", &["ui/pages/player_page.dart"]),
    ("brightness_low_rounded", &["ui/pages/player_page.dart"]),
    ("brightness_medium_rounded", &["ui/pages/player_page.dart"]),
    ("cast_connected_rounded", &["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart"]),
    ("chat_bubble_outline_rounded", &["ui/immersive/settings/group_subtitle.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart", "ui/widgets/party_chat_overlay.dart"]),
    ("check_box_outline_blank_rounded", &["ui/immersive/settings/group_content.dart"]),
    ("check_box_rounded", &["ui/immersive/settings/group_content.dart"]),
    ("check_circle_outline_rounded", &["ui/immersive/settings/group_content.dart", "ui/pages/settings_page.dart", "ui/widgets/offline_download/offline_record_tile.dart"]),
    ("check_circle_rounded", &["ui/pages/live_player_page.dart", "ui/pages/player/danmaku_search_dialog.dart", "ui/pages/player/playback_part.dart", "ui/pages/player/subtitle_menu.dart", "ui/pages/player_page.dart", "ui/pages/search_page.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings/source_widgets.dart", "ui/tv_assist/tv_assist_panel.dart", "ui/widgets/boss_key_dialog.dart", "ui/widgets/drive_share_push.dart", "ui/widgets/family_profiles/family_backup_picker.dart", "ui/widgets/source_picker.dart", "ui/widgets/update_dialog.dart"]),
    ("checklist_rounded", &["ui/pages/settings/source_widgets.dart", "ui/widgets/subtitle_panel.dart"]),
    ("chevron_left_rounded", &["ui/immersive/immersive_category_page.dart", "ui/immersive/immersive_widgets.dart", "ui/pages/folder_page.dart", "ui/pages/home_page.dart"]),
    ("chevron_right_rounded", &["ui/immersive/immersive_category_page.dart", "ui/immersive/immersive_home_page.dart", "ui/immersive/immersive_widgets.dart", "ui/pages/folder_page.dart", "ui/pages/home_page.dart", "ui/pages/player/danmaku_search_dialog.dart", "ui/pages/player/playback_part.dart", "ui/pages/settings/common_tiles.dart", "ui/pages/settings/source_widgets.dart", "ui/widgets/content_filter_panel.dart", "ui/widgets/source_variants_sheet.dart", "ui/widgets/watch_party_panel.dart"]),
    ("child_care_rounded", &["ui/widgets/family_profiles/family_avatar.dart"]),
    ("circle_outlined", &["ui/pages/settings/dialogs.dart"]),
    ("cleaning_services_outlined", &["ui/immersive/settings/group_playback.dart", "ui/pages/settings_page.dart"]),
    ("clear_all_rounded", &["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"]),
    ("clear_rounded", &["ui/pages/settings/source_widgets.dart"]),
    ("close_rounded", &["ui/immersive/immersive_search_page.dart", "ui/pages/detail_page.dart", "ui/pages/downloads_page.dart", "ui/pages/history_page.dart", "ui/pages/home_page.dart", "ui/pages/live_player_page.dart", "ui/pages/media_library_page.dart", "ui/pages/player/danmaku_search_dialog.dart", "ui/pages/player/player_sheet.dart", "ui/pages/player_page.dart", "ui/pages/search_page.dart", "ui/widgets/app_title_bar.dart", "ui/widgets/drive_web_login_dialog.dart", "ui/widgets/hyms_captcha_dialog.dart", "ui/widgets/repo_picker.dart", "ui/widgets/source_picker.dart", "ui/widgets/spider_action_web_page.dart", "ui/widgets/spider_dialog_view.dart"]),
    ("cloud_circle_outlined", &["ui/pages/settings/common_tiles.dart"]),
    ("cloud_done_outlined", &["ui/pages/settings/common_tiles.dart"]),
    ("cloud_done_rounded", &["ui/widgets/drive_config_sheet.dart"]),
    ("cloud_download_outlined", &["ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart", "ui/pages/sync_page.dart"]),
    ("cloud_off_rounded", &["ui/pages/dav_browse_page.dart", "ui/pages/features_page.dart", "ui/pages/folder_page.dart", "ui/pages/home_page.dart", "ui/pages/media_library_page.dart", "ui/pages/search_page.dart", "ui/widgets/drive_config_sheet.dart", "ui/widgets/drive_web_login_dialog.dart", "ui/widgets/spider_action_web_page.dart"]),
    ("cloud_outlined", &["ui/immersive/settings/group_data.dart", "ui/pages/settings/common_tiles.dart", "ui/pages/settings_page.dart", "ui/widgets/update_dialog.dart"]),
    ("cloud_queue_rounded", &["ui/pages/settings/common_tiles.dart"]),
    ("cloud_sync_outlined", &["ui/pages/settings/common_tiles.dart", "ui/pages/sync_page.dart"]),
    ("cloud_sync_rounded", &["ui/widgets/drive_config_sheet.dart"]),
    ("cloud_upload_outlined", &["ui/pages/sync_page.dart"]),
    ("code_rounded", &["ui/pages/settings_page.dart", "ui/widgets/import_sheet.dart"]),
    ("coffee_rounded", &["ui/pages/settings/runtime_tiles.dart"]),
    ("color_lens_outlined", &["ui/immersive/settings/group_appearance.dart"]),
    ("computer_rounded", &["ui/pages/player/flow_part.dart"]),
    ("content_copy_rounded", &["ui/pages/detail_page.dart"]),
    ("content_cut_rounded", &["ui/immersive/settings/group_data.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart"]),
    ("content_paste_rounded", &["ui/widgets/drive_config_sheet.dart", "ui/widgets/drive_share_push.dart", "ui/widgets/xunlei_login_dialog.dart"]),
    ("copy_rounded", &["ui/pages/detail_page.dart", "ui/pages/settings_page.dart", "ui/pages/sync_page.dart", "ui/widgets/drive_web_login_dialog.dart", "ui/widgets/watch_party_panel.dart"]),
    ("create_new_folder_outlined", &["ui/pages/media_library_page.dart"]),
    ("crop_16_9_rounded", &["ui/immersive/settings/group_subtitle.dart"]),
    ("crop_square_rounded", &["ui/widgets/app_title_bar.dart"]),
    ("dark_mode_rounded", &["ui/pages/settings/common_tiles.dart"]),
    ("dashboard_customize_outlined", &["ui/immersive/settings/group_playback.dart", "ui/pages/settings_page.dart"]),
    ("delete_outline_rounded", &["ui/immersive/settings/group_content.dart", "ui/pages/favorites_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings/source_widgets.dart", "ui/pages/video_downloads_page.dart", "ui/widgets/drive_config_sheet.dart", "ui/widgets/offline_download/cache_entry_tile.dart"]),
    ("delete_sweep_outlined", &["ui/immersive/immersive_history_page.dart", "ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/history_page.dart", "ui/pages/media_library_index_page.dart", "ui/pages/search_page.dart", "ui/pages/settings/source_widgets.dart"]),
    ("desktop_windows_outlined", &["ui/pages/settings/dialogs.dart"]),
    ("desktop_windows_rounded", &["ui/pages/player/flow_part.dart"]),
    ("devices_other_rounded", &["ui/pages/sync_page.dart"]),
    ("devices_rounded", &["ui/pages/player/assistant_part.dart", "ui/pages/sync_page.dart"]),
    ("display_settings_rounded", &["ui/pages/settings_page.dart"]),
    ("dns_outlined", &["ui/immersive/settings/group_picture.dart", "ui/pages/media_library_page.dart", "ui/pages/search_page.dart"]),
    ("dns_rounded", &["ui/immersive/settings/group_content.dart", "ui/pages/history_page.dart", "ui/pages/home_page.dart", "ui/pages/search_page.dart", "ui/pages/settings_page.dart"]),
    ("dock_outlined", &["ui/immersive/settings/group_appearance.dart"]),
    ("done_rounded", &["ui/pages/settings/source_widgets.dart"]),
    ("download_done_rounded", &["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart", "ui/pages/video_downloads_page.dart"]),
    ("download_for_offline_outlined", &["ui/pages/player/playback_part.dart", "ui/widgets/offline_download/cache_entry_tile.dart"]),
    ("download_outlined", &["ui/immersive/settings/group_data.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/downloads_page.dart", "ui/pages/settings_page.dart"]),
    ("download_rounded", &["ui/pages/detail_page.dart", "ui/pages/downloads_page.dart", "ui/pages/player/playback_part.dart", "ui/pages/sync_page.dart", "ui/pages/video_downloads_page.dart", "ui/widgets/family_profiles/family_member_backup_preview.dart", "ui/widgets/family_profiles/family_profiles_panel.dart", "ui/widgets/import_sheet.dart", "ui/widgets/subtitle_panel.dart", "ui/widgets/update_dialog.dart"]),
    ("downloading_rounded", &["ui/widgets/offline_download/offline_record_tile.dart"]),
    ("drive_file_move_outlined", &["ui/pages/settings/source_widgets.dart"]),
    ("eco_rounded", &["ui/widgets/family_profiles/family_avatar.dart"]),
    ("edit_note_rounded", &["ui/immersive/settings/group_features.dart"]),
    ("edit_outlined", &["ui/pages/favorites_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings/source_widgets.dart"]),
    ("edit_rounded", &["ui/pages/player/flow_part.dart", "ui/widgets/family_profiles/family_profiles_panel.dart", "ui/widgets/media_library/media_library_panel.dart"]),
    ("error_outline_rounded", &["ui/pages/detail_page.dart", "ui/pages/live_player_page.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart", "ui/pages/sync_page.dart", "ui/widgets/drive_share_push.dart", "ui/widgets/drive_web_login_dialog.dart", "ui/widgets/family_profiles/family_profiles_panel.dart", "ui/widgets/offline_download/offline_record_tile.dart"]),
    ("error_rounded", &["ui/pages/settings/source_widgets.dart"]),
    ("exit_to_app_rounded", &["ui/pages/player/assistant_part.dart"]),
    ("expand_more_rounded", &["ui/pages/features_page.dart", "ui/pages/home_page.dart", "ui/pages/search_page.dart", "ui/pages/settings_page.dart"]),
    ("extension_off_rounded", &["ui/pages/home_page.dart"]),
    ("extension_outlined", &["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"]),
    ("fact_check_outlined", &["ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_data.dart"]),
    ("family_restroom_rounded", &["ui/immersive/settings/group_features.dart", "ui/pages/settings_page.dart", "ui/widgets/family_profiles/family_profiles_panel.dart"]),
    ("fast_forward_rounded", &["ui/immersive/settings/group_playback.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart"]),
    ("fast_rewind_rounded", &["ui/pages/player_page.dart"]),
    ("favorite_border_rounded", &["ui/immersive/settings/group_data.dart", "ui/pages/detail_page.dart", "ui/pages/favorites_page.dart", "ui/pages/settings_page.dart", "ui/widgets/site_favorites.dart"]),
    ("favorite_outline_rounded", &["ui/immersive/settings/group_about.dart", "ui/widgets/special_thanks.dart"]),
    ("favorite_rounded", &["ui/pages/detail_page.dart", "ui/pages/search_page.dart", "ui/pages/settings_page.dart", "ui/widgets/library_tabs.dart", "ui/widgets/site_favorites.dart", "ui/widgets/source_picker.dart"]),
    ("file_download_outlined", &["ui/immersive/settings/group_data.dart", "ui/pages/live_page.dart", "ui/pages/settings_page.dart"]),
    ("file_open_outlined", &["ui/pages/settings_page.dart", "ui/widgets/import_sheet.dart"]),
    ("filter_alt_outlined", &["ui/pages/history_page.dart"]),
    ("filter_list_rounded", &["ui/pages/player/danmaku_search_dialog.dart"]),
    ("filter_none_rounded", &["ui/widgets/app_title_bar.dart"]),
    ("first_page_rounded", &["ui/pages/player_page.dart"]),
    ("flag_circle_outlined", &["ui/pages/player/playback_part.dart"]),
    ("flag_outlined", &["ui/pages/player/playback_part.dart"]),
    ("folder_off_rounded", &["ui/widgets/media_library/media_library_panel.dart"]),
    ("folder_open_rounded", &["ui/immersive/immersive_detail.dart", "ui/immersive/settings/group_data.dart", "ui/pages/dav_browse_page.dart", "ui/pages/folder_page.dart", "ui/pages/player/subtitle_menu.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings_page.dart", "ui/pages/video_downloads_page.dart", "ui/widgets/import_sheet.dart", "ui/widgets/media_library/media_library_panel.dart", "ui/widgets/update_dialog.dart", "ui/widgets/video_download_dialog.dart"]),
    ("folder_outlined", &["ui/pages/media_library_page.dart", "ui/widgets/poster_card.dart"]),
    ("folder_rounded", &["ui/immersive/immersive_widgets.dart", "ui/pages/dav_browse_page.dart", "ui/pages/detail_page.dart", "ui/widgets/poster_card.dart"]),
    ("folder_shared_outlined", &["ui/pages/settings/dialogs.dart", "ui/pages/settings_page.dart"]),
    ("folder_special_outlined", &["ui/pages/settings/common_tiles.dart"]),
    ("font_download_outlined", &["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"]),
    ("format_list_bulleted_rounded", &["ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart"]),
    ("format_quote_rounded", &["ui/immersive/settings/group_appearance.dart", "ui/pages/home_page.dart"]),
    ("format_size_rounded", &["ui/immersive/settings/group_appearance.dart", "ui/immersive/settings/group_subtitle.dart"]),
    ("fullscreen_exit_rounded", &["ui/immersive/immersive_rail.dart", "ui/immersive/immersive_shell.dart", "ui/pages/player_page.dart"]),
    ("fullscreen_rounded", &["ui/pages/live_player_page.dart", "ui/pages/player_page.dart"]),
    ("gavel_rounded", &["ui/shell/app_shell.dart"]),
    ("graphic_eq_rounded", &["ui/immersive/settings/group_playback.dart", "ui/pages/player/assistant_part.dart"]),
    ("grid_view_outlined", &["ui/immersive/settings/group_playback.dart"]),
    ("grid_view_rounded", &["ui/pages/live_player_page.dart"]),
    ("groups_rounded", &["ui/immersive/settings/group_about.dart", "ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart", "ui/pages/settings_page.dart"]),
    ("healing_rounded", &["ui/immersive/settings/group_content.dart", "ui/pages/settings_page.dart"]),
    ("health_and_safety_outlined", &["ui/immersive/settings/group_content.dart", "ui/pages/settings_page.dart"]),
    ("help_outline_rounded", &["ui/pages/live_player_page.dart", "ui/pages/search_page.dart"]),
    ("high_quality_outlined", &["ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart"]),
    ("history_rounded", &["ui/immersive/immersive_history_page.dart", "ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_data.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/history_page.dart", "ui/pages/search_page.dart", "ui/pages/settings_page.dart", "ui/widgets/library_tabs.dart"]),
    ("home_outlined", &["ui/shell/app_shell.dart"]),
    ("home_rounded", &["ui/immersive/immersive_shell.dart", "ui/shell/app_shell.dart"]),
    ("hourglass_top_rounded", &["ui/tv_detail_page.dart"]),
    ("hub_outlined", &["ui/pages/history_page.dart", "ui/pages/settings_page.dart"]),
    ("image_outlined", &["ui/pages/settings_page.dart"]),
    ("inbox_outlined", &["ui/pages/settings_page.dart"]),
    ("info_outline_rounded", &["ui/immersive/immersive_detail.dart", "ui/immersive/immersive_history_page.dart", "ui/immersive/immersive_home_page.dart", "ui/immersive/immersive_widgets.dart", "ui/immersive/settings/group_about.dart", "ui/pages/home_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart", "ui/widgets/drive_cookie_dialog.dart", "ui/widgets/family_profiles/family_backup_picker.dart", "ui/widgets/family_profiles/family_profiles_panel.dart", "ui/widgets/import_sheet.dart", "ui/widgets/offline_download/offline_record_tile.dart", "ui/widgets/watch_party_panel.dart"]),
    ("info_rounded", &["ui/pages/settings/source_widgets.dart"]),
    ("insert_drive_file_outlined", &["ui/pages/dav_browse_page.dart", "ui/pages/downloads_page.dart"]),
    ("insights_rounded", &["ui/pages/library_page.dart", "ui/pages/settings_page.dart"]),
    ("install_mobile_rounded", &["ui/widgets/update_dialog.dart"]),
    ("key_rounded", &["ui/widgets/xunlei_login_dialog.dart"]),
    ("keyboard_alt_outlined", &["ui/pages/player/assistant_part.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart"]),
    ("keyboard_arrow_down_rounded", &["ui/pages/detail_page.dart"]),
    ("keyboard_outlined", &["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart"]),
    ("keyboard_rounded", &["ui/immersive/immersive_search_page.dart"]),
    ("label_outline_rounded", &["ui/widgets/import_sheet.dart"]),
    ("lan_outlined", &["ui/immersive/settings/group_picture.dart"]),
    ("lan_rounded", &["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart", "ui/pages/sync_page.dart"]),
    ("language_rounded", &["ui/pages/player/flow_part.dart", "ui/widgets/source_web_fallback.dart"]),
    ("laptop_mac_rounded", &["ui/pages/player/flow_part.dart"]),
    ("last_page_rounded", &["ui/pages/player_page.dart"]),
    ("light_mode_rounded", &["ui/pages/settings/common_tiles.dart"]),
    ("link_off_rounded", &["ui/tv_assist/tv_assist_panel.dart"]),
    ("link_rounded", &["ui/immersive/settings/group_subtitle.dart", "ui/pages/downloads_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/settings_page.dart", "ui/widgets/import_sheet.dart"]),
    ("list_alt_rounded", &["ui/pages/downloads_page.dart"]),
    ("list_rounded", &["ui/pages/live_player_page.dart"]),
    ("live_tv_outlined", &["ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/live_page.dart", "ui/pages/settings_page.dart", "ui/shell/app_shell.dart"]),
    ("live_tv_rounded", &["ui/immersive/immersive_live_page.dart", "ui/immersive/immersive_shell.dart", "ui/immersive/settings/group_content.dart", "ui/pages/live_page.dart", "ui/pages/settings/source_widgets.dart", "ui/pages/settings_page.dart", "ui/shell/app_shell.dart", "ui/widgets/source_variants_sheet.dart"]),
    ("local_movies_rounded", &["ui/pages/search_page.dart"]),
    ("lock_open_rounded", &["ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart"]),
    ("lock_outline_rounded", &["ui/immersive/settings/group_picture.dart", "ui/pages/detail_page.dart", "ui/pages/media_library_page.dart", "ui/pages/player_page.dart"]),
    ("lock_rounded", &["ui/pages/player/assistant_part.dart", "ui/widgets/family_profiles/family_avatar.dart", "ui/widgets/family_profiles/family_backup_picker.dart"]),
    ("login_rounded", &["ui/pages/media_library_page.dart", "ui/widgets/drive_config_sheet.dart", "ui/widgets/watch_party_panel.dart"]),
    ("logout_rounded", &["ui/widgets/watch_party_panel.dart"]),
    ("manage_search_rounded", &["ui/immersive/settings/group_content.dart", "ui/pages/settings_page.dart"]),
    ("memory_rounded", &["ui/immersive/settings/group_data.dart", "ui/immersive/settings/group_features.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/settings_page.dart"]),
    ("monitor_heart_outlined", &["ui/immersive/settings/group_data.dart", "ui/pages/live_player_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/pages/settings/source_widgets.dart", "ui/pages/settings_page.dart"]),
    ("more_horiz_rounded", &["ui/pages/favorites_page.dart", "ui/pages/player_page.dart", "ui/pages/settings/source_widgets.dart"]),
    ("mouse_outlined", &["ui/immersive/settings/group_playback.dart"]),
    ("movie_filter_outlined", &["ui/pages/home_page.dart"]),
    ("movie_filter_rounded", &["ui/pages/settings/runtime_tiles.dart", "ui/widgets/sleep_timer_sheet.dart"]),
    ("movie_outlined", &["ui/immersive/immersive_home_page.dart", "ui/pages/dav_browse_page.dart", "ui/pages/detail_page.dart", "ui/pages/favorites_page.dart", "ui/pages/history_page.dart", "ui/pages/home_page.dart", "ui/pages/media_library_page.dart", "ui/pages/video_downloads_page.dart", "ui/widgets/poster_card.dart"]),
    ("network_check_rounded", &["ui/pages/settings/dialogs.dart"]),
    ("nightlight_round", &["ui/widgets/family_profiles/family_avatar.dart"]),
    ("north_east_rounded", &["ui/pages/player/flow_part.dart"]),
    ("notifications_active_outlined", &["ui/immersive/settings/group_about.dart"]),
    ("numbers_rounded", &["ui/immersive/settings/group_features.dart", "ui/immersive/settings/group_picture.dart"]),
    ("offline_pin_outlined", &["ui/widgets/offline_download/cache_entry_tile.dart"]),
    ("opacity_rounded", &["ui/immersive/settings/group_subtitle.dart"]),
    ("open_in_full_rounded", &["ui/pages/player_page.dart"]),
    ("open_in_new_rounded", &["ui/immersive/settings/group_appearance.dart", "ui/pages/drive_share_page.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings_page.dart", "ui/pages/video_downloads_page.dart", "ui/widgets/poster_card.dart"]),
    ("palette_outlined", &["ui/immersive/settings/group_appearance.dart", "ui/pages/settings_page.dart"]),
    ("password_rounded", &["ui/widgets/xunlei_login_dialog.dart"]),
    ("pause_circle_outline_rounded", &["ui/immersive/settings/group_playback.dart", "ui/pages/video_downloads_page.dart", "ui/widgets/offline_download/offline_record_tile.dart"]),
    ("pause_rounded", &["ui/pages/downloads_page.dart", "ui/pages/live_player_page.dart", "ui/pages/player_page.dart", "ui/widgets/offline_download/offline_record_tile.dart"]),
    ("person_add_alt_1_rounded", &["ui/widgets/family_profiles/family_profiles_panel.dart"]),
    ("person_outline_rounded", &["ui/immersive/settings/group_picture.dart"]),
    ("person_remove_rounded", &["ui/widgets/watch_party_panel.dart"]),
    ("person_rounded", &["ui/pages/detail_page.dart", "ui/widgets/family_profiles/family_avatar.dart", "ui/widgets/watch_party_panel.dart"]),
    ("pets_rounded", &["ui/widgets/family_profiles/family_avatar.dart"]),
    ("phone_android_rounded", &["ui/immersive/tv_assist_page.dart", "ui/pages/player/flow_part.dart", "ui/tv_assist/tv_assist_panel.dart"]),
    ("phone_iphone_rounded", &["ui/immersive/immersive_home_page.dart", "ui/immersive/settings/group_content.dart"]),
    ("photo_camera_outlined", &["ui/pages/player/assistant_part.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart"]),
    ("photo_library_outlined", &["ui/pages/player/assistant_part.dart", "ui/pages/player/playback_part.dart"]),
    ("photo_size_select_large_rounded", &["ui/pages/settings/dialogs.dart"]),
    ("picture_in_picture_alt_outlined", &["ui/pages/player_page.dart"]),
    ("play_arrow_rounded", &["ui/immersive/immersive_detail.dart", "ui/immersive/immersive_history_page.dart", "ui/immersive/immersive_home_page.dart", "ui/immersive/immersive_rail.dart", "ui/immersive/immersive_shell.dart", "ui/immersive/immersive_widgets.dart", "ui/immersive/settings/group_content.dart", "ui/pages/detail_page.dart", "ui/pages/downloads_page.dart", "ui/pages/drive_share_page.dart", "ui/pages/history_page.dart", "ui/pages/home_page.dart", "ui/pages/live_page.dart", "ui/pages/live_player_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart", "ui/tv_detail_page.dart", "ui/widgets/offline_download/offline_record_tile.dart", "ui/widgets/poster_card.dart", "ui/widgets/watch_party_panel.dart"]),
    ("play_circle_fill_rounded", &["ui/pages/home_page.dart", "ui/widgets/library_entry.dart"]),
    ("play_circle_outline_rounded", &["ui/immersive/immersive_live_page.dart", "ui/immersive/settings/group_picture.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/drive_share_page.dart", "ui/pages/live_player_page.dart", "ui/pages/player/cast_part.dart", "ui/pages/search_page.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings_page.dart", "ui/widgets/offline_download/offline_record_tile.dart"]),
    ("playlist_add_rounded", &["ui/pages/search_page.dart", "ui/pages/settings_page.dart"]),
    ("playlist_play_rounded", &["ui/immersive/immersive_library_page.dart", "ui/pages/library_page.dart"]),
    ("playlist_remove", &["ui/pages/media_library_page.dart"]),
    ("public_rounded", &["ui/immersive/settings/group_about.dart"]),
    ("push_pin_outlined", &["ui/pages/live_player_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart"]),
    ("push_pin_rounded", &["ui/pages/live_player_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/pages/search_page.dart"]),
    ("qr_code_2_rounded", &["ui/tv_assist/tv_assist_panel.dart", "ui/widgets/drive_web_login_dialog.dart", "ui/widgets/uc_tv_login_dialog.dart"]),
    ("qr_code_rounded", &["ui/widgets/drive_config_sheet.dart"]),
    ("radio_button_unchecked_rounded", &["ui/immersive/settings/group_content.dart", "ui/pages/settings/source_widgets.dart", "ui/widgets/family_profiles/family_backup_picker.dart", "ui/widgets/repo_picker.dart"]),
    ("refresh_rounded", &["ui/immersive/immersive_category_page.dart", "ui/immersive/immersive_home_page.dart", "ui/immersive/immersive_live_page.dart", "ui/pages/dav_browse_page.dart", "ui/pages/detail_page.dart", "ui/pages/favorites_page.dart", "ui/pages/features_page.dart", "ui/pages/folder_page.dart", "ui/pages/home_page.dart", "ui/pages/live_page.dart", "ui/pages/live_player_page.dart", "ui/pages/media_library_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player/danmaku_part.dart", "ui/pages/player_page.dart", "ui/pages/settings/source_widgets.dart", "ui/tv_assist/tv_assist_panel.dart", "ui/tv_detail_page.dart", "ui/widgets/drive_web_login_dialog.dart", "ui/widgets/media_library/media_library_panel.dart", "ui/widgets/repo_picker.dart", "ui/widgets/subtitle_panel.dart"]),
    ("remove_circle_outline", &["ui/immersive/settings/group_content.dart", "ui/pages/settings/source_widgets.dart", "ui/pages/settings_page.dart"]),
    ("remove_rounded", &["ui/pages/detail_page.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart", "ui/widgets/app_title_bar.dart"]),
    ("replay_rounded", &["ui/immersive/immersive_detail.dart", "ui/immersive/immersive_history_page.dart", "ui/immersive/immersive_home_page.dart", "ui/immersive/immersive_widgets.dart"]),
    ("restart_alt_rounded", &["ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/settings_page.dart"]),
    ("restore_rounded", &["ui/immersive/settings/group_content.dart", "ui/widgets/family_profiles/family_backup_picker.dart", "ui/widgets/family_profiles/family_member_backup_preview.dart"]),
    ("rule_rounded", &["ui/widgets/content_filter_panel.dart"]),
    ("save_outlined", &["ui/immersive/settings/group_playback.dart"]),
    ("schedule_rounded", &["ui/immersive/immersive_live_page.dart", "ui/immersive/settings/group_subtitle.dart", "ui/pages/live_page.dart", "ui/widgets/offline_download/offline_record_tile.dart"]),
    ("screen_rotation_rounded", &["ui/immersive/settings/group_playback.dart"]),
    ("sd_storage_outlined", &["ui/immersive/settings/group_playback.dart", "ui/pages/settings_page.dart", "ui/widgets/offline_download/cache_entry_tile.dart"]),
    ("search_off_rounded", &["ui/immersive/immersive_search_page.dart", "ui/immersive/settings/group_data.dart", "ui/pages/history_page.dart", "ui/pages/search_page.dart", "ui/pages/settings/source_widgets.dart", "ui/pages/settings_page.dart", "ui/widgets/source_picker.dart"]),
    ("search_rounded", &["ui/immersive/immersive_search_page.dart", "ui/immersive/immersive_shell.dart", "ui/immersive/immersive_widgets.dart", "ui/pages/detail_page.dart", "ui/pages/history_page.dart", "ui/pages/home_page.dart", "ui/pages/media_library_page.dart", "ui/pages/player/danmaku_part.dart", "ui/pages/player/danmaku_search_dialog.dart", "ui/pages/player/subtitle_menu.dart", "ui/pages/search_page.dart", "ui/pages/settings/source_widgets.dart", "ui/shell/app_shell.dart", "ui/widgets/source_picker.dart", "ui/widgets/subtitle_panel.dart"]),
    ("send_rounded", &["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart", "ui/pages/home_page.dart", "ui/widgets/watch_party_panel.dart"]),
    ("settings_backup_restore_rounded", &["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"]),
    ("settings_ethernet_rounded", &["ui/immersive/settings/group_picture.dart"]),
    ("settings_outlined", &["ui/shell/app_shell.dart"]),
    ("settings_rounded", &["ui/immersive/immersive_shell.dart", "ui/shell/app_shell.dart"]),
    ("share_rounded", &["ui/pages/settings_page.dart"]),
    ("shield_moon_rounded", &["ui/pages/settings/runtime_tiles.dart"]),
    ("shield_outlined", &["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart"]),
    ("skip_next_rounded", &["ui/immersive/settings/group_features.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/features_page.dart", "ui/pages/player_page.dart"]),
    ("skip_previous_rounded", &["ui/pages/player_page.dart"]),
    ("smart_display_outlined", &["ui/pages/settings/common_tiles.dart"]),
    ("source_outlined", &["ui/pages/settings_page.dart", "ui/widgets/source_picker.dart"]),
    ("speed_rounded", &["ui/immersive/settings/group_features.dart", "ui/immersive/settings/group_playback.dart", "ui/immersive/settings/group_subtitle.dart", "ui/pages/features_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart", "ui/pages/video_downloads_page.dart"]),
    ("star_border_rounded", &["ui/immersive/immersive_detail.dart", "ui/immersive/immersive_favorites_page.dart", "ui/immersive/immersive_live_page.dart", "ui/tv_detail_page.dart"]),
    ("star_outline_rounded", &["ui/immersive/immersive_favorites_page.dart"]),
    ("star_rounded", &["ui/immersive/immersive_detail.dart", "ui/immersive/immersive_favorites_page.dart", "ui/immersive/immersive_live_page.dart", "ui/tv_detail_page.dart", "ui/widgets/family_profiles/family_avatar.dart"]),
    ("stay_current_landscape_rounded", &["ui/pages/player_page.dart"]),
    ("stay_current_portrait_rounded", &["ui/pages/player_page.dart"]),
    ("stop_circle_outlined", &["ui/immersive/immersive_search_page.dart", "ui/pages/search_page.dart"]),
    ("storage_outlined", &["ui/immersive/settings/group_data.dart"]),
    ("storage_rounded", &["ui/immersive/settings/group_data.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/settings_page.dart", "ui/pages/video_downloads_page.dart"]),
    ("subtitles_off_outlined", &["ui/pages/player/subtitle_menu.dart"]),
    ("subtitles_outlined", &["ui/immersive/settings/group_subtitle.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player/subtitle_menu.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart"]),
    ("swap_horiz_rounded", &["ui/immersive/immersive_detail.dart", "ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/detail_page.dart", "ui/pages/home_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart"]),
    ("sync_rounded", &["ui/immersive/settings/group_data.dart", "ui/pages/media_library_page.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart", "ui/pages/sync_page.dart"]),
    ("system_update_alt_rounded", &["ui/immersive/settings/group_about.dart", "ui/pages/settings_page.dart", "ui/widgets/update_dialog.dart"]),
    ("terminal_rounded", &["ui/pages/settings/runtime_tiles.dart"]),
    ("text_fields_rounded", &["ui/immersive/settings/group_appearance.dart"]),
    ("theaters_outlined", &["ui/immersive/settings/group_appearance.dart"]),
    ("timeline_rounded", &["ui/immersive/settings/group_playback.dart"]),
    ("timer_off_outlined", &["ui/immersive/settings/group_content.dart", "ui/pages/settings_page.dart"]),
    ("timer_outlined", &["ui/pages/player/playback_part.dart"]),
    ("travel_explore_rounded", &["ui/immersive/settings/group_subtitle.dart", "ui/pages/search_page.dart", "ui/pages/settings_page.dart"]),
    ("tune_rounded", &["ui/immersive/immersive_home_page.dart", "ui/immersive/settings/group_features.dart", "ui/pages/history_page.dart", "ui/pages/home_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/pages/search_page.dart", "ui/widgets/spider_action_web_page.dart"]),
    ("tv_rounded", &["ui/immersive/settings/group_playback.dart", "ui/widgets/drive_config_sheet.dart"]),
    ("undo_rounded", &["ui/widgets/subtitle_panel.dart"]),
    ("upload_file_rounded", &["ui/widgets/family_profiles/family_profiles_panel.dart"]),
    ("upload_rounded", &["ui/pages/downloads_page.dart"]),
    ("verified_outlined", &["ui/immersive/settings/group_about.dart"]),
    ("verified_user_outlined", &["ui/widgets/hyms_captcha_dialog.dart"]),
    ("verified_user_rounded", &["ui/widgets/family_profiles/family_allowed_works_panel.dart"]),
    ("vertical_align_top_rounded", &["ui/pages/home_page.dart"]),
    ("video_library_outlined", &["ui/immersive/immersive_widgets.dart", "ui/immersive/settings/group_data.dart", "ui/pages/home_page.dart", "ui/pages/library_page.dart", "ui/pages/media_library_page.dart", "ui/pages/settings_page.dart", "ui/shell/app_shell.dart", "ui/widgets/xunlei_share_view.dart"]),
    ("video_library_rounded", &["ui/immersive/immersive_shell.dart", "ui/shell/app_shell.dart", "ui/widgets/media_library/media_library_panel.dart"]),
    ("view_carousel_outlined", &["ui/immersive/settings/group_playback.dart"]),
    ("visibility_off_outlined", &["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart", "ui/pages/player/playback_part.dart", "ui/pages/settings/dialogs.dart"]),
    ("visibility_outlined", &["ui/pages/settings/dialogs.dart"]),
    ("volume_down_rounded", &["ui/pages/live_player_page.dart", "ui/pages/player_page.dart", "ui/widgets/volume_hud.dart"]),
    ("volume_mute_rounded", &["ui/widgets/volume_sheet.dart"]),
    ("volume_off_rounded", &["ui/pages/live_player_page.dart", "ui/pages/player_page.dart", "ui/widgets/volume_hud.dart", "ui/widgets/volume_sheet.dart"]),
    ("volume_up_rounded", &["ui/pages/live_player_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/widgets/volume_hud.dart", "ui/widgets/volume_sheet.dart"]),
    ("vpn_lock_outlined", &["ui/immersive/settings/group_picture.dart", "ui/pages/settings_page.dart"]),
    ("warning_amber_rounded", &["ui/immersive/settings/group_content.dart", "ui/pages/settings_page.dart", "ui/pages/video_downloads_page.dart"]),
    ("widgets_outlined", &["ui/shell/app_shell.dart"]),
    ("widgets_rounded", &["ui/immersive/immersive_shell.dart", "ui/shell/app_shell.dart"]),
    ("wifi_off_rounded", &["ui/pages/live_page.dart"]),
    ("workspace_premium_rounded", &["ui/widgets/watch_party_panel.dart"]),
];

/// 上游图标符号 -> 桌面端 SVG token 映射（69 个桌面端图标全覆盖）。
pub const UPSTREAM_ICON_MAP: &[(&str, &str)] = &[
    ("account_tree_rounded", "group"),
    ("add_circle_outline_rounded", "addCircle"),
    ("add_rounded", "plus"),
    ("all_inbox_rounded", "archive"),
    ("analytics_outlined", "analytics"),
    ("apps_rounded", "grid"),
    ("arrow_back_rounded", "back"),
    ("arrow_downward_rounded", "expandMore"),
    ("arrow_forward_rounded", "chevron"),
    ("arrow_upward_rounded", "upward"),
    ("article_outlined", "file"),
    ("aspect_ratio_rounded", "crop"),
    ("audiotrack_rounded", "audio"),
    ("auto_awesome_motion_outlined", "speed"),
    ("auto_awesome_outlined", "speed"),
    ("auto_awesome_rounded", "speed"),
    ("backup_outlined", "cloud"),
    ("backup_rounded", "cloud"),
    ("badge_outlined", "info"),
    ("badge_rounded", "info"),
    ("bedtime_outlined", "darkMode"),
    ("bedtime_rounded", "darkMode"),
    ("block_outlined", "shield"),
    ("block_rounded", "shield"),
    ("bolt_outlined", "speed"),
    ("bolt_rounded", "speed"),
    ("bookmark_add_outlined", "plus"),
    ("bookmark_outline_rounded", "pin"),
    ("bookmark_remove_outlined", "minimize"),
    ("bookmark_rounded", "pin"),
    ("border_bottom_rounded", "crop"),
    ("border_left_rounded", "crop"),
    ("border_right_rounded", "crop"),
    ("brightness_auto_rounded", "brightnessAuto"),
    ("brightness_high_rounded", "brightnessAuto"),
    ("brightness_low_rounded", "brightnessAuto"),
    ("brightness_medium_rounded", "brightnessAuto"),
    ("cast_connected_rounded", "cast"),
    ("chat_bubble_outline_rounded", "danmaku"),
    ("check_box_outline_blank_rounded", "check"),
    ("check_box_rounded", "check"),
    ("check_circle_outline_rounded", "check"),
    ("check_circle_rounded", "check"),
    ("checklist_rounded", "playlistCheck"),
    ("chevron_left_rounded", "back"),
    ("chevron_right_rounded", "chevron"),
    ("child_care_rounded", "group"),
    ("circle_outlined", "radioUnchecked"),
    ("cleaning_services_outlined", "delete"),
    ("clear_all_rounded", "delete"),
    ("clear_rounded", "minimize"),
    ("close_rounded", "minimize"),
    ("cloud_circle_outlined", "cloud"),
    ("cloud_done_outlined", "cloud"),
    ("cloud_done_rounded", "cloud"),
    ("cloud_download_outlined", "cloud"),
    ("cloud_off_rounded", "cloud"),
    ("cloud_outlined", "cloud"),
    ("cloud_queue_rounded", "cloud"),
    ("cloud_sync_outlined", "cloud"),
    ("cloud_sync_rounded", "cloud"),
    ("cloud_upload_outlined", "cloud"),
    ("code_rounded", "code"),
    ("coffee_rounded", "timer"),
    ("color_lens_outlined", "palette"),
    ("computer_rounded", "devices"),
    ("content_copy_rounded", "code"),
    ("content_cut_rounded", "code"),
    ("content_paste_rounded", "code"),
    ("copy_rounded", "code"),
    ("create_new_folder_outlined", "folder"),
    ("crop_16_9_rounded", "crop"),
    ("crop_square_rounded", "crop"),
    ("dark_mode_rounded", "darkMode"),
    ("dashboard_customize_outlined", "tune"),
    ("delete_outline_rounded", "delete"),
    ("delete_sweep_outlined", "delete"),
    ("desktop_windows_outlined", "devices"),
    ("desktop_windows_rounded", "devices"),
    ("devices_other_rounded", "devices"),
    ("devices_rounded", "devices"),
    ("display_settings_rounded", "play"),
    ("dns_outlined", "dns"),
    ("dns_rounded", "dns"),
    ("dock_outlined", "devices"),
    ("done_rounded", "check"),
    ("download_done_rounded", "download"),
    ("download_for_offline_outlined", "download"),
    ("download_outlined", "download"),
    ("download_rounded", "download"),
    ("downloading_rounded", "download"),
    ("drive_file_move_outlined", "folder"),
    ("eco_rounded", "speed"),
    ("edit_note_rounded", "details"),
    ("edit_outlined", "details"),
    ("edit_rounded", "details"),
    ("error_outline_rounded", "info"),
    ("error_rounded", "info"),
    ("exit_to_app_rounded", "share"),
    ("expand_more_rounded", "expandMore"),
    ("extension_off_rounded", "widgets"),
    ("extension_outlined", "widgets"),
    ("fact_check_outlined", "shield"),
    ("family_restroom_rounded", "group"),
    ("fast_forward_rounded", "next"),
    ("fast_rewind_rounded", "prev"),
    ("favorite_border_rounded", "crop"),
    ("favorite_outline_rounded", "favorite"),
    ("favorite_rounded", "favorite"),
    ("file_download_outlined", "download"),
    ("file_open_outlined", "file"),
    ("filter_alt_outlined", "filter"),
    ("filter_list_rounded", "filter"),
    ("filter_none_rounded", "filter"),
    ("first_page_rounded", "prev"),
    ("flag_circle_outlined", "info"),
    ("flag_outlined", "info"),
    ("folder_off_rounded", "folder"),
    ("folder_open_rounded", "folder"),
    ("folder_outlined", "folder"),
    ("folder_rounded", "folder"),
    ("folder_shared_outlined", "folder"),
    ("folder_special_outlined", "folder"),
    ("font_download_outlined", "download"),
    ("format_list_bulleted_rounded", "details"),
    ("format_quote_rounded", "details"),
    ("format_size_rounded", "details"),
    ("fullscreen_exit_rounded", "fullscreenExit"),
    ("fullscreen_rounded", "fullscreen"),
    ("gavel_rounded", "shield"),
    ("graphic_eq_rounded", "audio"),
    ("grid_view_outlined", "grid"),
    ("grid_view_rounded", "grid"),
    ("groups_rounded", "group"),
    ("healing_rounded", "info"),
    ("health_and_safety_outlined", "shield"),
    ("help_outline_rounded", "info"),
    ("high_quality_outlined", "speed"),
    ("history_rounded", "history"),
    ("home_outlined", "home"),
    ("home_rounded", "home"),
    ("hourglass_top_rounded", "timer"),
    ("hub_outlined", "dns"),
    ("image_outlined", "file"),
    ("inbox_outlined", "archive"),
    ("info_outline_rounded", "info"),
    ("info_rounded", "info"),
    ("insert_drive_file_outlined", "file"),
    ("insights_rounded", "analytics"),
    ("install_mobile_rounded", "devices"),
    ("key_rounded", "code"),
    ("keyboard_alt_outlined", "devices"),
    ("keyboard_arrow_down_rounded", "expandMore"),
    ("keyboard_outlined", "devices"),
    ("keyboard_rounded", "devices"),
    ("label_outline_rounded", "info"),
    ("lan_outlined", "dns"),
    ("lan_rounded", "dns"),
    ("language_rounded", "dns"),
    ("laptop_mac_rounded", "devices"),
    ("last_page_rounded", "next"),
    ("light_mode_rounded", "lightMode"),
    ("link_off_rounded", "link"),
    ("link_rounded", "link"),
    ("list_alt_rounded", "list"),
    ("list_rounded", "list"),
    ("live_tv_outlined", "live"),
    ("live_tv_rounded", "live"),
    ("local_movies_rounded", "live"),
    ("lock_open_rounded", "shield"),
    ("lock_outline_rounded", "shield"),
    ("lock_rounded", "shield"),
    ("login_rounded", "share"),
    ("logout_rounded", "share"),
    ("manage_search_rounded", "search"),
    ("memory_rounded", "archive"),
    ("monitor_heart_outlined", "heart"),
    ("more_horiz_rounded", "list"),
    ("mouse_outlined", "devices"),
    ("movie_filter_outlined", "filter"),
    ("movie_filter_rounded", "filter"),
    ("movie_outlined", "live"),
    ("network_check_rounded", "dns"),
    ("nightlight_round", "darkMode"),
    ("north_east_rounded", "upward"),
    ("notifications_active_outlined", "info"),
    ("numbers_rounded", "list"),
    ("offline_pin_outlined", "download"),
    ("opacity_rounded", "palette"),
    ("open_in_full_rounded", "fullscreen"),
    ("open_in_new_rounded", "share"),
    ("palette_outlined", "palette"),
    ("password_rounded", "code"),
    ("pause_circle_outline_rounded", "pause"),
    ("pause_rounded", "pause"),
    ("person_add_alt_1_rounded", "plus"),
    ("person_outline_rounded", "group"),
    ("person_remove_rounded", "minimize"),
    ("person_rounded", "group"),
    ("pets_rounded", "group"),
    ("phone_android_rounded", "devices"),
    ("phone_iphone_rounded", "devices"),
    ("photo_camera_outlined", "file"),
    ("photo_library_outlined", "library"),
    ("photo_size_select_large_rounded", "crop"),
    ("picture_in_picture_alt_outlined", "pip"),
    ("play_arrow_rounded", "play"),
    ("play_circle_fill_rounded", "play"),
    ("play_circle_outline_rounded", "play"),
    ("playlist_add_rounded", "playlistAdd"),
    ("playlist_play_rounded", "playlistCheck"),
    ("playlist_remove", "playlistAdd"),
    ("public_rounded", "dns"),
    ("push_pin_outlined", "pin"),
    ("push_pin_rounded", "pin"),
    ("qr_code_2_rounded", "code"),
    ("qr_code_rounded", "code"),
    ("radio_button_unchecked_rounded", "radioUnchecked"),
    ("refresh_rounded", "refresh"),
    ("remove_circle_outline", "addCircle"),
    ("remove_rounded", "minimize"),
    ("replay_rounded", "play"),
    ("restart_alt_rounded", "refresh"),
    ("restore_rounded", "refresh"),
    ("rule_rounded", "shield"),
    ("save_outlined", "archive"),
    ("schedule_rounded", "timer"),
    ("screen_rotation_rounded", "crop"),
    ("sd_storage_outlined", "archive"),
    ("search_off_rounded", "search"),
    ("search_rounded", "search"),
    ("send_rounded", "share"),
    ("settings_backup_restore_rounded", "settings"),
    ("settings_ethernet_rounded", "settings"),
    ("settings_outlined", "settings"),
    ("settings_rounded", "settings"),
    ("share_rounded", "share"),
    ("shield_moon_rounded", "shield"),
    ("shield_outlined", "shield"),
    ("skip_next_rounded", "next"),
    ("skip_previous_rounded", "prev"),
    ("smart_display_outlined", "play"),
    ("source_outlined", "dns"),
    ("speed_rounded", "speed"),
    ("star_border_rounded", "crop"),
    ("star_outline_rounded", "favorite"),
    ("star_rounded", "favorite"),
    ("stay_current_landscape_rounded", "crop"),
    ("stay_current_portrait_rounded", "crop"),
    ("stop_circle_outlined", "radioUnchecked"),
    ("storage_outlined", "archive"),
    ("storage_rounded", "archive"),
    ("subtitles_off_outlined", "subtitle"),
    ("subtitles_outlined", "subtitle"),
    ("swap_horiz_rounded", "unfold"),
    ("sync_rounded", "refresh"),
    ("system_update_alt_rounded", "refresh"),
    ("terminal_rounded", "code"),
    ("text_fields_rounded", "details"),
    ("theaters_outlined", "live"),
    ("timeline_rounded", "monitorHeart"),
    ("timer_off_outlined", "timer"),
    ("timer_outlined", "timer"),
    ("travel_explore_rounded", "search"),
    ("tune_rounded", "tune"),
    ("tv_rounded", "live"),
    ("undo_rounded", "loop"),
    ("upload_file_rounded", "upward"),
    ("upload_rounded", "upward"),
    ("verified_outlined", "shield"),
    ("verified_user_outlined", "shield"),
    ("verified_user_rounded", "shield"),
    ("vertical_align_top_rounded", "upward"),
    ("video_library_outlined", "library"),
    ("video_library_rounded", "library"),
    ("view_carousel_outlined", "live"),
    ("visibility_off_outlined", "info"),
    ("visibility_outlined", "info"),
    ("volume_down_rounded", "volumeDown"),
    ("volume_mute_rounded", "volumeOff"),
    ("volume_off_rounded", "volumeOff"),
    ("volume_up_rounded", "volume"),
    ("vpn_lock_outlined", "shield"),
    ("warning_amber_rounded", "info"),
    ("widgets_outlined", "widgets"),
    ("widgets_rounded", "widgets"),
    ("wifi_off_rounded", "cast"),
    ("workspace_premium_rounded", "info"),
];

pub fn copy_catalog() -> Value {
    UPSTREAM_DYNAMIC_COPY
        .iter()
        .map(|(text, files)| json!({"text": text, "files": files}))
        .collect()
}

pub fn icon_catalog() -> Value {
    let mut files: BTreeMap<&str, &[&str]> = BTreeMap::new();
    for (name, f) in UPSTREAM_ICON_FILES {
        files.insert(name, f);
    }
    let mut tokens: BTreeMap<&str, &str> = BTreeMap::new();
    for (name, tok) in UPSTREAM_ICON_MAP {
        tokens.insert(name, tok);
    }
    tokens
        .iter()
        .map(|(name, tok)| {
            json!({
                "name": name,
                "token": tok,
                "files": files.get(name).copied().unwrap_or(&[]),
            })
        })
        .collect()
}

pub fn icon_token(name: &str) -> Option<&'static str> {
    UPSTREAM_ICON_MAP
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, t)| *t)
}

fn get_var<'a>(vars: &'a Value, key: &str) -> Option<&'a Value> {
    let mut cur = vars;
    for part in key.split('.') {
        cur = cur.get(part)?;
    }
    Some(cur)
}

fn render_value(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        _ => v.to_string(),
    }
}

/// 按上游 Dart 口径渲染 `$var` 与 `${var}` / `${a.b}` 模板；未知变量保留原占位。
pub fn render(template: &str, vars: &Value) -> String {
    let bytes = template.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'$' && i + 1 < bytes.len() {
            if bytes[i + 1] == b'{' {
                if let Some(end) = template[i + 2..].find('}') {
                    let key = &template[i + 2..i + 2 + end];
                    if let Some(v) = get_var(vars, key) {
                        out.push_str(&render_value(v));
                    } else {
                        out.push_str(&template[i..i + 3 + end]);
                    }
                    i += 3 + end;
                    continue;
                }
            } else if bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_' {
                let mut j = i + 1;
                while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                    j += 1;
                }
                let key = &template[i + 1..j];
                if let Some(v) = get_var(vars, key) {
                    out.push_str(&render_value(v));
                } else {
                    out.push_str(&template[i..j]);
                }
                i = j;
                continue;
            }
        }
        let ch = template[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub fn handle(q: &Value) -> Value {
    let op = q.get("op").and_then(Value::as_str).unwrap_or("stats");
    match op {
        "stats" => json!({
            "copy_count": UPSTREAM_DYNAMIC_COPY.len(),
            "en_count": UPSTREAM_EN_COPY.len(),
            "icon_count": UPSTREAM_ICON_FILES.len(),
            "icon_map_count": UPSTREAM_ICON_MAP.len(),
            "copy_file_count": UPSTREAM_DYNAMIC_COPY.iter()
                .flat_map(|(_, f)| f.iter()).collect::<std::collections::BTreeSet<_>>().len(),
            "token_count": UPSTREAM_ICON_MAP.iter()
                .map(|(_, t)| *t).collect::<std::collections::BTreeSet<_>>().len(),
        }),
        "group" => {
            let mut grouped: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
            for (text, files) in UPSTREAM_DYNAMIC_COPY {
                for f in *files {
                    grouped.entry(f).or_default().push(text);
                }
            }
            let items: Value = grouped
                .iter()
                .map(|(file, list)| json!({"file": file, "count": list.len(), "items": list}))
                .collect();
            items
        }
        "search" => {
            let kw = q.get("keyword").and_then(Value::as_str).unwrap_or("").to_lowercase();
            let mut out = Vec::new();
            for (text, files) in UPSTREAM_DYNAMIC_COPY {
                if kw.is_empty() || text.to_lowercase().contains(&kw) {
                    out.push(json!({"text": text, "files": files}));
                    if out.len() >= 120 { break; }
                }
            }
            json!(out)
        }
        "exact" => {
            let query = q.get("query").and_then(Value::as_str).unwrap_or("");
            match UPSTREAM_DYNAMIC_COPY.iter().find(|(t, _)| *t == query) {
                Some((text, files)) => json!({"found": true, "text": text, "files": files}),
                None => json!({"found": false, "query": query}),
            }
        }
        "render" => {
            let template = q.get("template").and_then(Value::as_str).unwrap_or("");
            let vars = q.get("vars").cloned().unwrap_or_else(|| json!({}));
            json!({"template": template, "rendered": render(template, &vars)})
        }
        "icons" => icon_catalog(),
        "icon" => {
            let name = q.get("name").and_then(Value::as_str).unwrap_or("");
            match icon_token(name) {
                Some(tok) => json!({"found": true, "name": name, "token": tok}),
                None => json!({"found": false, "name": name}),
            }
        }
        "en" => json!(UPSTREAM_EN_COPY.iter()
            .map(|(text, files)| json!({"text": text, "files": files})).collect::<Vec<_>>()),
        "audit" => {
            let corpus = q.get("corpus").and_then(Value::as_str).unwrap_or("");
            let miss_copy = UPSTREAM_DYNAMIC_COPY.iter()
                .filter(|(t, _)| !corpus.contains(*t)).count();
            let miss_icon = UPSTREAM_ICON_FILES.iter()
                .filter(|(n, _)| !corpus.contains(*n)).count();
            json!({
                "copy_total": UPSTREAM_DYNAMIC_COPY.len(),
                "copy_miss": miss_copy,
                "icon_total": UPSTREAM_ICON_FILES.len(),
                "icon_miss": miss_icon,
                "all_mapped": UPSTREAM_ICON_MAP.len() == UPSTREAM_ICON_FILES.len(),
            })
        }
        _ => json!({"error": "unknown v339_upstream_ui_ops op", "op": op}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_counts() {
        assert_eq!(UPSTREAM_DYNAMIC_COPY.len(), 292);
        assert_eq!(UPSTREAM_ICON_FILES.len(), 288);
        assert_eq!(UPSTREAM_ICON_MAP.len(), UPSTREAM_ICON_FILES.len());
    }

    #[test]
    fn all_icons_mapped() {
        for (name, tok) in UPSTREAM_ICON_MAP {
            assert!(!tok.is_empty(), "{}", name);
        }
        assert!(icon_token("play_arrow_rounded").is_some());
        assert!(icon_token("not_a_real_icon").is_none());
    }

    #[test]
    fn render_dollar_var() {
        let vars = json!({"playerName": "mpv", "e": "timeout"});
        assert_eq!(render("$playerName 启动失败：$e", &vars), "mpv 启动失败：timeout");
    }

    #[test]
    fn render_braced_var() {
        let vars = json!({"profile": {"siteCount": 12, "liveCount": 3}});
        assert_eq!(render("${profile.siteCount} 站点 · ${profile.liveCount} 直播", &vars),
                   "12 站点 · 3 直播");
    }

    #[test]
    fn render_keeps_unknown() {
        assert_eq!(render("$missing 条", &json!({})), "$missing 条");
        assert_eq!(render("${a.b} 条", &json!({"a": {}})), "${a.b} 条");
    }

    #[test]
    fn exact_and_search() {
        let found = handle(&json!({"op": "exact", "query": "$playerName 启动指令已发出"}));
        assert_eq!(found["found"].as_bool(), Some(true));
        let none = handle(&json!({"op": "exact", "query": "没有这样的模板"}));
        assert_eq!(none["found"].as_bool(), Some(false));
        let hits = handle(&json!({"op": "search", "keyword": "书签"}));
        assert!(hits.as_array().unwrap().len() > 0);
    }

    #[test]
    fn group_and_stats() {
        let g = handle(&json!({"op": "group"}));
        assert!(g.as_array().unwrap().len() > 20);
        let s = handle(&json!({"op": "stats"}));
        assert_eq!(s["copy_count"].as_u64(), Some(292));
        assert_eq!(s["icon_count"].as_u64(), Some(288));
    }

    #[test]
    fn audit_reports_missing() {
        let a = handle(&json!({"op": "audit", "corpus": "abc"}));
        assert_eq!(a["copy_miss"].as_u64(), Some(292));
        assert_eq!(a["all_mapped"].as_bool(), Some(true));
    }
}
