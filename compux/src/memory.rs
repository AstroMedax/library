use sysinfo::System;

use crate::error::CompuxResult;

pub fn total() -> CompuxResult<u64> {
    let mut sys = System::new();
    sys.refresh_memory();
    Ok(sys.total_memory())
}

pub fn used() -> CompuxResult<u64> {
    let mut sys = System::new();
    sys.refresh_memory();
    Ok(sys.used_memory())
}

pub fn free() -> CompuxResult<u64> {
    let mut sys = System::new();
    sys.refresh_memory();
    Ok(sys.free_memory())
}

pub fn available() -> CompuxResult<u64> {
    let mut sys = System::new();
    sys.refresh_memory();
    Ok(sys.available_memory())
}

pub fn usage_percent() -> CompuxResult<f64> {
    let mut sys = System::new();
    sys.refresh_memory();
    let total = sys.total_memory();
    if total == 0 {
        return Ok(0.0);
    }
    Ok((sys.used_memory() as f64 / total as f64) * 100.0)
}

pub fn swap_total() -> CompuxResult<u64> {
    let mut sys = System::new();
    sys.refresh_memory();
    Ok(sys.total_swap())
}

pub fn swap_used() -> CompuxResult<u64> {
    let mut sys = System::new();
    sys.refresh_memory();
    Ok(sys.used_swap())
}

pub fn swap_free() -> CompuxResult<u64> {
    let mut sys = System::new();
    sys.refresh_memory();
    Ok(sys.free_swap())
}

pub fn swap_usage_percent() -> CompuxResult<f64> {
    let mut sys = System::new();
    sys.refresh_memory();
    let total = sys.total_swap();
    if total == 0 {
        return Ok(0.0);
    }
    Ok((sys.used_swap() as f64 / total as f64) * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_total() {
        let t = total().unwrap();
        assert!(t > 0);
    }

    #[test]
    fn test_used() {
        let u = used().unwrap();
        assert!(u > 0);
    }

    #[test]
    fn test_free() {
        let f = free().unwrap();
        assert!(f > 0);
    }

    #[test]
    fn test_available() {
        let a = available().unwrap();
        assert!(a > 0);
    }

    #[test]
    fn test_usage_percent() {
        let u = usage_percent().unwrap();
        assert!((0.0..=100.0).contains(&u));
    }

    #[test]
    fn test_swap_total() {
        let _s = swap_total().unwrap();
    }

    #[test]
    fn test_swap_usage_percent() {
        let u = swap_usage_percent().unwrap();
        assert!(u >= 0.0);
    }
}
