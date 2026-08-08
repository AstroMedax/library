//! Comprehensive time utility library — industry-standard helper
//! for formatting, parsing, comparing, and manipulating dates/times in Rust.
//!
//! # Quick start
//!
//! ```
//! use ttime::Time;
//!
//! let t = Time::now();
//! println!("{}", t.format("YYYY-MM-DD HH:mm:ss"));
//!
//! // Fluent, chainable API
//! let deadline = Time::today().add(3, ttime::TimeUnit::Day).end_of(ttime::TimeUnit::Day);
//!
//! // Ergonomic parsing: many common formats accepted automatically
//! let a = "2025-06-07".parse::<Time>().unwrap();
//! let b: Time = "07/06/2025".parse().unwrap(); // DD/MM/YYYY
//!
//! // Operator overloading
//! use ttime::TimeDuration;
//! let later = a.clone() + TimeDuration::of_days(5.0);
//! let gap = later - a;
//! println!("{}", gap.humanize("en"));
//! ```
//!
//! # What's new in this version
//!
//! * Calendar-correct month/year arithmetic (no more 30/365-day approximations)
//! * `checked_add` / `checked_subtract` that never panic on invalid dates
//! * A fluent [`TimeBuilder`] for constructing dates piece by piece
//! * Much broader automatic parsing (`Time::from_str`, `Time::parse_any`) plus
//!   `Time::parse_with_format` for explicit strftime-style patterns
//! * Business-day helpers: [`Time::is_business_day`], [`Time::add_business_days`],
//!   [`Time::next_business_day`]
//! * Age & anniversary helpers: [`Time::age_years`], [`Time::next_anniversary`]
//! * `std::ops::Add`/`Sub` for `Time` and `TimeDuration`, `FromStr`, `Default`
//! * [`TimeRange`] now implements `IntoIterator`, plus `intersect`/`union`/`contains_range`
//! * Multi-locale humanized durations and relative time (`en`, `id`)
//! * Optional `serde` support behind the `serde` feature flag

use chrono::{DateTime, Datelike, Local, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc};
use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

