//! JAR 源启动预热计划（对齐上游 `lib/services/warmup_plan.dart`）。
//!
//! 每个 JAR 源都要起一只常驻 JVM，内存与启动开销都不小；订阅里常有十几个 JAR 源，
//! 全排上去会让启动后几分钟都在开 JVM，反而不如让用户先用 CMS 源。因此：
//!   · 运行时未就绪（没装 JRE）→ 空计划，不静默下载运行时；
//!   · 只考虑参与搜索（`searchable`）且确实需要 JVM 的源；
//!   · 按实测耗时升序（未知视为 0，同权重保持订阅原顺序），最多 3 个。

use crate::models::SiteConfig;

/// 一次预热最多拉起几个 JVM。
pub const WARM_UP_LIMIT: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WarmUpItem {
    pub key: String,
    pub name: String,
    /// 排序权重（越小越先预热）；来自实测耗时档案。
    pub weight: u128,
}

/// 是否是需要 JVM 的 JAR / DEX 蜘蛛源（与 `site_health.rs` 口径一致）。
pub fn is_jar_spider(site: &SiteConfig) -> bool {
    site.site_type == 3
        || site.api.starts_with("csp_")
        || site.api.starts_with("com.github.catvod")
}

/// 决定本次启动要预热哪些 JAR 源。
pub fn build_warm_up_plan(
    sites: &[SiteConfig],
    runtime_ready: bool,
    weight_of: impl Fn(&SiteConfig) -> u128,
    limit: usize,
) -> Vec<WarmUpItem> {
    if !runtime_ready || limit == 0 {
        return Vec::new();
    }
    let mut candidates: Vec<(u128, usize, &SiteConfig)> = Vec::new();
    let mut considered = 0usize;
    for (idx, site) in sites.iter().enumerate() {
        if !is_jar_spider(site) || !site.searchable {
            continue;
        }
        candidates.push((weight_of(site), idx, site));
        considered += 1;
        // 防御：订阅异常大时不无限遍历。
        if considered > limit.saturating_mul(8) {
            break;
        }
    }
    // 稳定排序：同权重保持订阅原顺序。
    candidates.sort_by_key(|(w, idx, _)| (*w, *idx));
    candidates
        .into_iter()
        .take(limit)
        .map(|(weight, _, site)| WarmUpItem {
            key: site.key.clone(),
            name: site.name.clone(),
            weight,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(key: &str, api: &str, searchable: bool) -> SiteConfig {
        SiteConfig {
            key: key.into(),
            name: key.into(),
            api: api.into(),
            searchable,
            enabled: true,
            filterable: false,
            site_type: 0,
            ext: String::new(),
            indexs: false,
            click: String::new(),
            play_url: String::new(),
            jar: String::new(),
            timeout: 0,
            style: String::new(),
            name_updated_at: None,
            home_page: String::new(),
        }
    }

    #[test]
    fn runtime_not_ready_returns_empty() {
        let sites = vec![site("a", "csp_A", true)];
        assert!(build_warm_up_plan(&sites, false, |_| 0, 3).is_empty());
    }

    #[test]
    fn only_searchable_jar_sites_and_limited() {
        let sites = vec![
            site("cms", "https://cms.example/api.php", true),
            site("j1", "csp_One", true),
            site("j2", "com.github.catvod.spider.Two", true),
            site("j3", "csp_Three", true),
            site("j4", "csp_Four", true),
            site("off", "csp_Off", false),
        ];
        let plan = build_warm_up_plan(&sites, true, |_| 0, 3);
        assert_eq!(plan.len(), 3);
        assert_eq!(plan[0].key, "j1");
        assert_eq!(plan[1].key, "j2");
        assert_eq!(plan[2].key, "j3");
    }

    #[test]
    fn sorts_by_weight_and_stable_on_tie() {
        let sites = vec![
            site("slow", "csp_Slow", true),
            site("fast", "csp_Fast", true),
            site("mid", "csp_Mid", true),
        ];
        let plan = build_warm_up_plan(
            &sites,
            true,
            |s| match s.key.as_str() {
                "slow" => 900,
                "mid" => 120,
                _ => 20,
            },
            3,
        );
        assert_eq!(
            plan.iter().map(|i| i.key.as_str()).collect::<Vec<_>>(),
            vec!["fast", "mid", "slow"]
        );
    }

    #[test]
    fn limit_zero_returns_empty() {
        let sites = vec![site("a", "csp_A", true)];
        assert!(build_warm_up_plan(&sites, true, |_| 0, 0).is_empty());
    }
}
