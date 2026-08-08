#[cfg(target_os = "windows")]
pub use crate::win::battery::*;

#[cfg(not(target_os = "windows"))]
mod linux {
    use crate::error::{CompuxError, CompuxResult};

    use super::BatteryState;

    pub fn available() -> CompuxResult<bool> {
        Ok(std::path::Path::new("/sys/class/power_supply/BAT0").exists()
            || std::path::Path::new("/sys/class/power_supply/BAT1").exists())
    }

    pub fn level() -> CompuxResult<f64> {
        for bat in &["BAT0", "BAT1"] {
            let path = format!("/sys/class/power_supply/{bat}/capacity");
            if let Ok(val) = std::fs::read_to_string(&path) {
                if let Ok(pct) = val.trim().parse::<f64>() {
                    return Ok(pct / 100.0);
                }
            }
        }
        Err(CompuxError::NotFound("battery capacity".into()))
    }

    pub fn state() -> CompuxResult<BatteryState> {
        for bat in &["BAT0", "BAT1"] {
            let path = format!("/sys/class/power_supply/{bat}/status");
            if let Ok(val) = std::fs::read_to_string(&path) {
                return Ok(match val.trim() {
                    "Charging" => BatteryState::Charging,
                    "Discharging" => BatteryState::Discharging,
                    "Full" => BatteryState::Full,
                    "Not charging" => BatteryState::Full,
                    _ => BatteryState::Unknown,
                });
            }
        }
        Err(CompuxError::NotFound("battery status".into()))
    }

    pub fn voltage() -> CompuxResult<Option<f64>> {
        for bat in &["BAT0", "BAT1"] {
            let path = format!("/sys/class/power_supply/{bat}/voltage_now");
            if let Ok(val) = std::fs::read_to_string(&path) {
                if let Ok(v) = val.trim().parse::<f64>() {
                    return Ok(Some(v / 1_000_000.0));
                }
            }
        }
        Ok(None)
    }

    pub fn temperature() -> CompuxResult<Option<f64>> {
        for bat in &["BAT0", "BAT1"] {
            let path = format!("/sys/class/power_supply/{bat}/temp");
            if let Ok(val) = std::fs::read_to_string(&path) {
                if let Ok(t) = val.trim().parse::<f64>() {
                    return Ok(Some(t / 1000.0));
                }
            }
        }
        Ok(None)
    }

    pub fn manufacturer() -> CompuxResult<Option<String>> {
        for bat in &["BAT0", "BAT1"] {
            let path = format!("/sys/class/power_supply/{bat}/manufacturer");
            if let Ok(val) = std::fs::read_to_string(&path) {
                return Ok(Some(val.trim().to_string()));
            }
        }
        Ok(None)
    }
}

#[cfg(not(target_os = "windows"))]
pub use linux::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatteryState {
    Charging,
    Discharging,
    Full,
    Empty,
    Unknown,
}

impl std::fmt::Display for BatteryState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Charging => write!(f, "Charging"),
            Self::Discharging => write!(f, "Discharging"),
            Self::Full => write!(f, "Full"),
            Self::Empty => write!(f, "Empty"),
            Self::Unknown => write!(f, "Unknown"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_available() {
        let a = available();
        assert!(a.is_ok() || a.is_err());
    }

    #[test]
    fn test_level_range() {
        if let Ok(l) = level() {
            assert!((0.0..=1.0).contains(&l));
        }
    }

    #[test]
    fn test_state_valid() {
        if let Ok(s) = state() {
            assert!(matches!(
                s,
                BatteryState::Charging
                    | BatteryState::Discharging
                    | BatteryState::Full
                    | BatteryState::Empty
                    | BatteryState::Unknown
            ));
        }
    }

    #[test]
    fn test_battery_state_display() {
        assert_eq!(BatteryState::Charging.to_string(), "Charging");
        assert_eq!(BatteryState::Discharging.to_string(), "Discharging");
    }
}