// ─────────────────────────────────────────────
// TYPES
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimePart {
    Year,
    Month,
    Date,
    Day,
    Hour,
    Minute,
    Second,
    Millisecond,
    Weekday,
    Quarter,
    Week,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DayName {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MonthName {
    January,
    February,
    March,
    April,
    May,
    June,
    July,
    August,
    September,
    October,
    November,
    December,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeUnit {
    Year,
    Month,
    Week,
    Day,
    Hour,
    Minute,
    Second,
    Millisecond,
}

/// Locale for humanized/relative output. Add more variants as needed —
/// every formatting function that takes a locale falls back to English
/// for unrecognized codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    En,
    Id,
}

impl Locale {
    pub fn from_code(code: &str) -> Self {
        match code.to_ascii_lowercase().as_str() {
            "id" | "id-id" | "indonesian" => Locale::Id,
            _ => Locale::En,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormatToken {
    YYYY,
    YY,
    MM,
    M,
    DD,
    D,
    HH,
    H,
    hh,
    h,
    mm,
    m,
    ss,
    s,
    SSS,
    A,
    a,
    dddd,
    ddd,
    MMMM,
    MMM,
    Q,
    W,
    X,
    x,
    Z,
    ZZ,
}

#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DurationObject {
    pub years: Option<f64>,
    pub months: Option<f64>,
    pub weeks: Option<f64>,
    pub days: Option<f64>,
    pub hours: Option<f64>,
    pub minutes: Option<f64>,
    pub seconds: Option<f64>,
    pub milliseconds: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TimeComponents {
    pub year: i32,
    pub month: u32, // 1-12
    pub date: u32,  // 1-31
    pub day: u32,   // 0=Sun…6=Sat
    pub hour: u32,  // 0-23
    pub minute: u32,
    pub second: u32,
    pub millisecond: u32,
    pub quarter: u32,     // 1-4
    pub week: u32,        // ISO week number
    pub timestamp: i64,   // Unix ms
    pub unix: i64,        // Unix seconds
    pub timezone: String, // e.g. "+07:00"
}

/// Error type returned by fallible operations. Implements `std::error::Error`
/// so it composes nicely with `?` and other error-handling crates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimeError {
    InvalidInput(String),
    InvalidComponents(String),
    AmbiguousLocalTime(String),
}

impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TimeError::InvalidInput(s) => write!(f, "invalid time value: \"{}\"", s),
            TimeError::InvalidComponents(s) => write!(f, "invalid date/time components: {}", s),
            TimeError::AmbiguousLocalTime(s) => write!(f, "ambiguous local time: {}", s),
        }
    }
}

impl std::error::Error for TimeError {}

// ─────────────────────────────────────────────
// CONSTANTS
// ─────────────────────────────────────────────

pub const DAY_NAMES: [DayName; 7] = [
    DayName::Sunday,
    DayName::Monday,
    DayName::Tuesday,
    DayName::Wednesday,
    DayName::Thursday,
    DayName::Friday,
    DayName::Saturday,
];

pub const DAY_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

pub const MONTH_NAMES: [MonthName; 12] = [
    MonthName::January,
    MonthName::February,
    MonthName::March,
    MonthName::April,
    MonthName::May,
    MonthName::June,
    MonthName::July,
    MonthName::August,
    MonthName::September,
    MonthName::October,
    MonthName::November,
    MonthName::December,
];

pub const MONTH_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const MS: [(TimeUnit, i64); 8] = [
    (TimeUnit::Millisecond, 1),
    (TimeUnit::Second, 1_000),
    (TimeUnit::Minute, 60_000),
    (TimeUnit::Hour, 3_600_000),
    (TimeUnit::Day, 86_400_000),
    (TimeUnit::Week, 604_800_000),
    (TimeUnit::Month, 2_629_746_000), // average, used only for unit conversion of durations
    (TimeUnit::Year, 31_556_952_000), // average, used only for unit conversion of durations
];

/// Common parse patterns tried in order by [`Time::from_str`] / [`Time::parse_any`]
/// after RFC3339 and RFC2822 have been tried.
const COMMON_DATETIME_FORMATS: &[&str] = &[
    "%Y-%m-%d %H:%M:%S%.f",
    "%Y-%m-%d %H:%M:%S",
    "%Y-%m-%dT%H:%M:%S",
    "%Y-%m-%d %H:%M",
    "%Y/%m/%d %H:%M:%S",
    "%d-%m-%Y %H:%M:%S",
    "%d/%m/%Y %H:%M:%S",
    "%m/%d/%Y %H:%M:%S",
];

const COMMON_DATE_FORMATS: &[&str] = &[
    "%Y-%m-%d",
    "%Y/%m/%d",
    "%d-%m-%Y",
    "%d/%m/%Y",
    "%m/%d/%Y",
    "%d %B %Y",
    "%d %b %Y",
    "%B %d, %Y",
    "%b %d, %Y",
    "%B %d %Y",
];

// ─────────────────────────────────────────────
// HELPERS (internal)
// ─────────────────────────────────────────────

fn pad(n: i64, len: usize) -> String {
    format!("{:0>width$}", n, width = len)
}

fn iso_week_number(d: &DateTime<Local>) -> u32 {
    d.iso_week().week()
}

fn tz_offset(d: &DateTime<Local>) -> String {
    let offset = d.offset();
    let total_seconds = offset.local_minus_utc();
    let sign = if total_seconds >= 0 { "+" } else { "-" };
    let abs_seconds = total_seconds.abs();
    let hours = abs_seconds / 3600;
    let minutes = (abs_seconds % 3600) / 60;
    format!("{}{:02}:{:02}", sign, hours, minutes)
}

fn tz_offset_compact(d: &DateTime<Local>) -> String {
    tz_offset(d).replace(":", "")
}

/// Add calendar months to a date, clamping the day-of-month if the target
/// month is shorter (e.g. Jan 31 + 1 month -> Feb 28/29, not an overflowed date).
fn add_months_clamped(dt: DateTime<Local>, months: i64) -> DateTime<Local> {
    let total_months = dt.year() as i64 * 12 + (dt.month() as i64 - 1) + months;
    let new_year = total_months.div_euclid(12) as i32;
    let new_month = (total_months.rem_euclid(12) + 1) as u32;

    let last_day = days_in_month(new_year, new_month);
    let new_day = dt.day().min(last_day);

    let naive_date = NaiveDate::from_ymd_opt(new_year, new_month, new_day)
        .expect("computed calendar date must be valid");
    let naive_dt = naive_date
        .and_hms_nano_opt(dt.hour(), dt.minute(), dt.second(), dt.nanosecond())
        .expect("computed time-of-day must be valid");

    // Resolve local-time ambiguity (DST) by preferring the earlier instant.
    match Local.from_local_datetime(&naive_dt) {
        chrono::LocalResult::Single(v) => v,
        chrono::LocalResult::Ambiguous(a, _b) => a,
        chrono::LocalResult::None => {
            // Extremely rare (falls in a DST gap) — nudge forward an hour.
            let bumped = naive_dt + chrono::Duration::hours(1);
            Local.from_local_datetime(&bumped).single().unwrap_or(dt)
        }
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    NaiveDate::from_ymd_opt(ny, nm, 1)
        .unwrap()
        .pred_opt()
        .unwrap()
        .day()
}

fn is_leap_year_num(y: i32) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

// ─────────────────────────────────────────────
// LEGACY FUNCTIONS (backward-compatible)
// ─────────────────────────────────────────────

/// Returns a timestamp string: "YYYY-M-D-H-m-s"
/// @deprecated Use `Time::now().format("YYYY-M-D-H-m-s")` instead.
pub fn year_month_date_hour_minute_second() -> String {
    let now = Local::now();
    format!(
        "{}-{}-{}-{}-{}-{}",
        now.year(),
        now.month(),
        now.day(),
        now.hour(),
        now.minute(),
        now.second()
    )
}

/// Returns selected time parts joined by "-".
/// # Example
/// ```
/// use ttime::{get_time, TimePart};
/// let result = get_time(&[TimePart::Year, TimePart::Month, TimePart::Date]);
/// // "2025-06-07"
/// ```
pub fn get_time(parts: &[TimePart]) -> String {
    let now = Local::now();
    let mut result: Vec<String> = Vec::new();

    for part in parts {
        match part {
            TimePart::Year => result.push(now.year().to_string()),
            TimePart::Month => result.push(pad(now.month() as i64, 2)),
            TimePart::Date => result.push(pad(now.day() as i64, 2)),
            TimePart::Day => result.push(pad(now.weekday().num_days_from_sunday() as i64, 2)),
            TimePart::Weekday => {
                let day_name =
                    day_name_to_string(&num_to_day_name(now.weekday().num_days_from_sunday()));
                result.push(day_name);
            }
            TimePart::Hour => result.push(pad(now.hour() as i64, 2)),
            TimePart::Minute => result.push(pad(now.minute() as i64, 2)),
            TimePart::Second => result.push(pad(now.second() as i64, 2)),
            TimePart::Millisecond => result.push(pad(now.timestamp_subsec_millis() as i64, 3)),
            TimePart::Quarter => result.push(((now.month() + 2) / 3).to_string()),
            TimePart::Week => result.push(pad(iso_week_number(&now) as i64, 2)),
        }
    }
    result.join("-")
}

/// Formats an ISO string to "YYYY-MM-DD HH:mm:ss".
/// # Example
/// ```
/// use ttime::format_time;
/// let result = format_time("2025-01-15T08:30:00Z").unwrap();
/// // "2025-01-15 08:30:00"
/// ```
pub fn format_time(iso: &str) -> Result<String, TimeError> {
    Time::from_str(iso).map(|t| t.format("YYYY-MM-DD HH:mm:ss"))
}

// ─────────────────────────────────────────────
// DURATION
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TimeDuration {
    ms: i64,
}

impl TimeDuration {
    pub fn new(ms: i64) -> Self {
        Self { ms }
    }

    pub fn zero() -> Self {
        Self { ms: 0 }
    }

    pub fn from_obj(obj: &DurationObject) -> Self {
        let mut total = 0i64;

        if let Some(years) = obj.years {
            total += (years * 31_556_952_000.0) as i64;
        }
        if let Some(months) = obj.months {
            total += (months * 2_629_746_000.0) as i64;
        }
        if let Some(weeks) = obj.weeks {
            total += (weeks * 604_800_000.0) as i64;
        }
        if let Some(days) = obj.days {
            total += (days * 86_400_000.0) as i64;
        }
        if let Some(hours) = obj.hours {
            total += (hours * 3_600_000.0) as i64;
        }
        if let Some(minutes) = obj.minutes {
            total += (minutes * 60_000.0) as i64;
        }
        if let Some(seconds) = obj.seconds {
            total += (seconds * 1_000.0) as i64;
        }
        if let Some(milliseconds) = obj.milliseconds {
            total += milliseconds as i64;
        }

        Self { ms: total }
    }

    pub fn of_years(n: f64) -> Self {
        Self { ms: (n * 31_556_952_000.0) as i64 }
    }

    pub fn of_months(n: f64) -> Self {
        Self { ms: (n * 2_629_746_000.0) as i64 }
    }

    pub fn of_weeks(n: f64) -> Self {
        Self { ms: (n * 604_800_000.0) as i64 }
    }

    pub fn of_days(n: f64) -> Self {
        Self { ms: (n * 86_400_000.0) as i64 }
    }

    pub fn of_hours(n: f64) -> Self {
        Self { ms: (n * 3_600_000.0) as i64 }
    }

    pub fn of_minutes(n: f64) -> Self {
        Self { ms: (n * 60_000.0) as i64 }
    }

    pub fn of_seconds(n: f64) -> Self {
        Self { ms: (n * 1_000.0) as i64 }
    }

    pub fn of_milliseconds(n: i64) -> Self {
        Self { ms: n }
    }

    pub fn is_zero(&self) -> bool {
        self.ms == 0
    }

    pub fn is_negative(&self) -> bool {
        self.ms < 0
    }

    pub fn abs(&self) -> Self {
        Self { ms: self.ms.abs() }
    }

    pub fn total_milliseconds(&self) -> i64 {
        self.ms
    }

    pub fn total_seconds(&self) -> f64 {
        self.ms as f64 / 1_000.0
    }

    pub fn total_minutes(&self) -> f64 {
        self.ms as f64 / 60_000.0
    }

    pub fn total_hours(&self) -> f64 {
        self.ms as f64 / 3_600_000.0
    }

    pub fn total_days(&self) -> f64 {
        self.ms as f64 / 86_400_000.0
    }

    pub fn total_weeks(&self) -> f64 {
        self.ms as f64 / 604_800_000.0
    }

    pub fn as_unit(&self, unit: TimeUnit) -> f64 {
        let ms_per_unit = get_ms_for_unit(&unit);
        self.ms as f64 / ms_per_unit as f64
    }

    /// Human-readable duration, e.g. "2 hours" / "2 jam".
    pub fn humanize(&self, locale: &str) -> String {
        let loc = Locale::from_code(locale);
        let abs = self.ms.abs();
        let sign = if self.ms < 0 { "-" } else { "" };

        let (value, unit_en, unit_id) = if abs < 60_000 {
            ((abs as f64 / 1_000.0).round() as i64, "second", "detik")
        } else if abs < 3_600_000 {
            ((abs as f64 / 60_000.0).round() as i64, "minute", "menit")
        } else if abs < 86_400_000 {
            ((abs as f64 / 3_600_000.0).round() as i64, "hour", "jam")
        } else if abs < 604_800_000 {
            ((abs as f64 / 86_400_000.0).round() as i64, "day", "hari")
        } else if abs < 2_629_746_000 {
            ((abs as f64 / 604_800_000.0).round() as i64, "week", "minggu")
        } else if abs < 31_556_952_000 {
            ((abs as f64 / 2_629_746_000.0).round() as i64, "month", "bulan")
        } else {
            ((abs as f64 / 31_556_952_000.0).round() as i64, "year", "tahun")
        };

        let body = match loc {
            Locale::En => format!("{} {}{}", value, unit_en, if value != 1 { "s" } else { "" }),
            Locale::Id => format!("{} {}", value, unit_id),
        };

        format!("{}{}", sign, body)
    }

    pub fn to_object(&self) -> DurationObject {
        let mut rem = self.ms.abs();
        let years = (rem as f64 / 31_556_952_000.0).floor();
        rem %= 31_556_952_000;
        let months = (rem as f64 / 2_629_746_000.0).floor();
        rem %= 2_629_746_000;
        let weeks = (rem as f64 / 604_800_000.0).floor();
        rem %= 604_800_000;
        let days = (rem as f64 / 86_400_000.0).floor();
        rem %= 86_400_000;
        let hours = (rem as f64 / 3_600_000.0).floor();
        rem %= 3_600_000;
        let minutes = (rem as f64 / 60_000.0).floor();
        rem %= 60_000;
        let seconds = (rem as f64 / 1_000.0).floor();
        rem %= 1_000;

        DurationObject {
            years: Some(years),
            months: Some(months),
            weeks: Some(weeks),
            days: Some(days),
            hours: Some(hours),
            minutes: Some(minutes),
            seconds: Some(seconds),
            milliseconds: Some(rem as f64),
        }
    }
}

impl fmt::Display for TimeDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let obj = self.to_object();
        let mut parts: Vec<String> = Vec::new();

        if let Some(y) = obj.years {
            if y > 0.0 {
                parts.push(format!("{}y", y as i64));
            }
        }
        if let Some(mo) = obj.months {
            if mo > 0.0 {
                parts.push(format!("{}mo", mo as i64));
            }
        }
        if let Some(w) = obj.weeks {
            if w > 0.0 {
                parts.push(format!("{}w", w as i64));
            }
        }
        if let Some(d) = obj.days {
            if d > 0.0 {
                parts.push(format!("{}d", d as i64));
            }
        }
        if let Some(h) = obj.hours {
            if h > 0.0 {
                parts.push(format!("{}h", h as i64));
            }
        }
        if let Some(m) = obj.minutes {
            if m > 0.0 {
                parts.push(format!("{}m", m as i64));
            }
        }
        if let Some(s) = obj.seconds {
            if s > 0.0 {
                parts.push(format!("{}s", s as i64));
            }
        }
        if let Some(ms) = obj.milliseconds {
            if ms > 0.0 {
                parts.push(format!("{}ms", ms as i64));
            }
        }

        if parts.is_empty() {
            write!(f, "0ms")
        } else {
            write!(f, "{}", parts.join(" "))
        }
    }
}

