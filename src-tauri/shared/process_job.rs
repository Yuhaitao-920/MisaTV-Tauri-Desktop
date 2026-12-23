//! Windows Job Object 子进程树收养（对齐上游 `core/platform/process_job_io.dart`）。
//!
//! 收养后，主程序正常关窗、崩溃、被任务管理器强杀时，整棵子进程树都会被
//! 系统一并终止——这是 `killNow()` 之外的最后一道兜底。只收养内部长驻运行时
//! （JVM / mpv / aria2）；更新安装器、外部播放器、浏览器等显式脱离的进程不能收养。
//!
//! 本文件通过 `#[path]` 同时被主 crate 与 mpv/spider 插件包含，零外部依赖。

#[cfg(target_os = "windows")]
use std::sync::Mutex;

/// 允许收养的内部长驻运行时类别。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManagedRuntime {
    Jvm,
    Mpv,
    Aria2,
}

/// 纯规则：只有合法 PID 与内部长驻运行时才允许交给 Job Object。
pub fn should_adopt(pid: u32, runtime: ManagedRuntime) -> bool {
    pid > 0
        && matches!(
            runtime,
            ManagedRuntime::Jvm | ManagedRuntime::Mpv | ManagedRuntime::Aria2
        )
}

/// 收养指定 PID；非 Windows、原生侧失败或 PID 非法返回 false。
/// 失败只影响崩溃兜底，不影响子进程正常使用。
pub fn adopt(pid: u32) -> bool {
    adopt_with(pid, ManagedRuntime::Jvm)
}

pub fn adopt_with(pid: u32, runtime: ManagedRuntime) -> bool {
    if !should_adopt(pid, runtime) {
        return false;
    }
    #[cfg(target_os = "windows")]
    {
        windows_adopt(pid)
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// 收养刚 spawn 的内部子进程；提前取 `child.id()` 避免借用冲突。
pub fn adopt_child(child: &std::process::Child, runtime: ManagedRuntime) -> bool {
    adopt_with(child.id(), runtime)
}

#[cfg(target_os = "windows")]
mod sys {
    use std::ffi::c_void;

    pub const JOB_OBJECT_BASIC_LIMIT_INFORMATION: u32 = 2;
    pub const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;
    pub const PROCESS_TERMINATE: u32 = 0x0001;
    pub const PROCESS_SET_QUOTA: u32 = 0x0100;

    #[repr(C)]
    #[derive(Default)]
    pub struct JobObjectBasicLimitInformation {
        pub per_process_user_time_limit: i64,
        pub per_job_user_time_limit: i64,
        pub limit_flags: u32,
        pub minimum_working_set_size: usize,
        pub maximum_working_set_size: usize,
        pub active_process_limit: u32,
        pub affinity: usize,
        pub priority_class: u32,
        pub scheduling_class: u32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn CreateJobObjectW(
            lp_job_attributes: *const c_void,
            lp_name: *const u16,
        ) -> *mut c_void;
        pub fn SetInformationJobObject(
            h_job: *mut c_void,
            job_object_information_class: u32,
            lp_job_object_information: *const c_void,
            cb_job_object_information_length: u32,
        ) -> i32;
        pub fn AssignProcessToJobObject(
            h_job: *mut c_void,
            h_process: *mut c_void,
        ) -> i32;
        pub fn OpenProcess(
            dw_desired_access: u32,
            b_inherit_handle: i32,
            dw_process_id: u32,
        ) -> *mut c_void;
        pub fn CloseHandle(h_object: *mut c_void) -> i32;
    }
}

#[cfg(target_os = "windows")]
#[derive(Clone, Copy)]
struct JobHandle(*mut std::ffi::c_void);

// 原始句柄仅在本进程内由 Mutex 串行访问，不跨线程共享裸指针。
#[cfg(target_os = "windows")]
unsafe impl Send for JobHandle {}

#[cfg(target_os = "windows")]
static JOB: Mutex<Option<JobHandle>> = Mutex::new(None);

#[cfg(target_os = "windows")]
fn windows_adopt(pid: u32) -> bool {
    use sys::*;

    let job = {
        let mut guard = match JOB.lock() {
            Ok(g) => g,
            Err(_) => return false,
        };
        if let Some(existing) = *guard {
            existing.0
        } else {
            // 匿名 Job Object：进程句柄全部关闭时自动销毁并触发 KILL_ON_JOB_CLOSE。
            let created = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
            if created.is_null() {
                return false;
            }
            let mut info = JobObjectBasicLimitInformation::default();
            info.limit_flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let ok = unsafe {
                SetInformationJobObject(
                    created,
                    JOB_OBJECT_BASIC_LIMIT_INFORMATION,
                    &info as *const _ as *const std::ffi::c_void,
                    std::mem::size_of::<JobObjectBasicLimitInformation>() as u32,
                )
            };
            if ok == 0 {
                unsafe { CloseHandle(created) };
                return false;
            }
            *guard = Some(JobHandle(created));
            created
        }
    };

    let proc = unsafe { OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, pid) };
    if proc.is_null() {
        return false;
    }
    let ok = unsafe { AssignProcessToJobObject(job, proc) } != 0;
    unsafe { CloseHandle(proc) };
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_internal_runtimes_are_adopted() {
        assert!(should_adopt(1234, ManagedRuntime::Jvm));
        assert!(should_adopt(1, ManagedRuntime::Mpv));
        assert!(should_adopt(99, ManagedRuntime::Aria2));
        assert!(!should_adopt(0, ManagedRuntime::Jvm));
        assert!(!adopt_with(0, ManagedRuntime::Jvm));
    }
}
