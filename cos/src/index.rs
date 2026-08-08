//! # cos
//!
//! `cos` adalah kumpulan 114+ makro utilitas sederhana namun sangat berguna untuk Rust,
//! disatukan dalam satu file (`index.rs`) agar mudah dipakai/ditempel di proyek mana pun.
//! Semua makro diekspor di root crate, jadi bisa dipanggil langsung dengan `cos::nama_makro!(...)`.
//!
//! ## Contoh
//! ```rust
//! let port = cos::getenv!("PORT", "8080");
//! let m = cos::hashmap!{ "a" => 1, "b" => 2 };
//! let s = cos::upper!("halo dunia");
//! assert_eq!(cos::clamp!(15, 0, 10), 10);
//! ```
//!
//! ## Cara pakai
//! - Sebagai crate: taruh file ini sebagai `src/lib.rs` pada project baru (`cargo init --lib`).
//! - Sebagai modul tunggal: taruh file ini di project kamu sebagai `src/index.rs`, lalu
//!   di `main.rs`/`lib.rs` tambahkan `#[path = "index.rs"] mod cos;` (macro tetap
//!   dipanggil dengan `cos::nama_makro!` karena `#[macro_export]` selalu mengekspor
//!   ke root crate).
//!
//! Kategori: env, control_flow, collections, strings, math, time, debug, io, conversion, misc.

//! Makro untuk membaca / menulis environment variable.

/// Ambil environment variable.
/// - `cos::getenv!("KEY")` -> panic jika tidak ada.
/// - `cos::getenv!("KEY", "default")` -> pakai nilai default jika tidak ada.
#[macro_export]
macro_rules! getenv {
    ($key:expr) => {{
        ::std::env::var($key)
            .unwrap_or_else(|_| panic!("environment variable `{}` tidak ditemukan", $key))
    }};
    ($key:expr, $default:expr) => {{
        ::std::env::var($key).unwrap_or_else(|_| $default.to_string())
    }};
}

/// Ambil env var sebagai `Option<String>`, tidak pernah panic.
#[macro_export]
macro_rules! env_opt {
    ($key:expr) => {{
        ::std::env::var($key).ok()
    }};
}

/// Ambil env var sebagai `i64` dengan nilai default.
#[macro_export]
macro_rules! env_int {
    ($key:expr, $default:expr) => {{
        ::std::env::var($key)
            .ok()
            .and_then(|__v| __v.parse::<i64>().ok())
            .unwrap_or($default)
    }};
}

/// Ambil env var sebagai `f64` dengan nilai default.
#[macro_export]
macro_rules! env_f64 {
    ($key:expr, $default:expr) => {{
        ::std::env::var($key)
            .ok()
            .and_then(|__v| __v.parse::<f64>().ok())
            .unwrap_or($default)
    }};
}