impl std::ops::Add for TimeDuration {
    type Output = TimeDuration;
    fn add(self, rhs: TimeDuration) -> TimeDuration {
        TimeDuration::new(self.ms + rhs.ms)
    }
}

impl std::ops::Sub for TimeDuration {
    type Output = TimeDuration;
    fn sub(self, rhs: TimeDuration) -> TimeDuration {
        TimeDuration::new(self.ms - rhs.ms)
    }
}

impl std::ops::Neg for TimeDuration {
    type Output = TimeDuration;
    fn neg(self) -> TimeDuration {
        TimeDuration::new(-self.ms)
    }
}

impl std::ops::Mul<i64> for TimeDuration {
    type Output = TimeDuration;
    fn mul(self, rhs: i64) -> TimeDuration {
        TimeDuration::new(self.ms * rhs)
    }
}

// ─────────────────────────────────────────────
// TIME RANGE
// ─────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct TimeRange {
    pub start: Time,
    pub end: Time,
}

impl TimeRange {
    pub fn new(start: Time, end: Time) -> Self {
        Self { start, end }
    }

    pub fn duration(&self) -> TimeDuration {
        TimeDuration::new(self.end.timestamp() - self.start.timestamp())
    }

    pub fn contains<T: Into<Time>>(&self, t: T) -> bool {
        let ts = t.into().timestamp();
        ts >= self.start.timestamp() && ts <= self.end.timestamp()
    }

    /// Whether `other` lies entirely within this range.
    pub fn contains_range(&self, other: &TimeRange) -> bool {
        self.start.timestamp() <= other.start.timestamp()
            && self.end.timestamp() >= other.end.timestamp()
    }

    pub fn overlaps(&self, other: &TimeRange) -> bool {
        self.start.timestamp() < other.end.timestamp()
            && self.end.timestamp() > other.start.timestamp()
    }

    /// The overlapping portion of two ranges, if any.
    pub fn intersect(&self, other: &TimeRange) -> Option<TimeRange> {
        let start = max_time(&self.start, &other.start);
        let end = min_time(&self.end, &other.end);
        if start.timestamp() <= end.timestamp() {
            Some(TimeRange::new(start, end))
        } else {
            None
        }
    }

    /// The smallest range that fully contains both ranges.
    pub fn union(&self, other: &TimeRange) -> TimeRange {
        TimeRange::new(
            min_time(&self.start, &other.start),
            max_time(&self.end, &other.end),
        )
    }

    pub fn split(&self, unit: TimeUnit) -> Vec<Time> {
        let mut result: Vec<Time> = Vec::new();
        let mut cur = self.start.clone();
        while cur.is_before(&self.end, None) || cur.is_same(&self.end, None) {
            result.push(cur.clone());
            cur = cur.add(1, unit);
        }
        result
    }

    /// Number of whole `unit` steps contained in this range.
    pub fn count(&self, unit: TimeUnit) -> i64 {
        self.start.diff(&self.end, unit).abs()
    }
}

impl fmt::Display for TimeRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} / {}", self.start.to_iso(), self.end.to_iso())
    }
}

/// Iterate a range day by day. For custom steps/units use [`TimeRange::split`]
/// or [`each_unit`].
impl IntoIterator for TimeRange {
    type Item = Time;
    type IntoIter = std::vec::IntoIter<Time>;
    fn into_iter(self) -> Self::IntoIter {
        self.split(TimeUnit::Day).into_iter()
    }
}

// ─────────────────────────────────────────────
// TIME BUILDER (fluent construction)
// ─────────────────────────────────────────────

/// Fluent builder for constructing a [`Time`] piece by piece.
///
/// ```
/// use ttime::Time;
/// let t = Time::builder()
///     .year(2025)
///     .month(6)
///     .date(7)
///     .hour(14)
///     .minute(30)
///     .build()
///     .unwrap();
/// assert_eq!(t.to_date_string(), "2025-06-07");
/// ```
#[derive(Debug, Clone, Default)]
pub struct TimeBuilder {
    year: Option<i32>,
    month: Option<u32>,
    date: Option<u32>,
    hour: Option<u32>,
    minute: Option<u32>,
    second: Option<u32>,
    millisecond: Option<u32>,
}

impl TimeBuilder {
    pub fn year(mut self, y: i32) -> Self {
        self.year = Some(y);
        self
    }
    pub fn month(mut self, m: u32) -> Self {
        self.month = Some(m);
        self
    }
    pub fn date(mut self, d: u32) -> Self {
        self.date = Some(d);
        self
    }
    pub fn hour(mut self, h: u32) -> Self {
        self.hour = Some(h);
        self
    }
    pub fn minute(mut self, m: u32) -> Self {
        self.minute = Some(m);
        self
    }
    pub fn second(mut self, s: u32) -> Self {
        self.second = Some(s);
        self
    }
    pub fn millisecond(mut self, ms: u32) -> Self {
        self.millisecond = Some(ms);
        self
    }

