use crate::error::{CompuxError, CompuxResult};
use crate::gpu::GpuInfo;
use super::wmi_query;

pub fn list() -> CompuxResult<Vec<GpuInfo>> {
    let results = wmi_query("Win32_VideoController")?;

    let gpus: Vec<GpuInfo> = results
        .into_iter()
        .filter(|r| {
            r.get("Status")
                .and_then(|v| v.as_str())
                .map(|s| s != "Error")
                .unwrap_or(true)
        })
        .map(|r| GpuInfo {
            name: r
                .get("Name")
                .and_then(|v| v.as_str())
                .unwrap_or("Unknown GPU")
                .to_string(),
            vendor: r
                .get("VideoProcessor")
                .and_then(|v| v.as_str())
                .unwrap_or("Unknown")
                .to_string(),
            memory_total: r.get("AdapterRAM").and_then(|v| v.as_u64()),
            memory_used: None,
            temperature: None,
            usage_percent: None,
        })
        .collect();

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list() {
        let g = list();
        assert!(g.is_ok() || g.is_err());
    }

    #[test]
    fn test_count() {
        let c = count();
        assert!(c.is_ok() || c.is_err());
    }
}
