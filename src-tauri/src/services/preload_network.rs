//! Windows 当前默认路由的网络类型探测
//! （对齐上游 `lib/services/player/preload_network.dart`）。
//!
//! 只查询 Windows IPv4 路由表，不发送任何网络请求。VPN、移动网络和查不到
//! 路由时一律返回 `unknown`，让「仅 Wi-Fi / 有线」预取门禁保守拒绝，
//! 绝不把硬编码的 `ethernet` 当成真实网络类型。
//!
//! NET_LUID 高 16 位是接口类型（IF_TYPE）：71 = 802.11 Wi-Fi，6 = 以太网。

/// 纯函数：由 NET_LUID 推断网络类型。
pub fn network_kind_from_luid(luid: u64) -> &'static str {
    match (luid >> 48) as u16 {
        71 => "wifi",
        6 => "ethernet",
        _ => "unknown",
    }
}

/// 预取门禁是否允许该网络类型（与 prefetch_settings::prefetch_budget 同口径）。
pub fn is_prefetch_allowed_kind(kind: &str, wifi_only: bool) -> bool {
    !wifi_only || kind == "wifi" || kind == "ethernet"
}

#[cfg(windows)]
mod win {
    use super::network_kind_from_luid;

    #[link(name = "iphlpapi")]
    extern "system" {
        fn GetBestInterface(dwDestAddr: u32, pdwBestIfIndex: *mut u32) -> u32;
        fn ConvertInterfaceIndexToLuid(InterfaceIndex: u32, pInterfaceLuid: *mut u64) -> u32;
    }

    /// 探测默认路由对应的接口类型；失败返回 "unknown"。
    pub fn prefetch_network_type() -> &'static str {
        unsafe {
            let mut index: u32 = 0;
            // 1.1.1.1 按小端 u32 传入（DWORD 形式的 IPv4 地址）。
            if GetBestInterface(0x0101_0101, &mut index) != 0 {
                return "unknown";
            }
            let mut luid: u64 = 0;
            if ConvertInterfaceIndexToLuid(index, &mut luid) != 0 {
                return "unknown";
            }
            network_kind_from_luid(luid)
        }
    }
}

#[cfg(not(windows))]
pub fn prefetch_network_type() -> &'static str {
    "unknown"
}

#[cfg(windows)]
pub use win::prefetch_network_type;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luid_if_type_matches_upstream() {
        assert_eq!(network_kind_from_luid(71u64 << 48), "wifi");
        assert_eq!(network_kind_from_luid(6u64 << 48), "ethernet");
        assert_eq!(network_kind_from_luid(24u64 << 48), "unknown");
        assert_eq!(network_kind_from_luid(0), "unknown");
    }

    #[test]
    fn wifi_only_gate_is_conservative() {
        assert!(is_prefetch_allowed_kind("wifi", true));
        assert!(is_prefetch_allowed_kind("ethernet", true));
        assert!(!is_prefetch_allowed_kind("unknown", true));
        assert!(is_prefetch_allowed_kind("unknown", false));
    }
}