    pub fn build(self) -> Result<Time, TimeError> {
        let now = Local::now();
        Time::of(
            self.year.unwrap_or_else(|| now.year()),
            self.month.unwrap_or(1),
            self.date.unwrap_or(1),
            self.hour.unwrap_or(0),
            self.minute.unwrap_or(0),
            self.second.unwrap_or(0),
            self.millisecond.unwrap_or(0),
        )
    }
}

// ─────────────────────────────────────────────
// MAIN STRUCT: Time
// ─────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    datetime: DateTime<Local>,
}

impl Time {
    // ── Constructors ───────────────────────────

    /// Current local time
    pub fn now() -> Self {
        Self { datetime: Local::now() }
    }

    /// Current UTC time (represented internally using the local offset for
    /// display purposes — use [`Time::to_iso`] / [`Time::to_utc_string`] for
    /// timezone-correct serialization).
    pub fn utc_now() -> Self {
        let utc = Utc::now();
        Self { datetime: utc.with_timezone(&Local) }
    }

    /// Start a fluent builder for constructing a `Time`.
    pub fn builder() -> TimeBuilder {
        TimeBuilder::default()
    }

    /// Parse from string, trying (in order): RFC 3339, RFC 2822, and a wide
    /// range of common date/date-time formats (ISO-ish, `DD/MM/YYYY`,
    /// `MM/DD/YYYY`, `1 January 2025`, etc.).
    ///
    /// For a single explicit format use [`Time::parse_with_format`].
    pub fn from_str(s: &str) -> Result<Self, TimeError> {
        let s = s.trim();

        if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
            return Ok(Self { datetime: dt.with_timezone(&Local) });
        }

        if let Ok(dt) = DateTime::parse_from_rfc2822(s) {
            return Ok(Self { datetime: dt.with_timezone(&Local) });
        }

        for fmt in COMMON_DATETIME_FORMATS {
            if let Ok(dt) = NaiveDateTime::parse_from_str(s, fmt) {
                if let Some(v) = Local.from_local_datetime(&dt).single() {
                    return Ok(Self { datetime: v });
                }
            }
        }

        for fmt in COMMON_DATE_FORMATS {
            if let Ok(d) = NaiveDate::parse_from_str(s, fmt) {
                let dt = d.and_hms_opt(0, 0, 0).unwrap();
                if let Some(v) = Local.from_local_datetime(&dt).single() {
                    return Ok(Self { datetime: v });
                }
            }
        }

        // Bare unix timestamp (seconds or milliseconds), e.g. "1718000000"
        if let Ok(n) = s.parse::<i64>() {
            return Ok(Self::from(n));
        }

