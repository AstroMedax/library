# ttime

> **Version:** 0.2.0 | **Edition:** Rust 2021 | **Tests:** 15 unit + 5 doctest | **Dependency:** `chrono 0.4`

Rust time utility library — automatic parsing, formatting, comparing, and manipulating dates/times. All example outputs below are verified from running the actual code.

---

## Changelog

- **2026-08-09** — Fixed the `Time::format()` bug: sequential token replacement was replaced with a **single-pass greedy longest-match tokenizer**, so expanded values (e.g. `Saturday` from `dddd`) are never re-scanned and literal text is not corrupted. `format("dddd, D MMMM YYYY")` now truly produces `"Saturday, 7 June 2025"`. +5 regression unit tests (15 unit + 5 doctest).

---

## Table of Contents

1. [Quick Start](#1-quick-start)
2. [Parsing](#2-parsing)
3. [Formatting](#3-formatting)
4. [Construction](#4-construction)
5. [Component Accessors](#5-component-accessors)
6. [Arithmetic & Manipulation](#6-arithmetic--manipulation)
7. [TimeDuration](#7-timeduration)
8. [TimeRange](#8-timerange)
9. [Comparison](#9-comparison)
10. [Business Days & Age](#10-business-days--age)
11. [Relative & Humanize](#11-relative--humanize)
12. [Legacy Functions](#12-legacy-functions)
13. [Module-Level Functions](#13-module-level-functions)
14. [Traits & Conversions](#14-traits--conversions)
15. [TimeError](#15-timeerror)
16. [Known Limitations](#16-known-limitations)

---

## 1. Quick Start

```rust
use ttime::Time;

let t = Time::now();
println!("{}", t.format("YYYY-MM-DD HH:mm:ss")); // "2025-06-07 14:30:45"

// Fluent, chainable API
let deadline = Time::today().add(3, ttime::TimeUnit::Day).end_of(ttime::TimeUnit::Day);

// Ergonomic parsing: many common formats accepted automatically
let a = "2025-06-07".parse::<Time>().unwrap();
let b: Time = "07/06/2025".parse().unwrap(); // DD/MM/YYYY

// Operator overloading
use ttime::TimeDuration;
let later = a.clone() + TimeDuration::of_days(5.0);
let gap = later - a;
println!("{}", gap.humanize("en"));
```

Add to your `Cargo.toml`:

```toml
[dependencies]
ttime = { path = "library/ttime" }
```

---

## 2. Parsing

`Time::from_str` (via `FromStr`) tries automatically, in order: RFC 3339 → RFC 2822 → common date-time formats → common date formats → unix timestamp (seconds or milliseconds).

```rust
use ttime::Time;

println!("{:?}", Time::from_str("2025-06-07").unwrap().to_date_string());
// Output: "2025-06-07"

println!("{:?}", Time::from_str("07/06/2025").unwrap().to_date_string());
// Output: "2025-06-07"  (DD/MM/YYYY)

println!("{:?}", Time::from_str("7 June 2025").unwrap().to_date_string());
// Output: "2025-06-07"

println!("{:?}", Time::from_str("2025-06-07T10:00:00Z").unwrap().to_utc_string());
// Output: "2025-06-07T10:00:00Z"

println!("{}", ttime::is_valid("2025-06-07")); // Output: true
println!("{}", ttime::is_valid("not a date")); // Output: false
```

**Methods:**
- `Time::from_str(s)` / `Time::parse_any(s)` — parse many formats automatically.
- `Time::parse_with_format(s, fmt)` — explicit chrono strftime pattern (e.g. `"%d.%m.%Y"`), returns `Result`.
- `Time::from(1750000000i64)` — from unix seconds/milliseconds (heuristic: `> 1e10` treated as ms).

> Timezone note: input with a `Z`/offset suffix is converted to the machine's local timezone; bare date strings are interpreted as local time.

---

## 3. Formatting

`Time::format(template)` replaces tokens with their values. **Paired/multi-char tokens** are safe to use together:

```rust
use ttime::Time;

let t = Time::from_str("2025-06-07 14:30:45").unwrap();
println!("{}", t.format("YYYY-MM-DD HH:mm:ss")); // Output: 2025-06-07 14:30:45
println!("{}", t.format("dddd, D MMMM YYYY"));   // Output: Saturday, 7 June 2025
println!("{}", t.to_date_string());              // Output: 2025-06-07
println!("{}", t.to_time_string());              // Output: 14:30:45
println!("{}", t.to_date_time_string());         // Output: 2025-06-07 14:30:45
println!("{}", t.to_iso());                      // Output: 2025-06-07T14:30:45+07:00 (local)
println!("{}", t.to_utc_string());               // Output: 2025-06-07T07:30:45Z
```

**Token list:**

| Token | Meaning | Token | Meaning |
|-------|---------|-------|---------|
| `YYYY` / `YY` | Year (4 / 2 digit) | `hh` / `h` | 12-hour (2 / 1 digit) |
| `MM` / `M` | Month 1-12 (2 / 1 digit) | `mm` / `m` | Minute (2 / 1 digit) |
| `DD` / `D` | Day 1-31 (2 / 1 digit) | `ss` / `s` | Second (2 / 1 digit) |
| `HH` / `H` | Hour 0-23 (2 / 1 digit) | `SSS` | Millisecond (3 digit) |
| `A` / `a` | AM/PM (upper / lower) | `Z` / `ZZ` | TZ offset (`+07:00` / `+0700`) |
| `dddd` | Full weekday name | `ddd` | Short weekday name |
| `MMMM` | Full month name | `MMM` | Short month name |
| `Q` | Quarter 1-4 | `W` | ISO week number |
| `X` | Unix seconds | `x` | Unix milliseconds |

`Time::strftime(fmt)` — escape hatch to full chrono syntax, e.g. `t.strftime("%A, %-d %B %Y")`.

> ⚠️ **Tokens are format letters — recognized anywhere in the template**, including inside literal text. Tokens are matched **greedy longest-first** (so `YYYY` beats `YY`, `MMM` beats `MM`, etc.), and expanded values are never re-scanned. Example: `format("dddd, D MMMM YYYY")` → `"Saturday, 7 June 2025"` (correct). But a literal like `"at HH:mm"` will parse `a` as AM/PM → `"pmt 14:30"`. For templates with free text use `Time::strftime("%A, %-d %B %Y")`.

---

## 4. Construction

| Method | Description | Example |
|--------|-------------|---------|
| `Time::now()` | Current local time | `Time::now()` |
| `Time::utc_now()` | Current UTC time (local representation) | `Time::utc_now()` |
| `Time::today()` | Today at 00:00:00.000 | `Time::today()` |
| `Time::yesterday()` / `Time::tomorrow()` | Yesterday / tomorrow at 00:00 | — |
| `Time::from_ymd(y, m, d)` | Calendar date (midnight) | `from_ymd(2025, 6, 7)` |
| `Time::of(y, m, d, h, min, s, ms)` | Full components, `Result` | `of(2025, 6, 7, 14, 30, 45, 0)` |
| `Time::builder()` | Fluent builder | see below |
| `Time::default()` | Same as `now()` | — |

**TimeBuilder:**

```rust
use ttime::Time;
let t = Time::builder()
    .year(2025).month(6).date(7)
    .hour(14).minute(30)
    .build().unwrap();
println!("{}", t.to_date_time_string()); // Output: 2025-06-07 14:30:00
```

---

## 5. Component Accessors

```rust
use ttime::Time;
let t = Time::from_str("2025-06-07 14:30:45").unwrap();

println!("{}", t.year());          // Output: 2025
println!("{}", t.month());         // Output: 6
println!("{}", t.date());          // Output: 7
println!("{}", t.day());           // Output: 6   (0=Sun..6=Sat; 2025-06-07 is Saturday)
println!("{}", t.hour());          // Output: 14
println!("{}", t.quarter());       // Output: 2
println!("{}", t.week());          // Output: 23  (ISO week)
println!("{}", t.is_weekend());    // Output: true
println!("{}", t.is_weekday());    // Output: false
println!("{}", t.is_leap_year());  // Output: false
println!("{}", t.days_in_month()); // Output: 30
println!("{}", t.day_of_year());   // Output: 158
```

Others: `second()`, `millisecond()`, `timestamp()` (unix ms), `unix()` (unix s), `iso_year()`, `timezone()` (e.g. `"+07:00"`), `day_name()` → `DayName`, `month_name()` → `MonthName`, `day_of_year()`, `is_today()`, `is_yesterday()`, `is_tomorrow()`, `is_past()`, `is_future()`.

**TimeComponents** — snapshot of all components at once:

```rust
use ttime::Time;
let c = Time::from_str("2025-06-07 14:30:45").unwrap().to_components();
println!("{:?}", c.timezone); // Output: "+07:00"
```

Fields: `year`, `month`, `date`, `day`, `hour`, `minute`, `second`, `millisecond`, `quarter`, `week`, `timestamp`, `unix`, `timezone`.

---

## 6. Arithmetic & Manipulation

Month/year arithmetic is **calendar-correct**: the day is clamped to the last day of the target month (Jan 31 + 1 month → Feb 28/29).

```rust
use ttime::{Time, TimeUnit};

let jan31 = Time::from_ymd(2025, 1, 31).unwrap();
println!("{}", jan31.add(1, TimeUnit::Month).to_date_string());
// Output: 2025-02-28  (Feb 2025 has 28 days)

println!("{}", Time::from_ymd(2024, 1, 31).unwrap().add(1, TimeUnit::Month).to_date_string());
// Output: 2024-02-29  (2024 is a leap year)
```

| Method | Description |
|--------|-------------|
| `add(amount, unit)` / `subtract(amount, unit)` | Add/subtract, panics only in extreme cases |
| `checked_add` / `checked_subtract` | Non-panicking variants → `Option<Self>` |
| `start_of(unit)` / `end_of(unit)` | Start/end of unit (e.g. start of day, end of month) |
| `set(y, m, d, h, min, s, ms)` / `checked_set(...)` | Set individual components (`Option`), non-panicking |
| `until(end)` | Build a `TimeRange` from `self` to `end` |

`TimeUnit`: `Year`, `Month`, `Week`, `Day`, `Hour`, `Minute`, `Second`, `Millisecond`.

---

## 7. TimeDuration

Millisecond-based duration. **Declarative**: `of_*`; **aggregates**: `total_*` / `as_unit`; **humanized**: `humanize` (en/id).

```rust
use ttime::{TimeDuration, TimeUnit};

println!("{}", TimeDuration::of_hours(2.0).humanize("en"));  // Output: 2 hours
println!("{}", TimeDuration::of_hours(2.0).humanize("id"));  // Output: 2 jam
println!("{}", TimeDuration::of_seconds(3725.0));            // Output: 1h 2m 5s
println!("{}", TimeDuration::of_days(10.0).total_days());    // Output: 10
println!("{}", TimeDuration::of_days(1.0).as_unit(TimeUnit::Hour)); // Output: 24
```

**Methods:**
- Construction: `new(ms)`, `zero()`, `from_obj(&DurationObject)`, `of_years/of_months/of_weeks/of_days/of_hours/of_minutes/of_seconds/of_milliseconds`.
- Query: `is_zero()`, `is_negative()`, `abs()`, `to_object()` → `DurationObject` (all fields `Option<f64>`).
- Aggregates: `total_milliseconds/seconds/minutes/hours/days/weeks`, `as_unit(unit)`.
- `humanize(locale)` — `"en"` → `"2 hours"`, `"id"` → `"2 jam"` (automatic plural).
- Operators: `+`, `-`, unary negate (`Neg`), `* i64`; `Display` → `"1h 2m 5s"` / `"0ms"`.

---

## 8. TimeRange

A range between two `Time`s — iterable, intersectable, unionable.

```rust
use ttime::{Time, TimeRange};

let start = Time::from_ymd(2025, 1, 1).unwrap();
let end   = Time::from_ymd(2025, 1, 3).unwrap();
let r = TimeRange::new(start, end);

for day in r.clone() {                    // IntoIterator, per day
    println!("{}", day.to_date_string()); // 2025-01-01, 2025-01-02, 2025-01-03
}

println!("{}", r.duration().humanize("en")); // Output: 2 days
let other = TimeRange::new(
    Time::from_ymd(2025, 1, 2).unwrap(),
    Time::from_ymd(2025, 1, 5).unwrap(),
);
println!("{}", r.overlaps(&other));        // Output: true
let inter = r.intersect(&other).unwrap();
println!("{} .. {}", inter.start.to_date_string(), inter.end.to_date_string());
// Output: 2025-01-02 .. 2025-01-03
```

**Methods:** `new(start, end)`, `duration()`, `contains<T: Into<Time>>`, `contains_range`, `overlaps`, `intersect` → `Option`, `union`, `split(unit)` → `Vec<Time>`, `count(unit)`. `IntoIterator` (per day); `Display` → `"start / end"` (RFC 3339).

---

## 9. Comparison

```rust
use ttime::{Time, TimeUnit};

let a = Time::from_ymd(2025, 1, 1).unwrap();
let b = Time::from_ymd(2025, 1, 11).unwrap();

println!("{}", a.is_before(&b, None));              // Output: true
println!("{}", b.diff(&a, TimeUnit::Day));          // Output: 10
println!("{}", a.is_same(&b, None));                // Output: false
println!("{}", b.clamp(&a, &Time::from_ymd(2025, 1, 5).unwrap()).to_date_string());
// Output: 2025-01-05
```

**Methods:** `diff(other, unit)` (rounded), `duration_since(other)` (absolute), `is_before/is_after/is_same(other, unit: Option<TimeUnit>)`, `is_same_or_before/is_same_or_after`, `is_between(start, end, inclusive)`, `clamp(min, max)`.

`Time` also compares directly against `i64` (unix ms): `t == 1_749_281_445_000`, `t > 1_700_000_000_000`.

---

## 10. Business Days & Age

```rust
use ttime::Time;

let mon = Time::from_ymd(2025, 6, 9).unwrap(); // Monday
println!("{}", mon.is_business_day(&[]));      // Output: true
println!("{}", mon.add_business_days(5, &[]).to_date_string()); // Output: 2025-06-16 (weekend skipped)
println!("{}", mon.next_business_day(&[]).to_date_string());    // Output: 2025-06-10

// age
let birth = Time::from_ymd(2000, 5, 17).unwrap();
println!("{}", birth.age_years());              // age in full years
println!("{}", birth.next_anniversary().to_date_string()); // next birthday
```

- `is_business_day(holidays: &[Time])` — Monday-Friday and not in `holidays`.
- `add_business_days(n, holidays)` — move `n` business days forward (negative = backward).
- `next_business_day(holidays)` — next business day.
- `age_years()` — full years between the date (treated as birthdate) and now.
- `next_anniversary()` — next occurrence of its month/day (today or in the future).

---

## 11. Relative & Humanize

```rust
use ttime::{Time, TimeUnit};

let past = Time::now().subtract(2, TimeUnit::Hour);
println!("{}", past.from_now());            // Output: 2 hours ago
println!("{}", past.from_now_locale("id")); // Output: 2 jam yang lalu

println!("{}", Time::today().calendar());   // Output: Today at 00:00
```

- `from_now()` — "2 hours ago" / "in 3 days" (locale `en`).
- `from_now_locale(locale)` — supports `"en"`, `"id"`.
- `calendar()` — "Today at 14:30", "Yesterday at 10:00", "Last Saturday at 09:00", or fallback "7 Jun 2025".

---

## 12. Legacy Functions

```rust
use ttime::{get_time, format_time, TimePart, year_month_date_hour_minute_second};

println!("{}", get_time(&[TimePart::Year, TimePart::Month, TimePart::Date]));
// Output: 2025-06-07  (based on current time)

println!("{:?}", format_time("2025-06-07T10:00:00Z"));
// Output: Ok("2025-06-07 17:00:00")  (converted to local +07:00)

println!("{}", year_month_date_hour_minute_second());
// Output: 2025-6-7-14-30-45  (@deprecated, use Time::now().format(...))
```

- `get_time(&[TimePart])` — join time parts with `-`. `TimePart`: `Year, Month, Date, Day, Hour, Minute, Second, Millisecond, Weekday, Quarter, Week`.
- `format_time(iso)` — ISO string → `"YYYY-MM-DD HH:mm:ss"` (local).
- `year_month_date_hour_minute_second()` — `@deprecated`.

---

## 13. Module-Level Functions

```rust
use ttime::*;

let a = Time::from_ymd(2025, 1, 1).unwrap();
let b = Time::from_ymd(2025, 1, 3).unwrap();

println!("{}", min_time(&a, &b).to_date_string()); // Output: 2025-01-01
println!("{}", max_time(&a, &b).to_date_string()); // Output: 2025-01-03
println!("{}", min_of(&[a.clone(), b.clone()]).unwrap().to_date_string()); // 2025-01-01
println!("{}", max_of(&[a.clone(), b.clone()]).unwrap().to_date_string()); // 2025-01-03

let mut v = vec![b, a];
sort_times(&mut v, false);
// v = [2025-01-01, 2025-01-03] (ascending; desc=true → descending)

println!("{:?}",
    each_unit(&a, &b, 1, TimeUnit::Day).iter().map(|x| x.to_date_string()).collect::<Vec<_>>());
// Output: ["2025-01-01", "2025-01-02", "2025-01-03"]

let r = range(a, b);                      // TimeRange
let d = duration(&DurationObject { days: Some(2.0), ..Default::default() }); // TimeDuration
println!("{}", parse("2025-06-07").unwrap().to_date_string()); // Output: 2025-06-07
```

---

## 14. Traits & Conversions

| Trait / Conversion | From | Description |
|--------------------|------|-------------|
| `FromStr` / `TryFrom<&str>` | `str` | Automatic parsing |
| `From<DateTime<Local>>` / `From<DateTime<Utc>>` | chrono | Timezone conversion |
| `From<NaiveDate>` / `From<NaiveDateTime>` | chrono | Naive → local |
| `From<i64>` | unix | `> 1e10` = ms, otherwise seconds |
| `Add<TimeDuration>` / `Sub<TimeDuration>` | `Time +/− TimeDuration` | → `Time` |
| `Sub<Time>` | `Time − Time` | → `TimeDuration` (may be negative) |
| `PartialEq<i64>` / `PartialOrd<i64>` | `Time` vs unix ms | `t == 1749281445000` |
| `Default` | `Time` | `= now()` |
| `Display` | `Time` | `"YYYY-MM-DD HH:mm:ss"` |
| `Display` | `TimeDuration` | `"1h 2m 5s"` |
| `Display` | `TimeRange` | `"start / end"` (RFC 3339) |
| `serde` | — | optional — see [§16](#16-known-limitations) |

---

## 15. TimeError

| Variant | Meaning |
|---------|---------|
| `InvalidInput(String)` | String could not be parsed |
| `InvalidComponents(String)` | Invalid date/time components (e.g. 30 Feb) |
| `AmbiguousLocalTime(String)` | Ambiguous local time (DST) |

`TimeError` implements `std::error::Error` + `Display` → usable with `?`.

---

## 16. Known Limitations

1. **Token letters are active inside literal text.** Since tokens are format letters (`a`, `m`, `d`, `h`, `s`, `Z`, etc.), literal words containing those letters get expanded too (e.g. `"at"` → `"pmt"`). Use `Time::strftime` for templates with free text. *Note: the old bug where expanded values got corrupted (e.g. `"Saturday"` → `"Spmturdpmy"`) was fixed on 2026-08-09 — expanded values are never re-scanned.*
2. **Local timezone.** `Time` wraps `DateTime<Local>`; input with a tz suffix is converted to local, so `format_time("...Z")` and `to_iso()` depend on the machine timezone (examples above use `+07:00`). For tz-independent serialization use `to_utc_string()`.
3. **`serde` feature is not declared.** The code uses `#[cfg(feature = "serde")]` (for `TimeDuration`, `DurationObject`, `TimeComponents`), but `Cargo.toml` does not declare a `[features] serde` entry (and no optional `serde` dep yet) — enabling it currently emits `unexpected cfg condition value` warnings. `Time` itself has no serde support yet.
4. **Not registered in the root workspace.** `library/ttime` is absent from the root `Cargo.toml` `members`, so it is not built or tested by the workspace.

---

*This documentation is verified from `examples/demo.rs`. Built-in tests: 15 unit + 5 doctest.*