/// Ambil env var sebagai `bool` dengan nilai default.
/// Menerima "1", "true", "yes", "on" (case-insensitive) sebagai `true`.
#[macro_export]
macro_rules! env_bool {
    ($key:expr, $default:expr) => {{
        match ::std::env::var($key) {
            Ok(__v) => matches!(__v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"),
            Err(_) => $default,
        }
    }};
}

/// Cek apakah sebuah environment variable ada.
#[macro_export]
macro_rules! env_exists {
    ($key:expr) => {{
        ::std::env::var($key).is_ok()
    }};
}

/// Set environment variable untuk proses saat ini.
#[macro_export]
macro_rules! env_set {
    ($key:expr, $val:expr) => {{
        ::std::env::set_var($key, $val)
    }};
}
// Makro untuk mempersingkat pola kontrol alur (error handling, early return, dsb).

/// Keluar lebih awal dari fungsi dengan `Err(...)`, mirip `bail!` di crate `anyhow`.
#[macro_export]
macro_rules! bail {
    ($msg:expr) => {
        return Err(format!($msg).into())
    };
    ($fmt:expr, $($arg:tt)*) => {
        return Err(format!($fmt, $($arg)*).into())
    };
}

/// Pastikan kondisi terpenuhi, jika tidak langsung `return Err(...)`.
#[macro_export]
macro_rules! ensure {
    ($cond:expr, $msg:expr) => {
        if !($cond) {
            return Err(format!($msg).into());
        }
    };
    ($cond:expr, $fmt:expr, $($arg:tt)*) => {
        if !($cond) {
            return Err(format!($fmt, $($arg)*).into());
        }
    };
}

/// Unwrap `Option`, atau `return` dari fungsi jika `None`.
#[macro_export]
macro_rules! unwrap_or_return {
    ($e:expr) => {
        match $e {
            Some(__v) => __v,
            None => return,
        }
    };
    ($e:expr, $ret:expr) => {
        match $e {
            Some(__v) => __v,
            None => return $ret,
        }
    };
}

/// Unwrap `Result`, atau `return` dari fungsi jika `Err`.
#[macro_export]
macro_rules! result_or_return {
    ($e:expr) => {
        match $e {
            Ok(__v) => __v,
            Err(_) => return,
        }
    };
    ($e:expr, $ret:expr) => {
        match $e {
            Ok(__v) => __v,
            Err(_) => return $ret,
        }
    };
}

/// Unwrap `Option` di dalam loop, atau `continue` jika `None`.
#[macro_export]
macro_rules! unwrap_or_continue {
    ($e:expr) => {
        match $e {
            Some(__v) => __v,
            None => continue,
        }
    };
}

/// Unwrap `Option` di dalam loop, atau `break` jika `None`.
#[macro_export]
macro_rules! unwrap_or_break {
    ($e:expr) => {
        match $e {
            Some(__v) => __v,
            None => break,
        }
    };
}

/// Kebalikan dari `if`: jalankan block hanya jika kondisi salah.
#[macro_export]
macro_rules! unless {
    ($cond:expr, $body:block) => {
        if !($cond) $body
    };
}

/// Ulangi eksekusi sebuah `Result`-returning expression sampai `Ok` atau mencapai batas percobaan.
/// Hasil akhirnya adalah `Result` dari percobaan terakhir.
#[macro_export]
macro_rules! retry {
    ($times:expr, $body:expr) => {{
        let mut __attempt = 0u32;
        let mut __result = (|| $body)();
        while __result.is_err() && __attempt + 1 < $times {
            __attempt += 1;
            __result = (|| $body)();
        }
        __result
    }};
}

/// Jalankan sebuah closure ketika scope berakhir (mirip `defer` di Go).
#[macro_export]
macro_rules! defer {
    ($body:expr) => {
        let _guard = $crate::index::__DeferGuard::new(|| { $body });
    };
}

/// Jalankan block hanya sekali sepanjang umur program (berbasis `std::sync::Once`).
#[macro_export]
macro_rules! once {
    ($body:block) => {{
        static __COS_ONCE: ::std::sync::Once = ::std::sync::Once::new();
        __COS_ONCE.call_once(|| $body);
    }};
}

/// Jalankan block sebanyak `n` kali.
#[macro_export]
macro_rules! loop_n {
    ($n:expr, $body:block) => {
        for _ in 0..$n { $body }
    };
    ($i:ident in $n:expr, $body:block) => {
        for $i in 0..$n { $body }
    };
}

/// Pastikan sebuah nilai cocok dengan pattern tertentu, jika tidak jalankan `$else_expr`
/// (biasanya `return`, `continue`, `break`, atau `panic!`).
#[macro_export]
macro_rules! matches_or {
    ($expr:expr, $pat:pat, $else_expr:expr) => {
        match $expr {
            $pat => {}
            _ => {
                $else_expr
            }
        }
    };
}
// Makro untuk membuat & memanipulasi koleksi dengan cepat.

/// Buat `HashMap` secara literal: `cos::hashmap!{ "a" => 1, "b" => 2 }`.
#[macro_export]
macro_rules! hashmap {
    () => { ::std::collections::HashMap::new() };
    ($($key:expr => $val:expr),+ $(,)?) => {{
        let mut __m = ::std::collections::HashMap::new();
        $(__m.insert($key, $val);)+
        __m
    }};
}

/// Buat `HashSet` secara literal: `cos::hashset!{1, 2, 3}`.
#[macro_export]
macro_rules! hashset {
    () => { ::std::collections::HashSet::new() };
    ($($val:expr),+ $(,)?) => {{
        let mut __s = ::std::collections::HashSet::new();
        $(__s.insert($val);)+
        __s
    }};
}

/// Buat `BTreeMap` secara literal.
#[macro_export]
macro_rules! btreemap {
    () => { ::std::collections::BTreeMap::new() };
    ($($key:expr => $val:expr),+ $(,)?) => {{
        let mut __m = ::std::collections::BTreeMap::new();
        $(__m.insert($key, $val);)+
        __m
    }};
}

/// Buat `BTreeSet` secara literal.
#[macro_export]
macro_rules! btreeset {
    () => { ::std::collections::BTreeSet::new() };
    ($($val:expr),+ $(,)?) => {{
        let mut __s = ::std::collections::BTreeSet::new();
        $(__s.insert($val);)+
        __s
    }};
}

/// Buat `VecDeque` secara literal.
#[macro_export]
macro_rules! vecdeque {
    () => { ::std::collections::VecDeque::new() };
    ($($val:expr),+ $(,)?) => {{
        let mut __d = ::std::collections::VecDeque::new();
        $(__d.push_back($val);)+
        __d
    }};
}

/// Buat `Vec<String>` dari daftar nilai yang bisa di-`to_string()`.
#[macro_export]
macro_rules! vec_string {
    ($($val:expr),* $(,)?) => {
        vec![$($val.to_string()),*]
    };
}

/// Hitung jumlah kemunculan tiap elemen pada suatu iterator, hasilnya `HashMap<T, usize>`.
#[macro_export]
macro_rules! counter {
    ($iter:expr) => {{
        let mut __map = ::std::collections::HashMap::new();
        for __item in $iter {
            *__map.entry(__item).or_insert(0usize) += 1;
        }
        __map
    }};
}

/// Ambil value dari map berdasarkan key, atau nilai default jika tidak ada.
#[macro_export]
macro_rules! map_get_or {
    ($map:expr, $key:expr, $default:expr) => {
        $map.get(&$key).cloned().unwrap_or($default)
    };
}

/// Gabungkan dua map menjadi satu map baru (entri dari `$b` menimpa `$a` jika key sama).
#[macro_export]
macro_rules! merge_maps {
    ($a:expr, $b:expr) => {{
        let mut __m = $a.clone();
        for (__k, __v) in $b.clone() {
            __m.insert(__k, __v);
        }
        __m
    }};
}

/// Ambil elemen pertama dari iterator, atau nilai default jika kosong.
#[macro_export]
macro_rules! first_or {
    ($iter:expr, $default:expr) => {
        $iter.into_iter().next().unwrap_or($default)
    };
}

/// Ambil elemen terakhir dari iterator, atau nilai default jika kosong.
#[macro_export]
macro_rules! last_or {
    ($iter:expr, $default:expr) => {
        $iter.into_iter().last().unwrap_or($default)
    };
}

/// Hasilkan salinan `Vec` yang sudah dihapus duplikat elemen bersebelahannya.
#[macro_export]
macro_rules! dedup_vec {
    ($vec:expr) => {{
        let mut __v = $vec.clone();
        __v.dedup();
        __v
    }};
}
// Makro untuk manipulasi string sehari-hari.

/// Gabungkan beberapa nilai (yang punya `to_string()`) menjadi satu `String`.
#[macro_export]
macro_rules! concat_str {
    ($($s:expr),+ $(,)?) => {{
        let mut __s = String::new();
        $(__s.push_str(&$s.to_string());)+
        __s
    }};
}

/// Ulangi string sebanyak `n` kali.
#[macro_export]
macro_rules! str_repeat {
    ($s:expr, $n:expr) => {
        $s.to_string().repeat($n)
    };
}

/// Trim whitespace di awal & akhir string, hasil `String`.
#[macro_export]
macro_rules! trim_all {
    ($s:expr) => {
        $s.trim().to_string()
    };
}

/// Ubah string menjadi huruf besar semua.
#[macro_export]
macro_rules! upper {
    ($s:expr) => {
        $s.to_string().to_uppercase()
    };
}

/// Ubah string menjadi huruf kecil semua.
#[macro_export]
macro_rules! lower {
    ($s:expr) => {
        $s.to_string().to_lowercase()
    };
}

/// Kapitalkan huruf pertama string.
#[macro_export]
macro_rules! capitalize {
    ($s:expr) => {{
        let __s: String = $s.to_string();
        let mut __chars = __s.chars();
        match __chars.next() {
            Some(__f) => __f.to_uppercase().collect::<String>() + __chars.as_str(),
            None => String::new(),
        }
    }};
}

/// Cek apakah string kosong atau hanya berisi whitespace.
#[macro_export]
macro_rules! is_blank {
    ($s:expr) => {
        $s.trim().is_empty()
    };
}

/// Potong string sampai `n` karakter, tambahkan "..." jika terpotong.
#[macro_export]
macro_rules! truncate_str {
    ($s:expr, $n:expr) => {{
        let __s: String = $s.to_string();
        if __s.chars().count() > $n {
            let __t: String = __s.chars().take($n).collect();
            format!("{}...", __t)
        } else {
            __s
        }
    }};
}

/// Pilih bentuk tunggal / jamak berdasarkan jumlah.
/// `cos::pluralize!(count, "item", "items")`.
#[macro_export]
macro_rules! pluralize {
    ($count:expr, $singular:expr, $plural:expr) => {
        if $count == 1 { $singular.to_string() } else { $plural.to_string() }
    };
}

/// Gabungkan iterator menjadi satu string dengan separator.
#[macro_export]
macro_rules! join_str {
    ($iter:expr, $sep:expr) => {
        $iter
            .into_iter()
            .map(|__x| __x.to_string())
            .collect::<Vec<String>>()
            .join($sep)
    };
}

/// Format ukuran byte menjadi bentuk yang mudah dibaca manusia (KB, MB, GB, ...).
#[macro_export]
macro_rules! format_bytes {
    ($bytes:expr) => {{
        const __UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
        let mut __size = $bytes as f64;
        let mut __i = 0usize;
        while __size >= 1024.0 && __i < __UNITS.len() - 1 {
            __size /= 1024.0;
            __i += 1;
        }
        format!("{:.2} {}", __size, __UNITS[__i])
    }};
}

/// Cek apakah string mengandung salah satu dari beberapa substring.
/// `cos::str_contains_any!(s, ["foo", "bar"])`.
#[macro_export]
macro_rules! str_contains_any {
    ($s:expr, [$($needle:expr),+ $(,)?]) => {{
        let __s = $s;
        false $(|| __s.contains($needle))+
    }};
}

/// Cek apakah string diawali oleh salah satu dari beberapa prefix.
#[macro_export]
macro_rules! str_starts_with_any {
    ($s:expr, [$($needle:expr),+ $(,)?]) => {{
        let __s = $s;
        false $(|| __s.starts_with($needle))+
    }};
}

/// Balikkan urutan karakter dalam string.
#[macro_export]
macro_rules! reverse_str {
    ($s:expr) => {
        $s.to_string().chars().rev().collect::<String>()
    };
}

/// Hitung jumlah kata dalam string (dipisah whitespace).
#[macro_export]
macro_rules! word_count {
    ($s:expr) => {
        $s.split_whitespace().count()
    };
}

/// Ubah string menjadi bentuk slug (huruf kecil, non-alfanumerik jadi `-`).
#[macro_export]
macro_rules! slugify {
    ($s:expr) => {{
        let __s: String = $s.to_string().to_lowercase();
        let mut __out = String::new();
        let mut __last_dash = false;
        for __ch in __s.chars() {
            if __ch.is_ascii_alphanumeric() {
                __out.push(__ch);
                __last_dash = false;
            } else if !__last_dash {
                __out.push('-');
                __last_dash = true;
            }
        }
        __out.trim_matches('-').to_string()
    }};
}

/// Sembunyikan sebagian karakter string (misal untuk menampilkan password/secret),
/// menyisakan `$visible` karakter pertama yang terlihat.
#[macro_export]
macro_rules! mask_str {
    ($s:expr, $visible:expr) => {{
        let __s: String = $s.to_string();
        let __len = __s.chars().count();
        if __len <= $visible {
            "*".repeat(__len)
        } else {
            let __visible_part: String = __s.chars().take($visible).collect();
            format!("{}{}", __visible_part, "*".repeat(__len - $visible))
        }
    }};
}
// Makro untuk operasi matematika sederhana.

/// Batasi nilai agar berada di antara `min` dan `max`.
#[macro_export]
macro_rules! clamp {
    ($val:expr, $min:expr, $max:expr) => {{
        let __v = $val;
        if __v < $min { $min } else if __v > $max { $max } else { __v }
    }};
}

/// Ambil nilai maksimum dari 2 atau lebih nilai.
#[macro_export]
macro_rules! max_of {
    ($a:expr, $b:expr) => {
        if $a > $b { $a } else { $b }
    };
    ($a:expr, $($rest:expr),+ $(,)?) => {
        $crate::max_of!($a, $crate::max_of!($($rest),+))
    };
}

/// Ambil nilai minimum dari 2 atau lebih nilai.
#[macro_export]
macro_rules! min_of {
    ($a:expr, $b:expr) => {
        if $a < $b { $a } else { $b }
    };
    ($a:expr, $($rest:expr),+ $(,)?) => {
        $crate::min_of!($a, $crate::min_of!($($rest),+))
    };
}

/// Hitung rata-rata dari beberapa nilai numerik.
#[macro_export]
macro_rules! avg {
    ($($val:expr),+ $(,)?) => {{
        let __vals = [$($val as f64),+];
        __vals.iter().sum::<f64>() / __vals.len() as f64
    }};
}

/// Jumlahkan beberapa nilai.
#[macro_export]
macro_rules! sum_of {
    ($($val:expr),+ $(,)?) => {
        0 $(+ $val)+
    };
}

/// Hitung persentase `part` dari `total`.
#[macro_export]
macro_rules! percent {
    ($part:expr, $total:expr) => {
        ($part as f64 / $total as f64) * 100.0
    };
}

/// Cek apakah bilangan genap.
#[macro_export]
macro_rules! is_even {
    ($n:expr) => {
        $n % 2 == 0
    };
}

/// Cek apakah bilangan ganjil.
#[macro_export]
macro_rules! is_odd {
    ($n:expr) => {
        $n % 2 != 0
    };
}

/// Bulatkan nilai `f64` ke sejumlah `$decimals` desimal.
#[macro_export]
macro_rules! round_to {
    ($val:expr, $decimals:expr) => {{
        let __factor = 10f64.powi($decimals);
        (($val as f64) * __factor).round() / __factor
    }};
}

/// Interpolasi linear antara `a` dan `b` sejauh `t` (0.0 - 1.0).
#[macro_export]
macro_rules! lerp {
    ($a:expr, $b:expr, $t:expr) => {
        ($a as f64) + (($b as f64) - ($a as f64)) * ($t as f64)
    };
}

/// Kuadratkan nilai.
#[macro_export]
macro_rules! sq {
    ($x:expr) => {
        $x * $x
    };
}

/// Pangkat tigakan nilai.
#[macro_export]
macro_rules! octopus {
    ($x:expr) => {
        $x * $x * $x
    };
}

/// Selisih absolut antara dua nilai (aman untuk unsigned).
#[macro_export]
macro_rules! abs_diff {
    ($a:expr, $b:expr) => {
        if $a > $b { $a - $b } else { $b - $a }
    };
}

/// Cek apakah nilai berada di antara `min` dan `max` (inklusif).
#[macro_export]
macro_rules! is_between {
    ($val:expr, $min:expr, $max:expr) => {
        $val >= $min && $val <= $max
    };
}

/// Ubah derajat ke radian.
#[macro_export]
macro_rules! to_radians {
    ($deg:expr) => {
        ($deg as f64) * ::std::f64::consts::PI / 180.0
    };
}

/// Ubah radian ke derajat.
#[macro_export]
macro_rules! to_degrees {
    ($rad:expr) => {
        ($rad as f64) * 180.0 / ::std::f64::consts::PI
    };
}

/// Hitung FPB (GCD) dua bilangan bulat.
#[macro_export]
macro_rules! gcd {
    ($a:expr, $b:expr) => {{
        fn __cos_gcd(mut __a: u64, mut __b: u64) -> u64 {
            while __b != 0 {
                let __t = __b;
                __b = __a % __b;
                __a = __t;
            }
            __a
        }
        __cos_gcd($a as u64, $b as u64)
    }};
}

/// Hitung KPK (LCM) dua bilangan bulat.
#[macro_export]
macro_rules! lcm {
    ($a:expr, $b:expr) => {{
        let __a = $a as u64;
        let __b = $b as u64;
        __a / $crate::gcd!(__a, __b) * __b
    }};
}
// Makro terkait waktu, durasi, dan pengukuran performa.

/// Waktu Unix sekarang dalam milidetik.
#[macro_export]
macro_rules! now_ms {
    () => {
        ::std::time::SystemTime::now()
            .duration_since(::std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    };
}

/// Waktu Unix sekarang dalam detik.
#[macro_export]
macro_rules! now_secs {
    () => {
        ::std::time::SystemTime::now()
            .duration_since(::std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    };
}

/// Ukur waktu eksekusi sebuah expression. Hasilnya `(hasil, Duration)`.
#[macro_export]
macro_rules! timeit {
    ($body:expr) => {{
        let __start = ::std::time::Instant::now();
        let __result = $body;
        (__result, __start.elapsed())
    }};
}

/// Ambil `Duration` yang telah berlalu sejak sebuah `Instant`.
#[macro_export]
macro_rules! elapsed_since {
    ($instant:expr) => {
        $instant.elapsed()
    };
}

/// Tidur (blocking) selama `$ms` milidetik.
#[macro_export]
macro_rules! sleep_ms {
    ($ms:expr) => {
        ::std::thread::sleep(::std::time::Duration::from_millis($ms))
    };
}

/// Tidur (blocking) selama `$secs` detik.
#[macro_export]
macro_rules! sleep_secs {
    ($secs:expr) => {
        ::std::thread::sleep(::std::time::Duration::from_secs($secs))
    };
}

/// Jalankan expression, cetak durasi eksekusinya dengan label, lalu kembalikan hasilnya.
#[macro_export]
macro_rules! stopwatch {
    ($label:expr, $body:expr) => {{
        let __start = ::std::time::Instant::now();
        let __result = $body;
        println!("[stopwatch] {}: {:?}", $label, __start.elapsed());
        __result
    }};
}

/// Jalankan expression sebanyak `$n` kali, kembalikan rata-rata durasi per eksekusi.
#[macro_export]
macro_rules! bench {
    ($n:expr, $body:expr) => {{
        let __start = ::std::time::Instant::now();
        for _ in 0..$n {
            let _ = $body;
        }
        __start.elapsed() / ($n as u32)
    }};
}

/// Ambil jumlah detik (`f64`) dari sebuah `Duration`.
#[macro_export]
macro_rules! duration_secs {
    ($dur:expr) => {
        $dur.as_secs_f64()
    };
}

/// Cek apakah suatu `Instant` sudah melewati `Duration` tertentu.
#[macro_export]
macro_rules! is_expired {
    ($instant:expr, $duration:expr) => {
        $instant.elapsed() >= $duration
    };
}
// Makro untuk debugging dan logging sederhana (tanpa dependency eksternal).

/// Seperti `dbg!` bawaan tapi mengembalikan nilai dan mencetak ke stderr dengan format ringkas.
#[macro_export]
macro_rules! dbgp {
    ($val:expr) => {{
        let __v = $val;
        eprintln!("[dbg] {}:{} `{}` = {:?}", file!(), line!(), stringify!($val), __v);
        __v
    }};
}

/// Cetak pesan level INFO ke stdout.
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {
        println!("[INFO] {}", format!($($arg)*))
    };
}

/// Cetak pesan level WARN ke stdout.
#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {
        println!("[WARN] {}", format!($($arg)*))
    };
}

