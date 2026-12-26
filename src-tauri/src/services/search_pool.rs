//! 用户搜索覆盖调度（对齐上游 `search_service.dart` + `jar_spider.dart::searchPoolLimit`）。
//!
//! 关键口径（与上游 `test/search_coverage_test.dart` 一致）：
//! - 用户搜索不设整轮预算，只有播放器自动换源有 35s 整轮上限；
//! - 「长期零结果」跳过只用于自动换源，用户搜索仍覆盖全部可用站点；
//! - CMS 与蜘蛛分池并发，共享同一 JAR 的站点按 `jarLimit` 排队，
//!   排队不消耗单源超时，也不会阻塞其他 JAR 的站点。

use std::collections::{HashMap, VecDeque};

use crate::models::SiteConfig;

pub const CMS_CONCURRENCY: usize = 16;
pub const SPIDER_CONCURRENCY: usize = 32;
pub const JAR_GROUP_LIMIT: usize = 3;
pub const AUTO_SWITCH_BUDGET_SEC: u64 = 35;

pub fn is_spider(site: &SiteConfig) -> bool {
    site.site_type == 3 || site.api.starts_with("csp_")
}

/// 共享常驻 JVM 的分组键（对齐上游 `group(site)`）。
pub fn jar_group(site: &SiteConfig, global_jar: &str) -> Option<String> {
    if !is_spider(site) { return None; }
    let jar = site.api.trim();
    let key = if jar.is_empty() { global_jar.trim() } else { jar };
    if key.is_empty() { None } else { Some(key.to_string()) }
}

/// 用户搜索无整轮预算；自动换源保留 35s 硬上限。
pub fn round_budget_sec(auto_filter: bool) -> Option<u64> {
    if auto_filter { Some(AUTO_SWITCH_BUDGET_SEC) } else { None }
}

/// 同一 JAR 的队列调度器：一次只放行不超过 `group_limit` 个站点，
/// 跑完一个立即从该 JAR 的等待队列补一个，不影响其他 JAR。
pub struct SearchPoolScheduler {
    ready: VecDeque<usize>,
    waiting: HashMap<String, VecDeque<usize>>,
    slots: HashMap<String, usize>,
    group_of: HashMap<usize, Option<String>>,
    group_limit: usize,
}

impl SearchPoolScheduler {
    pub fn new(indices: &[usize], group_of: HashMap<usize, Option<String>>, group_limit: usize) -> Self {
        let limit = group_limit.max(1);
        let mut s = Self {
            ready: VecDeque::new(),
            waiting: HashMap::new(),
            slots: HashMap::new(),
            group_of,
            group_limit: limit,
        };
        for &idx in indices {
            let key = s.group_of.get(&idx).cloned().flatten();
            if let Some(g) = key {
                let used = *s.slots.get(&g).unwrap_or(&0);
                if used >= limit {
                    s.waiting.entry(g).or_default().push_back(idx);
                    continue;
                }
                s.slots.insert(g, used + 1);
            }
            s.ready.push_back(idx);
        }
        s
    }

    pub fn take(&mut self) -> Option<usize> {
        self.ready.pop_front()
    }

    /// 释放该站点占用的 JAR 槽位，并把同组下一个排队站点放进 ready。
    pub fn finish(&mut self, idx: usize) -> Option<usize> {
        let key = self.group_of.get(&idx).cloned().flatten();
        let Some(g) = key else { return None; };
        let next = self.waiting.get_mut(&g).and_then(|q| q.pop_front());
        if let Some(next_idx) = next {
            self.ready.push_back(next_idx);
        } else {
            let used = self.slots.get(&g).copied().unwrap_or(1);
            if used <= 1 { self.slots.remove(&g); }
            else { self.slots.insert(g, used - 1); }
        }
        None
    }

    pub fn is_idle(&self) -> bool {
        self.ready.is_empty() && self.waiting.values().all(VecDeque::is_empty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(key: &str, api: &str, site_type: i32) -> SiteConfig {
        SiteConfig {
            key: key.into(), name: key.into(), api: api.into(), searchable: true,
            enabled: true, filterable: false, site_type, ext: String::new(), indexs: false,
            click: String::new(), play_url: String::new(), jar: String::new(), timeout: 0,
            style: String::new(), name_updated_at: None, home_page: String::new(),
        }
    }

    #[test]
    fn user_search_has_no_whole_round_budget() {
        assert_eq!(round_budget_sec(false), None);
        assert_eq!(round_budget_sec(true), Some(35));
    }

    #[test]
    fn jar_group_limits_shared_jvm_only() {
        let a = site("a", "csp_Test", 3);
        let b = site("b", "csp_Other", 3);
        let cms = site("c", "https://cms.org/api.php", 1);
        assert_eq!(jar_group(&a, "global.jar"), Some("csp_Test".into()));
        assert_eq!(jar_group(&b, "global.jar"), Some("csp_Other".into()));
        assert_eq!(jar_group(&cms, "global.jar"), None);
    }

    #[test]
    fn same_jar_queues_without_blocking_other_jar() {
        let sites = vec![
            site("a1", "csp_Test", 3), site("a2", "csp_Test", 3),
            site("a3", "csp_Test", 3), site("a4", "csp_Test", 3),
            site("other", "csp_Other", 3),
        ];
        let groups = sites.iter().enumerate()
            .map(|(i, s)| (i, jar_group(s, "")))
            .collect();
        let mut pool = SearchPoolScheduler::new(&[0, 1, 2, 3, 4], groups, 3);
        let mut first = Vec::new();
        while let Some(i) = pool.take() { first.push(i); }
        assert_eq!(first, vec![0, 1, 2, 4]);
        pool.finish(0);
        assert_eq!(pool.take(), Some(3));
        assert!(pool.is_idle());
    }

    #[test]
    fn global_jar_fallback_groups_empty_api() {
        let sites = vec![site("a", "", 3), site("b", "", 3), site("c", "", 3), site("d", "", 3)];
        let groups = sites.iter().enumerate().map(|(i, s)| (i, jar_group(s, "global.jar"))).collect();
        let mut pool = SearchPoolScheduler::new(&[0, 1, 2, 3], groups, JAR_GROUP_LIMIT);
        let mut dispatched = Vec::new();
        while let Some(i) = pool.take() {
            dispatched.push(i);
            pool.finish(i);
        }
        assert_eq!(dispatched, vec![0, 1, 2, 3]);
    }
}
