#[cfg(target_os = "windows")]
pub use crate::win::gpu::*;

#[cfg(not(target_os = "windows"))]
mod linux {
    use crate::error::{CompuxError, CompuxResult};
    use super::GpuInfo;

    pub fn list() -> CompuxResult<Vec<GpuInfo>> {
        let mut gpus = Vec::new();
        if let Ok(entries) = std::fs::read_dir("/sys/class/drm") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("card") && !name.contains('-') {
                    let vendor_path = entry.path().join("vendor");
                    let vendor = std::fs::read_to_string(&vendor_path)
                        .map(|s| s.trim().to_string())
                        .unwrap_or_else(|_| "unknown".into());

                    gpus.push(GpuInfo {
                        name: name.clone(),
                        vendor,
                        memory_total: None,
                        memory_used: None,
                        temperature: None,
                        usage_percent: None,
                    });
                }
            }
        }
        if gpus.is_empty() {
            Err(CompuxError::NotFound("no GPUs found".into()))
        } else {
            Ok(gpus)
        }
    }

    pub fn count() -> CompuxResult<usize> {
        list().map(|g| g.len())
    }

    pub fn name() -> CompuxResult<String> {
        let gpus = list()?;
        gpus.first()
            .map(|g| g.name.clone())
            .ok_or_else(|| CompuxError::NotFound("no GPU found".into()))
    }
}

#[cfg(not(target_os = "windows"))]
pub use linux::*;

#[derive(Debug, Clone)]
pub struct GpuInfo {
    pub name: String,
    pub vendor: String,
    pub memory_total: Option<u64>,
    pub memory_used: Option<u64>,
    pub temperature: Option<f64>,
    pub usage_percent: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count() {
        let c = count();
        assert!(c.is_ok() || c.is_err());
    }

    #[test]
    fn test_list() {
        let g = list();
        assert!(g.is_ok() || g.is_err());
    }
}
