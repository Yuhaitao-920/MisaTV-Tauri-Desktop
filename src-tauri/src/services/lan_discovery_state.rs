//! 局域网设备发现状态（对齐上游 `services/lan/lan_discovery_io.dart`）。
//!
//! 关键约束：
//! - `listenOnly` 被动就绪只应答 probe，**绝不广播**（避免启动即每 5 秒外发流量）；
//! - `start` 主动寻找时复用监听 socket 但仍建立主动状态，并发起头两次补发（UDP 丢包补偿）；
//! - `acquire` / `release` 引用计数控制主动探测窗口；`forget` 移除已失联设备；
//! - 设备条目只含设备名、地址、端口与最近响应时间，不保存凭据或订阅内容。

use std::collections::BTreeMap;

use serde_json::{json, Value};

pub const ANNOUNCE_INTERVAL_MS: i64 = 5000;

#[derive(Clone, Debug, Default)]
pub struct LanDevice {
    pub device_id: String,
    pub name: String,
    pub address: String,
    pub port: i64,
    pub last_seen_ms: i64,
}

impl LanDevice {
    pub fn to_json(&self) -> Value {
        json!({
            "deviceId": self.device_id,
            "name": self.name,
            "address": self.address,
            "port": self.port,
            "lastSeenMs": self.last_seen_ms,
        })
    }

    pub fn try_from_json(v: &Value) -> Option<Self> {
        let id = v.get("deviceId").and_then(Value::as_str)?;
        if id.is_empty() { return None; }
        Some(Self {
            device_id: id.to_string(),
            name: v.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
            address: v.get("address").and_then(Value::as_str).unwrap_or("").to_string(),
            port: v.get("port").and_then(Value::as_i64).unwrap_or(0),
            last_seen_ms: v.get("lastSeenMs").and_then(Value::as_i64).unwrap_or(0),
        })
    }
}

#[derive(Clone, Debug, Default)]
pub struct LanDiscoveryState {
    pub socket_open: bool,
    pub active: bool,
    pub ref_count: i64,
    pub devices: BTreeMap<String, LanDevice>,
    pub burst_left: i64,
    pub last_probe_ms: i64,
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

impl LanDiscoveryState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn listen_only(&mut self) -> bool {
        self.socket_open = true;
        // 只打开监听 socket，不启动 probe 定时器
        self.active = false;
        self.burst_left = 0;
        true
    }

    pub fn start(&mut self, now_ms: i64) -> bool {
        if !self.listen_only() { return false; }
        self.active = true;
        self.burst_left = 2;
        self.last_probe_ms = now_ms;
        true
    }

    pub fn probe_now(&mut self, now_ms: i64) -> i64 {
        let burst = self.burst_left > 0;
        if burst { self.burst_left -= 1; }
        self.last_probe_ms = now_ms;
        if burst { 2 } else { 1 }
    }

    pub fn on_device(&mut self, q: &Value, now_ms: i64) -> bool {
        let Some(mut dev) = LanDevice::try_from_json(q) else { return false; };
        dev.last_seen_ms = now_ms;
        self.devices.insert(dev.device_id.clone(), dev);
        true
    }

    pub fn forget(&mut self, device_id: &str) -> bool {
        self.devices.remove(device_id).is_some()
    }

    pub fn acquire(&mut self, now_ms: i64) -> bool {
        self.ref_count += 1;
        if !self.active {
            self.start(now_ms);
        }
        true
    }

    pub fn release(&mut self) -> bool {
        self.ref_count = (self.ref_count - 1).max(0);
        if self.ref_count == 0 {
            self.active = false;
            self.burst_left = 0;
        }
        !self.active
    }

    pub fn dispose(&mut self) {
        self.socket_open = false;
        self.active = false;
        self.ref_count = 0;
        self.devices.clear();
        self.burst_left = 0;
    }

    pub fn to_json(&self) -> Value {
        json!({
            "socketOpen": self.socket_open,
            "active": self.active,
            "refCount": self.ref_count,
            "burstLeft": self.burst_left,
            "lastProbeMs": self.last_probe_ms,
            "devices": self.devices.values().map(LanDevice::to_json).collect::<Vec<_>>(),
        })
    }
}

pub fn handle(q: &Value) -> Value {
    let action = s(q, "action");
    let mut st = LanDiscoveryState::default();
    let now = q.get("nowMs").and_then(Value::as_i64).unwrap_or(0);
    match action {
        "listenOnly" => json!({ "ok": st.listen_only() }),
        "start" => json!({ "ok": st.start(now), "state": st.to_json() }),
        "probeNow" => json!({ "packets": st.probe_now(now) }),
        "onDevice" => json!({ "accepted": st.on_device(q, now) }),
        "forget" => json!({ "forgotten": st.forget(s(q, "deviceId")) }),
        "acquire" => json!({ "ok": st.acquire(now) }),
        "release" => json!({ "stopped": st.release() }),
        "dispose" => { st.dispose(); json!({ "disposed": true }) }
        "toJson" => st.to_json(),
        _ => json!({ "error": "unknown lan_discovery_state action" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listen_only_does_not_broadcast_but_start_bursts() {
        let mut st = LanDiscoveryState::new();
        st.listen_only();
        assert!(st.socket_open && !st.active);
        assert_eq!(st.probe_now(100), 1);
        assert_eq!(st.start(200), true);
        assert_eq!(st.burst_left, 2);
        assert_eq!(st.probe_now(300), 2);
        assert_eq!(st.probe_now(400), 2);
        assert_eq!(st.probe_now(500), 1);
    }

    #[test]
    fn ref_count_and_forget() {
        let mut st = LanDiscoveryState::new();
        st.acquire(100);
        st.acquire(200);
        assert_eq!(st.release(), false);
        assert_eq!(st.release(), true);
        st.on_device(&json!({"deviceId":"d1","name":"PC"}), 300);
        assert_eq!(st.devices.len(), 1);
        assert!(st.forget("d1"));
    }
}