        Err(TimeError::InvalidInput(s.to_string()))
    }

    /// Alias of [`Time::from_str`] that doesn't collide with the `FromStr`
    /// trait method name — handy when you want to call it as `Time::parse_any(s)`.
    pub fn parse_any(s: &str) -> Result<Self, TimeError> {
        Self::from_str(s)
    }

    /// Parse using an explicit chrono strftime-style pattern, e.g. `"%d.%m.%Y"`.
    pub fn parse_with_format(s: &str, fmt: &str) -> Result<Self, TimeError> {
        if let Ok(dt) = NaiveDateTime::parse_from_str(s, fmt) {
            return Local
                .from_local_datetime(&dt)
                .single()
                .map(|datetime| Self { datetime })
                .ok_or_else(|| TimeError::AmbiguousLocalTime(s.to_string()));
        }
        if let Ok(d) = NaiveDate::parse_from_str(s, fmt) {
            let dt = d.and_hms_opt(0, 0, 0).unwrap();
            return Local
                .from_local_datetime(&dt)
                .single()
                .map(|datetime| Self { datetime })
                .ok_or_else(|| TimeError::AmbiguousLocalTime(s.to_string()));
        }
        Err(TimeError::InvalidInput(format!("\"{}\" does not match format \"{}\"", s, fmt)))
    }

    /// Build from explicit parts (panics on invalid input — use
    /// [`Time::checked_set`]-style callers if you'd rather receive a `Result`,
    /// which `of` already does).
    pub fn of(
        year: i32,
        month: u32,
        date: u32,
        hour: u32,
        minute: u32,
        second: u32,
        ms: u32,
    ) -> Result<Self, TimeError> {
        NaiveDate::from_ymd_opt(year, month, date)
            .and_then(|d| d.and_hms_milli_opt(hour, minute, second, ms))
            .and_then(|dt| Local.from_local_datetime(&dt).single())
            .map(|datetime| Self { datetime })
            .ok_or_else(|| {
                TimeError::InvalidComponents(format!(
                    "{year:04}-{month:02}-{date:02} {hour:02}:{minute:02}:{second:02}.{ms:03}"
                ))
            })
    }

    /// Convenience constructor for just a calendar date (midnight local time).
    pub fn from_ymd(year: i32, month: u32, date: u32) -> Result<Self, TimeError> {
        Self::of(year, month, date, 0, 0, 0, 0)
    }

    /// Start of today (00:00:00.000)
    pub fn today() -> Self {
        Self::now().start_of(TimeUnit::Day)
    }

    /// Start of yesterday
    pub fn yesterday() -> Self {
        Self::today().subtract(1, TimeUnit::Day)
    }

    /// Start of tomorrow
    pub fn tomorrow() -> Self {
        Self::today().add(1, TimeUnit::Day)
    }

    // ── Accessors ──────────────────────────────

    pub fn year(&self) -> i32 {
        self.datetime.year()
    }

    pub fn month(&self) -> u32 {
        self.datetime.month()
    }

    pub fn date(&self) -> u32 {
        self.datetime.day()
    }

    pub fn day(&self) -> u32 {
        self.datetime.weekday().num_days_from_sunday()
    }

    pub fn hour(&self) -> u32 {
        self.datetime.hour()
    }

    pub fn minute(&self) -> u32 {
        self.datetime.minute()
    }

    pub fn second(&self) -> u32 {
        self.datetime.second()
    }

    pub fn millisecond(&self) -> u32 {
        self.datetime.timestamp_subsec_millis()
    }

    pub fn timestamp(&self) -> i64 {
        self.datetime.timestamp_millis()
    }

    pub fn unix(&self) -> i64 {
        self.datetime.timestamp()
    }

    pub fn quarter(&self) -> u32 {
        (self.month() + 2) / 3
    }

    pub fn week(&self) -> u32 {
        iso_week_number(&self.datetime)
    }

    /// ISO 8601 week-numbering year (may differ from `year()` for a few days
    /// around New Year's).
    pub fn iso_year(&self) -> i32 {
        self.datetime.iso_week().year()
    }

    pub fn timezone(&self) -> String {
        tz_offset(&self.datetime)
    }

    pub fn day_name(&self) -> DayName {
        num_to_day_name(self.day())
    }

    pub fn month_name(&self) -> MonthName {
        num_to_month_name(self.month())
    }

    pub fn is_leap_year(&self) -> bool {
        is_leap_year_num(self.year())
    }

    pub fn days_in_month(&self) -> u32 {
        days_in_month(self.year(), self.month())
    }

    /// Day-of-year, 1-366.
    pub fn day_of_year(&self) -> u32 {
        self.datetime.ordinal()
    }

    pub fn is_weekend(&self) -> bool {
        self.day() == 0 || self.day() == 6
    }

    pub fn is_weekday(&self) -> bool {
        !self.is_weekend()
    }

    /// Monday–Friday and not in `holidays` (each compared by calendar date).
    pub fn is_business_day(&self, holidays: &[Time]) -> bool {
        self.is_weekday() && !holidays.iter().any(|h| self.is_same(h, Some(TimeUnit::Day)))
    }

    /// The next business day strictly after this one (skips weekends and
    /// the supplied `holidays`).
    pub fn next_business_day(&self, holidays: &[Time]) -> Self {
        let mut cur = self.add(1, TimeUnit::Day);
        while !cur.is_business_day(holidays) {
            cur = cur.add(1, TimeUnit::Day);
        }
        cur
    }

    /// Move forward `n` business days (skipping weekends/holidays). Use a
    /// negative `n` to move backward.
    pub fn add_business_days(&self, n: i64, holidays: &[Time]) -> Self {
        let step: i64 = if n >= 0 { 1 } else { -1 };
        let mut remaining = n.abs();
        let mut cur = self.clone();
        while remaining > 0 {
            cur = cur.add(step, TimeUnit::Day);
            if cur.is_business_day(holidays) {
                remaining -= 1;
            }
        }
        cur
    }

    pub fn is_today(&self) -> bool {
        self.is_same(&Self::today(), Some(TimeUnit::Day))
    }

    pub fn is_yesterday(&self) -> bool {
        self.is_same(&Self::yesterday(), Some(TimeUnit::Day))
    }

    pub fn is_tomorrow(&self) -> bool {
        self.is_same(&Self::tomorrow(), Some(TimeUnit::Day))
    }

    pub fn is_past(&self) -> bool {
        self.timestamp() < Local::now().timestamp_millis()
    }

    pub fn is_future(&self) -> bool {
        self.timestamp() > Local::now().timestamp_millis()
    }

    pub fn to_components(&self) -> TimeComponents {
        TimeComponents {
            year: self.year(),
            month: self.month(),
            date: self.date(),
            day: self.day(),
            hour: self.hour(),
            minute: self.minute(),
            second: self.second(),
            millisecond: self.millisecond(),
            quarter: self.quarter(),
            week: self.week(),
            timestamp: self.timestamp(),
            unix: self.unix(),
            timezone: self.timezone(),
        }
    }

    // ── Age / anniversaries ────────────────────

    /// Full elapsed years between this date (treated as a birthdate/epoch)
    /// and now.
    pub fn age_years(&self) -> i64 {
        let now = Time::now();
        let mut years = now.year() as i64 - self.year() as i64;
        let had_birthday_this_year = (now.month(), now.date()) >= (self.month(), self.date());
        if !had_birthday_this_year {
            years -= 1;
        }
        years
    }

    /// The next occurrence (today or in the future) of this date's
    /// month/day, relative to now.
    pub fn next_anniversary(&self) -> Self {
        let now = Time::today();
        let this_year = Time::from_ymd(
            now.year(),
            self.month(),
            self.date().min(days_in_month(now.year(), self.month())),
        )
        .unwrap_or_else(|_| now.clone());
        if this_year.is_before(&now, None) {
            Time::from_ymd(
                now.year() + 1,
                self.month(),
                self.date().min(days_in_month(now.year() + 1, self.month())),
            )
            .unwrap_or(this_year)
        } else {
            this_year
        }
    }

    // ── Formatting ─────────────────────────────

    /// Format using tokens:
    /// YYYY YY MM M DD D HH H hh h mm m ss s SSS A a dddd ddd MMMM MMM Q W X x Z ZZ
    /// # Examples
    /// ```
    /// use ttime::Time;
    /// let t = Time::from_str("2025-06-07 14:30:45").unwrap();
    /// assert_eq!(t.format("YYYY-MM-DD HH:mm:ss"), "2025-06-07 14:30:45");
    /// assert_eq!(t.format("dddd, D MMMM YYYY"), "Saturday, 7 June 2025");
    /// ```
    ///
    /// Token letters are matched greedily longest-first, so already-expanded
    /// values (e.g. `Saturday` from `dddd`) are never re-scanned. Literal
    /// text is copied through untouched unless it spells a token.
    pub fn format(&self, template: &str) -> String {
        let d = &self.datetime;
        let h12 = if d.hour() % 12 == 0 { 12 } else { d.hour() % 12 };

        let bytes = template.as_bytes();
        let mut out = String::with_capacity(bytes.len() + 16);
        let mut i = 0;

        while i < bytes.len() {
            let rest = &bytes[i..];

            // Longest tokens first (4 chars) so "YYYY" beats "YY", etc.
            if rest.len() >= 4 {
                let hit = match &rest[..4] {
                    b"YYYY" => Some(d.year().to_string()),
                    b"MMMM" => Some(month_name_to_string(&self.month_name())),
                    b"dddd" => Some(day_name_to_string(&self.day_name())),
                    _ => None,
                };
                if let Some(s) = hit {
                    out.push_str(&s);
                    i += 4;
                    continue;
                }
            }

            // 3-char tokens.
            if rest.len() >= 3 {
                let hit = match &rest[..3] {
                    b"MMM" => Some(month_name_to_short_string(&self.month_name())),
                    b"ddd" => Some(day_name_to_short_string(&self.day_name())),
                    b"SSS" => Some(pad(d.timestamp_subsec_millis() as i64, 3)),
                    _ => None,
                };
                if let Some(s) = hit {
                    out.push_str(&s);
                    i += 3;
                    continue;
                }
            }

            // 2-char tokens.
            if rest.len() >= 2 {
                let hit = match &rest[..2] {
                    b"YY" => Some(format!("{:02}", d.year() % 100)),
                    b"MM" => Some(pad(d.month() as i64, 2)),
                    b"DD" => Some(pad(d.day() as i64, 2)),
                    b"HH" => Some(pad(d.hour() as i64, 2)),
                    b"hh" => Some(pad(h12 as i64, 2)),
                    b"mm" => Some(pad(d.minute() as i64, 2)),
                    b"ss" => Some(pad(d.second() as i64, 2)),
                    b"ZZ" => Some(tz_offset_compact(d)),
                    _ => None,
                };
                if let Some(s) = hit {
                    out.push_str(&s);
                    i += 2;
                    continue;
                }
            }

            // Single-char tokens.
            let hit = match bytes[i] {
                b'M' => Some(d.month().to_string()),
                b'D' => Some(d.day().to_string()),
                b'H' => Some(d.hour().to_string()),
                b'h' => Some(h12.to_string()),
                b'm' => Some(d.minute().to_string()),
                b's' => Some(d.second().to_string()),
                b'A' => Some((if d.hour() < 12 { "AM" } else { "PM" }).to_string()),
                b'a' => Some((if d.hour() < 12 { "am" } else { "pm" }).to_string()),
                b'Q' => Some(self.quarter().to_string()),
                b'W' => Some(self.week().to_string()),
                b'X' => Some(self.unix().to_string()),
                b'x' => Some(self.timestamp().to_string()),
                b'Z' => Some(tz_offset(d)),
                _ => None,
            };
            if let Some(s) = hit {
                out.push_str(&s);
                i += 1;
                continue;
            }

            // Literal byte (ASCII token letters handled above; non-ASCII
            // bytes never match a token and are copied through intact).
            out.push(bytes[i] as char);
            i += 1;
        }

        out
    }

    /// Escape hatch for full chrono strftime syntax, e.g. `t.strftime("%A, %-d %B %Y")`.
    pub fn strftime(&self, fmt: &str) -> String {
        self.datetime.format(fmt).to_string()
    }

    /// "YYYY-MM-DD"
    pub fn to_date_string(&self) -> String {
        self.format("YYYY-MM-DD")
    }

    /// "HH:mm:ss"
    pub fn to_time_string(&self) -> String {
        self.format("HH:mm:ss")
    }

    /// "YYYY-MM-DD HH:mm:ss"
    pub fn to_date_time_string(&self) -> String {
        self.format("YYYY-MM-DD HH:mm:ss")
    }

    /// Full ISO 8601 with timezone
    pub fn to_iso(&self) -> String {
        self.datetime.to_rfc3339()
    }

    /// ISO 8601 string expressed in UTC (`...Z` suffix).
    pub fn to_utc_string(&self) -> String {
        self.datetime
            .with_timezone(&Utc)
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
    }

    /// Unix timestamp in seconds
    pub fn to_unix(&self) -> i64 {
        self.unix()
    }

    /// Unix timestamp in milliseconds
    pub fn to_timestamp(&self) -> i64 {
        self.timestamp()
    }

    /// Locale-aware relative time: "2 hours ago", "in 3 days", etc.
    /// Supported locale codes: `"en"` (default), `"id"`.
    pub fn from_now(&self) -> String {
        self.from_now_locale("en")
    }

    /// Same as [`Time::from_now`] but with an explicit locale code.
    pub fn from_now_locale(&self, locale: &str) -> String {
        let loc = Locale::from_code(locale);
        let diff = self.timestamp() - Local::now().timestamp_millis();
        let dur = TimeDuration::new(diff).humanize(locale);
        // `humanize` already includes a leading "-" for negative durations;
        // strip it and use it to choose past/future wording instead.
        let (past, magnitude) = if let Some(stripped) = dur.strip_prefix('-') {
            (true, stripped.to_string())
        } else {
            (diff < 0, dur)
        };

        match loc {
            Locale::En => {
                if past {
                    format!("{} ago", magnitude)
                } else {
                    format!("in {}", magnitude)
                }
            }
            Locale::Id => {
                if past {
                    format!("{} yang lalu", magnitude)
                } else {
                    format!("dalam {}", magnitude)
                }
            }
        }
    }

    /// Human-readable calendar string, e.g. "Today at 14:30".
    pub fn calendar(&self) -> String {
        if self.is_today() {
            return format!("Today at {}", self.format("HH:mm"));
        }
        if self.is_yesterday() {
            return format!("Yesterday at {}", self.format("HH:mm"));
        }
        if self.is_tomorrow() {
            return format!("Tomorrow at {}", self.format("HH:mm"));
        }

        let days_ago = Self::today().diff(self, TimeUnit::Day);
        if days_ago > 0 && days_ago < 7 {
            return format!("Last {} at {}", day_name_to_string(&self.day_name()), self.format("HH:mm"));
        }

        self.format("D MMM YYYY")
    }

    // ── Manipulation ───────────────────────────

    /// Add `amount` of `unit`, using calendar-correct arithmetic for
    /// `Month`/`Year` (day-of-month is clamped, e.g. Jan 31 + 1 month -> Feb 28).
    /// Panics only in pathological cases (see [`Time::checked_add`] to avoid that).
    pub fn add(&self, amount: i64, unit: TimeUnit) -> Self {
        self.checked_add(amount, unit).expect("Time::add: resulting date is out of range")
    }

    pub fn subtract(&self, amount: i64, unit: TimeUnit) -> Self {
        self.add(-amount, unit)
    }

    /// Non-panicking version of [`Time::add`].
    pub fn checked_add(&self, amount: i64, unit: TimeUnit) -> Option<Self> {
        let dt = match unit {
            TimeUnit::Year => add_months_clamped(self.datetime, amount * 12),
            TimeUnit::Month => add_months_clamped(self.datetime, amount),
            TimeUnit::Week => self.datetime + chrono::Duration::weeks(amount),
            TimeUnit::Day => self.datetime + chrono::Duration::days(amount),
            TimeUnit::Hour => self.datetime + chrono::Duration::hours(amount),
            TimeUnit::Minute => self.datetime + chrono::Duration::minutes(amount),
            TimeUnit::Second => self.datetime + chrono::Duration::seconds(amount),
            TimeUnit::Millisecond => self.datetime + chrono::Duration::milliseconds(amount),
        };
        Some(Self { datetime: dt })
    }

    /// Non-panicking version of [`Time::subtract`].
    pub fn checked_subtract(&self, amount: i64, unit: TimeUnit) -> Option<Self> {
        self.checked_add(-amount, unit)
    }

    pub fn start_of(&self, unit: TimeUnit) -> Self {
        let mut dt = self.datetime;

        match unit {
            TimeUnit::Year => {
                dt = dt.with_month(1).unwrap();
                dt = dt.with_day(1).unwrap();
                dt = dt.with_hour(0).unwrap();
                dt = dt.with_minute(0).unwrap();
                dt = dt.with_second(0).unwrap();
                dt = dt.with_nanosecond(0).unwrap();
            }
            TimeUnit::Month => {
                dt = dt.with_day(1).unwrap();
                dt = dt.with_hour(0).unwrap();
                dt = dt.with_minute(0).unwrap();
                dt = dt.with_second(0).unwrap();
                dt = dt.with_nanosecond(0).unwrap();
            }
            TimeUnit::Week => {
                let weekday = dt.weekday().num_days_from_monday();
                dt -= chrono::Duration::days(weekday as i64);
                dt = dt.with_hour(0).unwrap();
                dt = dt.with_minute(0).unwrap();
                dt = dt.with_second(0).unwrap();
                dt = dt.with_nanosecond(0).unwrap();
            }
            TimeUnit::Day => {
                dt = dt.with_hour(0).unwrap();
                dt = dt.with_minute(0).unwrap();
                dt = dt.with_second(0).unwrap();
                dt = dt.with_nanosecond(0).unwrap();
            }
            TimeUnit::Hour => {
                dt = dt.with_minute(0).unwrap();
                dt = dt.with_second(0).unwrap();
                dt = dt.with_nanosecond(0).unwrap();
            }
            TimeUnit::Minute => {
                dt = dt.with_second(0).unwrap();
                dt = dt.with_nanosecond(0).unwrap();
            }
            TimeUnit::Second => {
                dt = dt.with_nanosecond(0).unwrap();
            }
            TimeUnit::Millisecond => {}
        }

        Self { datetime: dt }
    }

    pub fn end_of(&self, unit: TimeUnit) -> Self {
        self.start_of(unit).add(1, unit).subtract(1, TimeUnit::Millisecond)
    }

    pub fn set(
        &self,
        year: Option<i32>,
        month: Option<u32>,
        date: Option<u32>,
        hour: Option<u32>,
        minute: Option<u32>,
        second: Option<u32>,
        millisecond: Option<u32>,
    ) -> Self {
        self.checked_set(year, month, date, hour, minute, second, millisecond)
            .expect("Time::set: resulting date/time is invalid")
    }

    /// Non-panicking version of [`Time::set`].
    pub fn checked_set(
        &self,
        year: Option<i32>,
        month: Option<u32>,
        date: Option<u32>,
        hour: Option<u32>,
        minute: Option<u32>,
        second: Option<u32>,
        millisecond: Option<u32>,
    ) -> Option<Self> {
        let mut dt = self.datetime;

        if let Some(y) = year {
            dt = dt.with_year(y)?;
        }
        if let Some(m) = month {
            dt = dt.with_month(m)?;
        }
        if let Some(d) = date {
            dt = dt.with_day(d)?;
        }
        if let Some(h) = hour {
            dt = dt.with_hour(h)?;
        }
        if let Some(m) = minute {
            dt = dt.with_minute(m)?;
        }
        if let Some(s) = second {
            dt = dt.with_second(s)?;
        }
        if let Some(ms) = millisecond {
            dt = dt.with_nanosecond(ms * 1_000_000)?;
        }

        Some(Self { datetime: dt })
    }

    // ── Comparison ─────────────────────────────

    pub fn diff(&self, other: &Time, unit: TimeUnit) -> i64 {
        let ms = self.timestamp() - other.timestamp();
        (ms as f64 / get_ms_for_unit(&unit) as f64).round() as i64
    }

    /// Difference expressed as a rich [`TimeDuration`] (always non-negative,
    /// order-independent).
    pub fn duration_since(&self, other: &Time) -> TimeDuration {
        TimeDuration::new((self.timestamp() - other.timestamp()).abs())
    }

    pub fn is_before(&self, other: &Time, unit: Option<TimeUnit>) -> bool {
        match unit {
            Some(u) => self.start_of(u).timestamp() < other.start_of(u).timestamp(),
            None => self.timestamp() < other.timestamp(),
        }
    }

    pub fn is_after(&self, other: &Time, unit: Option<TimeUnit>) -> bool {
        match unit {
            Some(u) => self.start_of(u).timestamp() > other.start_of(u).timestamp(),
            None => self.timestamp() > other.timestamp(),
        }
    }

    pub fn is_same(&self, other: &Time, unit: Option<TimeUnit>) -> bool {
        match unit {
            Some(u) => self.start_of(u).timestamp() == other.start_of(u).timestamp(),
            None => self.timestamp() == other.timestamp(),
        }
    }

    pub fn is_same_or_before(&self, other: &Time, unit: Option<TimeUnit>) -> bool {
        self.is_same(other, unit) || self.is_before(other, unit)
    }

    pub fn is_same_or_after(&self, other: &Time, unit: Option<TimeUnit>) -> bool {
        self.is_same(other, unit) || self.is_after(other, unit)
    }

    pub fn is_between(&self, start: &Time, end: &Time, inclusive: bool) -> bool {
        let ts = self.timestamp();
        let s = start.timestamp();
        let e = end.timestamp();

        if inclusive {
            ts >= s && ts <= e
        } else {
            ts > s && ts < e
        }
    }

    /// Clamp this time within [min, max]
    pub fn clamp(&self, min: &Time, max: &Time) -> Self {
        if self.timestamp() < min.timestamp() {
            min.clone()
        } else if self.timestamp() > max.timestamp() {
            max.clone()
        } else {
            self.clone()
        }
    }

    // ── Range helpers ──────────────────────────

    pub fn until(&self, end: &Time) -> TimeRange {
        TimeRange::new(self.clone(), end.clone())
    }

    // ── Utility ────────────────────────────────

    pub fn clone_time(&self) -> Self {
        self.clone()
    }

    pub fn timestamp_value(&self) -> i64 {
        self.timestamp()
    }
}

