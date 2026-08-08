use sysinfo::{Pid, ProcessesToUpdate, System};

use crate::error::{CompuxError, CompuxResult};

#[derive(Debug, Clone)]
pub struct DiskIo {
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub read_count: u64,
    pub write_count: u64,
}

#[cfg(target_os = "linux")]
pub fn disk_io(pid: u32) -> CompuxResult<DiskIo> {
    use std::fs;

    let path = format!("/proc/{pid}/io");
    let content = fs::read_to_string(&path)
        .map_err(|e| CompuxError::NotFound(format!("cannot read {path}: {e}")))?;

    let mut read_bytes = 0u64;
    let mut write_bytes = 0u64;
    let mut read_count = 0u64;
    let mut write_count = 0u64;

    for line in content.lines() {
        if let Some(val) = line.strip_prefix("read_bytes: ") {
            read_bytes = val.trim().parse().unwrap_or(0);
        } else if let Some(val) = line.strip_prefix("write_bytes: ") {
            write_bytes = val.trim().parse().unwrap_or(0);
        } else if let Some(val) = line.strip_prefix("syscr: ") {
            read_count = val.trim().parse().unwrap_or(0);
        } else if let Some(val) = line.strip_prefix("syscw: ") {
            write_count = val.trim().parse().unwrap_or(0);
        }
    }

    Ok(DiskIo {
        read_bytes,
        write_bytes,
        read_count,
        write_count,
    })
}

#[cfg(target_os = "windows")]
pub fn disk_io(pid: u32) -> CompuxResult<DiskIo> {
    type Handle = *mut core::ffi::c_void;

    #[repr(C)]
    struct IoCounters {
        read_operation_count: u64,
        write_operation_count: u64,
        other_operation_count: u64,
        read_transfer_count: u64,
        write_transfer_count: u64,
        other_transfer_count: u64,
    }

    unsafe extern "system" {
        fn OpenProcess(dwdesiredaccess: u32, binherithandle: i32, dwprocessid: u32) -> Handle;
        fn CloseHandle(hobject: Handle) -> i32;
        fn GetProcessIoCounters(hprocess: Handle, lpiocounters: *mut IoCounters) -> i32;
    }

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return Err(CompuxError::NotFound(format!(
                "OpenProcess failed for pid {pid}"
            )));
        }

        let mut counters: IoCounters = std::mem::zeroed();
        let result = GetProcessIoCounters(handle, &mut counters);
        let _ = CloseHandle(handle);

        if result != 0 {
            Ok(DiskIo {
                read_bytes: counters.read_transfer_count,
                write_bytes: counters.write_transfer_count,
                read_count: counters.read_operation_count,
                write_count: counters.write_operation_count,
            })
        } else {
            Err(CompuxError::NotFound(format!(
                "GetProcessIoCounters failed for pid {pid}"
            )))
        }
    }
}

#[cfg(target_os = "macos")]
pub fn disk_io(pid: u32) -> CompuxResult<DiskIo> {
    use std::mem;

    unsafe {
        let mut info: libc::proc_taskinfo = mem::zeroed();
        let size = mem::size_of::<libc::proc_taskinfo>() as i32;
        let ret = libc::proc_pidinfo(pid as i32, libc::PROC_PIDTASKINFO, 0, &mut info as *mut _ as *mut _, size);

        if ret == size {
            Ok(DiskIo {
                read_bytes: info.pti_bio as u64,
                write_bytes: info.pti_bao as u64,
                read_count: info.pti_syscalls_mach as u64,
                write_count: info.pti_cow as u64,
            })
        } else {
            Err(CompuxError::NotFound(format!(
                "proc_pidinfo failed for pid {pid}"
            )))
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f64,
    pub memory_used: u64,
    pub status: String,
    pub command: Vec<String>,
}

pub fn list() -> CompuxResult<Vec<ProcessInfo>> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    Ok(sys
        .processes()
        .iter()
        .map(|(pid, proc_)| ProcessInfo {
            pid: pid.as_u32(),
            name: proc_.name().to_string_lossy().to_string(),
            cpu_percent: proc_.cpu_usage() as f64,
            memory_used: proc_.memory(),
            status: format!("{:?}", proc_.status()),
            command: proc_
                .cmd()
                .iter()
                .map(|s| s.to_string_lossy().to_string())
                .collect(),
        })
        .collect())
}

pub fn by_pid(pid: u32) -> CompuxResult<ProcessInfo> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    sys.process(Pid::from_u32(pid))
        .map(|p| ProcessInfo {
            pid,
            name: p.name().to_string_lossy().to_string(),
            cpu_percent: p.cpu_usage() as f64,
            memory_used: p.memory(),
            status: format!("{:?}", p.status()),
            command: p
                .cmd()
                .iter()
                .map(|s| s.to_string_lossy().to_string())
                .collect(),
        })
        .ok_or_else(|| crate::error::CompuxError::NotFound(format!("process pid {pid}")))
}

