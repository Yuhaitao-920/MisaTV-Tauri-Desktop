//! 播放期间阻止系统自动休眠 / 关屏。
//! 对齐上游 `lib/core/platform/sleep_inhibitor_io.dart`：
//! Windows 的 `SetThreadExecutionState` 是**按线程**记录状态的，必须在同一个线程
//! 先 `ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED`，结束时再
//! `ES_CONTINUOUS` 撤销。这里用一条常驻 OS 线程 + 通道保证 acquire/release 成对、
//! 同线程执行；引用计数避免换集/重进播放器时提前撤销。

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Mutex;

const ES_CONTINUOUS: u32 = 0x8000_0000;
const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;

#[cfg(target_os = "windows")]
extern "system" {
    fn SetThreadExecutionState(es_flags: u32) -> u32;
}

#[cfg(not(target_os = "windows"))]
unsafe fn SetThreadExecutionState(_es_flags: u32) -> u32 {
    ES_CONTINUOUS
}

static DEPTH: AtomicU32 = AtomicU32::new(0);
static ACTIVE: AtomicU32 = AtomicU32::new(0);
static SENDER: Mutex<Option<Sender<bool>>> = Mutex::new(None);

fn set_keep_screen_on(active: bool) {
    let flags = if active {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
    } else {
        ES_CONTINUOUS
    };
    // SAFETY: 仅在常驻专用线程中调用；参数为上述常量组合，无指针参数。
    let prev = unsafe { SetThreadExecutionState(flags) };
    ACTIVE.store(u32::from(active), Ordering::SeqCst);
    if prev == 0 {
        log::warn!("[sleep-inhibitor] SetThreadExecutionState 失败 (active={active})");
    }
}

fn sender() -> Option<Sender<bool>> {
    if let Ok(guard) = SENDER.lock() {
        if let Some(tx) = guard.as_ref() {
            return Some(tx.clone());
        }
    }
    let mut guard = SENDER.lock().ok()?;
    if let Some(tx) = guard.as_ref() {
        return Some(tx.clone());
    }
    let (tx, rx) = mpsc::channel::<bool>();
    std::thread::Builder::new()
        .name("misatv-sleep-inhibitor".into())
        .spawn(move || {
            for active in rx {
                set_keep_screen_on(active);
            }
            set_keep_screen_on(false);
        })
        .ok()?;
    *guard = Some(tx.clone());
    Some(tx)
}

/// 引用计数 +1；从 0 变为 1 时阻止系统休眠与关屏。
pub fn acquire() {
    let prev = DEPTH.fetch_add(1, Ordering::SeqCst);
    if prev != 0 {
        return;
    }
    if let Some(tx) = sender() {
        if tx.send(true).is_err() {
            log::warn!("[sleep-inhibitor] 常驻线程已退出");
        }
    }
}

/// 引用计数 -1；归零时恢复系统默认休眠策略。
pub fn release() {
    let mut current = DEPTH.load(Ordering::SeqCst);
    loop {
        if current == 0 {
            return;
        }
        match DEPTH.compare_exchange_weak(current, current - 1, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => break,
            Err(actual) => current = actual,
        }
    }
    if current != 1 {
        return;
    }
    if let Some(tx) = sender() {
        let _ = tx.send(false);
    }
}

/// 播放器销毁或进程退出时兜底：无论计数多少都恢复系统默认休眠策略。
pub fn release_all() {
    DEPTH.store(0, Ordering::SeqCst);
    if let Some(tx) = sender() {
        let _ = tx.send(false);
    }
}

/// 当前是否处于阻止休眠状态（诊断用）。
pub fn is_active() -> bool {
    ACTIVE.load(Ordering::SeqCst) != 0
}

/// 当前引用计数（诊断用）。
pub fn depth() -> u32 {
    DEPTH.load(Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 全局静态 DEPTH 在并行测试间共享，串行化计数用例。
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn flags_match_upstream() {
        assert_eq!(ES_CONTINUOUS, 0x8000_0000);
        assert_eq!(ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED, 0x0000_0003);
    }

    #[test]
    fn reference_counting_is_balanced() {
        let _guard = TEST_LOCK.lock().unwrap();
        release_all();
        assert_eq!(depth(), 0);
        acquire();
        acquire();
        assert_eq!(depth(), 2);
        release();
        assert_eq!(depth(), 1);
        release();
        assert_eq!(depth(), 0);
        release();
        assert_eq!(depth(), 0);
    }

    #[test]
    fn release_all_resets_depth() {
        let _guard = TEST_LOCK.lock().unwrap();
        acquire();
        acquire();
        assert_eq!(depth(), 2);
        release_all();
        assert_eq!(depth(), 0);
    }
}
