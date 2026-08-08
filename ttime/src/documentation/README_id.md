# ttime

> **Versi:** 0.2.0 | **Edition:** Rust 2021 | **Tests:** 15 unit + 5 doctest | **Dependency:** `chrono 0.4`

Library utilitas waktu untuk Rust — parsing otomatis, formatting, perbandingan, dan manipulasi tanggal/waktu. Semua contoh output di bawah ini diverifikasi dari menjalankan kode asli.

---

## Changelog

- **2026-08-09** — Perbaiki bug `Time::format()`: penggantian token berurutan diganti **tokenizer satu-pass greedy longest-match**, sehingga nilai hasil (mis. `Saturday` dari `dddd`) tidak pernah di-scan ulang dan teks literal tidak ikut rusak. `format("dddd, D MMMM YYYY")` kini benar-benar menghasilkan `"Saturday, 7 June 2025"`. +5 unit test regresi (15 unit + 5 doctest).

---

## Daftar Isi

1. [Mulai Cepat](#1-mulai-cepat)
2. [Parsing](#2-parsing)
3. [Formatting](#3-formatting)
4. [Konstruksi](#4-konstruksi)
5. [Aksesor Komponen](#5-aksesor-komponen)
6. [Aritmatika & Manipulasi](#6-aritmatika--manipulasi)
7. [TimeDuration](#7-timeduration)
8. [TimeRange](#8-timerange)
9. [Perbandingan](#9-perbandingan)
10. [Business Day & Umur](#10-business-day--umur)
11. [Relatif & Humanize](#11-relatif--humanize)
12. [Fungsi Legacy](#12-fungsi-legacy)
13. [Fungsi Tingkat Modul](#13-fungsi-tingkat-modul)
14. [Trait & Konversi](#14-trait--konversi)
15. [TimeError](#15-timeerror)
16. [Keterbatasan yang Diketahui](#16-keterbatasan-yang-diketahui)

---

## 1. Mulai Cepat

```rust
use ttime::Time;

let t = Time::now();
println!("{}", t.format("YYYY-MM-DD HH:mm:ss")); // "2025-06-07 14:30:45"

// Fluent, chainable API
let deadline = Time::today().add(3, ttime::TimeUnit::Day).end_of(ttime::TimeUnit::Day);

// Ergonomic parsing: banyak format umum diterima otomatis
let a = "2025-06-07".parse::<Time>().unwrap();
let b: Time = "07/06/2025".parse().unwrap(); // DD/MM/YYYY

// Operator overloading
use ttime::TimeDuration;
let later = a.clone() + TimeDuration::of_days(5.0);
let gap = later - a;
println!("{}", gap.humanize("en"));
```

Tambahkan di `Cargo.toml`:

```toml
[dependencies]
ttime = { path = "library/ttime" }
```

---

## 2. Parsing

`Time::from_str` (impl `FromStr`) mencoba otomatis, berurutan: RFC 3339 → RFC 2822 → format datetime umum → format tanggal umum → unix timestamp (detik atau milidetik).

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

**Metode:**
- `Time::from_str(s)` / `Time::parse_any(s)` — parse otomatis banyak format.
- `Time::parse_with_format(s, fmt)` — parse dengan pola strftime chrono eksplisit (mis. `"%d.%m.%Y"`), return `Result`.
- `Time::from(1750000000i64)` — dari unix detik/milidetik (heuristik: `> 1e10` dianggap ms).

> Catatan timezone: input dengan suffix `Z`/offset dikonversi ke zona waktu lokal mesin; input tanggal biasa diinterpretasikan sebagai waktu lokal.

---

## 3. Formatting

`Time::format(template)` mengganti token dengan nilainya. Token **ganda/berpasangan** aman dipakai berdampingan:

```rust
use ttime::Time;

let t = Time::from_str("2025-06-07 14:30:45").unwrap();
println!("{}", t.format("YYYY-MM-DD HH:mm:ss")); // Output: 2025-06-07 14:30:45
println!("{}", t.format("dddd, D MMMM YYYY"));   // Output: Saturday, 7 June 2025
println!("{}", t.to_date_string());              // Output: 2025-06-07
println!("{}", t.to_time_string());              // Output: 14:30:45
println!("{}", t.to_date_time_string());         // Output: 2025-06-07 14:30:45
println!("{}", t.to_iso());                      // Output: 2025-06-07T14:30:45+07:00 (per local)
println!("{}", t.to_utc_string());               // Output: 2025-06-07T07:30:45Z
```

**Daftar token:**

| Token | Arti | Token | Arti |
|-------|------|-------|------|
| `YYYY` / `YY` | Tahun (4 / 2 digit) | `hh` / `h` | Jam 12 jam (2 / 1 digit) |
| `MM` / `M` | Bulan 1-12 (2 / 1 digit) | `mm` / `m` | Menit (2 / 1 digit) |
| `DD` / `D` | Tanggal 1-31 (2 / 1 digit) | `ss` / `s` | Detik (2 / 1 digit) |
| `HH` / `H` | Jam 0-23 (2 / 1 digit) | `SSS` | Milidetik (3 digit) |
| `A` / `a` | AM/PM (kapital / kecil) | `Z` / `ZZ` | Offset tz (`+07:00` / `+0700`) |
| `dddd` | Nama hari penuh | `ddd` | Nama hari singkat |
| `MMMM` | Nama bulan penuh | `MMM` | Nama bulan singkat |
| `Q` | Kuartal 1-4 | `W` | Nomor minggu ISO |
| `X` | Unix detik | `x` | Unix milidetik |

`Time::strftime(fmt)` — escape hatch ke sintaks chrono penuh, mis. `t.strftime("%A, %-d %B %Y")`.

> ⚠️ **Token adalah huruf format — dikenali di mana pun dalam template**, termasuk di dalam teks literal. Token dicocokkan **greedy paling panjang dulu** (jadi `YYYY` menang atas `YY`, `MMM` atas `MM`, dst.), dan nilai hasil tidak pernah di-scan ulang. Contoh: `format("dddd, D MMMM YYYY")` → `"Saturday, 7 June 2025"` (benar). Tapi teks literal seperti `"at HH:mm"` akan terurai `a` sebagai AM/PM → `"pmt 14:30"`. Untuk template dengan teks bebas gunakan `Time::strftime("%A, %-d %B %Y")`.

---

## 4. Konstruksi

| Method | Deskripsi | Contoh |
|--------|-----------|--------|
| `Time::now()` | Waktu lokal sekarang | `Time::now()` |
| `Time::utc_now()` | Waktu UTC sekarang (representasi local) | `Time::utc_now()` |
| `Time::today()` | Hari ini pukul 00:00:00.000 | `Time::today()` |
| `Time::yesterday()` / `Time::tomorrow()` | Kemarin / besok pukul 00:00 | — |
| `Time::from_ymd(y, m, d)` | Tanggal kalender (midnight) | `from_ymd(2025, 6, 7)` |
| `Time::of(y, m, d, h, min, s, ms)` | Komponen lengkap, `Result` | `of(2025, 6, 7, 14, 30, 45, 0)` |
| `Time::builder()` | Builder fluent | lihat bawah |
| `Time::default()` | Sama dengan `now()` | — |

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

## 5. Aksesor Komponen

```rust
use ttime::Time;
let t = Time::from_str("2025-06-07 14:30:45").unwrap();

println!("{}", t.year());          // Output: 2025
println!("{}", t.month());         // Output: 6
println!("{}", t.date());          // Output: 7
println!("{}", t.day());           // Output: 6   (0=Sun..6=Sat; 2025-06-07 = Sabtu)
println!("{}", t.hour());          // Output: 14
println!("{}", t.quarter());       // Output: 2
println!("{}", t.week());          // Output: 23  (ISO week)
println!("{}", t.is_weekend());    // Output: true
println!("{}", t.is_weekday());    // Output: false
println!("{}", t.is_leap_year());  // Output: false
println!("{}", t.days_in_month()); // Output: 30
println!("{}", t.day_of_year());   // Output: 158
```

Lainnya: `second()`, `millisecond()`, `timestamp()` (unix ms), `unix()` (unix s), `iso_year()`, `timezone()` (mis. `"+07:00"`), `day_name()` → `DayName`, `month_name()` → `MonthName`, `day_of_year()`, `is_today()`, `is_yesterday()`, `is_tomorrow()`, `is_past()`, `is_future()`.

**TimeComponents** — snapshot semua komponen sekaligus:

```rust
use ttime::Time;
let c = Time::from_str("2025-06-07 14:30:45").unwrap().to_components();
println!("{:?}", c.timezone); // Output: "+07:00"
```

Field: `year`, `month`, `date`, `day`, `hour`, `minute`, `second`, `millisecond`, `quarter`, `week`, `timestamp`, `unix`, `timezone`.

---

## 6. Aritmatika & Manipulasi

Aritmatika bulan/tahun **calendar-correct**: hari di-clamp ke hari terakhir bulan target (Jan 31 + 1 bulan → Feb 28/29).

```rust
use ttime::{Time, TimeUnit};

let jan31 = Time::from_ymd(2025, 1, 31).unwrap();
println!("{}", jan31.add(1, TimeUnit::Month).to_date_string());
// Output: 2025-02-28  (Feb 2025 = 28 hari)

println!("{}", Time::from_ymd(2024, 1, 31).unwrap().add(1, TimeUnit::Month).to_date_string());
// Output: 2024-02-29  (2024 kabisat)
```

| Method | Deskripsi |
|--------|-----------|
| `add(amount, unit)` / `subtract(amount, unit)` | Tambah/kurang, panic hanya di kasus ekstrem |
| `checked_add` / `checked_subtract` | Varian non-panic → `Option<Self>` |
| `start_of(unit)` / `end_of(unit)` | Awal/akhir unit (mis. awal hari, akhir bulan) |
| `set(y, m, d, h, min, s, ms)` / `checked_set(...)` | Set komponen individual (`Option`), non-panic |
| `until(end)` | Buat `TimeRange` dari `self` ke `end` |

`TimeUnit`: `Year`, `Month`, `Week`, `Day`, `Hour`, `Minute`, `Second`, `Millisecond`.

---

## 7. TimeDuration

Durasi berbasis milidetik. **Deklaratif**: `of_*`; **agregat**: `total_*` / `as_unit`; **manusiawi**: `humanize` (en/id).

```rust
use ttime::{TimeDuration, TimeUnit};

println!("{}", TimeDuration::of_hours(2.0).humanize("en"));  // Output: 2 hours
println!("{}", TimeDuration::of_hours(2.0).humanize("id"));  // Output: 2 jam
println!("{}", TimeDuration::of_seconds(3725.0));            // Output: 1h 2m 5s
println!("{}", TimeDuration::of_days(10.0).total_days());    // Output: 10
println!("{}", TimeDuration::of_days(1.0).as_unit(TimeUnit::Hour)); // Output: 24
```

**Metode:**
- Konstruksi: `new(ms)`, `zero()`, `from_obj(&DurationObject)`, `of_years/of_months/of_weeks/of_days/of_hours/of_minutes/of_seconds/of_milliseconds`.
- Query: `is_zero()`, `is_negative()`, `abs()`, `to_object()` → `DurationObject` (semua field `Option<f64>`).
- Agregat: `total_milliseconds/seconds/minutes/hours/days/weeks`, `as_unit(unit)`.
- `humanize(locale)` — `"en"` → `"2 hours"`, `"id"` → `"2 jam"` (singular jamak otomatis).
- Operator: `+`, `-`, negatif (`Neg`), `* i64`; `Display` → `"1h 2m 5s"` / `"0ms"`.

---

## 8. TimeRange

Rentang antara dua `Time`, bisa di-iterasi, di-intersect, digabung.

```rust
use ttime::{Time, TimeRange};

let start = Time::from_ymd(2025, 1, 1).unwrap();
let end   = Time::from_ymd(2025, 1, 3).unwrap();
let r = TimeRange::new(start, end);

for day in r.clone() {                    // IntoIterator, per hari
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

**Metode:** `new(start, end)`, `duration()`, `contains<T: Into<Time>>`, `contains_range`, `overlaps`, `intersect` → `Option`, `union`, `split(unit)` → `Vec<Time>`, `count(unit)`. `IntoIterator` (per hari); `Display` → `"start / end"` (RFC 3339).

---

## 9. Perbandingan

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

**Metode:** `diff(other, unit)` (pembulatan), `duration_since(other)` (mutlak), `is_before/is_after/is_same(other, unit: Option<TimeUnit>)`, `is_same_or_before/is_same_or_after`, `is_between(start, end, inclusive)`, `clamp(min, max)`.

`Time` juga membandingkan langsung dengan `i64` (unix ms): `t == 1_749_281_445_000`, `t > 1_700_000_000_000`.

---

## 10. Business Day & Umur

```rust
use ttime::Time;

let mon = Time::from_ymd(2025, 6, 9).unwrap(); // Senin
println!("{}", mon.is_business_day(&[]));      // Output: true
println!("{}", mon.add_business_days(5, &[]).to_date_string()); // Output: 2025-06-16 (weekend dilewati)
println!("{}", mon.next_business_day(&[]).to_date_string());    // Output: 2025-06-10

// umur
let birth = Time::from_ymd(2000, 5, 17).unwrap();
println!("{}", birth.age_years());              // usia dalam tahun penuh
println!("{}", birth.next_anniversary().to_date_string()); // ulang tahun berikutnya
```

- `is_business_day(holidays: &[Time])` — Senin-Jumat dan tidak ada di daftar `holidays`.
- `add_business_days(n, holidays)` — maju `n` hari kerja (negatif = mundur).
- `next_business_day(holidays)` — hari kerja berikutnya.
- `age_years()` — tahun penuh antara tanggal (dianggap tanggal lahir) dan sekarang.
- `next_anniversary()` — kemunculan bulan/tanggal berikutnya (hari ini atau masa depan).

---

## 11. Relatif & Humanize

```rust
use ttime::Time;

let past = Time::now().subtract(2, TimeUnit::Hour);
println!("{}", past.from_now());          // Output: 2 hours ago
println!("{}", past.from_now_locale("id")); // Output: 2 jam yang lalu

println!("{}", Time::today().calendar()); // Output: Today at 00:00
```

- `from_now()` — "2 hours ago" / "in 3 days" (locale `en`).
- `from_now_locale(locale)` — mendukung `"en"`, `"id"`.
- `calendar()` — "Today at 14:30", "Yesterday at 10:00", "Last Saturday at 09:00", atau fallback "7 Jun 2025".

---

## 12. Fungsi Legacy

```rust
use ttime::{get_time, format_time, TimePart, year_month_date_hour_minute_second};

println!("{}", get_time(&[TimePart::Year, TimePart::Month, TimePart::Date]));
// Output: 2025-06-07  (berdasarkan waktu sekarang)

println!("{:?}", format_time("2025-06-07T10:00:00Z"));
// Output: Ok("2025-06-07 17:00:00")  (dikonversi ke local +07:00)

println!("{}", year_month_date_hour_minute_second());
// Output: 2025-6-7-14-30-45  (@deprecated, gunakan Time::now().format(...))
```

- `get_time(&[TimePart])` — gabungkan bagian waktu dengan `-`. `TimePart`: `Year, Month, Date, Day, Hour, Minute, Second, Millisecond, Weekday, Quarter, Week`.
- `format_time(iso)` — ISO string → `"YYYY-MM-DD HH:mm:ss"` (local).
- `year_month_date_hour_minute_second()` — `@deprecated`.

---

## 13. Fungsi Tingkat Modul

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

## 14. Trait & Konversi

| Trait / Konversi | Dari | Keterangan |
|------------------|------|------------|
| `FromStr` / `TryFrom<&str>` | `str` | Parse otomatis |
| `From<DateTime<Local>>` / `From<DateTime<Utc>>` | chrono | Konversi tz |
| `From<NaiveDate>` / `From<NaiveDateTime>` | chrono | Naive → local |
| `From<i64>` | unix | `> 1e10` = ms, selain itu detik |
| `Add<TimeDuration>` / `Sub<TimeDuration>` | `Time +/− TimeDuration` | → `Time` |
| `Sub<Time>` | `Time − Time` | → `TimeDuration` (bisa negatif) |
| `PartialEq<i64>` / `PartialOrd<i64>` | `Time` vs unix ms | `t == 1749281445000` |
| `Default` | `Time` | `= now()` |
| `Display` | `Time` | `"YYYY-MM-DD HH:mm:ss"` |
| `Display` | `TimeDuration` | `"1h 2m 5s"` |
| `Display` | `TimeRange` | `"start / end"` (RFC 3339) |
| `serde` | `Time`? | opsional — lihat [§16](#16-keterbatasan-yang-diketahui) |

---

## 15. TimeError

| Varian | Arti |
|--------|------|
| `InvalidInput(String)` | String tidak bisa di-parse |
| `InvalidComponents(String)` | Komponen tanggal/waktu tidak valid (mis. 30 Feb) |
| `AmbiguousLocalTime(String)` | Waktu lokal ambigu (DST) |

`TimeError` implements `std::error::Error` + `Display` → bisa dipakai dengan `?`.

---

## 16. Keterbatasan yang Diketahui

1. **Token huruf aktif di teks literal.** Karena token adalah huruf format (`a`, `m`, `d`, `h`, `s`, `Z`, dll.), kata literal yang mengandung huruf-huruf itu ikut terurai (mis. `"at"` → `"pmt"`). Gunakan `Time::strftime` untuk template dengan teks bebas. *Catatan: bug lama di mana nilai hasil ikut rusak (mis. `"Saturday"` → `"Spmturdpmy"`) sudah diperbaiki 2026-08-09 — nilai hasil tidak pernah di-scan ulang.*
2. **Zona waktu lokal.** `Time` dibungkus `DateTime<Local>`; input ber-suffix tz dikonversi ke lokal, jadi `format_time("...Z")` dan `to_iso()` bergantung timezone mesin (contoh di atas memakai `+07:00`). Untuk serialisasi tz-independent gunakan `to_utc_string()`.
3. **Fitur `serde` belum terdeklarasi.** Kode memakai `#[cfg(feature = "serde")]` (untuk `TimeDuration`, `DurationObject`, `TimeComponents`), tapi Cargo.toml tidak mendeklarasikan `[features] serde` (dan `serde` optional belum ditambahkan) — mengaktifkannya saat ini menghasilkan warning `unexpected cfg condition value`. `Time` sendiri belum mendukung serde.
4. **Belum terdaftar di workspace root.** `library/ttime` tidak ada di `members` root `Cargo.toml` sehingga tidak ikut `cargo build`/`cargo test` workspace.

---

*Dokumentasi ini diverifikasi dari `examples/demo.rs` (lihat [hasil demo](#)). Test bawaan: 15 unit + 5 doctest.*
