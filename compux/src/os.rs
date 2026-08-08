use sysinfo::System;

use crate::error::CompuxResult;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub enum OsType {
    Windows,
    Linux,
    Macos,
    Unknown,
}

impl std::fmt::Display for OsType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Windows => write!(f, "Windows"),
            Self::Linux => write!(f, "Linux"),
            Self::Macos => write!(f, "macOS"),
            Self::Unknown => write!(f, "Unknown"),
        }
    }
}

pub fn name() -> CompuxResult<String> {
    Ok(System::name().unwrap_or_else(|| "Unknown".into()))
}

pub fn version() -> CompuxResult<String> {
    Ok(System::os_version().unwrap_or_else(|| "Unknown".into()))
}

pub fn kernel_version() -> CompuxResult<String> {
    Ok(System::long_os_version().unwrap_or_else(|| "Unknown".into()))
}

pub fn architecture() -> CompuxResult<String> {
    Ok(std::env::consts::ARCH.to_string())
}

pub fn hostname() -> CompuxResult<String> {
    Ok(System::host_name().unwrap_or_else(|| "Unknown".into()))
}

pub fn os_type() -> OsType {
    match std::env::consts::OS {
        "windows" => OsType::Windows,
        "linux" => OsType::Linux,
        "macos" => OsType::Macos,
        _ => OsType::Unknown,
    }
}

pub fn distribution() -> CompuxResult<String> {
    #[cfg(target_os = "linux")]
    {
        if let Ok(content) = std::fs::read_to_string("/etc/os-release") {
            for line in content.lines() {
                if let Some(val) = line.strip_prefix("PRETTY_NAME=") {
                    return Ok(val.trim_matches('"').to_string());
                }
            }
        }
        return Ok(System::name().unwrap_or_else(|| "Unknown Linux".into()));
    }
    #[cfg(not(target_os = "linux"))]
    {
        name()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_name() {
        let n = name().unwrap();
        assert!(!n.is_empty());
    }

    #[test]
    fn test_os_type() {
        let t = os_type();
        assert!(matches!(t, OsType::Windows | OsType::Linux | OsType::Macos | OsType::Unknown));
    }

    #[test]
    fn test_architecture() {
        let a = architecture().unwrap();
        assert!(!a.is_empty());
    }

    #[test]
    fn test_hostname() {
        let h = hostname().unwrap();
        assert!(!h.is_empty());
    }

    #[test]
    fn test_os_type_display() {
        assert_eq!(OsType::Windows.to_string(), "Windows");
        assert_eq!(OsType::Linux.to_string(), "Linux");
        assert_eq!(OsType::Macos.to_string(), "macOS");
    }
}