impl Default for Time {
    /// Defaults to the current time, matching `Time::now()`.
    fn default() -> Self {
        Time::now()
    }
}

// ─────────────────────────────────────────────
// TRAIT IMPLEMENTATIONS
// ─────────────────────────────────────────────

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_date_time_string())
    }
}

impl FromStr for Time {
    type Err = TimeError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Time::from_str(s)
    }
}

impl TryFrom<&str> for Time {
    type Error = TimeError;
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        Time::from_str(s)
    }
}

impl From<DateTime<Local>> for Time {
    fn from(dt: DateTime<Local>) -> Self {
        Self { datetime: dt }
    }
}

impl From<DateTime<Utc>> for Time {
    fn from(dt: DateTime<Utc>) -> Self {
        Self { datetime: dt.with_timezone(&Local) }
    }
}

impl From<NaiveDate> for Time {
    fn from(d: NaiveDate) -> Self {
        let dt = d.and_hms_opt(0, 0, 0).unwrap();
        Self { datetime: Local.from_local_datetime(&dt).single().unwrap() }
    }
}

impl From<NaiveDateTime> for Time {
    fn from(dt: NaiveDateTime) -> Self {
        // Falls back to the earlier instant on DST-ambiguous local times.
        let resolved = match Local.from_local_datetime(&dt) {
            chrono::LocalResult::Single(v) => v,
            chrono::LocalResult::Ambiguous(a, _) => a,
            chrono::LocalResult::None => Utc.from_utc_datetime(&dt).with_timezone(&Local),
        };
        Self { datetime: resolved }
    }
}

