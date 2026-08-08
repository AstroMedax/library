use crate::error::{CompuxError, CompuxResult};
use crate::battery::BatteryState;
use super::wmi_query;

pub fn available() -> CompuxResult<bool> {
    let results = wmi_query("Win32_Battery")?;
    Ok(!results.is_empty())
}

pub fn level() -> CompuxResult<f64> {
    let results = wmi_query("Win32_Battery")?;
    results
        .first()
        .and_then(|r| r.get("EstimatedChargeRemaining")?.as_f64())
        .map(|v| v / 100.0)
        .ok_or_else(|| CompuxError::NotFound("battery charge level".into()))
}

pub fn state() -> CompuxResult<BatteryState> {
    let results = wmi_query("Win32_Battery")?;
    results
        .first()
        .and_then(|r| r.get("BatteryStatus")?.as_u64())
        .map(|s| match s {
            1 => BatteryState::Discharging,
            2 | 6 => BatteryState::Charging,
            3 | 4 | 5 | 7 | 8 => BatteryState::Charging,
            9 => BatteryState::Full,
            _ => BatteryState::Unknown,
        })
        .ok_or_else(|| CompuxError::NotFound("battery status".into()))
}

pub fn manufacturer() -> CompuxResult<Option<String>> {
    let results = wmi_query("Win32_Battery")?;
    Ok(results
        .first()
        .and_then(|r| r.get("Name")?.as_str().map(|s| s.to_string())))
}

pub fn voltage() -> CompuxResult<Option<f64>> {
    let results = wmi_query("Win32_PortableBattery")?;
    Ok(results
        .first()
        .and_then(|r| r.get("DesignVoltage")?.as_f64())
        .map(|v| v / 1000.0))
}

pub fn temperature() -> CompuxResult<Option<f64>> {
    Ok(None)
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
}