/// Cetak pesan level ERROR ke stderr.
#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {
        eprintln!("[ERROR] {}", format!($($arg)*))
    };
}

/// Cetak pesan level DEBUG, hanya aktif pada build debug (`debug_assertions`).
#[macro_export]
macro_rules! log_debug {
    ($($arg:tt)*) => {
        if cfg!(debug_assertions) {
            println!("[DEBUG] {}", format!($($arg)*));
        }
    };
}

/// Cetak lokasi kode saat ini (`file:line:column`), berguna untuk melacak eksekusi.
#[macro_export]
macro_rules! here {
    () => {
        println!("[here] {}:{}:{}", file!(), line!(), column!())
    };
}

/// Cetak nama variabel beserta nilainya (debug), bisa lebih dari satu.
/// `cos::print_vars!(a, b, c);`
#[macro_export]
macro_rules! print_vars {
    ($($var:expr),+ $(,)?) => {
        $(println!("{} = {:?}", stringify!($var), $var);)+
    };
}

/// Seperti `todo!()` bawaan tapi dengan pesan custom yang lebih jelas.
#[macro_export]
macro_rules! todo_msg {
    ($msg:expr) => {
        panic!("TODO: {}", $msg)
    };
}

/// `println!` yang hanya aktif pada build debug (dihilangkan sepenuhnya saat release).
#[macro_export]
macro_rules! cfg_println {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        println!($($arg)*);
    };
}

