pub mod battery;
pub mod gpu;
pub mod sensor;

use std::process::Command;

use crate::error::{CompuxError, CompuxResult};

pub fn wmi_query(class: &str) -> CompuxResult<Vec<serde_json::Value>> {
    let ps_script = format!("Get-CimInstance {class} | ConvertTo-Json -Compress");
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &ps_script])
        .output()
        .map_err(|e| CompuxError::Io(format!("PowerShell execution failed: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(CompuxError::Io(format!(
            "PowerShell query failed for {class}: {stderr}"
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let trimmed = stdout.trim();

    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let parsed: serde_json::Value = serde_json::from_str(trimmed)
        .map_err(|e| CompuxError::Parse(format!("JSON parse failed for {class}: {e}")))?;

    match parsed {
        serde_json::Value::Array(arr) => Ok(arr),
        serde_json::Value::Object(_) => Ok(vec![parsed]),
        _ => Ok(Vec::new()),
    }
}