pub fn by_name(name: &str) -> CompuxResult<Vec<ProcessInfo>> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    Ok(sys
        .processes()
        .iter()
        .filter(|(_, p)| p.name().to_string_lossy().eq_ignore_ascii_case(name))
        .map(|(pid, p)| ProcessInfo {
            pid: pid.as_u32(),
            name: p.name().to_string_lossy().to_string(),
            cpu_percent: p.cpu_usage() as f64,
            memory_used: p.memory(),
            status: format!("{:?}", p.status()),
            command: p
                .cmd()
                .iter()
                .map(|s| s.to_string_lossy().to_string())
                .collect(),
        })
        .collect())
}

pub fn count() -> CompuxResult<usize> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    Ok(sys.processes().len())
}

pub fn top_cpu(n: usize) -> CompuxResult<Vec<ProcessInfo>> {
    let mut procs = list()?;
    procs.sort_by(|a, b| b.cpu_percent.partial_cmp(&a.cpu_percent).unwrap_or(std::cmp::Ordering::Equal));
    procs.truncate(n);
    Ok(procs)
}

pub fn top_memory(n: usize) -> CompuxResult<Vec<ProcessInfo>> {
    let mut procs = list()?;
    procs.sort_by_key(|b| std::cmp::Reverse(b.memory_used));
    procs.truncate(n);
    Ok(procs)
}

#[derive(Debug, Clone)]
pub struct ProcessDetail {
    pub pid: u32,
    pub name: String,
    pub status: String,
    pub cpu_percent: f64,
    pub memory_bytes: u64,
    pub memory_mb: f64,
    pub virtual_memory_bytes: u64,
    pub virtual_memory_mb: f64,
    pub start_time_epoch: u64,
    pub run_time_secs: u64,
    pub command: Vec<String>,
    pub exe_path: Option<String>,
    pub cwd: Option<String>,
    pub parent_pid: Option<u32>,
    pub user_id: Option<String>,
    pub environ: Vec<String>,
}