/// Seperti `assert!` tapi dengan pesan format custom yang lebih deskriptif.
#[macro_export]
macro_rules! assert_msg {
    ($cond:expr, $($arg:tt)*) => {
        if !($cond) {
            panic!($($arg)*);
        }
    };
}
// Makro untuk operasi file & IO sederhana.

/// Baca isi file sebagai `String`, atau kembalikan nilai default jika gagal.
#[macro_export]
macro_rules! read_file_or {
    ($path:expr, $default:expr) => {
        ::std::fs::read_to_string($path).unwrap_or_else(|_| $default.to_string())
    };
}

/// Tulis (timpa) isi file dengan konten tertentu.
#[macro_export]
macro_rules! write_file {
    ($path:expr, $content:expr) => {
        ::std::fs::write($path, $content)
    };
}

/// Tambahkan (append) konten ke akhir file, buat file jika belum ada.
#[macro_export]
macro_rules! append_file {
    ($path:expr, $content:expr) => {{
        use ::std::io::Write;
        ::std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open($path)
            .and_then(|mut __f| __f.write_all($content.as_bytes()))
    }};
}

/// Cek apakah sebuah path merupakan file yang ada.
#[macro_export]
macro_rules! file_exists {
    ($path:expr) => {
        ::std::path::Path::new($path).is_file()
    };
}

/// Cek apakah sebuah path merupakan direktori yang ada.
#[macro_export]
macro_rules! dir_exists {
    ($path:expr) => {
        ::std::path::Path::new($path).is_dir()
    };
}

/// Baca file baris per baris menjadi `Vec<String>`.
#[macro_export]
macro_rules! read_lines_vec {
    ($path:expr) => {
        ::std::fs::read_to_string($path)
            .map(|__s| __s.lines().map(|__l| __l.to_string()).collect::<Vec<String>>())
    };
}

/// Buat direktori beserta parent-nya, anggap sukses walau direktori sudah ada.
#[macro_export]
macro_rules! create_dir_all_ok {
    ($path:expr) => {{
        match ::std::fs::create_dir_all($path) {
            Ok(_) => true,
            Err(__e) if __e.kind() == ::std::io::ErrorKind::AlreadyExists => true,
            Err(_) => false,
        }
    }};
}

/// Ambil ukuran file dalam byte.
#[macro_export]
macro_rules! file_size {
    ($path:expr) => {
        ::std::fs::metadata($path).map(|__m| __m.len())
    };
}
// Makro untuk konversi tipe data secara ringkas.

/// Parse string menjadi tipe tertentu, atau nilai default jika gagal.
/// `cos::parse_or!("42", i32, 0)`.
#[macro_export]
macro_rules! parse_or {
    ($s:expr, $ty:ty, $default:expr) => {
        $s.parse::<$ty>().unwrap_or($default)
    };
}

/// Bungkus nilai ke dalam `Box`.
#[macro_export]
macro_rules! into_box {
    ($val:expr) => {
        Box::new($val)
    };
}

