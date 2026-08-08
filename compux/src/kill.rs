use sysinfo::{Pid, ProcessesToUpdate, System};

use crate::error::{CompuxError, CompuxResult};

const PROTECTED_PIDS: &[u32] = &[
    0,  // idle / kernel scheduler
    1,  // init / systemd / launchd
    2,  // Linux: kthreadd (kernel thread daemon)
];

#[cfg(target_os = "windows")]
const PROTECTED_WINDOWS_NAMES: &[&str] = &[
    "system",
    "csrss.exe",
    "smss.exe",
    "lsass.exe",
    "wininit.exe",
    "services.exe",
    "winlogon.exe",
    "conhost.exe",
];

#[cfg(target_os = "linux")]
const PROTECTED_LINUX_NAMES: &[&str] = &[
    "systemd",
    "kthreadd",
    "ksoftirqd",
    "migration",
    "watchdog",
    "sshd",
];

#[cfg(target_os = "macos")]
const PROTECTED_MACOS_NAMES: &[&str] = &[
    "kernel_task",
    "launchd",
    "WindowServer",
    "kextd",
    "diskarbitrationd",
    "fseventsd",
];

fn is_protected_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    #[cfg(target_os = "windows")]
    {
        PROTECTED_WINDOWS_NAMES.iter().any(|p| lower == *p)
    }
    #[cfg(target_os = "linux")]
    {
        PROTECTED_LINUX_NAMES.iter().any(|p| lower == *p)
    }
    #[cfg(target_os = "macos")]
    {
        PROTECTED_MACOS_NAMES.iter().any(|p| lower == *p)
    }
}

pub fn is_protected(pid: u32) -> bool {
    if PROTECTED_PIDS.contains(&pid) {
        return true;
    }
    let current_pid = std::process::id();
    if pid == current_pid {
        return true;
    }
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, false);
    if let Some(proc_) = sys.process(Pid::from_u32(pid)) {
        is_protected_name(&proc_.name().to_string_lossy())
    } else {
        false
    }
}

pub fn is_safe_to_kill(pid: u32) -> CompuxResult<bool> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, false);
    if sys.process(Pid::from_u32(pid)).is_none() {
        return Err(CompuxError::NotFound(format!("process pid {pid}")));
    }
    if is_protected(pid) {
        return Ok(false);
    }
    Ok(true)
}

pub fn kill(pid: u32) -> CompuxResult<()> {
    if is_protected(pid) {
        return Err(CompuxError::ProtectedProcess(format!(
            "refusing to kill protected pid {pid}"
        )));
    }
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, false);
    let proc_ = sys
        .process(Pid::from_u32(pid))
        .ok_or_else(|| CompuxError::NotFound(format!("process pid {pid}")))?;
    let name = proc_.name().to_string_lossy().to_string();

    #[cfg(unix)]
    {
        let ret = unsafe { libc::kill(pid as i32, libc::SIGTERM) };
        if ret == 0 {
            return Ok(());
        }
        let err = std::io::Error::last_os_error();
        return Err(CompuxError::PermissionDenied(format!(
            "SIGTERM to {name} (pid {pid}) failed: {err}"
        )));
    }

    #[cfg(target_os = "windows")]
    {
        type Handle = *mut core::ffi::c_void;

        unsafe extern "system" {
            fn OpenProcess(dwdesiredaccess: u32, binherithandle: i32, dwprocessid: u32) -> Handle;
            fn CloseHandle(hobject: Handle) -> i32;
            fn TerminateProcess(hprocess: Handle, uexitcode: u32) -> i32;
        }

        const PROCESS_TERMINATE: u32 = 0x0001;

        unsafe {
            let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
            if handle.is_null() {
                return Err(CompuxError::PermissionDenied(format!(
                    "OpenProcess for {name} (pid {pid}) failed"
                )));
            }
            let result = TerminateProcess(handle, 1);
            let _ = CloseHandle(handle);
            if result == 0 {
                let err = std::io::Error::last_os_error();
                return Err(CompuxError::PermissionDenied(format!(
                    "TerminateProcess for {name} (pid {pid}) failed: {err}"
                )));
            }
        }
        Ok(())
    }
}

pub fn kill_force(pid: u32) -> CompuxResult<()> {
    if is_protected(pid) {
        return Err(CompuxError::ProtectedProcess(format!(
            "refusing to force-kill protected pid {pid}"
        )));
    }
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, false);
    sys.process(Pid::from_u32(pid))
        .ok_or_else(|| CompuxError::NotFound(format!("process pid {pid}")))?;

    #[cfg(unix)]
    {
        let name = sys
            .process(Pid::from_u32(pid))
            .map(|p| p.name().to_string_lossy().to_string())
            .unwrap_or_default();
        let ret = unsafe { libc::kill(pid as i32, libc::SIGKILL) };
        if ret == 0 {
            return Ok(());
        }
        let err = std::io::Error::last_os_error();
        return Err(CompuxError::PermissionDenied(format!(
            "SIGKILL to {name} (pid {pid}) failed: {err}"
        )));
    }

    #[cfg(target_os = "windows")]
    {
        kill(pid)
    }
}

pub fn kill_by_name(name: &str) -> CompuxResult<Vec<u32>> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, false);
    let pids: Vec<u32> = sys
        .processes()
        .iter()
        .filter(|(_, p)| p.name().to_string_lossy().eq_ignore_ascii_case(name))
        .map(|(pid, _)| pid.as_u32())
        .filter(|pid| !is_protected(*pid))
        .collect();
    let mut killed = Vec::new();
    for pid in pids {
        if kill(pid).is_ok() {
            killed.push(pid);
        }
    }
    Ok(killed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_protected_pid_0() {
        assert!(is_protected(0));
    }

    #[test]
    fn test_is_protected_pid_1() {
        assert!(is_protected(1));
    }

    #[test]
    fn test_is_protected_self() {
        assert!(is_protected(std::process::id()));
    }

    #[test]
    fn test_is_safe_to_kill_nonexistent() {
        assert!(is_safe_to_kill(9999999).is_err());
    }

    #[test]
    fn test_kill_protected_pid_0() {
        assert!(kill(0).is_err());
    }

    #[test]
    fn test_kill_force_protected_pid_1() {
        assert!(kill_force(1).is_err());
    }

    #[test]
    fn test_kill_nonexistent() {
        assert!(kill(9999999).is_err());
    }

    #[test]
    fn test_kill_by_name_nonexistent() {
        let killed = kill_by_name("nonexistent_process_xyz_12345").unwrap();
        assert!(killed.is_empty());
    }

    #[test]
    fn test_protected_process_error_display() {
        let err = CompuxError::ProtectedProcess("test".into());
        assert!(err.to_string().contains("protected process"));
    }

    #[test]
    fn test_current_pid_is_protected() {
        let pid = std::process::id();
        assert!(is_protected(pid));
        assert!(kill(pid).is_err());
    }

    #[test]
    fn test_kill_self_fails() {
        assert!(kill(std::process::id()).is_err());
    }

    #[test]
    fn test_kill_force_self_fails() {
        assert!(kill_force(std::process::id()).is_err());
    }
}
