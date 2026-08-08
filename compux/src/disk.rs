use sysinfo::Disks;

use crate::error::CompuxResult;

#[derive(Debug, Clone)]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub total: u64,
    pub available: u64,
    pub is_removable: bool,
}

impl DiskInfo {
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.available)
    }

    pub fn usage_percent(&self) -> f64 {
        if self.total == 0 {
            return 0.0;
        }
        (self.used() as f64 / self.total as f64) * 100.0
    }
}

pub fn disks() -> CompuxResult<Vec<DiskInfo>> {
    let disks = Disks::new_with_refreshed_list();
    Ok(disks
        .iter()
        .map(|d| DiskInfo {
            name: d.name().to_string_lossy().to_string(),
            mount_point: d.mount_point().to_string_lossy().to_string(),
            file_system: d.file_system().to_string_lossy().to_string(),
            total: d.total_space(),
            available: d.available_space(),
            is_removable: d.is_removable(),
        })
        .collect())
}

pub fn total() -> CompuxResult<u64> {
    let disks = Disks::new_with_refreshed_list();
    Ok(disks.iter().map(|d| d.total_space()).sum())
}

pub fn used() -> CompuxResult<u64> {
    let disks = Disks::new_with_refreshed_list();
    Ok(disks
        .iter()
        .map(|d| d.total_space().saturating_sub(d.available_space()))
        .sum())
}

pub fn free() -> CompuxResult<u64> {
    let disks = Disks::new_with_refreshed_list();
    Ok(disks.iter().map(|d| d.available_space()).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disks() {
        let d = disks().unwrap();
        assert!(!d.is_empty());
    }

    #[test]
    fn test_disk_info_fields() {
        let d = disks().unwrap();
        let first = &d[0];
        assert!(!first.name.is_empty());
        assert!(!first.mount_point.is_empty());
        assert!(first.total > 0);
    }

    #[test]
    fn test_total() {
        let t = total().unwrap();
        assert!(t > 0);
    }

    #[test]
    fn test_used() {
        let _u = used().unwrap();
    }

    #[test]
    fn test_free() {
        let f = free().unwrap();
        assert!(f > 0);
    }

    #[test]
    fn test_disk_usage_percent() {
        let d = disks().unwrap();
        let first = &d[0];
        let pct = first.usage_percent();
        assert!((0.0..=100.0).contains(&pct));
    }
}