/// Bungkus nilai ke dalam `Rc`.
#[macro_export]
macro_rules! into_rc {
    ($val:expr) => {
        ::std::rc::Rc::new($val)
    };
}

/// Bungkus nilai ke dalam `Arc`.
#[macro_export]
macro_rules! into_arc {
    ($val:expr) => {
        ::std::sync::Arc::new($val)
    };
}

/// Cast nilai numerik ke `f64`.
#[macro_export]
macro_rules! as_f64 {
    ($val:expr) => {
        $val as f64
    };
}

/// Cast nilai numerik ke `i64`.
#[macro_export]
macro_rules! as_i64 {
    ($val:expr) => {
        $val as i64
    };
}

/// Ubah slice byte menjadi string heksadesimal.
#[macro_export]
macro_rules! bytes_to_hex {
    ($bytes:expr) => {{
        $bytes.iter().map(|__b| format!("{:02x}", __b)).collect::<String>()
    }};
}

/// Ubah `bool` menjadi `1` atau `0`.
#[macro_export]
macro_rules! bool_to_int {
    ($val:expr) => {
        if $val { 1 } else { 0 }
    };
}

/// Ubah `Option<T>` menjadi `Vec<T>` (kosong jika `None`, satu elemen jika `Some`).
#[macro_export]
macro_rules! option_to_vec {
    ($opt:expr) => {
        match $opt {
            Some(__v) => vec![__v],
            None => vec![],
        }
    };
}

// ─── ToBytes trait ────────────────────────────────────────────────────────────

/// Trait utama: setiap tipe yang mengimplementasikan ini
/// bisa dikonversi menjadi `Vec<u8>` secara eksplisit & aman.
pub trait ToBytes {
    fn to_bytes(&self) -> Vec<u8>;
}

// ---- serde_json::Value ----
impl ToBytes for serde_json::Value {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            serde_json::Value::Null => Vec::new(),
            serde_json::Value::Bool(b) => vec![*b as u8],
            serde_json::Value::Number(n) => n.to_string().into_bytes(),
            serde_json::Value::String(s) => s.as_bytes().to_vec(),
            serde_json::Value::Array(_) | serde_json::Value::Object(_) => self.to_string().into_bytes(),
        }
    }
}

// ---- string-like ----
impl ToBytes for str {
    fn to_bytes(&self) -> Vec<u8> { self.as_bytes().to_vec() }
}
impl ToBytes for String {
    fn to_bytes(&self) -> Vec<u8> { self.as_bytes().to_vec() }
}

// ---- byte-like ----
impl ToBytes for [u8] {
    fn to_bytes(&self) -> Vec<u8> { self.to_vec() }
}
impl ToBytes for Vec<u8> {
    fn to_bytes(&self) -> Vec<u8> { self.clone() }
}

// ---- angka & bool ----
macro_rules! impl_to_bytes_for_num {
    ($($t:ty),*) => {
        $(
            impl ToBytes for $t {
                fn to_bytes(&self) -> Vec<u8> {
                    self.to_string().into_bytes()
                }
            }
        )*
    };
}
impl_to_bytes_for_num!(i8, i16, i32, i64, i128, u8, u16, u32, u64, u128, f32, f64, bool);

// ---- Option<T> ----
impl<T: ToBytes> ToBytes for Option<T> {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            Some(v) => v.to_bytes(),
            None => Vec::new(),
        }
    }
}

// ---- &T blanket impl ----
impl<T: ToBytes> ToBytes for &T {
    fn to_bytes(&self) -> Vec<u8> {
        (*self).to_bytes()
    }
}

/// Konversi nilai menjadi `Vec<u8>` (bytes).
///
/// ```
/// let b = cos::to_bytes!("hello");
/// let b = cos::to_bytes!(serde_json::json!({"key": "value"}));
/// let b = cos::to_bytes!(42u64);
/// ```
#[macro_export]
macro_rules! to_bytes {
    ($value:expr) => {
        $crate::index::ToBytes::to_bytes(&$value)
    };
}

/// Ubah `Result<T, E>` menjadi `Option<T>` (alias singkat untuk `.ok()`).
#[macro_export]
macro_rules! result_to_option {
    ($res:expr) => {
        $res.ok()
    };
}
// Makro serbaguna lainnya yang tidak masuk kategori spesifik.

/// Tukar dua variabel `mut` jika kondisi terpenuhi.
#[macro_export]
macro_rules! swap_if {
    ($cond:expr, $a:expr, $b:expr) => {
        if $cond {
            ::std::mem::swap(&mut $a, &mut $b);
        }
    };
}

/// Ambil nilai default dari sebuah tipe yang mengimplementasikan `Default`.
#[macro_export]
macro_rules! default_val {
    ($ty:ty) => {
        <$ty as Default>::default()
    };
}

/// Buat `&'static str` dari hasil `format!(...)` (dengan sengaja "membocorkan" memori,
/// cocok untuk kasus yang memang butuh string berumur statis).
#[macro_export]
macro_rules! static_str {
    ($($arg:tt)*) => {
        Box::leak(format!($($arg)*).into_boxed_str()) as &'static str
    };
}

/// Ambil `(min, max)` dari sebuah iterator, hasilnya `Option<(T, T)>` (`None` jika kosong).
#[macro_export]
macro_rules! min_max {
    ($iter:expr) => {{
        let mut __it = $iter.into_iter();
        __it.next().map(|__first| {
            __it.fold((__first, __first), |(__mn, __mx), __x| {
                (
                    if __x < __mn { __x } else { __mn },
                    if __x > __mx { __x } else { __mx },
                )
            })
        })
    }};
}

/// Ambil nama tipe dari sebuah nilai (untuk debugging).
#[macro_export]
macro_rules! type_name_of {
    ($val:expr) => {{
        fn __cos_type_name_of<T>(_: &T) -> &'static str {
            ::std::any::type_name::<T>()
        }
        __cos_type_name_of(&$val)
    }};
}

/// Buat fungsi accessor singleton sederhana berbasis `OnceLock`.
/// `cos::lazy_static_simple!(config: Config = Config::load());`
/// lalu panggil dengan `config()`.
#[macro_export]
macro_rules! lazy_static_simple {
    ($name:ident : $ty:ty = $init:expr) => {
        fn $name() -> &'static $ty {
            static __COS_CELL: ::std::sync::OnceLock<$ty> = ::std::sync::OnceLock::new();
            __COS_CELL.get_or_init(|| $init)
        }
    };
}

/// Buat array tetap berisi nilai yang sama sebanyak `n` (alias untuk `[val; n]`).
#[macro_export]
macro_rules! array_of {
    ($val:expr; $n:expr) => {
        [$val; $n]
    };
}

/// Rangkai (chain) beberapa iterator menjadi satu iterator.
#[macro_export]
macro_rules! chain_iters {
    ($first:expr, $($rest:expr),+ $(,)?) => {
        $first.into_iter()$(.chain($rest.into_iter()))+
    };
}

/// Ratakan `Vec<Vec<T>>` (atau iterator bersarang lain) menjadi satu `Vec<T>`.
#[macro_export]
macro_rules! flatten_vec {
    ($v:expr) => {
        $v.into_iter().flatten().collect::<Vec<_>>()
    };
}