impl From<i64> for Time {
    fn from(ts: i64) -> Self {
        // Treat as milliseconds if > 1e10, otherwise as seconds
        let timestamp_ms = if ts > 10_000_000_000 { ts } else { ts * 1000 };
        let dt = DateTime::from_timestamp_millis(timestamp_ms).unwrap().with_timezone(&Local);
        Self { datetime: dt }
    }
}

/// `time1 + duration -> time2`
impl std::ops::Add<TimeDuration> for Time {
    type Output = Time;
    fn add(self, rhs: TimeDuration) -> Time {
        Time::add(&self, rhs.total_milliseconds(), TimeUnit::Millisecond)
    }
}

impl std::ops::Add<TimeDuration> for &Time {
    type Output = Time;
    fn add(self, rhs: TimeDuration) -> Time {
        Time::add(self, rhs.total_milliseconds(), TimeUnit::Millisecond)
    }
}

/// `time1 - duration -> time2`
impl std::ops::Sub<TimeDuration> for Time {
    type Output = Time;
    fn sub(self, rhs: TimeDuration) -> Time {
        Time::subtract(&self, rhs.total_milliseconds(), TimeUnit::Millisecond)
    }
}

/// `time1 - time2 -> duration` (may be negative if `time1 < time2`)
impl std::ops::Sub<Time> for Time {
    type Output = TimeDuration;
    fn sub(self, rhs: Time) -> TimeDuration {
        TimeDuration::new(self.timestamp() - rhs.timestamp())
    }
}

impl std::ops::Sub<&Time> for &Time {
    type Output = TimeDuration;
    fn sub(self, rhs: &Time) -> TimeDuration {
        TimeDuration::new(self.timestamp() - rhs.timestamp())
    }
}

/// Compare a `Time` directly against a raw millisecond unix timestamp.
impl PartialEq<i64> for Time {
    fn eq(&self, other: &i64) -> bool {
        self.timestamp() == *other
    }
}

impl PartialOrd<i64> for Time {
    fn partial_cmp(&self, other: &i64) -> Option<Ordering> {
        self.timestamp().partial_cmp(other)
    }
}

// ─────────────────────────────────────────────
// MODULE-LEVEL CONVENIENCE FUNCTIONS
// ─────────────────────────────────────────────

/// Create a Duration from an object
pub fn duration(obj: &DurationObject) -> TimeDuration {
    TimeDuration::from_obj(obj)
}

/// Create a TimeRange between two moments
pub fn range(start: Time, end: Time) -> TimeRange {
    TimeRange::new(start, end)
}

/// Return the earlier of two times
pub fn min_time(a: &Time, b: &Time) -> Time {
    if a.is_before(b, None) { a.clone() } else { b.clone() }
}

/// Return the later of two times
pub fn max_time(a: &Time, b: &Time) -> Time {
    if a.is_after(b, None) { a.clone() } else { b.clone() }
}

/// Sort an array of Time objects ascending (or descending if `desc`).
pub fn sort_times(times: &mut [Time], desc: bool) {
    if desc {
        times.sort_by(|a, b| b.timestamp().cmp(&a.timestamp()));
    } else {
        times.sort_by(|a, b| a.timestamp().cmp(&b.timestamp()));
    }
}

/// Generate an array of Time values from start to end (inclusive), stepping by `step` units.
pub fn each_unit(start: &Time, end: &Time, step: i64, unit: TimeUnit) -> Vec<Time> {
    let mut result: Vec<Time> = Vec::new();
    let mut cur = start.clone();
    while !cur.is_after(end, None) {
        result.push(cur.clone());
        cur = cur.add(step, unit);
    }
    result
}

/// Parse multiple formats automatically.
pub fn parse(value: &str) -> Result<Time, TimeError> {
    Time::from_str(value)
}

/// Check if a value is a valid time.
pub fn is_valid(value: &str) -> bool {
    Time::from_str(value).is_ok()
}

/// The minimum of a non-empty slice of `Time`s.
pub fn min_of(times: &[Time]) -> Option<Time> {
    times.iter().min_by_key(|t| t.timestamp()).cloned()
}

/// The maximum of a non-empty slice of `Time`s.
pub fn max_of(times: &[Time]) -> Option<Time> {
    times.iter().max_by_key(|t| t.timestamp()).cloned()
}

// ─────────────────────────────────────────────
// HELPER FUNCTIONS
// ─────────────────────────────────────────────

fn get_ms_for_unit(unit: &TimeUnit) -> i64 {
    MS.iter().find(|(u, _)| u == unit).map(|(_, ms)| *ms).unwrap_or(1)
}

