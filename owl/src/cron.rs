use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
pub struct CronExpr {
    pub minute: Vec<u8>,
    pub hour: Vec<u8>,
    pub day_of_month: Vec<u8>,
    pub month: Vec<u8>,
    pub day_of_week: Vec<u8>,
}

impl CronExpr {
    pub fn parse(expr: &str) -> Result<Self, String> {
        let parts: Vec<&str> = expr.split_whitespace().collect();
        if parts.len() != 5 {
            return Err(format!(
                "expected 5 fields, got {}",
                parts.len()
            ));
        }

        Ok(Self {
            minute: parse_field(parts[0], 0, 59)?,
            hour: parse_field(parts[1], 0, 23)?,
            day_of_month: parse_field(parts[2], 1, 31)?,
            month: parse_field(parts[3], 1, 12)?,
            day_of_week: parse_field(parts[4], 0, 6)?,
        })
    }

    pub fn next_run_after(&self, after: Instant) -> Option<Instant> {
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_secs();

        let mut candidate = now_secs + 60;
        let limit = now_secs + 365 * 24 * 3600;

        while candidate < limit {
            let dt = chrono_like(candidate);
            if self.matches(&dt) {
                let offset = candidate - now_secs;
                return Some(after + Duration::from_secs(offset));
            }
            candidate += 60;
        }

        None
    }

    fn matches(&self, dt: &DateTime) -> bool {
        self.minute.contains(&dt.minute)
            && self.hour.contains(&dt.hour)
            && self.day_of_month.contains(&dt.day)
            && self.month.contains(&dt.month)
            && self.day_of_week.contains(&dt.dow)
    }
}

struct DateTime {
    minute: u8,
    hour: u8,
    day: u8,
    month: u8,
    dow: u8,
}

fn chrono_like(secs: u64) -> DateTime {
    let total_days = (secs / 86400) as i64;
    let time_of_day = secs % 86400;
    let minute = ((time_of_day % 3600) / 60) as u8;
    let hour = (time_of_day / 3600) as u8;

    let mut y = 1970i64;
    let mut remaining = total_days;
    loop {
        let days_in_year = if is_leap(y) { 366 } else { 365 };
        if remaining < days_in_year {
            break;
        }
        remaining -= days_in_year;
        y += 1;
    }

    let leap = is_leap(y);
    let days_in_month = [
        31,
        if leap { 29 } else { 28 },
        31, 30, 31, 30, 31, 31, 30, 31, 30, 31,
    ];

    let mut month = 1u8;
    let mut day = remaining as u8;
    for (i, &dim) in days_in_month.iter().enumerate() {
        if day < dim {
            month = (i + 1) as u8;
            day += 1;
            break;
        }
        day -= dim;
    }

    let dow = ((total_days + 4) % 7) as u8;

    DateTime {
        minute,
        hour,
        day,
        month,
        dow,
    }
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}

fn parse_field(field: &str, min: u8, max: u8) -> Result<Vec<u8>, String> {
    let mut values = Vec::new();

    for part in field.split(',') {
        if part == "*" {
            values.extend(min..=max);
        } else if let Some((start_s, end_s)) = part.split_once('-') {
            let start: u8 = start_s.parse().map_err(|_| format!("invalid: {}", start_s))?;
            let end: u8 = end_s.parse().map_err(|_| format!("invalid: {}", end_s))?;
            if start < min || end > max || start > end {
                return Err(format!("range {}-{} out of bounds {}-{}", start, end, min, max));
            }
            values.extend(start..=end);
        } else if let Some((val_s, step_s)) = part.split_once('/') {
            let step: u8 = step_s.parse().map_err(|_| format!("invalid step: {}", step_s))?;
            if step == 0 {
                return Err("step cannot be 0".into());
            }
            if val_s == "*" {
                let mut v = min;
                while v <= max {
                    values.push(v);
                    v += step;
                }
            } else {
                let start: u8 = val_s.parse().map_err(|_| format!("invalid: {}", val_s))?;
                let mut v = start;
                while v <= max {
                    values.push(v);
                    v += step;
                }
            }
        } else {
            let val: u8 = part.parse().map_err(|_| format!("invalid: {}", part))?;
            if val < min || val > max {
                return Err(format!("{} out of bounds {}-{}", val, min, max));
            }
            values.push(val);
        }
    }

    values.sort_unstable();
    values.dedup();
    Ok(values)
}