/// Tidak melakukan apa-apa, berguna sebagai placeholder/stub.
#[macro_export]
macro_rules! noop {
    () => {{}};
}

// ===========================================================================
// STRING — Operasi string ringkas tambahan.
// ===========================================================================

/// `contains!("haystack", "needle")` — cek apakah string mengandung substring.
#[macro_export]
macro_rules! contains {
    ($haystack:expr, $needle:expr) => {
        $haystack.contains($needle)
    };
}

/// `replace_all!("text", "pattern", "replacement")` — ganti semua kemunculan.
#[macro_export]
macro_rules! replace_all {
    ($text:expr, $from:expr, $to:expr) => {
        $text.replace($from, $to)
    };
}

/// `split_vec!("a,b,c", ",")` — split string menjadi `Vec<&str>`.
#[macro_export]
macro_rules! split_vec {
    ($text:expr, $sep:expr) => {
        $text.split($sep).collect::<Vec<_>>()
    };
}

// ===========================================================================
// COLLECTIONS — Operasi collection tambahan.
// ===========================================================================

/// `filter_map!(iter, |x| ...)` — shorthand untuk `iter.filter_map(f).collect::<Vec<_>>()`.
#[macro_export]
macro_rules! filter_map {
    ($iter:expr, $f:expr) => {
        $iter.into_iter().filter_map($f).collect::<Vec<_>>()
    };
}

/// `sort_by!(vec, |a, b| a.cmp(b))` — sort vector in-place dengan comparator.
#[macro_export]
macro_rules! sort_by {
    ($vec:expr, $cmp:expr) => {
        $vec.sort_by($cmp)
    };
}

/// `unique!(iter)` — hapus duplikat, menghasilkan `Vec<T>`.
#[macro_export]
macro_rules! unique {
    ($iter:expr) => {{
        let mut __seen = std::collections::HashSet::new();
        $iter.into_iter().filter(|x| __seen.insert(x.clone())).collect::<Vec<_>>()
    }};
}

/// `partition!(iter, |x| bool)` — split menjadi `(true_vec, false_vec)`.
#[macro_export]
macro_rules! partition {
    ($iter:expr, $pred:expr) => {{
        let (__a, __b): (Vec<_>, Vec<_>) = $iter.into_iter().partition($pred);
        (__a, __b)
    }};
}

// ===========================================================================
// RANDOM — Random number generator sederhana tanpa crate tambahan.
// Menggunakan timestamp + counter sebagai seed.
// ===========================================================================

/// `rand_range!(min, max)` — bilangan random integer `[min, max)` (inklusif min, ekslusif max).
#[macro_export]
macro_rules! rand_range {
    ($min:expr, $max:expr) => {{
        use std::sync::atomic::{AtomicU64, Ordering};
        static __COS_RAND_COUNTER: AtomicU64 = AtomicU64::new(0);
        let __min: i128 = $min as i128;
        let __max: i128 = $max as i128;
        let __counter = __COS_RAND_COUNTER.fetch_add(1, Ordering::Relaxed);
        let __seed = __counter
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407)
            .wrapping_add(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos() as u64,
            );
        let __range = (__max - __min).max(1) as u128;
        let __result = (__seed as u128 % __range) as i128;
        (__min + __result) as i64
    }};
}

/// `rand_bool!()` — boolean random (50/50).
#[macro_export]
macro_rules! rand_bool {
    () => {
        $crate::rand_range!(0, 2) == 0
    };
}

/// `rand_choice!(a, b, ...)` — pilih salah satu dari beberapa nilai secara random.
#[macro_export]
macro_rules! rand_choice {
    ($($val:expr),+ $(,)?) => {{
        let __vals = [$($val),+];
        let __idx = $crate::rand_range!(0, __vals.len() as i64) as usize;
        __vals[__idx].clone()
    }};
}

// ===========================================================================
// REGEX — Operasi regex ringkas (memerlukan crate `regex`).
// ===========================================================================

/// `is_match!("text", r"pattern")` — cek apakah string cocok dengan regex.
#[macro_export]
macro_rules! is_match {
    ($text:expr, $pattern:expr) => {{
        ::regex::Regex::new($pattern)
            .expect("invalid regex pattern")
            .is_match($text)
    }};
}

/// `capture!("text", r"pattern")` — ambil capture group pertama (returns `Option<&str>`).
#[macro_export]
macro_rules! capture {
    ($text:expr, $pattern:expr) => {{
        let __re = ::regex::Regex::new($pattern).expect("invalid regex pattern");
        __re.captures($text).and_then(|__c| __c.get(1)).map(|__m| __m.as_str())
    }};
}

/// `find_all!("text", r"pattern")` — ambil semua match sebagai `Vec<&str>`.
#[macro_export]
macro_rules! find_all {
    ($text:expr, $pattern:expr) => {{
        let __re = ::regex::Regex::new($pattern).expect("invalid regex pattern");
        __re.find_iter($text).map(|__m| __m.as_str()).collect::<Vec<_>>()
    }};
}

// ===========================================================================
// PROCESS — Jalankan shell command.
// ===========================================================================

/// `cmd!("ls", "-la")` — jalankan command, return `Result<Output>`.
#[macro_export]
macro_rules! cmd {
    ($program:expr $(, $arg:expr)* $(,)?) => {
        ::std::process::Command::new($program)$(.arg($arg))*.output()
    };
}

/// `cmd_output!("ls", "-la")` — jalankan command, return stdout sebagai `String` (panic jika gagal).
#[macro_export]
macro_rules! cmd_output {
    ($program:expr $(, $arg:expr)* $(,)?) => {{
        let __output = $crate::cmd!($program $(, $arg)*).expect(
            concat!("failed to execute: ", $program)
        );
        String::from_utf8(__output.stdout).expect("invalid utf-8 in stdout")
    }};
}

// ===========================================================================
// PATH — Operasi path ringkas.
// ===========================================================================

/// `path_join!("dir", "file.txt")` — join path components.
#[macro_export]
macro_rules! path_join {
    ($($component:expr),+ $(,)?) => {{
        let mut __p = ::std::path::PathBuf::new();
        $( __p.push($component); )+
        __p
    }};
}

/// `path_exists!("some/path")` — cek apakah path ada (file atau direktori).
#[macro_export]
macro_rules! path_exists {
    ($path:expr) => {
        ::std::path::Path::new($path).exists()
    };
}

// ===========================================================================
// ATOMIC — Wrapper untuk Atomic types tanpa boilerplate.
// ===========================================================================

/// `atomic!(AtomicU64, 0)` — deklarasi atomic variable dengan initial value.
/// Variable harus di-declare sebagai `static`.
///
/// # Contoh
/// ```rust
/// static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// ```
/// Atau gunakan macro:
/// ```ignore
/// cos::atomic_u64!(MY_COUNTER, 0);
/// ```
#[macro_export]
macro_rules! atomic_u64 {
    ($name:ident, $init:expr) => {
        static $name: ::std::sync::atomic::AtomicU64 = ::std::sync::atomic::AtomicU64::new($init);
    };
}

/// `atomic_bool!(NAME, false)` — deklarasi AtomicBool.
#[macro_export]
macro_rules! atomic_bool {
    ($name:ident, $init:expr) => {
        static $name: ::std::sync::atomic::AtomicBool = ::std::sync::atomic::AtomicBool::new($init);
    };
}