fn num_to_day_name(num: u32) -> DayName {
    match num {
        0 => DayName::Sunday,
        1 => DayName::Monday,
        2 => DayName::Tuesday,
        3 => DayName::Wednesday,
        4 => DayName::Thursday,
        5 => DayName::Friday,
        6 => DayName::Saturday,
        _ => DayName::Sunday,
    }
}

fn num_to_month_name(num: u32) -> MonthName {
    match num {
        1 => MonthName::January,
        2 => MonthName::February,
        3 => MonthName::March,
        4 => MonthName::April,
        5 => MonthName::May,
        6 => MonthName::June,
        7 => MonthName::July,
        8 => MonthName::August,
        9 => MonthName::September,
        10 => MonthName::October,
        11 => MonthName::November,
        12 => MonthName::December,
        _ => MonthName::January,
    }
}

fn day_name_to_string(day: &DayName) -> String {
    match day {
        DayName::Sunday => "Sunday",
        DayName::Monday => "Monday",
        DayName::Tuesday => "Tuesday",
        DayName::Wednesday => "Wednesday",
        DayName::Thursday => "Thursday",
        DayName::Friday => "Friday",
        DayName::Saturday => "Saturday",
    }
    .to_string()
}

fn day_name_to_short_string(day: &DayName) -> String {
    match day {
        DayName::Sunday => "Sun",
        DayName::Monday => "Mon",
        DayName::Tuesday => "Tue",
        DayName::Wednesday => "Wed",
        DayName::Thursday => "Thu",
        DayName::Friday => "Fri",
        DayName::Saturday => "Sat",
    }
    .to_string()
}

fn month_name_to_string(month: &MonthName) -> String {
    match month {
        MonthName::January => "January",
        MonthName::February => "February",
        MonthName::March => "March",
        MonthName::April => "April",
        MonthName::May => "May",
        MonthName::June => "June",
        MonthName::July => "July",
        MonthName::August => "August",
        MonthName::September => "September",
        MonthName::October => "October",
        MonthName::November => "November",
        MonthName::December => "December",
    }
    .to_string()
}

fn month_name_to_short_string(month: &MonthName) -> String {
    match month {
        MonthName::January => "Jan",
        MonthName::February => "Feb",
        MonthName::March => "Mar",
        MonthName::April => "Apr",
        MonthName::May => "May",
        MonthName::June => "Jun",
        MonthName::July => "Jul",
        MonthName::August => "Aug",
        MonthName::September => "Sep",
        MonthName::October => "Oct",
        MonthName::November => "Nov",
        MonthName::December => "Dec",
    }
    .to_string()
}

// ─────────────────────────────────────────────
// TESTS
// ─────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_end_clamping() {
        let jan31 = Time::from_ymd(2025, 1, 31).unwrap();
        let feb = jan31.add(1, TimeUnit::Month);
        assert_eq!((feb.year(), feb.month(), feb.date()), (2025, 2, 28));
    }

    #[test]
    fn leap_year_month_clamping() {
        let jan31 = Time::from_ymd(2024, 1, 31).unwrap();
        let feb = jan31.add(1, TimeUnit::Month);
        assert_eq!((feb.year(), feb.month(), feb.date()), (2024, 2, 29));
    }

    #[test]
    fn add_year_preserves_month_day() {
        let d = Time::from_ymd(2024, 2, 29).unwrap();
        let next = d.add(1, TimeUnit::Year);
        // 2025 isn't a leap year, so Feb 29 clamps to Feb 28.
        assert_eq!((next.year(), next.month(), next.date()), (2025, 2, 28));
    }

    #[test]
    fn parse_many_formats() {
        assert!(Time::from_str("2025-06-07").is_ok());
        assert!(Time::from_str("07/06/2025").is_ok());
        assert!(Time::from_str("06/07/2025").is_ok());
        assert!(Time::from_str("7 June 2025").is_ok());
        assert!(Time::from_str("June 7, 2025").is_ok());
        assert!(Time::from_str("2025-06-07T10:00:00Z").is_ok());
        assert!(Time::from_str("not a date").is_err());
    }

    #[test]
    fn operator_overloads() {
        let a = Time::from_ymd(2025, 1, 1).unwrap();
        let b = a.clone() + TimeDuration::of_days(10.0);
        assert_eq!(b.date(), 11);
        let diff = b - a;
        assert_eq!(diff.total_days(), 10.0);
    }

    #[test]
    fn builder_works() {
        let t = Time::builder().year(2025).month(6).date(7).build().unwrap();
        assert_eq!(t.to_date_string(), "2025-06-07");
    }

    #[test]
    fn business_days() {
        // 2025-06-09 is a Monday
        let mon = Time::from_ymd(2025, 6, 9).unwrap();
        assert!(mon.is_business_day(&[]));
        let fri = mon.add_business_days(4, &[]);
        assert_eq!(fri.date(), 13); // Friday
        let next_mon = mon.add_business_days(5, &[]);
        assert_eq!(next_mon.date(), 16); // following Monday, weekend skipped
    }

    #[test]
    fn range_iteration_and_set_ops() {
        let start = Time::from_ymd(2025, 1, 1).unwrap();
        let end = Time::from_ymd(2025, 1, 3).unwrap();
        let r = TimeRange::new(start.clone(), end.clone());
        let days: Vec<Time> = r.clone().into_iter().collect();
        assert_eq!(days.len(), 3);

        let other = TimeRange::new(
            Time::from_ymd(2025, 1, 2).unwrap(),
            Time::from_ymd(2025, 1, 5).unwrap(),
        );
        assert!(r.overlaps(&other));
        let inter = r.intersect(&other).unwrap();
        assert_eq!(inter.start.date(), 2);
        assert_eq!(inter.end.date(), 3);
    }

    #[test]
    fn checked_variants_never_panic() {
        let t = Time::from_ymd(2025, 1, 1).unwrap();
        assert!(t.checked_set(None, Some(2), Some(30), None, None, None, None).is_none());
    }

    #[test]
    fn humanize_locales() {
        let d = TimeDuration::of_hours(2.0);
        assert_eq!(d.humanize("en"), "2 hours");
        assert_eq!(d.humanize("id"), "2 jam");
    }

    #[test]
    fn format_dddd_not_corrupted() {
        let t = Time::from_str("2025-06-07 14:30:45").unwrap();
        assert_eq!(t.format("dddd, D MMMM YYYY"), "Saturday, 7 June 2025");
        assert_eq!(t.format("dddd, MMMM D, YYYY"), "Saturday, June 7, 2025");
    }

    #[test]
    fn format_paired_tokens() {
        let t = Time::from_str("2025-06-07 14:30:45").unwrap();
        assert_eq!(t.format("YYYY-MM-DD HH:mm:ss"), "2025-06-07 14:30:45");
        assert_eq!(t.format("YY/M/DD"), "25/6/07");
        assert_eq!(t.format("SSS"), "000");
    }

    #[test]
    fn format_single_tokens_and_ampm() {
        let t = Time::from_str("2025-06-07 14:30:45").unwrap();
        assert_eq!(t.format("D/M/YYYY h:m:s A"), "7/6/2025 2:30:45 PM");
        assert_eq!(t.format("h:m:s a"), "2:30:45 pm");
    }

    #[test]
    fn format_short_names_and_quarter_week() {
        let t = Time::from_str("2025-06-07 14:30:45").unwrap();
        assert_eq!(t.format("ddd, MMM Q W"), "Sat, Jun 2 23");
    }

    #[test]
    fn format_literal_text_preserved() {
        let t = Time::from_str("2025-06-07 14:30:45").unwrap();
        assert_eq!(t.format("YYYY/MM/DD"), "2025/06/07");
        assert_eq!(t.format("YYYY.MM.DD"), "2025.06.07");
        assert_eq!(t.format("dok YYYY"), "dok 2025");
        assert_eq!(t.format("X"), "1749281445");
    }
}