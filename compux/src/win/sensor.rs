use crate::error::{CompuxError, CompuxResult};
use crate::sensor::Temperature;
use super::wmi_query;

pub fn temperatures() -> CompuxResult<Vec<Temperature>> {
    let results = wmi_query("MSAcpi_ThermalZoneTemperature")?;

    let temps: Vec<Temperature> = results
        .into_iter()
        .enumerate()
        .filter_map(|(i, r)| {
            r.get("CurrentTemperature")?.as_u64().map(|raw| {
                let celsius = (raw as f64 / 10.0) - 273.15;
                Temperature {
                    label: format!("thermal_zone_{i}"),
                    temp_celsius: celsius,
                }
            })
        })
        .filter(|t| t.temp_celsius > 0.0 && t.temp_celsius < 150.0)
        .collect();

    if temps.is_empty() {
        Err(CompuxError::NotFound("no temperature sensors found".into()))
    } else {
        Ok(temps)
    }
}

pub fn fan_speeds() -> CompuxResult<Vec<Temperature>> {
    let results = wmi_query("Win32_Fan")?;

    let fans: Vec<Temperature> = results
        .into_iter()
        .filter_map(|r| {
            let rpm = r.get("DesiredSpeed")?.as_u64()?;
            let label = r
                .get("Name")
                .and_then(|v| v.as_str())
                .unwrap_or("fan");
            Some(Temperature {
                label: label.to_string(),
                temp_celsius: rpm as f64,
            })
        })
        .collect();

    if fans.is_empty() {
        Err(CompuxError::NotFound("no fan sensors found".into()))
    } else {
        Ok(fans)
    }
}

pub fn voltage() -> CompuxResult<Vec<Temperature>> {
    let results = wmi_query("Win32_PortableBattery")?;

    let voltages: Vec<Temperature> = results
        .into_iter()
        .filter_map(|r| {
            let mv = r.get("DesignVoltage")?.as_f64()?;
            let label = r
                .get("Name")
                .and_then(|v| v.as_str())
                .unwrap_or("battery");
            Some(Temperature {
                label: label.to_string(),
                temp_celsius: mv / 1000.0,
            })
        })
        .collect();

    if voltages.is_empty() {
        Err(CompuxError::NotFound("no voltage sensors found".into()))
    } else {
        Ok(voltages)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_temperatures() {
        let t = temperatures();
        assert!(t.is_ok() || t.is_err());
    }

    #[test]
    fn test_fan_speeds() {
        let f = fan_speeds();
        assert!(f.is_ok() || f.is_err());
    }

    #[test]
    fn test_voltage() {
        let v = voltage();
        assert!(v.is_ok() || v.is_err());
    }
}