/// `atomic_i64!(NAME, 0)` — deklarasi AtomicI64.
#[macro_export]
macro_rules! atomic_i64 {
    ($name:ident, $init:expr) => {
        static $name: ::std::sync::atomic::AtomicI64 = ::std::sync::atomic::AtomicI64::new($init);
    };
}

/// `atomic_store!(ATOMIC_VAR, value)` — store value ke atomic.
#[macro_export]
macro_rules! atomic_store {
    ($atomic:expr, $val:expr) => {
        $atomic.store($val, ::std::sync::atomic::Ordering::Relaxed)
    };
}

/// `atomic_load!(ATOMIC_VAR)` — load value dari atomic.
#[macro_export]
macro_rules! atomic_load {
    ($atomic:expr) => {
        $atomic.load(::std::sync::atomic::Ordering::Relaxed)
    };
}

/// `atomic_add!(ATOMIC_VAR, val)` — fetch_add + return new value.
#[macro_export]
macro_rules! atomic_add {
    ($atomic:expr, $val:expr) => {
        $atomic.fetch_add($val, ::std::sync::atomic::Ordering::Relaxed)
    };
}

/// `atomic_cas!(ATOMIC_VAR, current, new)` — compare-and-swap.
#[macro_export]
macro_rules! atomic_cas {
    ($atomic:expr, $current:expr, $new:expr) => {
        $atomic.compare_exchange(
            $current,
            $new,
            ::std::sync::atomic::Ordering::Relaxed,
            ::std::sync::atomic::Ordering::Relaxed,
        )
    };
}

// ===========================================================================
// THREADING — Parallel execution ringkas.
// ===========================================================================

/// `thread_spawn!(|| { ... })` — spawn thread, return `JoinHandle`.
#[macro_export]
macro_rules! thread_spawn {
    ($body:expr) => {
        ::std::thread::spawn($body)
    };
}

/// `parallel!(expr1, expr2, ...)` — jalankan beberapa closure di thread terpisah, tunggu semua selesai.
/// Menghasilkan `Vec<T>` dari hasil setiap closure.
///
/// # Contoh
/// ```ignore
/// let results = cos::parallel!(
///     || heavy_computation_a(),
///     || heavy_computation_b(),
///     || heavy_computation_c(),
/// );
/// ```
#[macro_export]
macro_rules! parallel {
    ($($body:expr),+ $(,)?) => {{
        let __handles: Vec<_> = vec![
            $( $crate::thread_spawn!($body) ),+
        ];
        __handles
            .into_iter()
            .map(|__h| __h.join().expect("thread panicked"))
            .collect::<Vec<_>>()
    }};
}

// ===========================================================================
// Struct pendukung internal (dipakai oleh makro defer!). Jangan dipakai langsung.
// ===========================================================================

/// Guard internal yang dipakai oleh makro [`defer!`]. Jangan dipakai langsung.
#[doc(hidden)]
pub struct __DeferGuard<F: FnMut()> {
    f: F,
}

#[allow(dead_code)]
impl<F: FnMut()> __DeferGuard<F> {
    #[doc(hidden)]
    pub fn new(f: F) -> Self {
        Self { f }
    }
}

impl<F: FnMut()> Drop for __DeferGuard<F> {
    fn drop(&mut self) {
        (self.f)();
    }
}

#[cfg(test)]
mod test {
    #[test]
    fn test_hashmap() {
        let m = hashmap! { "a" => 1, "b" => 2 };
        assert_eq!(m["a"], 1);
        assert_eq!(m["b"], 2);
    }

    #[test]
    fn test_hashset() {
        let s = hashset! { 1, 2, 3 };
        assert!(s.contains(&1));
        assert_eq!(s.len(), 3);
    }

    #[test]
    fn test_vec_string() {
        let v = vec_string!["hello", "world"];
        assert_eq!(v, vec!["hello".to_string(), "world".to_string()]);
    }

    #[test]
    fn test_concat_str() {
        assert_eq!(concat_str!("a", "b", "c"), "abc");
    }

    #[test]
    fn test_upper_lower() {
        assert_eq!(upper!("hello"), "HELLO");
        assert_eq!(lower!("WORLD"), "world");
    }

    #[test]
    fn test_is_blank() {
        assert!(is_blank!("  "));
        assert!(!is_blank!("a"));
    }

    #[test]
    fn test_slugify() {
        assert_eq!(slugify!("Hello World!"), "hello-world");
    }

    #[test]
    fn test_mask_str() {
        assert_eq!(mask_str!("password123", 3), "pas********");
    }

    #[test]
    fn test_clamp() {
        assert_eq!(clamp!(15, 0, 10), 10);
        assert_eq!(clamp!(-5, 0, 10), 0);
        assert_eq!(clamp!(5, 0, 10), 5);
    }

    #[test]
    fn test_avg() {
        assert_eq!(avg!(10, 20, 30), 20.0);
    }

    #[test]
    fn test_is_even_is_odd() {
        assert!(is_even!(4));
        assert!(!is_even!(3));
        assert!(is_odd!(3));
        assert!(!is_odd!(4));
    }

    #[test]
    fn test_round_to() {
        assert_eq!(round_to!(3.14159, 2), 3.14);
    }

    #[test]
    fn test_format_bytes() {
        let s = format_bytes!(1536);
        assert!(s.contains("1.50"));
    }

    #[test]
    fn test_counter() {
        let c = counter!(vec!["a", "b", "a"]);
        assert_eq!(c[&"a"], 2);
        assert_eq!(c[&"b"], 1);
    }

    #[test]
    fn test_merge_maps() {
        let a = hashmap! { "x" => 1 };
        let b = hashmap! { "y" => 2 };
        let merged = merge_maps!(a, b);
        assert_eq!(merged.len(), 2);
    }

    #[test]
    fn test_pluralize() {
        assert_eq!(pluralize!(1, "item", "items"), "item");
        assert_eq!(pluralize!(2, "item", "items"), "items");
    }

    #[test]
    fn test_word_count() {
        assert_eq!(word_count!("hello world foo"), 3);
    }

    #[test]
    fn test_join_str() {
        assert_eq!(join_str!(vec!["a", "b", "c"], ","), "a,b,c");
    }

    #[test]
    fn test_str_repeat() {
        assert_eq!(str_repeat!("ab", 3), "ababab");
    }

    #[test]
    fn test_truncate_str() {
        assert_eq!(truncate_str!("abcdef", 3), "abc...");
    }

    #[test]
    fn test_reverse_str() {
        assert_eq!(reverse_str!("abc"), "cba");
    }

    #[test]
    fn test_lerp() {
        assert_eq!(lerp!(0, 100, 0.5), 50.0);
    }

    #[test]
    fn test_sq_octopus() {
        assert_eq!(sq!(5), 25);
        assert_eq!(octopus!(3), 27);
    }

    #[test]
    fn test_abs_diff() {
        assert_eq!(abs_diff!(5, 8), 3);
        assert_eq!(abs_diff!(8, 5), 3);
    }