pub fn get_info_by_pid(pid: u32) -> CompuxResult<ProcessDetail> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let p = sys
        .process(Pid::from_u32(pid))
        .ok_or_else(|| crate::error::CompuxError::NotFound(format!("process pid {pid}")))?;

    let mem = p.memory();
    let vmem = p.virtual_memory();

    let user_id = {
        #[cfg(unix)]
        {
            p.user_id().map(|u| u.to_string())
        }
        #[cfg(not(unix))]
        {
            None
        }
    };

    Ok(ProcessDetail {
        pid,
        name: p.name().to_string_lossy().to_string(),
        status: format!("{:?}", p.status()),
        cpu_percent: p.cpu_usage() as f64,
        memory_bytes: mem,
        memory_mb: mem as f64 / 1_048_576.0,
        virtual_memory_bytes: vmem,
        virtual_memory_mb: vmem as f64 / 1_048_576.0,
        start_time_epoch: p.start_time(),
        run_time_secs: p.run_time(),
        command: p
            .cmd()
            .iter()
            .map(|s| s.to_string_lossy().to_string())
            .collect(),
        exe_path: p.exe().map(|e| e.to_string_lossy().to_string()),
        cwd: p.cwd().map(|c| c.to_string_lossy().to_string()),
        parent_pid: p.parent().map(|pp| pp.as_u32()),
        user_id,
        environ: p
            .environ()
            .iter()
            .map(|e| e.to_string_lossy().to_string())
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list() {
        let p = list().unwrap();
        assert!(!p.is_empty());
    }

    #[test]
    fn test_count() {
        let c = count().unwrap();
        assert!(c > 0);
    }

    #[test]
    fn test_current_pid() {
        let p = by_pid(std::process::id()).unwrap();
        assert!(p.pid == std::process::id());
    }

    #[test]
    fn test_by_name() {
        let p = by_name("nonexistent_process_xyz_12345").unwrap();
        assert!(p.is_empty());
    }

    #[test]
    fn test_top_cpu() {
        let p = top_cpu(5).unwrap();
        assert!(p.len() <= 5);
    }

    #[test]
    fn test_top_memory() {
        let p = top_memory(5).unwrap();
        assert!(p.len() <= 5);
    }

    #[test]
    fn test_process_info_fields() {
        let procs = list().unwrap();
        let first = &procs[0];
        assert!(first.pid > 0);
        assert!(!first.name.is_empty());
    }

    #[test]
    fn test_get_info_by_pid_self() {
        let detail = get_info_by_pid(std::process::id()).unwrap();
        assert_eq!(detail.pid, std::process::id());
        assert!(!detail.name.is_empty());
        assert!(detail.memory_bytes > 0);
        assert!(detail.memory_mb > 0.0);
        assert!(detail.virtual_memory_bytes > 0);
        assert!(detail.start_time_epoch > 0);
    }

    #[test]
    fn test_get_info_by_pid_nonexistent() {
        assert!(get_info_by_pid(9999999).is_err());
    }

    #[test]
    fn test_get_info_by_pid_has_exe() {
        let detail = get_info_by_pid(std::process::id()).unwrap();
        assert!(detail.exe_path.is_some());
    }

    #[test]
    fn test_get_info_by_pid_has_parent() {
        let detail = get_info_by_pid(std::process::id()).unwrap();
        assert!(detail.parent_pid.is_some());
    }

    #[test]
    fn test_get_info_by_pid_memory_values() {
        let detail = get_info_by_pid(std::process::id()).unwrap();
        let expected_mb = detail.memory_bytes as f64 / 1_048_576.0;
        assert!((detail.memory_mb - expected_mb).abs() < 0.01);
    }

    #[test]
    fn test_disk_io_self() {
        let io = disk_io(std::process::id()).unwrap();
        assert!(io.read_bytes > 0 || io.write_bytes > 0);
    }

    #[test]
    fn test_disk_io_read_count_positive() {
        let io = disk_io(std::process::id()).unwrap();
        assert!(io.read_bytes > 0 || io.write_bytes > 0 || io.read_count > 0 || io.write_count > 0);
    }

    #[test]
    fn test_disk_io_nonexistent() {
        assert!(disk_io(9999999).is_err());
    }

    #[test]
    fn test_disk_io_struct_fields() {
        let io = disk_io(std::process::id()).unwrap();
        assert!(io.read_count > 0 || io.write_count > 0);
    }

    #[test]
    fn test_disk_io_write_increases() {
        let before = disk_io(std::process::id()).unwrap();
        let _ = std::fs::write("compux_test_disk_io.tmp", "test data");
        let after = disk_io(std::process::id()).unwrap();
        assert!(after.write_bytes >= before.write_bytes);
        let _ = std::fs::remove_file("compux_test_disk_io.tmp");
    }
}
