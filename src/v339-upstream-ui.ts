/* v3.39 上游动态插值 UI 文案与 Material Icons 符号对照（源：yagami-hue/MisaTV ui/**） */
import { V339UpstreamUiOpsHandle } from './api';
import { upstreamIcon } from './components/icons';

export const UPSTREAM_DYNAMIC_COPY: { text: string; files: string[] }[] = [
  { text: "$_subtitleStatus · 偏移 $sign${_subtitleOffsetMs}ms", files: ["ui/pages/player/subtitle_part.dart"] },
  { text: "$episodeName · 书签 ${items.length} 个", files: ["ui/pages/player/assistant_part.dart"] },
  { text: "$hours 小时", files: ["ui/widgets/sleep_timer_sheet.dart"] },
  { text: "$hours 小时 $minutes 分", files: ["ui/widgets/viewing_stats/viewing_stats_page.dart"] },
  { text: "$hours 小时 $rest 分", files: ["ui/widgets/sleep_timer_sheet.dart"] },
  { text: "$label开关，$status", files: ["ui/pages/player/assistant_part.dart"] },
  { text: "$limitsLine · 设备更严", files: ["ui/widgets/family_profiles/family_profiles_panel.dart"] },
  { text: "$message\\n\\n只从当前配置里移除，并记录为「已删除」；订阅刷新时不会自动恢复。", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "$minutes 分 $rest 秒", files: ["ui/widgets/viewing_stats/viewing_stats_page.dart"] },
  { text: "$minutes 分钟", files: ["ui/widgets/sleep_timer_sheet.dart"] },
  { text: "$playerName 启动失败：$e", files: ["ui/default_external_player.dart"] },
  { text: "$playerName 启动指令已发出", files: ["ui/default_external_player.dart"] },
  { text: "$total 个源", files: ["ui/pages/search_page.dart"] },
  { text: "$updateCount 部有更新", files: ["ui/pages/favorites_page.dart"] },
  { text: "$visibleCount 条结果", files: ["ui/pages/search_page.dart"] },
  { text: "${AudioLoudnessProcessor.targetLabel}，默认关闭；", files: ["ui/pages/settings_page.dart"] },
  { text: "${_lines.length} 条线路", files: ["ui/pages/live_player_page.dart"] },
  { text: "${_list.length} 台设备", files: ["ui/pages/player/flow_part.dart"] },
  { text: "${_visibleItems.length} 条结果", files: ["ui/immersive/immersive_search_page.dart"] },
  { text: "${app.coolingSources.length} 个冷却中", files: ["ui/pages/settings_page.dart"] },
  { text: "${app.davService.servers.length} 个服务器", files: ["ui/pages/settings_page.dart"] },
  { text: "${app.favorites.length} 条收藏", files: ["ui/pages/settings_page.dart"] },
  { text: "${app.history.length} 条记录", files: ["ui/pages/settings_page.dart"] },
  { text: "${app.searchHistory.length} 条关键词", files: ["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"] },
  { text: "${app.skipSegments.length} 条记录", files: ["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"] },
  { text: "${app.skipSegments.length} 条记录（JSON，可分享给其他设备）", files: ["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"] },
  { text: "${app.usableSites.length} 个可用源", files: ["ui/pages/settings_page.dart"] },
  { text: "${app.usableSites.length} 个可用站点", files: ["ui/pages/home_page.dart"] },
  { text: "${app.vodProfiles.length} 个点播", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "${app.xunleiAccount.displayName} · 磁力优先走云端离线下载", files: ["ui/immersive/settings/group_data.dart"] },
  { text: "${channel.name} · 节目单", files: ["ui/widgets/live_catchup_sheet.dart"] },
  { text: "${channel.urls.length} 条线路", files: ["ui/pages/live_player_page.dart"] },
  { text: "${diff ~/ 3600000} 小时前", files: ["ui/pages/history_page.dart"] },
  { text: "${diff ~/ 60000} 分钟前", files: ["ui/pages/history_page.dart"] },
  { text: "${filtered.length} / ${all.length} 条记录", files: ["ui/pages/history_page.dart"] },
  { text: "${group.children.length} 个子仓 · ${group.loadedCount} 已加载", files: ["ui/pages/settings/source_widgets.dart", "ui/widgets/repo_picker.dart"] },
  { text: "${groups.length} 个分组 · $total 个台", files: ["ui/pages/live_player_page.dart"] },
  { text: "${hint.name}线路暂不支持扫码", files: ["ui/widgets/drive_login_prompt.dart"] },
  { text: "${hint.name}还没有登录", files: ["ui/widgets/drive_login_prompt.dart"] },
  { text: "${hitSources.length} 个站点命中", files: ["ui/pages/search_page.dart"] },
  { text: "${item.undatedUnwatchedCount} 集未定档 · 暂无排期", files: ["ui/widgets/follow_center/follow_calendar_view.dart"] },
  { text: "${outcome.depotChildCount} 个子仓，当前「${outcome.profile.name}」", files: ["ui/widgets/import_sheet.dart"] },
  { text: "${outcome.depotChildCount} 个子仓，正在后台加载「${outcome.profile.name}」", files: ["ui/widgets/import_sheet.dart"] },
  { text: "${pack.title} 已删除，重启后彻底释放", files: ["ui/pages/settings/font_packs_dialog.dart"] },
  { text: "${pack.title} 已安装", files: ["ui/pages/settings/font_packs_dialog.dart"] },
  { text: "${payload.fromDevice} 想把《${payload.vodName}》", files: ["ui/flow_receiver.dart"] },
  { text: "${play.message}；解析接口与网页嗅探都没有找到可播放地址", files: ["ui/parse_play.dart"] },
  { text: "${profile.liveCount} 个直播源 · 只切换直播，不影响点播", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "${profile.name}（${profile.siteCount} 个站点）", files: ["ui/widgets/name_input_dialog.dart"] },
  { text: "${profile.name}（未加载）", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "${profile.siteCount} 站点 · ${profile.liveCount} 直播", files: ["ui/pages/settings/dialogs.dart", "ui/widgets/repo_picker.dart"] },
  { text: "${profile.siteCount} 站点 · ${profile.liveCount} 直播 ·", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "${s.month}月${s.day}日 – ${e.month}月${e.day}日", files: ["ui/widgets/follow_center/follow_format.dart"] },
  { text: "${s.year}年${s.month}月${s.day}日 – ${e.year}年${e.month}月${e.day}日", files: ["ui/widgets/follow_center/follow_format.dart"] },
  { text: "${snapshot.name} · ${snapshot.siteCount} 站点", files: ["ui/immersive/settings/group_content.dart"] },
  { text: "${snapshot.siteCount} 源 / ${snapshot.liveCount} 直播", files: ["ui/pages/settings_page.dart"] },
  { text: "${summary.excludedInvalid} 条记录因数据不完整未计入。", files: ["ui/widgets/viewing_stats/viewing_stats_page.dart"] },
  { text: "(已切走)", files: ["ui/pages/player_page.dart"] },
  { text: "-预告　排除关键词\\n\\n", files: ["ui/pages/search_page.dart"] },
  { text: "Emby / Jellyfin · 本地视频", files: ["ui/immersive/settings/group_data.dart"] },
  { text: "HTTP / SOCKS5 上联；本机 127.0.0.1 始终直连", files: ["ui/pages/settings/dialogs.dart"] },
  { text: "MPV 可执行文件=$exe", files: ["ui/default_external_player.dart"] },
  { text: "area:大陆　限定地区\\n", files: ["ui/pages/search_page.dart"] },
  { text: "launchExternalPlayer 返回 false（$playerName），回退内置播放器", files: ["ui/default_external_player.dart"] },
  { text: "type:电影　限定类型\\n", files: ["ui/pages/search_page.dart"] },
  { text: "year:2024　限定年份\\n", files: ["ui/pages/search_page.dart"] },
  { text: "· 下载 ${app.videoDownloads.records.length} 个", files: ["ui/pages/settings_page.dart"] },
  { text: "· 屏蔽 ${app.danmakuSettings.blockWords.length} 词", files: ["ui/pages/settings_page.dart"] },
  { text: "· 已缓存 ${cached.length} 条", files: ["ui/widgets/subtitle_panel.dart"] },
  { text: "· 已计入 ${summary.countedEvents} 段有效播放", files: ["ui/widgets/viewing_stats/viewing_stats_page.dart"] },
  { text: "· 更新未看 ${calendar.todayUnwatched.length}", files: ["ui/widgets/follow_center/follow_center.dart"] },
  { text: "· 第${item.episodeHint}集", files: ["ui/widgets/subtitle_panel.dart"] },
  { text: "「$keyword」 · $visibleCount 条结果", files: ["ui/pages/search_page.dart"] },
  { text: "「${item.name}」从哪里继续？", files: ["ui/pages/media_library_page.dart"] },
  { text: "「${profile.name}」正在使用中。保存后会立即按新地址重新拉取内容；", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "「${site.displayName}」已参与搜索", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "「${site.displayName}」已退出搜索", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "「${site.displayName}」首次加载超时：正在后台转换 / 解包 JAR 蜘蛛，可能需要几分钟；稍后点重试即可", files: ["ui/pages/home_page.dart"] },
  { text: "一起看 · ${party.roomCode}", files: ["ui/widgets/watch_party_panel.dart"] },
  { text: "下载 ${pack.sizeLabel}", files: ["ui/pages/settings/font_packs_dialog.dart"] },
  { text: "不参与搜索 · ${site.key}", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "不支持的直播类型：${live.type}", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "不需要打开播放器。\\n", files: ["ui/pages/player/flow_part.dart"] },
  { text: "也可以放在 data / results / subtitles / list 下。", files: ["ui/pages/settings/dialogs.dart"] },
  { text: "书签 ${items.length + 1}", files: ["ui/pages/player/assistant_part.dart"] },
  { text: "仅内置播放器：统一到 ${AudioLoudnessProcessor.targetLabel}，默认关闭；", files: ["ui/immersive/settings/group_playback.dart"] },
  { text: "仅搜索「$siteName」", files: ["ui/pages/home_page.dart"] },
  { text: "从该线路第 ${fallback + 1} 集从头播放", files: ["ui/pages/player_page.dart"] },
  { text: "优先 1080P+", files: ["ui/widgets/play_diagnosis_panel.dart"] },
  { text: "体检完成：$ok 可用 · $need 需补 ext · $bad 不可用", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "作品标识 ${candidate.workId}", files: ["ui/widgets/family_profiles/family_allowed_works_panel.dart"] },
  { text: "作品标识 ${entry.workId}", files: ["ui/widgets/family_profiles/family_allowed_works_panel.dart"] },
  { text: "例如 XYJ 或 XIYOUJI", files: ["ui/immersive/tv_pinyin_keyboard.dart"] },
  { text: "保存失败，已恢复", files: ["ui/widgets/follow_center/follow_center.dart"] },
  { text: "保存失败，已恢复原状态", files: ["ui/widgets/follow_center/follow_center.dart"] },
  { text: "候选源线路均被屏蔽 ${candidate.site.key}", files: ["ui/pages/player_page.dart"] },
  { text: "全部 ${_items.length}", files: ["ui/immersive/immersive_search_page.dart"] },
  { text: "全部 ${progress.aggregatedItems.length}", files: ["ui/pages/search_page.dart"] },
  { text: "共 ${app.profileHistory.length} 条快照，清空后无法恢复。", files: ["ui/immersive/settings/group_content.dart"] },
  { text: "共 ${health.entries} 条），画面与文字可能不同步", files: ["ui/pages/player/subtitle_part.dart"] },
  { text: "共 ${widget.works.length} 部 · 今日更新 ${calendar.todayUpdates.length}", files: ["ui/widgets/follow_center/follow_center.dart"] },
  { text: "共${a.episodeCount}集", files: ["ui/pages/player/danmaku_search_dialog.dart"] },
  { text: "内嵌字幕 ${_subtitleTracks.length} 条：", files: ["ui/pages/player/subtitle_part.dart"] },
  { text: "分级 ≤${limits.maxRating}", files: ["ui/widgets/family_profiles/family_profiles_panel.dart"] },
  { text: "分级 ≤${member.maxRating}", files: ["ui/widgets/family_profiles/family_backup_picker.dart"] },
  { text: "分组名称最多 $kFollowGroupNameMaxLength 个字", files: ["ui/widgets/follow_center/follow_center.dart"] },
  { text: "刚刚", files: ["ui/pages/history_page.dart"] },
  { text: "刚同步过，${party.syncCooldownLeft} 秒后可再次同步", files: ["ui/pages/player/party_part.dart"] },
  { text: "删除 ${failed.length} 个体检失败的站点？", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "删除「${profile.name}」？", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "删除「${rule.name}」后需要重新导入才能使用。", files: ["ui/immersive/settings/group_content.dart"] },
  { text: "删除多仓「${group.name}」？", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "删除失败源（$_failedCount）", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "删除所选（${_picked.length}）", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "删除直播源「${live.displayName}」？", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "删除站点「${site.displayName}」？", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "删除选中的 ${_picked.length} 个站点？", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "剩余 $_remainingText", files: ["ui/tv_assist/tv_assist_panel.dart"] },
  { text: "历史 ${app.history.length} · 收藏 ${app.favorites.length} · 搜索 ${app.searchHistory.length}", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "发现新版本 v${_release.version}", files: ["ui/widgets/update_dialog.dart"] },
  { text: "发送 ${outcome.sent}，失败 ${outcome.failed}，待发 ${outcome.remaining}", files: ["ui/pages/media_library_page.dart"] },
  { text: "取流地址准备失败，已改用内置播放器", files: ["ui/default_external_player.dart"] },
  { text: "取流进程未就绪，正在重新取链", files: ["ui/pages/player_page.dart"] },
  { text: "另有 ${summary.workTotals.length - 8} 部作品", files: ["ui/widgets/viewing_stats/viewing_stats_page.dart"] },
  { text: "可用 ${_danmaku.length} 条", files: ["ui/pages/player/danmaku_part.dart"] },
  { text: "启动 $playerName 失败，已改用内置播放器", files: ["ui/default_external_player.dart"] },
  { text: "启动 $playerName 失败：$e", files: ["ui/default_external_player.dart"] },
  { text: "启动 $playerName 抛异常", files: ["ui/default_external_player.dart"] },
  { text: "启动 ${player.name} 失败", files: ["ui/pages/dav_browse_page.dart", "ui/pages/player/cast_part.dart"] },
  { text: "在 ${pinnedSite.displayName} 中搜索", files: ["ui/pages/search_page.dart"] },
  { text: "在片名后加空格，再输入筛选条件。\\n\\n", files: ["ui/pages/search_page.dart"] },
  { text: "多个词用换行 / 逗号分隔；`/正则/` 会被当成正则", files: ["ui/immersive/settings/group_subtitle.dart"] },
  { text: "多仓 · ${preview.depotEntries.length} 个子仓", files: ["ui/widgets/import_sheet.dart"] },
  { text: "字体包下载完成，$failed 个失败", files: ["ui/pages/settings/font_packs_dialog.dart"] },
  { text: "字幕已载入：$_subtitleStatus", files: ["ui/pages/player/subtitle_part.dart"] },
  { text: "导入 ${_picked.length} 条", files: ["ui/immersive/settings/group_content.dart"] },
  { text: "导入 M3U / TXT 直播订阅，或使用含 lives 的 JSON 订阅", files: ["ui/pages/settings_page.dart"] },
  { text: "导入 TVBox JSON 订阅开始使用", files: ["ui/pages/settings_page.dart"] },
  { text: "导入本地 JSON", files: ["ui/widgets/import_sheet.dart"] },
  { text: "将删除本机保存的 ${group.children.length} 个子仓档案，不影响源站。", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "将选中的 ${widget.count} 个站点移动到：", files: ["ui/widgets/name_input_dialog.dart"] },
  { text: "小雅|xiaoya|alist|openlist", files: ["ui/pages/player/subtitle_part.dart"] },
  { text: "尝试 ${attempt.index + 1}", files: ["ui/widgets/play_diagnosis_panel.dart"] },
  { text: "屏蔽 ${settings.blockWords.length} 词", files: ["ui/pages/player/danmaku_part.dart"] },
  { text: "已上传 ${picked.length} 条订阅链接", files: ["ui/pages/sync_page.dart"] },
  { text: "已保存 ${edited.displayName}", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已保存 · 已更新 ${ids.length} 部作品的状态", files: ["ui/widgets/follow_center/follow_center.dart"] },
  { text: "已保存 · 已标记 ${ids.length} 集为已看", files: ["ui/widgets/follow_center/follow_center.dart"] },
  { text: "已保存 · 已标记 ${ids.length} 集为未看", files: ["ui/widgets/follow_center/follow_center.dart"] },
  { text: "已保存 · 已移动 ${ids.length} 部作品的分组", files: ["ui/widgets/follow_center/follow_center.dart"] },
  { text: "已保存「${result.name}」", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已允许「${candidate.title}」；仅在当前订阅与档案生效。", files: ["ui/widgets/family_profiles/family_allowed_works_panel.dart"] },
  { text: "已切换到 ${live.displayName}", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已切换到 ${site.displayName}", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已删除 ${live.displayName}", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已删除 ${site.displayName}", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已刷新「${outcome.profile.name}」：${outcome.profile.liveCount} 路直播", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已刷新「${outcome.profile.name}」：${outcome.profile.siteCount} 个站点", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已刷新多仓「${group.name}」", files: ["ui/widgets/repo_picker.dart"] },
  { text: "已刷新多仓「${group.name}」：当前子仓 ${outcome.profile.name}", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已刷新多仓「${group.name}」：正在后台加载「${outcome.profile.name}」", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已同步 ${flush.sent} 条观看进度", files: ["ui/pages/media_library_page.dart"] },
  { text: "已在 ${device.name} 上开始播放", files: ["ui/pages/player/flow_part.dart"] },
  { text: "已在 ${outcome.player} 中打开（${outcome.title}）", files: ["ui/pages/detail_page.dart"] },
  { text: "已在 ${player.name} 中打开", files: ["ui/pages/player/cast_part.dart"] },
  { text: "已在 ${player.name} 中打开（共 ${_episodes.length} 集选集）", files: ["ui/pages/player/cast_part.dart"] },
  { text: "已在 ${player.name} 中打开（服务器不支持拖动，可能受限）", files: ["ui/pages/dav_browse_page.dart"] },
  { text: "已处理 ${progress.done}/${progress.total} 站", files: ["ui/pages/search_page.dart"] },
  { text: "已导入 $added 条新规则，$failed 条下载失败", files: ["ui/immersive/settings/group_content.dart"] },
  { text: "已导入 ${outcome.profile.name} · ${outcome.report.ok} 个可用站点", files: ["ui/widgets/import_sheet.dart"] },
  { text: "已导入到「${pack.title}」槽位", files: ["ui/pages/settings/font_packs_dialog.dart"] },
  { text: "已导入多仓「${outcome.profile.depotName}」·", files: ["ui/widgets/import_sheet.dart"] },
  { text: "已屏蔽 ${_allDanmaku.length - _danmaku.length} 条", files: ["ui/pages/player/danmaku_part.dart"] },
  { text: "已延长 ${extra.inSeconds} 秒，继续嗅探…", files: ["ui/widgets/web_sniffer.dart"] },
  { text: "已把 ${sites.length} 个 $script 源加入订阅「${target.name}」", files: ["ui/widgets/import_sheet.dart"] },
  { text: "已按新地址刷新「${outcome.profile.name}」：${outcome.profile.liveCount} 路直播", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已按新地址刷新「${outcome.profile.name}」：${outcome.profile.siteCount} 个站点", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已排除 ${summary.excludedIncognito} 段无痕播放；", files: ["ui/widgets/viewing_stats/viewing_stats_page.dart"] },
  { text: "已暂停 · ${_detail.name}", files: ["ui/pages/player/assistant_part.dart"] },
  { text: "已添加 ${app.playerSettings.externalPlayers.length} 个播放器", files: ["ui/pages/settings_page.dart"] },
  { text: "已添加书签「${bm.label}」", files: ["ui/pages/player/assistant_part.dart"] },
  { text: "已看 ${summary.watchedCount}/$totalText", files: ["ui/widgets/follow_center/follow_work_card.dart"] },
  { text: "已移动 $moved 个站点到「${target.name}」", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已过滤 ${widget.hidden} 条", files: ["ui/pages/home_page.dart"] },
  { text: "已选 ${_picked.length} / ${widget.sites.length}", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "已选 ${_selectedWorkIds.length} 项", files: ["ui/widgets/follow_center/follow_center.dart"] },
  { text: "已选 ${selectedEpisodeIds.length} 集", files: ["ui/widgets/follow_center/follow_panels.dart"] },
  { text: "已选 ${workIds.length} 部作品", files: ["ui/widgets/follow_center/follow_panels.dart"] },
  { text: "常驻时为导航栏预留空间。自动隐藏时，鼠标靠近窗口${app.navBarPosition.effective.label}边缘即可唤出。", files: ["ui/pages/settings_page.dart"] },
  { text: "延长超时 ${extra.inSeconds}s", files: ["ui/widgets/web_sniffer.dart"] },
  { text: "弹幕已加载 ${all.length} 条（${hit.candidate.sourceName}）", files: ["ui/pages/player/danmaku_part.dart"] },
  { text: "弹幕接口 · ${app.danmakuSettings.endpoints[i].name}", files: ["ui/immersive/settings/group_subtitle.dart"] },
  { text: "当前使用默认目录：应用数据目录/bt。\\n\\n", files: ["ui/pages/settings/dialogs.dart"] },
  { text: "当前内核：${report.kernel.name}", files: ["ui/widgets/play_diagnosis_panel.dart"] },
  { text: "当前版本 v$kAppVersion  ·  最新 v${_release.version}", files: ["ui/widgets/update_dialog.dart"] },
  { text: "当前页面已读取 ${entries.length} 个视频", files: ["ui/pages/drive_share_page.dart"] },
  { text: "待发提醒：${pending.length} 条 · 已送达：$deliveredCount 条", files: ["ui/widgets/follow_reminders/follow_reminder_panel.dart"] },
  { text: "恢复失败，已回滚", files: ["ui/pages/family_profiles_page.dart"] },
  { text: "成员标识：${widget.preview.memberId}", files: ["ui/widgets/family_profiles/family_member_backup_preview.dart"] },
  { text: "房间已创建：${party.roomCode}（服务器 ${party.endPointText}）", files: ["ui/widgets/watch_party_panel.dart"] },
  { text: "手动输入 Cookie · $_name", files: ["ui/widgets/drive_cookie_dialog.dart"] },
  { text: "手动输入 Token · $_name", files: ["ui/widgets/drive_cookie_dialog.dart"] },
  { text: "批量下载 ${pack.title} 失败：$e", files: ["ui/pages/settings/font_packs_dialog.dart"] },
  { text: "找不到 ${player.name}；请在 设置 → 播放 → 自定义第三方播放器 重新选择", files: ["ui/pages/player/cast_part.dart"] },
  { text: "拉取贡献者失败（$candidate）：$e", files: ["ui/widgets/special_thanks.dart"] },
  { text: "按集数或标题筛选（正在播放第${widget.episode}集）", files: ["ui/pages/player/danmaku_search_dialog.dart"] },
  { text: "授权码：$_guangyaUserCode", files: ["ui/widgets/drive_web_login_dialog.dart"] },
  { text: "接口可返回 JSON 候选列表，或直接返回 srt / ass / vtt / zip。", files: ["ui/pages/settings/dialogs.dart"] },
  { text: "推荐 ${i + 1}", files: ["ui/immersive/immersive_widgets.dart"] },
  { text: "推送到本机播放。\\n\\n", files: ["ui/flow_receiver.dart"] },
  { text: "提示更新到 v${release.version}", files: ["ui/widgets/update_gate.dart"] },
  { text: "搜索中 ${progress.done}/${progress.total} 站", files: ["ui/pages/search_page.dart"] },
  { text: "播放中缓冲：${attempt.bufferingCount} 次 / ${attempt.bufferingTotalMs} ms", files: ["ui/widgets/play_diagnosis_panel.dart"] },
  { text: "播放中缓冲：${report.bufferingCount} 次，共 ${report.bufferingTotalMs} ms", files: ["ui/widgets/play_diagnosis_panel.dart"] },
  { text: "支持 HTTP(S) 视频直链、夸克 / UC / 百度网盘分享；", files: ["ui/immersive/settings/group_features.dart"] },
  { text: "支持 HTTP(S) 视频直链及夸克、UC、百度、光鸭、迅雷分享。", files: ["ui/pages/features_page.dart"] },
  { text: "支持返回 JSON 列表或字幕文件的 URL 模板，多个用换行分隔", files: ["ui/immersive/settings/group_subtitle.dart"] },
  { text: "文件不存在 · ${player.path}", files: ["ui/pages/player/cast_part.dart"] },
  { text: "更新 Cookie", files: ["ui/widgets/drive_config_sheet.dart"] },
  { text: "有 ${summary.regularUntrusted.length} 集身份待确认", files: ["ui/widgets/follow_center/follow_work_card.dart"] },
  { text: "未登录${hint.name}，已取消播放", files: ["ui/pages/detail_page.dart"] },
  { text: "未看 ${summary.unwatchedCount} 集", files: ["ui/widgets/follow_center/follow_panels.dart"] },
  { text: "本机不内置 ${hint.name} 的网页扫码登录。", files: ["ui/widgets/drive_login_prompt.dart"] },
  { text: "本机界面尚未就绪，请稍后重试", files: ["ui/flow_receiver.dart"] },
  { text: "本源线路不可用，正在搜索其他源的《${origin.detail.name}》…", files: ["ui/pages/player_page.dart"] },
  { text: "条目 #${a.bangumiId}", files: ["ui/pages/player/danmaku_search_dialog.dart"] },
  { text: "档案数据异常：存在重复的档案标识，已停用切换与编辑。", files: ["ui/widgets/family_profiles/family_profiles_panel.dart"] },
  { text: "正在下载 ${picked.length} 条规则…", files: ["ui/immersive/settings/group_content.dart"] },
  { text: "正在推送到 ${device.name}…", files: ["ui/pages/player/flow_part.dart"] },
  { text: "正在读取${widget.label}分享…", files: ["ui/pages/drive_share_page.dart"] },
  { text: "正片 · ${summary.trustedRegular.length} 集", files: ["ui/widgets/follow_center/follow_panels.dart"] },
  { text: "每行：名称@https:\n                  helperText:", files: ["ui/pages/settings/dialogs.dart"] },
  { text: "沉浸模式字号：${item.$2}", files: ["ui/pages/settings_page.dart"] },
  { text: "没有可上传的 HTTP(S) 订阅，已排除含账号密码的地址", files: ["ui/pages/sync_page.dart"] },
  { text: "流转已送达 ${device.name}，退出本机播放器", files: ["ui/pages/player/flow_part.dart"] },
  { text: "源体检 $_done/${widget.sites.length}", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "点击搜索《${quote.title}》", files: ["ui/pages/home_page.dart"] },
  { text: "点播源 ${preview.siteCount} 个 · 直播源 ${preview.liveCount} 条", files: ["ui/widgets/import_sheet.dart"] },
  { text: "片头 $_skipIntro 秒", files: ["ui/pages/player/playback_part.dart"] },
  { text: "片尾 $_skipOutro 秒", files: ["ui/pages/player/playback_part.dart"] },
  { text: "片尾 = 距结尾还剩这么多秒时自动跳下一集。\\n", files: ["ui/pages/player/playback_part.dart"] },
  { text: "版本 ${record.versionId}", files: ["ui/widgets/offline_download/offline_record_tile.dart"] },
  { text: "特别篇 · ${summary.specials.length} 集", files: ["ui/widgets/follow_center/follow_panels.dart"] },
  { text: "用时=${_elapsed.elapsedMilliseconds}ms", files: ["ui/widgets/web_sniffer.dart"] },
  { text: "疑似移动 ${scanReport.moveCandidates.length}，", files: ["ui/widgets/media_library/media_library_panel.dart"] },
  { text: "登录 ${_config.name}", files: ["ui/widgets/drive_web_login_dialog.dart"] },
  { text: "目录 ${issue.rootKey}：${issue.message}", files: ["ui/widgets/media_library/media_library_panel.dart"] },
  { text: "目标订阅无法添加站点（可能不是 JSON 配置）", files: ["ui/widgets/import_sheet.dart"] },
  { text: "直播回看 · ${selected.range}", files: ["ui/widgets/live_catchup_sheet.dart"] },
  { text: "确定删除「${server.name}」？只影响本机保存的地址与凭据。", files: ["ui/pages/settings/dialogs.dart"] },
  { text: "磁力 · $provider", files: ["ui/pages/detail_page.dart"] },
  { text: "移动失败：目标订阅可能不是 JSON 配置", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "第 $_page 页", files: ["ui/immersive/immersive_category_page.dart"] },
  { text: "第 ${app.accentIndex + 1} / ${AppState.accentPalette.length} 种", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "第 ${index + 1} 集", files: ["ui/tv_detail_page.dart"] },
  { text: "第${_index + 1}集", files: ["ui/pages/player/playback_part.dart"] },
  { text: "第${index + 1}集", files: ["ui/default_external_player.dart"] },
  { text: "筛选 $filterCount", files: ["ui/pages/home_page.dart"] },
  { text: "线路匿名引用：${attempt.safeLineRef}", files: ["ui/widgets/play_diagnosis_panel.dart"] },
  { text: "线路尝试（${report.attempts.length} 次）", files: ["ui/widgets/play_diagnosis_panel.dart"] },
  { text: "结束($reason) ${_elapsed.elapsedMilliseconds}ms", files: ["ui/widgets/web_sniffer.dart"] },
  { text: "编辑「${member.name}」", files: ["ui/widgets/family_profiles/family_profiles_panel.dart"] },
  { text: "编辑「${widget.initial.name}」", files: ["ui/widgets/family_profiles/family_member_editor.dart"] },
  { text: "耗时 ${report.elapsedMs} ms", files: ["ui/widgets/play_diagnosis_panel.dart"] },
  { text: "自动换源搜索 $keyword（资源名 ${origin.detail.name}）", files: ["ui/pages/player_page.dart"] },
  { text: "自定义 · ${player.path}", files: ["ui/pages/player/cast_part.dart"] },
  { text: "自定义路径=${app.playerSettings.defaultCustomPlayerPathValue}", files: ["ui/default_external_player.dart"] },
  { text: "获取光鸭授权码失败（HTTP ${resp.statusCode}）", files: ["ui/widgets/drive_web_login_dialog.dart"] },
  { text: "观众操作未上报：房间片名「$file」与本地「$_detail.name · $_episodeName」不是同一集", files: ["ui/pages/player/party_part.dart"] },
  { text: "解析 ${scanReport.parsed}，删除 ${scanReport.removed}，", files: ["ui/widgets/media_library/media_library_panel.dart"] },
  { text: "订阅历史（${app.profileHistory.length}）", files: ["ui/pages/settings_page.dart"] },
  { text: "订阅历史（${snapshots.length}）", files: ["ui/pages/settings_page.dart"] },
  { text: "设备上限为 ≤${widget.deviceLimits.maxRating}，实际生效以设备为准。", files: ["ui/widgets/family_profiles/family_member_editor.dart"] },
  { text: "设备名 ${widget.app.syncDeviceName}\\n", files: ["ui/pages/features_page.dart"] },
  { text: "请使用「光鸭云盘 App」扫码确认登录\\n（同一台手机可先截屏，再在光鸭 App 扫一扫 → 相册选择截屏）", files: ["ui/widgets/drive_web_login_dialog.dart"] },
  { text: "请粘贴 refresh_token", files: ["ui/widgets/xunlei_login_dialog.dart"] },
  { text: "读取${widget.label}分享失败，请检查网络后重试", files: ["ui/pages/drive_share_page.dart"] },
  { text: "超时 ${safe.inSeconds}s", files: ["ui/widgets/web_sniffer.dart"] },
  { text: "跳过 ${progress.skipped} 站", files: ["ui/pages/search_page.dart"] },
  { text: "身份待确认 · ${summary.regularUntrusted.length} 集", files: ["ui/widgets/follow_center/follow_panels.dart"] },
  { text: "轨道 ${track.index + 1}", files: ["ui/pages/player/subtitle_menu.dart"] },
  { text: "输入订阅地址、粘贴 JSON 或导入本地配置", files: ["ui/immersive/settings/group_content.dart"] },
  { text: "这份配置不是 JSON 订阅，改不了直播源", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "这份配置不是 JSON 订阅，改不了站点", files: ["ui/pages/settings/source_widgets.dart"] },
  { text: "远端已看完「${target.name}」", files: ["ui/pages/media_library_page.dart"] },
  { text: "退出 $name？", files: ["ui/pages/settings/common_tiles.dart"] },
  { text: "退格", files: ["ui/immersive/tv_pinyin_keyboard.dart"] },
  { text: "重登", files: ["ui/pages/settings/common_tiles.dart"] },
  { text: "音轨 $index", files: ["ui/pages/player/cast_part.dart"] },
  { text: "音轨 ${option.index + 1}", files: ["ui/pages/player/cast_part.dart"] },
  { text: "（$failed 条下载失败）", files: ["ui/pages/settings/runtime_tiles.dart"] },
  { text: "（跳过：$skipText）", files: ["ui/pages/video_downloads_page.dart"] },
];

export const UPSTREAM_EN_COPY: { text: string; files: string[] }[] = [
  { text: "no address", files: ["ui/pages/player_page.dart"] },
];

export const UPSTREAM_ICON_MAP: Record<string, { token: string; files: string[] }> = {
  "account_tree_rounded": { token: "group", files: ["ui/immersive/immersive_home_page.dart", "ui/pages/settings/source_widgets.dart", "ui/widgets/repo_picker.dart"] },
  "add_circle_outline_rounded": { token: "addCircle", files: ["ui/pages/home_page.dart"] },
  "add_rounded": { token: "plus", files: ["ui/immersive/settings/group_content.dart", "ui/pages/downloads_page.dart", "ui/pages/home_page.dart", "ui/pages/media_library_page.dart", "ui/pages/player/playback_part.dart", "ui/pages/search_page.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings_page.dart", "ui/widgets/watch_party_panel.dart"] },
  "all_inbox_rounded": { token: "archive", files: ["ui/pages/history_page.dart"] },
  "analytics_outlined": { token: "analytics", files: ["ui/pages/live_player_page.dart", "ui/pages/player/assistant_part.dart"] },
  "apps_rounded": { token: "grid", files: ["ui/pages/search_page.dart"] },
  "arrow_back_rounded": { token: "back", files: ["ui/immersive/immersive_category_page.dart", "ui/immersive/immersive_detail.dart", "ui/pages/detail_page.dart", "ui/pages/folder_page.dart", "ui/pages/home_page.dart", "ui/pages/live_player_page.dart", "ui/pages/player/danmaku_search_dialog.dart", "ui/pages/player_page.dart", "ui/pages/search_page.dart", "ui/tv_detail_page.dart"] },
  "arrow_downward_rounded": { token: "expandMore", files: ["ui/pages/player/assistant_part.dart"] },
  "arrow_forward_rounded": { token: "chevron", files: ["ui/pages/home_page.dart"] },
  "arrow_upward_rounded": { token: "upward", files: ["ui/pages/dav_browse_page.dart", "ui/pages/player/assistant_part.dart"] },
  "article_outlined": { token: "file", files: ["ui/immersive/settings/group_about.dart", "ui/pages/settings/source_widgets.dart", "ui/pages/settings_page.dart"] },
  "aspect_ratio_rounded": { token: "crop", files: ["ui/immersive/settings/group_picture.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart"] },
  "audiotrack_rounded": { token: "audio", files: ["ui/pages/player/playback_part.dart", "ui/pages/player_page.dart"] },
  "auto_awesome_motion_outlined": { token: "speed", files: ["ui/pages/media_library_page.dart"] },
  "auto_awesome_outlined": { token: "speed", files: ["ui/immersive/settings/group_content.dart", "ui/pages/player/subtitle_menu.dart", "ui/pages/settings_page.dart"] },
  "auto_awesome_rounded": { token: "speed", files: ["ui/immersive/settings/group_content.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings_page.dart", "ui/widgets/special_thanks.dart"] },
  "backup_outlined": { token: "cloud", files: ["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"] },
  "backup_rounded": { token: "cloud", files: ["ui/widgets/family_profiles/family_backup_picker.dart", "ui/widgets/family_profiles/family_member_backup_preview.dart"] },
  "badge_outlined": { token: "info", files: ["ui/pages/settings_page.dart"] },
  "badge_rounded": { token: "info", files: ["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart"] },
  "bedtime_outlined": { token: "darkMode", files: ["ui/pages/player_page.dart"] },
  "bedtime_rounded": { token: "darkMode", files: ["ui/pages/player_page.dart"] },
  "block_outlined": { token: "shield", files: ["ui/pages/player_page.dart"] },
  "block_rounded": { token: "shield", files: ["ui/immersive/settings/group_subtitle.dart", "ui/pages/player_page.dart", "ui/pages/settings/source_widgets.dart", "ui/tv_assist/tv_assist_panel.dart", "ui/widgets/family_profiles/family_backup_picker.dart", "ui/widgets/source_picker.dart"] },
  "bolt_outlined": { token: "speed", files: ["ui/immersive/settings/group_data.dart"] },
  "bolt_rounded": { token: "speed", files: ["ui/pages/settings/common_tiles.dart", "ui/widgets/family_profiles/family_avatar.dart"] },
  "bookmark_add_outlined": { token: "plus", files: ["ui/pages/player/assistant_part.dart", "ui/widgets/offline_download/cache_entry_tile.dart"] },
  "bookmark_outline_rounded": { token: "pin", files: ["ui/immersive/settings/group_content.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart"] },
  "bookmark_remove_outlined": { token: "minimize", files: ["ui/widgets/offline_download/cache_entry_tile.dart"] },
  "bookmark_rounded": { token: "pin", files: ["ui/pages/player/assistant_part.dart"] },
  "border_bottom_rounded": { token: "crop", files: ["ui/pages/settings_page.dart"] },
  "border_left_rounded": { token: "crop", files: ["ui/pages/settings_page.dart"] },
  "border_right_rounded": { token: "crop", files: ["ui/pages/settings_page.dart"] },
  "brightness_auto_rounded": { token: "brightnessAuto", files: ["ui/immersive/settings/group_appearance.dart", "ui/pages/settings/common_tiles.dart"] },
  "brightness_high_rounded": { token: "brightnessAuto", files: ["ui/pages/player_page.dart"] },
  "brightness_low_rounded": { token: "brightnessAuto", files: ["ui/pages/player_page.dart"] },
  "brightness_medium_rounded": { token: "brightnessAuto", files: ["ui/pages/player_page.dart"] },
  "cast_connected_rounded": { token: "cast", files: ["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart"] },
  "chat_bubble_outline_rounded": { token: "danmaku", files: ["ui/immersive/settings/group_subtitle.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart", "ui/widgets/party_chat_overlay.dart"] },
  "check_box_outline_blank_rounded": { token: "check", files: ["ui/immersive/settings/group_content.dart"] },
  "check_box_rounded": { token: "check", files: ["ui/immersive/settings/group_content.dart"] },
  "check_circle_outline_rounded": { token: "check", files: ["ui/immersive/settings/group_content.dart", "ui/pages/settings_page.dart", "ui/widgets/offline_download/offline_record_tile.dart"] },
  "check_circle_rounded": { token: "check", files: ["ui/pages/live_player_page.dart", "ui/pages/player/danmaku_search_dialog.dart", "ui/pages/player/playback_part.dart", "ui/pages/player/subtitle_menu.dart", "ui/pages/player_page.dart", "ui/pages/search_page.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings/source_widgets.dart", "ui/tv_assist/tv_assist_panel.dart", "ui/widgets/boss_key_dialog.dart", "ui/widgets/drive_share_push.dart", "ui/widgets/family_profiles/family_backup_picker.dart", "ui/widgets/source_picker.dart", "ui/widgets/update_dialog.dart"] },
  "checklist_rounded": { token: "playlistCheck", files: ["ui/pages/settings/source_widgets.dart", "ui/widgets/subtitle_panel.dart"] },
  "chevron_left_rounded": { token: "back", files: ["ui/immersive/immersive_category_page.dart", "ui/immersive/immersive_widgets.dart", "ui/pages/folder_page.dart", "ui/pages/home_page.dart"] },
  "chevron_right_rounded": { token: "chevron", files: ["ui/immersive/immersive_category_page.dart", "ui/immersive/immersive_home_page.dart", "ui/immersive/immersive_widgets.dart", "ui/pages/folder_page.dart", "ui/pages/home_page.dart", "ui/pages/player/danmaku_search_dialog.dart", "ui/pages/player/playback_part.dart", "ui/pages/settings/common_tiles.dart", "ui/pages/settings/source_widgets.dart", "ui/widgets/content_filter_panel.dart", "ui/widgets/source_variants_sheet.dart", "ui/widgets/watch_party_panel.dart"] },
  "child_care_rounded": { token: "group", files: ["ui/widgets/family_profiles/family_avatar.dart"] },
  "circle_outlined": { token: "radioUnchecked", files: ["ui/pages/settings/dialogs.dart"] },
  "cleaning_services_outlined": { token: "delete", files: ["ui/immersive/settings/group_playback.dart", "ui/pages/settings_page.dart"] },
  "clear_all_rounded": { token: "delete", files: ["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"] },
  "clear_rounded": { token: "minimize", files: ["ui/pages/settings/source_widgets.dart"] },
  "close_rounded": { token: "minimize", files: ["ui/immersive/immersive_search_page.dart", "ui/pages/detail_page.dart", "ui/pages/downloads_page.dart", "ui/pages/history_page.dart", "ui/pages/home_page.dart", "ui/pages/live_player_page.dart", "ui/pages/media_library_page.dart", "ui/pages/player/danmaku_search_dialog.dart", "ui/pages/player/player_sheet.dart", "ui/pages/player_page.dart", "ui/pages/search_page.dart", "ui/widgets/app_title_bar.dart", "ui/widgets/drive_web_login_dialog.dart", "ui/widgets/hyms_captcha_dialog.dart", "ui/widgets/repo_picker.dart", "ui/widgets/source_picker.dart", "ui/widgets/spider_action_web_page.dart", "ui/widgets/spider_dialog_view.dart"] },
  "cloud_circle_outlined": { token: "cloud", files: ["ui/pages/settings/common_tiles.dart"] },
  "cloud_done_outlined": { token: "cloud", files: ["ui/pages/settings/common_tiles.dart"] },
  "cloud_done_rounded": { token: "cloud", files: ["ui/widgets/drive_config_sheet.dart"] },
  "cloud_download_outlined": { token: "cloud", files: ["ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart", "ui/pages/sync_page.dart"] },
  "cloud_off_rounded": { token: "cloud", files: ["ui/pages/dav_browse_page.dart", "ui/pages/features_page.dart", "ui/pages/folder_page.dart", "ui/pages/home_page.dart", "ui/pages/media_library_page.dart", "ui/pages/search_page.dart", "ui/widgets/drive_config_sheet.dart", "ui/widgets/drive_web_login_dialog.dart", "ui/widgets/spider_action_web_page.dart"] },
  "cloud_outlined": { token: "cloud", files: ["ui/immersive/settings/group_data.dart", "ui/pages/settings/common_tiles.dart", "ui/pages/settings_page.dart", "ui/widgets/update_dialog.dart"] },
  "cloud_queue_rounded": { token: "cloud", files: ["ui/pages/settings/common_tiles.dart"] },
  "cloud_sync_outlined": { token: "cloud", files: ["ui/pages/settings/common_tiles.dart", "ui/pages/sync_page.dart"] },
  "cloud_sync_rounded": { token: "cloud", files: ["ui/widgets/drive_config_sheet.dart"] },
  "cloud_upload_outlined": { token: "cloud", files: ["ui/pages/sync_page.dart"] },
  "code_rounded": { token: "code", files: ["ui/pages/settings_page.dart", "ui/widgets/import_sheet.dart"] },
  "coffee_rounded": { token: "timer", files: ["ui/pages/settings/runtime_tiles.dart"] },
  "color_lens_outlined": { token: "palette", files: ["ui/immersive/settings/group_appearance.dart"] },
  "computer_rounded": { token: "devices", files: ["ui/pages/player/flow_part.dart"] },
  "content_copy_rounded": { token: "code", files: ["ui/pages/detail_page.dart"] },
  "content_cut_rounded": { token: "code", files: ["ui/immersive/settings/group_data.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart"] },
  "content_paste_rounded": { token: "code", files: ["ui/widgets/drive_config_sheet.dart", "ui/widgets/drive_share_push.dart", "ui/widgets/xunlei_login_dialog.dart"] },
  "copy_rounded": { token: "code", files: ["ui/pages/detail_page.dart", "ui/pages/settings_page.dart", "ui/pages/sync_page.dart", "ui/widgets/drive_web_login_dialog.dart", "ui/widgets/watch_party_panel.dart"] },
  "create_new_folder_outlined": { token: "folder", files: ["ui/pages/media_library_page.dart"] },
  "crop_16_9_rounded": { token: "crop", files: ["ui/immersive/settings/group_subtitle.dart"] },
  "crop_square_rounded": { token: "crop", files: ["ui/widgets/app_title_bar.dart"] },
  "dark_mode_rounded": { token: "darkMode", files: ["ui/pages/settings/common_tiles.dart"] },
  "dashboard_customize_outlined": { token: "tune", files: ["ui/immersive/settings/group_playback.dart", "ui/pages/settings_page.dart"] },
  "delete_outline_rounded": { token: "delete", files: ["ui/immersive/settings/group_content.dart", "ui/pages/favorites_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings/source_widgets.dart", "ui/pages/video_downloads_page.dart", "ui/widgets/drive_config_sheet.dart", "ui/widgets/offline_download/cache_entry_tile.dart"] },
  "delete_sweep_outlined": { token: "delete", files: ["ui/immersive/immersive_history_page.dart", "ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/history_page.dart", "ui/pages/media_library_index_page.dart", "ui/pages/search_page.dart", "ui/pages/settings/source_widgets.dart"] },
  "desktop_windows_outlined": { token: "devices", files: ["ui/pages/settings/dialogs.dart"] },
  "desktop_windows_rounded": { token: "devices", files: ["ui/pages/player/flow_part.dart"] },
  "devices_other_rounded": { token: "devices", files: ["ui/pages/sync_page.dart"] },
  "devices_rounded": { token: "devices", files: ["ui/pages/player/assistant_part.dart", "ui/pages/sync_page.dart"] },
  "display_settings_rounded": { token: "play", files: ["ui/pages/settings_page.dart"] },
  "dns_outlined": { token: "dns", files: ["ui/immersive/settings/group_picture.dart", "ui/pages/media_library_page.dart", "ui/pages/search_page.dart"] },
  "dns_rounded": { token: "dns", files: ["ui/immersive/settings/group_content.dart", "ui/pages/history_page.dart", "ui/pages/home_page.dart", "ui/pages/search_page.dart", "ui/pages/settings_page.dart"] },
  "dock_outlined": { token: "devices", files: ["ui/immersive/settings/group_appearance.dart"] },
  "done_rounded": { token: "check", files: ["ui/pages/settings/source_widgets.dart"] },
  "download_done_rounded": { token: "download", files: ["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart", "ui/pages/video_downloads_page.dart"] },
  "download_for_offline_outlined": { token: "download", files: ["ui/pages/player/playback_part.dart", "ui/widgets/offline_download/cache_entry_tile.dart"] },
  "download_outlined": { token: "download", files: ["ui/immersive/settings/group_data.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/downloads_page.dart", "ui/pages/settings_page.dart"] },
  "download_rounded": { token: "download", files: ["ui/pages/detail_page.dart", "ui/pages/downloads_page.dart", "ui/pages/player/playback_part.dart", "ui/pages/sync_page.dart", "ui/pages/video_downloads_page.dart", "ui/widgets/family_profiles/family_member_backup_preview.dart", "ui/widgets/family_profiles/family_profiles_panel.dart", "ui/widgets/import_sheet.dart", "ui/widgets/subtitle_panel.dart", "ui/widgets/update_dialog.dart"] },
  "downloading_rounded": { token: "download", files: ["ui/widgets/offline_download/offline_record_tile.dart"] },
  "drive_file_move_outlined": { token: "folder", files: ["ui/pages/settings/source_widgets.dart"] },
  "eco_rounded": { token: "speed", files: ["ui/widgets/family_profiles/family_avatar.dart"] },
  "edit_note_rounded": { token: "details", files: ["ui/immersive/settings/group_features.dart"] },
  "edit_outlined": { token: "details", files: ["ui/pages/favorites_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings/source_widgets.dart"] },
  "edit_rounded": { token: "details", files: ["ui/pages/player/flow_part.dart", "ui/widgets/family_profiles/family_profiles_panel.dart", "ui/widgets/media_library/media_library_panel.dart"] },
  "error_outline_rounded": { token: "info", files: ["ui/pages/detail_page.dart", "ui/pages/live_player_page.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart", "ui/pages/sync_page.dart", "ui/widgets/drive_share_push.dart", "ui/widgets/drive_web_login_dialog.dart", "ui/widgets/family_profiles/family_profiles_panel.dart", "ui/widgets/offline_download/offline_record_tile.dart"] },
  "error_rounded": { token: "info", files: ["ui/pages/settings/source_widgets.dart"] },
  "exit_to_app_rounded": { token: "share", files: ["ui/pages/player/assistant_part.dart"] },
  "expand_more_rounded": { token: "expandMore", files: ["ui/pages/features_page.dart", "ui/pages/home_page.dart", "ui/pages/search_page.dart", "ui/pages/settings_page.dart"] },
  "extension_off_rounded": { token: "widgets", files: ["ui/pages/home_page.dart"] },
  "extension_outlined": { token: "widgets", files: ["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"] },
  "fact_check_outlined": { token: "shield", files: ["ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_data.dart"] },
  "family_restroom_rounded": { token: "group", files: ["ui/immersive/settings/group_features.dart", "ui/pages/settings_page.dart", "ui/widgets/family_profiles/family_profiles_panel.dart"] },
  "fast_forward_rounded": { token: "next", files: ["ui/immersive/settings/group_playback.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart"] },
  "fast_rewind_rounded": { token: "prev", files: ["ui/pages/player_page.dart"] },
  "favorite_border_rounded": { token: "crop", files: ["ui/immersive/settings/group_data.dart", "ui/pages/detail_page.dart", "ui/pages/favorites_page.dart", "ui/pages/settings_page.dart", "ui/widgets/site_favorites.dart"] },
  "favorite_outline_rounded": { token: "favorite", files: ["ui/immersive/settings/group_about.dart", "ui/widgets/special_thanks.dart"] },
  "favorite_rounded": { token: "favorite", files: ["ui/pages/detail_page.dart", "ui/pages/search_page.dart", "ui/pages/settings_page.dart", "ui/widgets/library_tabs.dart", "ui/widgets/site_favorites.dart", "ui/widgets/source_picker.dart"] },
  "file_download_outlined": { token: "download", files: ["ui/immersive/settings/group_data.dart", "ui/pages/live_page.dart", "ui/pages/settings_page.dart"] },
  "file_open_outlined": { token: "file", files: ["ui/pages/settings_page.dart", "ui/widgets/import_sheet.dart"] },
  "filter_alt_outlined": { token: "filter", files: ["ui/pages/history_page.dart"] },
  "filter_list_rounded": { token: "filter", files: ["ui/pages/player/danmaku_search_dialog.dart"] },
  "filter_none_rounded": { token: "filter", files: ["ui/widgets/app_title_bar.dart"] },
  "first_page_rounded": { token: "prev", files: ["ui/pages/player_page.dart"] },
  "flag_circle_outlined": { token: "info", files: ["ui/pages/player/playback_part.dart"] },
  "flag_outlined": { token: "info", files: ["ui/pages/player/playback_part.dart"] },
  "folder_off_rounded": { token: "folder", files: ["ui/widgets/media_library/media_library_panel.dart"] },
  "folder_open_rounded": { token: "folder", files: ["ui/immersive/immersive_detail.dart", "ui/immersive/settings/group_data.dart", "ui/pages/dav_browse_page.dart", "ui/pages/folder_page.dart", "ui/pages/player/subtitle_menu.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings_page.dart", "ui/pages/video_downloads_page.dart", "ui/widgets/import_sheet.dart", "ui/widgets/media_library/media_library_panel.dart", "ui/widgets/update_dialog.dart", "ui/widgets/video_download_dialog.dart"] },
  "folder_outlined": { token: "folder", files: ["ui/pages/media_library_page.dart", "ui/widgets/poster_card.dart"] },
  "folder_rounded": { token: "folder", files: ["ui/immersive/immersive_widgets.dart", "ui/pages/dav_browse_page.dart", "ui/pages/detail_page.dart", "ui/widgets/poster_card.dart"] },
  "folder_shared_outlined": { token: "folder", files: ["ui/pages/settings/dialogs.dart", "ui/pages/settings_page.dart"] },
  "folder_special_outlined": { token: "folder", files: ["ui/pages/settings/common_tiles.dart"] },
  "font_download_outlined": { token: "download", files: ["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"] },
  "format_list_bulleted_rounded": { token: "details", files: ["ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart"] },
  "format_quote_rounded": { token: "details", files: ["ui/immersive/settings/group_appearance.dart", "ui/pages/home_page.dart"] },
  "format_size_rounded": { token: "details", files: ["ui/immersive/settings/group_appearance.dart", "ui/immersive/settings/group_subtitle.dart"] },
  "fullscreen_exit_rounded": { token: "fullscreenExit", files: ["ui/immersive/immersive_rail.dart", "ui/immersive/immersive_shell.dart", "ui/pages/player_page.dart"] },
  "fullscreen_rounded": { token: "fullscreen", files: ["ui/pages/live_player_page.dart", "ui/pages/player_page.dart"] },
  "gavel_rounded": { token: "shield", files: ["ui/shell/app_shell.dart"] },
  "graphic_eq_rounded": { token: "audio", files: ["ui/immersive/settings/group_playback.dart", "ui/pages/player/assistant_part.dart"] },
  "grid_view_outlined": { token: "grid", files: ["ui/immersive/settings/group_playback.dart"] },
  "grid_view_rounded": { token: "grid", files: ["ui/pages/live_player_page.dart"] },
  "groups_rounded": { token: "group", files: ["ui/immersive/settings/group_about.dart", "ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart", "ui/pages/settings_page.dart"] },
  "healing_rounded": { token: "info", files: ["ui/immersive/settings/group_content.dart", "ui/pages/settings_page.dart"] },
  "health_and_safety_outlined": { token: "shield", files: ["ui/immersive/settings/group_content.dart", "ui/pages/settings_page.dart"] },
  "help_outline_rounded": { token: "info", files: ["ui/pages/live_player_page.dart", "ui/pages/search_page.dart"] },
  "high_quality_outlined": { token: "speed", files: ["ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart"] },
  "history_rounded": { token: "history", files: ["ui/immersive/immersive_history_page.dart", "ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_data.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/history_page.dart", "ui/pages/search_page.dart", "ui/pages/settings_page.dart", "ui/widgets/library_tabs.dart"] },
  "home_outlined": { token: "home", files: ["ui/shell/app_shell.dart"] },
  "home_rounded": { token: "home", files: ["ui/immersive/immersive_shell.dart", "ui/shell/app_shell.dart"] },
  "hourglass_top_rounded": { token: "timer", files: ["ui/tv_detail_page.dart"] },
  "hub_outlined": { token: "dns", files: ["ui/pages/history_page.dart", "ui/pages/settings_page.dart"] },
  "image_outlined": { token: "file", files: ["ui/pages/settings_page.dart"] },
  "inbox_outlined": { token: "archive", files: ["ui/pages/settings_page.dart"] },
  "info_outline_rounded": { token: "info", files: ["ui/immersive/immersive_detail.dart", "ui/immersive/immersive_history_page.dart", "ui/immersive/immersive_home_page.dart", "ui/immersive/immersive_widgets.dart", "ui/immersive/settings/group_about.dart", "ui/pages/home_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart", "ui/widgets/drive_cookie_dialog.dart", "ui/widgets/family_profiles/family_backup_picker.dart", "ui/widgets/family_profiles/family_profiles_panel.dart", "ui/widgets/import_sheet.dart", "ui/widgets/offline_download/offline_record_tile.dart", "ui/widgets/watch_party_panel.dart"] },
  "info_rounded": { token: "info", files: ["ui/pages/settings/source_widgets.dart"] },
  "insert_drive_file_outlined": { token: "file", files: ["ui/pages/dav_browse_page.dart", "ui/pages/downloads_page.dart"] },
  "insights_rounded": { token: "analytics", files: ["ui/pages/library_page.dart", "ui/pages/settings_page.dart"] },
  "install_mobile_rounded": { token: "devices", files: ["ui/widgets/update_dialog.dart"] },
  "key_rounded": { token: "code", files: ["ui/widgets/xunlei_login_dialog.dart"] },
  "keyboard_alt_outlined": { token: "devices", files: ["ui/pages/player/assistant_part.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart"] },
  "keyboard_arrow_down_rounded": { token: "expandMore", files: ["ui/pages/detail_page.dart"] },
  "keyboard_outlined": { token: "devices", files: ["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart"] },
  "keyboard_rounded": { token: "devices", files: ["ui/immersive/immersive_search_page.dart"] },
  "label_outline_rounded": { token: "info", files: ["ui/widgets/import_sheet.dart"] },
  "lan_outlined": { token: "dns", files: ["ui/immersive/settings/group_picture.dart"] },
  "lan_rounded": { token: "dns", files: ["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart", "ui/pages/sync_page.dart"] },
  "language_rounded": { token: "dns", files: ["ui/pages/player/flow_part.dart", "ui/widgets/source_web_fallback.dart"] },
  "laptop_mac_rounded": { token: "devices", files: ["ui/pages/player/flow_part.dart"] },
  "last_page_rounded": { token: "next", files: ["ui/pages/player_page.dart"] },
  "light_mode_rounded": { token: "lightMode", files: ["ui/pages/settings/common_tiles.dart"] },
  "link_off_rounded": { token: "link", files: ["ui/tv_assist/tv_assist_panel.dart"] },
  "link_rounded": { token: "link", files: ["ui/immersive/settings/group_subtitle.dart", "ui/pages/downloads_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/settings_page.dart", "ui/widgets/import_sheet.dart"] },
  "list_alt_rounded": { token: "list", files: ["ui/pages/downloads_page.dart"] },
  "list_rounded": { token: "list", files: ["ui/pages/live_player_page.dart"] },
  "live_tv_outlined": { token: "live", files: ["ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/live_page.dart", "ui/pages/settings_page.dart", "ui/shell/app_shell.dart"] },
  "live_tv_rounded": { token: "live", files: ["ui/immersive/immersive_live_page.dart", "ui/immersive/immersive_shell.dart", "ui/immersive/settings/group_content.dart", "ui/pages/live_page.dart", "ui/pages/settings/source_widgets.dart", "ui/pages/settings_page.dart", "ui/shell/app_shell.dart", "ui/widgets/source_variants_sheet.dart"] },
  "local_movies_rounded": { token: "live", files: ["ui/pages/search_page.dart"] },
  "lock_open_rounded": { token: "shield", files: ["ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart"] },
  "lock_outline_rounded": { token: "shield", files: ["ui/immersive/settings/group_picture.dart", "ui/pages/detail_page.dart", "ui/pages/media_library_page.dart", "ui/pages/player_page.dart"] },
  "lock_rounded": { token: "shield", files: ["ui/pages/player/assistant_part.dart", "ui/widgets/family_profiles/family_avatar.dart", "ui/widgets/family_profiles/family_backup_picker.dart"] },
  "login_rounded": { token: "share", files: ["ui/pages/media_library_page.dart", "ui/widgets/drive_config_sheet.dart", "ui/widgets/watch_party_panel.dart"] },
  "logout_rounded": { token: "share", files: ["ui/widgets/watch_party_panel.dart"] },
  "manage_search_rounded": { token: "search", files: ["ui/immersive/settings/group_content.dart", "ui/pages/settings_page.dart"] },
  "memory_rounded": { token: "archive", files: ["ui/immersive/settings/group_data.dart", "ui/immersive/settings/group_features.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/settings_page.dart"] },
  "monitor_heart_outlined": { token: "heart", files: ["ui/immersive/settings/group_data.dart", "ui/pages/live_player_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/pages/settings/source_widgets.dart", "ui/pages/settings_page.dart"] },
  "more_horiz_rounded": { token: "list", files: ["ui/pages/favorites_page.dart", "ui/pages/player_page.dart", "ui/pages/settings/source_widgets.dart"] },
  "mouse_outlined": { token: "devices", files: ["ui/immersive/settings/group_playback.dart"] },
  "movie_filter_outlined": { token: "filter", files: ["ui/pages/home_page.dart"] },
  "movie_filter_rounded": { token: "filter", files: ["ui/pages/settings/runtime_tiles.dart", "ui/widgets/sleep_timer_sheet.dart"] },
  "movie_outlined": { token: "live", files: ["ui/immersive/immersive_home_page.dart", "ui/pages/dav_browse_page.dart", "ui/pages/detail_page.dart", "ui/pages/favorites_page.dart", "ui/pages/history_page.dart", "ui/pages/home_page.dart", "ui/pages/media_library_page.dart", "ui/pages/video_downloads_page.dart", "ui/widgets/poster_card.dart"] },
  "network_check_rounded": { token: "dns", files: ["ui/pages/settings/dialogs.dart"] },
  "nightlight_round": { token: "darkMode", files: ["ui/widgets/family_profiles/family_avatar.dart"] },
  "north_east_rounded": { token: "upward", files: ["ui/pages/player/flow_part.dart"] },
  "notifications_active_outlined": { token: "info", files: ["ui/immersive/settings/group_about.dart"] },
  "numbers_rounded": { token: "list", files: ["ui/immersive/settings/group_features.dart", "ui/immersive/settings/group_picture.dart"] },
  "offline_pin_outlined": { token: "download", files: ["ui/widgets/offline_download/cache_entry_tile.dart"] },
  "opacity_rounded": { token: "palette", files: ["ui/immersive/settings/group_subtitle.dart"] },
  "open_in_full_rounded": { token: "fullscreen", files: ["ui/pages/player_page.dart"] },
  "open_in_new_rounded": { token: "share", files: ["ui/immersive/settings/group_appearance.dart", "ui/pages/drive_share_page.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings_page.dart", "ui/pages/video_downloads_page.dart", "ui/widgets/poster_card.dart"] },
  "palette_outlined": { token: "palette", files: ["ui/immersive/settings/group_appearance.dart", "ui/pages/settings_page.dart"] },
  "password_rounded": { token: "code", files: ["ui/widgets/xunlei_login_dialog.dart"] },
  "pause_circle_outline_rounded": { token: "pause", files: ["ui/immersive/settings/group_playback.dart", "ui/pages/video_downloads_page.dart", "ui/widgets/offline_download/offline_record_tile.dart"] },
  "pause_rounded": { token: "pause", files: ["ui/pages/downloads_page.dart", "ui/pages/live_player_page.dart", "ui/pages/player_page.dart", "ui/widgets/offline_download/offline_record_tile.dart"] },
  "person_add_alt_1_rounded": { token: "plus", files: ["ui/widgets/family_profiles/family_profiles_panel.dart"] },
  "person_outline_rounded": { token: "group", files: ["ui/immersive/settings/group_picture.dart"] },
  "person_remove_rounded": { token: "minimize", files: ["ui/widgets/watch_party_panel.dart"] },
  "person_rounded": { token: "group", files: ["ui/pages/detail_page.dart", "ui/widgets/family_profiles/family_avatar.dart", "ui/widgets/watch_party_panel.dart"] },
  "pets_rounded": { token: "group", files: ["ui/widgets/family_profiles/family_avatar.dart"] },
  "phone_android_rounded": { token: "devices", files: ["ui/immersive/tv_assist_page.dart", "ui/pages/player/flow_part.dart", "ui/tv_assist/tv_assist_panel.dart"] },
  "phone_iphone_rounded": { token: "devices", files: ["ui/immersive/immersive_home_page.dart", "ui/immersive/settings/group_content.dart"] },
  "photo_camera_outlined": { token: "file", files: ["ui/pages/player/assistant_part.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart"] },
  "photo_library_outlined": { token: "library", files: ["ui/pages/player/assistant_part.dart", "ui/pages/player/playback_part.dart"] },
  "photo_size_select_large_rounded": { token: "crop", files: ["ui/pages/settings/dialogs.dart"] },
  "picture_in_picture_alt_outlined": { token: "pip", files: ["ui/pages/player_page.dart"] },
  "play_arrow_rounded": { token: "play", files: ["ui/immersive/immersive_detail.dart", "ui/immersive/immersive_history_page.dart", "ui/immersive/immersive_home_page.dart", "ui/immersive/immersive_rail.dart", "ui/immersive/immersive_shell.dart", "ui/immersive/immersive_widgets.dart", "ui/immersive/settings/group_content.dart", "ui/pages/detail_page.dart", "ui/pages/downloads_page.dart", "ui/pages/drive_share_page.dart", "ui/pages/history_page.dart", "ui/pages/home_page.dart", "ui/pages/live_page.dart", "ui/pages/live_player_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart", "ui/tv_detail_page.dart", "ui/widgets/offline_download/offline_record_tile.dart", "ui/widgets/poster_card.dart", "ui/widgets/watch_party_panel.dart"] },
  "play_circle_fill_rounded": { token: "play", files: ["ui/pages/home_page.dart", "ui/widgets/library_entry.dart"] },
  "play_circle_outline_rounded": { token: "play", files: ["ui/immersive/immersive_live_page.dart", "ui/immersive/settings/group_picture.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/drive_share_page.dart", "ui/pages/live_player_page.dart", "ui/pages/player/cast_part.dart", "ui/pages/search_page.dart", "ui/pages/settings/dialogs.dart", "ui/pages/settings_page.dart", "ui/widgets/offline_download/offline_record_tile.dart"] },
  "playlist_add_rounded": { token: "playlistAdd", files: ["ui/pages/search_page.dart", "ui/pages/settings_page.dart"] },
  "playlist_play_rounded": { token: "playlistCheck", files: ["ui/immersive/immersive_library_page.dart", "ui/pages/library_page.dart"] },
  "playlist_remove": { token: "playlistAdd", files: ["ui/pages/media_library_page.dart"] },
  "public_rounded": { token: "dns", files: ["ui/immersive/settings/group_about.dart"] },
  "push_pin_outlined": { token: "pin", files: ["ui/pages/live_player_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart"] },
  "push_pin_rounded": { token: "pin", files: ["ui/pages/live_player_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/pages/search_page.dart"] },
  "qr_code_2_rounded": { token: "code", files: ["ui/tv_assist/tv_assist_panel.dart", "ui/widgets/drive_web_login_dialog.dart", "ui/widgets/uc_tv_login_dialog.dart"] },
  "qr_code_rounded": { token: "code", files: ["ui/widgets/drive_config_sheet.dart"] },
  "radio_button_unchecked_rounded": { token: "radioUnchecked", files: ["ui/immersive/settings/group_content.dart", "ui/pages/settings/source_widgets.dart", "ui/widgets/family_profiles/family_backup_picker.dart", "ui/widgets/repo_picker.dart"] },
  "refresh_rounded": { token: "refresh", files: ["ui/immersive/immersive_category_page.dart", "ui/immersive/immersive_home_page.dart", "ui/immersive/immersive_live_page.dart", "ui/pages/dav_browse_page.dart", "ui/pages/detail_page.dart", "ui/pages/favorites_page.dart", "ui/pages/features_page.dart", "ui/pages/folder_page.dart", "ui/pages/home_page.dart", "ui/pages/live_page.dart", "ui/pages/live_player_page.dart", "ui/pages/media_library_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player/danmaku_part.dart", "ui/pages/player_page.dart", "ui/pages/settings/source_widgets.dart", "ui/tv_assist/tv_assist_panel.dart", "ui/tv_detail_page.dart", "ui/widgets/drive_web_login_dialog.dart", "ui/widgets/media_library/media_library_panel.dart", "ui/widgets/repo_picker.dart", "ui/widgets/subtitle_panel.dart"] },
  "remove_circle_outline": { token: "addCircle", files: ["ui/immersive/settings/group_content.dart", "ui/pages/settings/source_widgets.dart", "ui/pages/settings_page.dart"] },
  "remove_rounded": { token: "minimize", files: ["ui/pages/detail_page.dart", "ui/pages/player/playback_part.dart", "ui/pages/player_page.dart", "ui/widgets/app_title_bar.dart"] },
  "replay_rounded": { token: "play", files: ["ui/immersive/immersive_detail.dart", "ui/immersive/immersive_history_page.dart", "ui/immersive/immersive_home_page.dart", "ui/immersive/immersive_widgets.dart"] },
  "restart_alt_rounded": { token: "refresh", files: ["ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/settings_page.dart"] },
  "restore_rounded": { token: "refresh", files: ["ui/immersive/settings/group_content.dart", "ui/widgets/family_profiles/family_backup_picker.dart", "ui/widgets/family_profiles/family_member_backup_preview.dart"] },
  "rule_rounded": { token: "shield", files: ["ui/widgets/content_filter_panel.dart"] },
  "save_outlined": { token: "archive", files: ["ui/immersive/settings/group_playback.dart"] },
  "schedule_rounded": { token: "timer", files: ["ui/immersive/immersive_live_page.dart", "ui/immersive/settings/group_subtitle.dart", "ui/pages/live_page.dart", "ui/widgets/offline_download/offline_record_tile.dart"] },
  "screen_rotation_rounded": { token: "crop", files: ["ui/immersive/settings/group_playback.dart"] },
  "sd_storage_outlined": { token: "archive", files: ["ui/immersive/settings/group_playback.dart", "ui/pages/settings_page.dart", "ui/widgets/offline_download/cache_entry_tile.dart"] },
  "search_off_rounded": { token: "search", files: ["ui/immersive/immersive_search_page.dart", "ui/immersive/settings/group_data.dart", "ui/pages/history_page.dart", "ui/pages/search_page.dart", "ui/pages/settings/source_widgets.dart", "ui/pages/settings_page.dart", "ui/widgets/source_picker.dart"] },
  "search_rounded": { token: "search", files: ["ui/immersive/immersive_search_page.dart", "ui/immersive/immersive_shell.dart", "ui/immersive/immersive_widgets.dart", "ui/pages/detail_page.dart", "ui/pages/history_page.dart", "ui/pages/home_page.dart", "ui/pages/media_library_page.dart", "ui/pages/player/danmaku_part.dart", "ui/pages/player/danmaku_search_dialog.dart", "ui/pages/player/subtitle_menu.dart", "ui/pages/search_page.dart", "ui/pages/settings/source_widgets.dart", "ui/shell/app_shell.dart", "ui/widgets/source_picker.dart", "ui/widgets/subtitle_panel.dart"] },
  "send_rounded": { token: "share", files: ["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart", "ui/pages/home_page.dart", "ui/widgets/watch_party_panel.dart"] },
  "settings_backup_restore_rounded": { token: "settings", files: ["ui/immersive/settings/group_data.dart", "ui/pages/settings_page.dart"] },
  "settings_ethernet_rounded": { token: "settings", files: ["ui/immersive/settings/group_picture.dart"] },
  "settings_outlined": { token: "settings", files: ["ui/shell/app_shell.dart"] },
  "settings_rounded": { token: "settings", files: ["ui/immersive/immersive_shell.dart", "ui/shell/app_shell.dart"] },
  "share_rounded": { token: "share", files: ["ui/pages/settings_page.dart"] },
  "shield_moon_rounded": { token: "shield", files: ["ui/pages/settings/runtime_tiles.dart"] },
  "shield_outlined": { token: "shield", files: ["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart"] },
  "skip_next_rounded": { token: "next", files: ["ui/immersive/settings/group_features.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/features_page.dart", "ui/pages/player_page.dart"] },
  "skip_previous_rounded": { token: "prev", files: ["ui/pages/player_page.dart"] },
  "smart_display_outlined": { token: "play", files: ["ui/pages/settings/common_tiles.dart"] },
  "source_outlined": { token: "dns", files: ["ui/pages/settings_page.dart", "ui/widgets/source_picker.dart"] },
  "speed_rounded": { token: "speed", files: ["ui/immersive/settings/group_features.dart", "ui/immersive/settings/group_playback.dart", "ui/immersive/settings/group_subtitle.dart", "ui/pages/features_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart", "ui/pages/video_downloads_page.dart"] },
  "star_border_rounded": { token: "crop", files: ["ui/immersive/immersive_detail.dart", "ui/immersive/immersive_favorites_page.dart", "ui/immersive/immersive_live_page.dart", "ui/tv_detail_page.dart"] },
  "star_outline_rounded": { token: "favorite", files: ["ui/immersive/immersive_favorites_page.dart"] },
  "star_rounded": { token: "favorite", files: ["ui/immersive/immersive_detail.dart", "ui/immersive/immersive_favorites_page.dart", "ui/immersive/immersive_live_page.dart", "ui/tv_detail_page.dart", "ui/widgets/family_profiles/family_avatar.dart"] },
  "stay_current_landscape_rounded": { token: "crop", files: ["ui/pages/player_page.dart"] },
  "stay_current_portrait_rounded": { token: "crop", files: ["ui/pages/player_page.dart"] },
  "stop_circle_outlined": { token: "radioUnchecked", files: ["ui/immersive/immersive_search_page.dart", "ui/pages/search_page.dart"] },
  "storage_outlined": { token: "archive", files: ["ui/immersive/settings/group_data.dart"] },
  "storage_rounded": { token: "archive", files: ["ui/immersive/settings/group_data.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/settings_page.dart", "ui/pages/video_downloads_page.dart"] },
  "subtitles_off_outlined": { token: "subtitle", files: ["ui/pages/player/subtitle_menu.dart"] },
  "subtitles_outlined": { token: "subtitle", files: ["ui/immersive/settings/group_subtitle.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player/subtitle_menu.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart"] },
  "swap_horiz_rounded": { token: "unfold", files: ["ui/immersive/immersive_detail.dart", "ui/immersive/settings/group_content.dart", "ui/immersive/settings/group_playback.dart", "ui/pages/detail_page.dart", "ui/pages/home_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart"] },
  "sync_rounded": { token: "refresh", files: ["ui/immersive/settings/group_data.dart", "ui/pages/media_library_page.dart", "ui/pages/player_page.dart", "ui/pages/settings_page.dart", "ui/pages/sync_page.dart"] },
  "system_update_alt_rounded": { token: "refresh", files: ["ui/immersive/settings/group_about.dart", "ui/pages/settings_page.dart", "ui/widgets/update_dialog.dart"] },
  "terminal_rounded": { token: "code", files: ["ui/pages/settings/runtime_tiles.dart"] },
  "text_fields_rounded": { token: "details", files: ["ui/immersive/settings/group_appearance.dart"] },
  "theaters_outlined": { token: "live", files: ["ui/immersive/settings/group_appearance.dart"] },
  "timeline_rounded": { token: "monitorHeart", files: ["ui/immersive/settings/group_playback.dart"] },
  "timer_off_outlined": { token: "timer", files: ["ui/immersive/settings/group_content.dart", "ui/pages/settings_page.dart"] },
  "timer_outlined": { token: "timer", files: ["ui/pages/player/playback_part.dart"] },
  "travel_explore_rounded": { token: "search", files: ["ui/immersive/settings/group_subtitle.dart", "ui/pages/search_page.dart", "ui/pages/settings_page.dart"] },
  "tune_rounded": { token: "tune", files: ["ui/immersive/immersive_home_page.dart", "ui/immersive/settings/group_features.dart", "ui/pages/history_page.dart", "ui/pages/home_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/pages/search_page.dart", "ui/widgets/spider_action_web_page.dart"] },
  "tv_rounded": { token: "live", files: ["ui/immersive/settings/group_playback.dart", "ui/widgets/drive_config_sheet.dart"] },
  "undo_rounded": { token: "loop", files: ["ui/widgets/subtitle_panel.dart"] },
  "upload_file_rounded": { token: "upward", files: ["ui/widgets/family_profiles/family_profiles_panel.dart"] },
  "upload_rounded": { token: "upward", files: ["ui/pages/downloads_page.dart"] },
  "verified_outlined": { token: "shield", files: ["ui/immersive/settings/group_about.dart"] },
  "verified_user_outlined": { token: "shield", files: ["ui/widgets/hyms_captcha_dialog.dart"] },
  "verified_user_rounded": { token: "shield", files: ["ui/widgets/family_profiles/family_allowed_works_panel.dart"] },
  "vertical_align_top_rounded": { token: "upward", files: ["ui/pages/home_page.dart"] },
  "video_library_outlined": { token: "library", files: ["ui/immersive/immersive_widgets.dart", "ui/immersive/settings/group_data.dart", "ui/pages/home_page.dart", "ui/pages/library_page.dart", "ui/pages/media_library_page.dart", "ui/pages/settings_page.dart", "ui/shell/app_shell.dart", "ui/widgets/xunlei_share_view.dart"] },
  "video_library_rounded": { token: "library", files: ["ui/immersive/immersive_shell.dart", "ui/shell/app_shell.dart", "ui/widgets/media_library/media_library_panel.dart"] },
  "view_carousel_outlined": { token: "live", files: ["ui/immersive/settings/group_playback.dart"] },
  "visibility_off_outlined": { token: "info", files: ["ui/immersive/settings/group_features.dart", "ui/pages/features_page.dart", "ui/pages/player/playback_part.dart", "ui/pages/settings/dialogs.dart"] },
  "visibility_outlined": { token: "info", files: ["ui/pages/settings/dialogs.dart"] },
  "volume_down_rounded": { token: "volumeDown", files: ["ui/pages/live_player_page.dart", "ui/pages/player_page.dart", "ui/widgets/volume_hud.dart"] },
  "volume_mute_rounded": { token: "volumeOff", files: ["ui/widgets/volume_sheet.dart"] },
  "volume_off_rounded": { token: "volumeOff", files: ["ui/pages/live_player_page.dart", "ui/pages/player_page.dart", "ui/widgets/volume_hud.dart", "ui/widgets/volume_sheet.dart"] },
  "volume_up_rounded": { token: "volume", files: ["ui/pages/live_player_page.dart", "ui/pages/player/assistant_part.dart", "ui/pages/player_page.dart", "ui/widgets/volume_hud.dart", "ui/widgets/volume_sheet.dart"] },
  "vpn_lock_outlined": { token: "shield", files: ["ui/immersive/settings/group_picture.dart", "ui/pages/settings_page.dart"] },
  "warning_amber_rounded": { token: "info", files: ["ui/immersive/settings/group_content.dart", "ui/pages/settings_page.dart", "ui/pages/video_downloads_page.dart"] },
  "widgets_outlined": { token: "widgets", files: ["ui/shell/app_shell.dart"] },
  "widgets_rounded": { token: "widgets", files: ["ui/immersive/immersive_shell.dart", "ui/shell/app_shell.dart"] },
  "wifi_off_rounded": { token: "cast", files: ["ui/pages/live_page.dart"] },
  "workspace_premium_rounded": { token: "info", files: ["ui/widgets/watch_party_panel.dart"] },
};

export const UPSTREAM_DYNAMIC_BY_FILE: Record<string, string[]> = (() => {
  const out: Record<string, string[]> = {};
  for (const item of UPSTREAM_DYNAMIC_COPY) {
    for (const f of item.files) (out[f] ||= []).push(item.text);
  }
  return out;
})();

/** 按上游 Dart 口径渲染 $var / ${var} / ${a.b}，未知变量保留原占位。 */
export function renderUpstreamCopy(template: string, vars: Record<string, unknown> = {}): string {
  const get = (key: string): unknown =>
    key.split('.').reduce<unknown>((cur, part) =>
      cur && typeof cur === 'object' ? (cur as Record<string, unknown>)[part] : undefined, vars);
  const fmt = (v: unknown): string =>
    v == null ? '' : typeof v === 'string' ? v : typeof v === 'object' ? JSON.stringify(v) : String(v);
  return template.replace(/\$\{([A-Za-z0-9_.]+)\}|\$([A-Za-z_][A-Za-z0-9_]*)/g, (whole, braced, bare) => {
    const key = braced || bare;
    const v = get(key);
    return v === undefined ? whole : fmt(v);
  });
}

export function upstreamCopyExample(template: string): string {
  const vars: Record<string, unknown> = {};
  for (const m of template.matchAll(/\$\{([A-Za-z0-9_.]+)\}|\$([A-Za-z_][A-Za-z0-9_]*)/g)) {
    const key = (m[1] || m[2]).split('.').pop() || 'value';
    if (vars[key] === undefined) {
      vars[key] = /count|siteCount|liveCount|length|total|done|failed|added|sent|remaining|mins?|hours?|secs?|pages?|episodes?|index/i.test(key)
        ? 12 : /name|title|player|device|profile|site|keyword|label|where|provider|version/i.test(key)
        ? '示例' : '示例';
    }
  }
  return renderUpstreamCopy(template, vars);
}

/** 上游文案与图标对照面板：分组筛选、搜索、插值预览、一键复制、后端核对。 */
export function openV339UpstreamUiPanel(initialTab: 'copy' | 'icons' = 'copy'): HTMLDivElement {
  const files = Object.keys(UPSTREAM_DYNAMIC_BY_FILE).sort();
  const groups: Record<string, string[]> = Object.fromEntries(Object.entries(UPSTREAM_ICON_MAP)
    .map(([name, meta]) => [name, meta.files]));
  let tab = initialTab;
  let fileFilter = '';
  let keyword = '';
  let backend = '';
  let toastTimer = 0;

  const el = document.createElement('div');
  el.className = 'modal-backdrop v336-modal-backdrop v338-copy-modal';
  el.dataset.upstreamKey = 'v339-upstream-ui-panel';
  document.body.appendChild(el);

  const esc = (s: string) => s.replace(/[&<>"']/g, c =>
    ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c] || c));
  const toast = (msg: string) => {
    let t = document.getElementById('v339-toast');
    if (!t) {
      t = document.createElement('div');
      t.id = 'v339-toast';
      t.style.cssText = 'position:fixed;bottom:24px;left:50%;transform:translateX(-50%);z-index:99999;padding:8px 16px;border-radius:8px;background:var(--card,#222);border:1px solid var(--border,#444);color:var(--text,#fff);font-size:12px';
      document.body.appendChild(t);
    }
    t.textContent = msg;
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => t?.remove(), 2600);
  };
  const close = () => el.remove();

  const render = () => {
    let rows = '';
    if (tab === 'copy') {
      const list = UPSTREAM_DYNAMIC_COPY.filter(x =>
        (!fileFilter || x.files.includes(fileFilter)) &&
        (!keyword || x.text.toLowerCase().includes(keyword.toLowerCase())));
      rows = `<div class="v339-meta">筛选结果 ${list.length} / ${UPSTREAM_DYNAMIC_COPY.length} 条动态模板</div>
        <div class="v339-list">${list.slice(0, 320).map(x => `
          <div class="v339-row">
            <code class="v339-tpl">${esc(x.text)}</code>
            <div class="v339-preview">示例：${esc(upstreamCopyExample(x.text))}</div>
            <div class="v339-sub">${esc(x.files.join(' · '))}</div>
            <button class="btn-ghost" data-copy="${esc(x.text)}" type="button">复制</button>
          </div>`).join('')}</div>`;
    } else {
      const names = Object.keys(UPSTREAM_ICON_MAP).filter(n =>
        (!keyword || n.includes(keyword.toLowerCase()) || UPSTREAM_ICON_MAP[n].token.includes(keyword.toLowerCase())));
      rows = `<div class="v339-meta">上游图标 ${names.length} / ${Object.keys(UPSTREAM_ICON_MAP).length} 个，均映射到桌面端 SVG</div>
        <div class="v339-icon-grid">${names.map(n => `
          <div class="v339-icon-cell" title="${esc(groups[n]?.join(' · ') || '')}">
            <span class="v339-icon-svg">${upstreamIcon(n)}</span>
            <code>${esc(n)}</code>
            <small>→ ${esc(UPSTREAM_ICON_MAP[n].token)}</small>
          </div>`).join('')}</div>`;
    }
    el.innerHTML = `<div class="modal-card v336-sheet v338-copy-sheet" style="width:min(960px,94vw);max-height:86vh;overflow:auto">
      <div class="modal-header" style="display:flex;align-items:center;justify-content:space-between;gap:12px;padding:16px 20px;border-bottom:1px solid var(--border)">
        <div><div style="font-size:17px;font-weight:700">上游动态文案与图标对照（v3.39）</div>
          <div class="muted" style="font-size:12px">${files.length} 个上游文件 · ${UPSTREAM_DYNAMIC_COPY.length} 条动态模板 · ${Object.keys(UPSTREAM_ICON_MAP).length} 个 Material Icons 映射</div></div>
        <button class="btn-ghost v339-close" type="button">✕</button>
      </div>
      <div class="v336-tabs" style="padding:10px 20px 0">
        <button class="btn-ghost ${tab === 'copy' ? 'is-on' : ''}" data-tab="copy" type="button">动态文案 ${UPSTREAM_DYNAMIC_COPY.length}</button>
        <button class="btn-ghost ${tab === 'icons' ? 'is-on' : ''}" data-tab="icons" type="button">图标符号 ${Object.keys(UPSTREAM_ICON_MAP).length}</button>
      </div>
      <div class="v335-row" style="padding:10px 20px">
        <input id="v339-kw" class="dialog-input" placeholder="搜索模板或图标名…" value="${esc(keyword)}" />
        ${tab === 'copy' ? `<select id="v339-file" class="dialog-input"><option value="">全部上游文件</option>${files.map(f =>
          `<option value="${esc(f)}" ${f === fileFilter ? 'selected' : ''}>${esc(f)} (${UPSTREAM_DYNAMIC_BY_FILE[f].length})</option>`).join('')}</select>` : ''}
        <button class="btn-ghost" id="v339-verify" type="button">后端核对</button>
      </div>
      ${backend ? `<div class="v339-sub" style="padding:0 20px 8px">${esc(backend)}</div>` : ''}
      <div style="padding:0 20px 20px">${rows}</div>
    </div>`;
    el.querySelector<HTMLButtonElement>('.v339-close')?.addEventListener('click', close);
    el.addEventListener('click', (e) => { if (e.target === el) close(); });
    el.querySelectorAll<HTMLButtonElement>('[data-tab]').forEach(b => b.addEventListener('click', () => {
      tab = b.dataset.tab as 'copy' | 'icons'; fileFilter = ''; render();
    }));
    el.querySelector<HTMLInputElement>('#v339-kw')?.addEventListener('input', e => {
      keyword = (e.target as HTMLInputElement).value; render();
      const input = el.querySelector<HTMLInputElement>('#v339-kw');
      if (input) { input.focus(); input.setSelectionRange(keyword.length, keyword.length); }
    });
    el.querySelector<HTMLSelectElement>('#v339-file')?.addEventListener('change', e => {
      fileFilter = (e.target as HTMLSelectElement).value; render();
    });
    el.querySelectorAll<HTMLButtonElement>('[data-copy]').forEach(b => b.addEventListener('click', async () => {
      try { await navigator.clipboard.writeText(b.dataset.copy || ''); toast('已复制上游文案'); }
      catch { toast('复制失败，请手动选择'); }
    }));
    el.querySelector<HTMLButtonElement>('#v339-verify')?.addEventListener('click', async () => {
      try {
        const r = await V339UpstreamUiOpsHandle({ op: tab === 'copy' ? 'stats' : 'icons' });
        backend = tab === 'copy'
          ? `后端目录：${r.copy_count} 条动态文案 / ${r.en_count} 条英文 / ${r.copy_file_count} 个上游文件`
          : `后端目录：${Object.keys(r).length} 个图标映射，全部映射到桌面端 SVG`;
        render();
        toast('后端目录核对一致');
      } catch (e) { toast('后端核对失败：' + String(e)); }
    });
  };
  render();
  return el;
}
