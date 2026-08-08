use sysinfo::System;

use crate::error::{CompuxError, CompuxResult};

pub fn model() -> CompuxResult<String> {
    let sys = System::new_all();
    Ok(sys.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or_default())
}

pub fn vendor() -> CompuxResult<String> {
    let sys = System::new_all();
    Ok(sys.cpus().first().map(|c| c.vendor_id().trim().to_string()).unwrap_or_default())
}

pub fn cores_physical() -> CompuxResult<u32> {
    Ok(System::physical_core_count().unwrap_or(0) as u32)
}

pub fn cores_logical() -> CompuxResult<u32> {
    let sys = System::new_all();
    Ok(sys.cpus().len() as u32)
}

pub fn frequency_current() -> CompuxResult<u64> {
    let sys = System::new_all();
    Ok(sys.cpus().first().map(|c| c.frequency()).unwrap_or(0))
}

pub fn frequency_max() -> CompuxResult<u64> {
    let sys = System::new_all();
    Ok(sys.cpus().first().map(|c| c.frequency()).unwrap_or(0))
}

pub fn frequency_min() -> CompuxResult<u64> {
    Ok(0)
}

pub fn usage() -> CompuxResult<f64> {
    let mut sys = System::new_all();
    sys.refresh_cpu_all();
    let cpus = sys.cpus();
    let total: f64 = cpus.iter().map(|c| c.cpu_usage() as f64).sum();
    let count = cpus.len() as f64;
    Ok(if count > 0.0 { total / count } else { 0.0 })
}

pub fn usage_per_core() -> CompuxResult<Vec<f64>> {
    let mut sys = System::new_all();
    sys.refresh_cpu_all();
    Ok(sys.cpus().iter().map(|c| c.cpu_usage() as f64).collect())
}

pub fn temperature() -> CompuxResult<f64> {
    Err(CompuxError::NotSupported(
        "use compux::sensor::temperatures() for CPU temperature".into(),
    ))
}

pub fn brand() -> CompuxResult<String> {
    let sys = System::new_all();
    Ok(sys.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or_default())
}

pub fn architecture() -> CompuxResult<String> {
    Ok(std::env::consts::ARCH.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model() {
        let m = model().unwrap();
        assert!(!m.is_empty());
    }

    #[test]
    fn test_cores_physical() {
        let c = cores_physical().unwrap();
        assert!(c > 0);
    }

    #[test]
    fn test_cores_logical() {
        let c = cores_logical().unwrap();
        assert!(c > 0);
    }

    #[test]
    fn test_frequency_current() {
        let f = frequency_current().unwrap();
        assert!(f > 0);
    }

    #[test]
    fn test_usage() {
        let u = usage().unwrap();
        assert!((0.0..=100.0).contains(&u));
    }

    #[test]
    fn test_usage_per_core() {
        let u = usage_per_core().unwrap();
        assert!(!u.is_empty());
        assert!(u.iter().all(|v| (0.0..=100.0).contains(v)));
    }

    #[test]
    fn test_architecture() {
        let a = architecture().unwrap();
        assert!(!a.is_empty());
    }

    #[test]
    fn test_brand() {
        let b = brand().unwrap();
        assert!(!b.is_empty());
    }

    #[test]
    fn test_vendor() {
        let v = vendor().unwrap();
        assert!(!v.is_empty());
    }

    #[test]
    fn test_temperature_not_supported() {
        assert!(temperature().is_err());
    }
}