    #[test]
    fn test_is_between() {
        assert!(is_between!(5, 1, 10));
        assert!(!is_between!(15, 1, 10));
    }

    #[test]
    fn test_min_max() {
        let r = min_max!(vec![3, 1, 4, 1, 5]);
        assert_eq!(r, Some((1, 5)));
    }

    #[test]
    fn test_parse_or() {
        assert_eq!(parse_or!("42", i32, 0), 42);
        assert_eq!(parse_or!("abc", i32, 0), 0);
    }

    #[test]
    fn test_option_to_vec() {
        assert_eq!(option_to_vec!(Some(5)), vec![5]);
        let empty: Vec<i32> = option_to_vec!(None::<i32>);
        assert!(empty.is_empty());
    }

    #[test]
    fn test_result_to_option() {
        assert_eq!(result_to_option!(Ok::<i32, &str>(42)), Some(42));
        assert_eq!(result_to_option!(Err::<i32, &str>("err")), None);
    }

    #[test]
    fn test_bool_to_int() {
        assert_eq!(bool_to_int!(true), 1);
        assert_eq!(bool_to_int!(false), 0);
    }

    #[test]
    fn test_array_of() {
        assert_eq!(array_of!(0; 3), [0, 0, 0]);
    }

    #[test]
    fn test_flatten_vec() {
        assert_eq!(flatten_vec!(vec![vec![1, 2], vec![3]]), vec![1, 2, 3]);
    }

    #[test]
    fn test_type_name_of() {
        let name = type_name_of!(42);
        assert!(name.contains("i32"));
    }

    #[test]
    fn test_map_get_or() {
        let m = hashmap! { "a" => 1 };
        assert_eq!(map_get_or!(m, "a", 0), 1);
        assert_eq!(map_get_or!(m, "b", 0), 0);
    }

    #[test]
    fn test_first_or_last_or() {
        let v = vec![10, 20, 30];
        assert_eq!(first_or!(v.iter(), &0), &10);
        assert_eq!(last_or!(v.iter(), &0), &30);
    }

    #[test]
    fn test_dedup_vec() {
        assert_eq!(dedup_vec!(vec![1, 1, 2, 3, 3]), vec![1, 2, 3]);
    }

    #[test]
    fn test_capitalize() {
        assert_eq!(capitalize!("hello"), "Hello");
    }

    #[test]
    fn test_str_contains_any() {
        assert!(str_contains_any!("abcde", ["x", "c"]));
        assert!(!str_contains_any!("abcde", ["x", "y"]));
    }

    #[test]
    fn test_str_starts_with_any() {
        assert!(str_starts_with_any!("hello", ["h", "x"]));
        assert!(!str_starts_with_any!("hello", ["x", "y"]));
    }

    #[test]
    fn test_percent() {
        assert_eq!(percent!(25, 200), 12.5);
    }

    #[test]
    fn test_sum_of() {
        assert_eq!(sum_of!(1, 2, 3, 4), 10);
    }

    #[test]
    fn test_max_of_min_of() {
        assert_eq!(max_of!(3, 7, 2), 7);
        assert_eq!(min_of!(3, 7, 2), 2);
    }

    #[test]
    fn test_defer_executes_on_scope_end() {
        use std::cell::Cell;
        let flag = Cell::new(false);
        {
            let _g = flag.clone();
            defer!({
                flag.set(true);
            });
            assert!(!flag.get());
        }
        assert!(flag.get());
    }

    #[test]
    fn test_contains() {
        assert!(contains!("hello world", "world"));
        assert!(!contains!("hello", "xyz"));
    }

    #[test]
    fn test_replace_all() {
        assert_eq!(replace_all!("aabbcc", "b", "x"), "aaxxcc");
    }

    #[test]
    fn test_split_vec() {
        assert_eq!(split_vec!("a,b,c", ","), vec!["a", "b", "c"]);
    }

    #[test]
    fn test_filter_map() {
        let r = filter_map!(vec![1, 2, 3, 4], |x| if x % 2 == 0 { Some(x * 10) } else { None });
        assert_eq!(r, vec![20, 40]);
    }

    #[test]
    fn test_sort_by() {
        let mut v = vec![3, 1, 2];
        sort_by!(v, |a, b| a.cmp(b));
        assert_eq!(v, vec![1, 2, 3]);
    }

    #[test]
    fn test_unique() {
        assert_eq!(unique!(vec![1, 2, 2, 3, 3, 3]), vec![1, 2, 3]);
    }

    #[test]
    fn test_partition() {
        let (evens, odds) = partition!(vec![1, 2, 3, 4, 5, 6], |x| x % 2 == 0);
        assert_eq!(evens, vec![2, 4, 6]);
        assert_eq!(odds, vec![1, 3, 5]);
    }

    #[test]
    fn test_rand_range() {
        for _ in 0..100 {
            let r = rand_range!(0, 10);
            assert!(r >= 0 && r < 10, "got {r}");
        }
    }

    #[test]
    fn test_rand_bool() {
        let mut seen_true = false;
        let mut seen_false = false;
        for _ in 0..200 {
            if rand_bool!() { seen_true = true; } else { seen_false = true; }
        }
        assert!(seen_true && seen_false);
    }

    #[test]
    fn test_is_match() {
        assert!(is_match!("hello123", r"\d+"));
        assert!(!is_match!("hello", r"^\d+$"));
    }

    #[test]
    fn test_capture() {
        assert_eq!(capture!("foo123bar", r"(\d+)"), Some("123"));
        assert_eq!(capture!("no digits", r"(\d+)"), None);
    }

    #[test]
    fn test_find_all() {
        assert_eq!(find_all!("a1b2c3", r"\d"), vec!["1", "2", "3"]);
    }

    #[test]
    fn test_cmd_output() {
        let out = cmd_output!("cmd", "/C", "echo", "hello");
        assert!(out.contains("hello"));
    }

    #[test]
    fn test_path_join() {
        let p = path_join!("a", "b", "c.txt");
        assert_eq!(p, std::path::PathBuf::from("a/b/c.txt"));
    }

    #[test]
    fn test_path_exists() {
        assert!(path_exists!("."));
        assert!(!path_exists!("nonexistent_path_12345"));
    }

    atomic_u64!(__TEST_COUNTER, 0);
    atomic_bool!(__TEST_FLAG, false);

    #[test]
    fn test_atomic_u64() {
        atomic_store!(__TEST_COUNTER, 42);
        assert_eq!(atomic_load!(__TEST_COUNTER), 42);
        atomic_add!(__TEST_COUNTER, 8);
        assert_eq!(atomic_load!(__TEST_COUNTER), 50);
    }

    #[test]
    fn test_atomic_bool() {
        atomic_store!(__TEST_FLAG, true);
        assert!(atomic_load!(__TEST_FLAG));
        atomic_store!(__TEST_FLAG, false);
        assert!(!atomic_load!(__TEST_FLAG));
    }

    #[test]
    fn test_thread_spawn() {
        let h = thread_spawn!(|| 42);
        assert_eq!(h.join().unwrap(), 42);
    }

    #[test]
    fn test_parallel() {
        let results = parallel!(
            || 1 + 1,
            || 2 + 2,
            || 3 + 3,
        );
        assert_eq!(results, vec![2, 4, 6]);
    }
}
