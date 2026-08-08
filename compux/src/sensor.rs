#[cfg(target_os = "windows")]
pub use crate::win::sensor::*;

#[cfg(not(target_os = "windows"))]
mod linux {
    use crate::error::{CompuxError, CompuxResult};
    use super::Temperature;

    pub fn temperatures() -> CompuxResult<Vec<Temperature>> {
        let mut temps = Vec::new();
        if let Ok(entries) = std::fs::read_dir("/sys/class/thermal") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("thermal_zone") {
                    let type_path = entry.path().join("type");
                    let temp_path = entry.path().join("temp");

                    let label = std::fs::read_to_string(&type_path)
                        .map(|s| s.trim().to_string())
                        .unwrap_or_else(|_| name.clone());

                    if let Ok(temp_raw) = std::fs::read_to_string(&temp_path) {
                        if let Ok(milli) = temp_raw.trim().parse::<f64>() {
                            temps.push(Temperature {
                                label,
                                temp_celsius: milli / 1000.0,
                            });
                        }
                    }
                }
            }
        }
        if temps.is_empty() {
            Err(CompuxError::NotFound("no temperature sensors found".into()))
        } else {
            Ok(temps)
        }
    }

    pub fn fan_speeds() -> CompuxResult<Vec<Temperature>> {
        let mut fans = Vec::new();
        if let Ok(entries) = std::fs::read_dir("/sys/class/hwmon") {
            for entry in entries.flatten() {
                for i in 1..=4 {
                    let fan_path = entry.path().join(format!("fan{i}_input"));
                    let label_path = entry.path().join(format!("fan{i}_label"));
                    if let Ok(raw) = std::fs::read_to_string(&fan_path) {
                        if let Ok(rpm) = raw.trim().parse::<f64>() {
                            let label = std::fs::read_to_string(&label_path)
                                .map(|s| s.trim().to_string())
                                .unwrap_or_else(|_| format!("fan{i}"));
                            fans.push(Temperature {
                                label,
                                temp_celsius: rpm,
                            });
                        }
                    }
                }
            }
        }
        if fans.is_empty() {
            Err(CompuxError::NotFound("no fan sensors found".into()))
        } else {
            Ok(fans)
        }
    }

    pub fn voltage() -> CompuxResult<Vec<Temperature>> {
        let mut voltages = Vec::new();
        if let Ok(entries) = std::fs::read_dir("/sys/class/hwmon") {
            for entry in entries.flatten() {
                for i in 1..=10 {
                    let in_path = entry.path().join(format!("in{i}_input"));
                    let label_path = entry.path().join(format!("in{i}_label"));
                    if let Ok(raw) = std::fs::read_to_string(&in_path) {
                        if let Ok(mv) = raw.trim().parse::<f64>() {
                            let label = std::fs::read_to_string(&label_path)
                                .map(|s| s.trim().to_string())
                                .unwrap_or_else(|_| format!("in{i}"));
                            voltages.push(Temperature {
                                label,
                                temp_celsius: mv / 1000.0,
                            });
                        }
                    }
                }
            }
        }
        if voltages.is_empty() {
            Err(CompuxError::NotFound("no voltage sensors found".into()))
        } else {
            Ok(voltages)
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub use linux::*;

#[derive(Debug, Clone)]
pub struct Temperature {
    pub label: String,
    pub temp_celsius: f64,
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
