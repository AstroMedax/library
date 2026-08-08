# cos — Kumpulan Makro Utilitas Rust

`cos` adalah kumpulan **114+ makro utilitas** untuk Rust, disatukan dalam satu file agar mudah dipakai di proyek mana pun.

## Instalasi / Cara Pakai

### Sebagai modul tunggal
```rust
// main.rs atau lib.rs
#[path = "path/to/cos/index.rs"]
mod cos;
```

### Sebagai crate
Taruh `index.rs` sebagai `src/lib.rs` pada project baru (`cargo init --lib`).

Semua makro diekspor dengan `#[macro_export]`, jadi bisa dipanggil langsung:
```rust
let port = cos::getenv!("PORT", "8080");
let m = cos::hashmap!{ "a" => 1, "b" => 2 };
```

---

## Daftar Makro per Kategori

### 1. Environment Variable

| Makro | Fungsi | Contoh |
|-------|--------|--------|
| `getenv!("KEY")` | Ambil env var, panic jika tidak ada | `cos::getenv!("PORT")` |
| `getenv!("KEY", "default")` | Ambil env var dengan default | `cos::getenv!("PORT", "8080")` |
| `env_opt!("KEY")` | Ambil sebagai `Option<String>` | `cos::env_opt!("PORT")` |
| `env_int!("KEY", 0)` | Ambil sebagai `i64` | `cos::env_int!("PORT", 3000)` |
| `env_f64!("KEY", 0.0)` | Ambil sebagai `f64` | `cos::env_f64!("RATE", 1.5)` |
| `env_bool!("KEY", false)` | Ambil sebagai `bool` (menerima "1","true","yes","on") | `cos::env_bool!("DEBUG", false)` |
| `env_exists!("KEY")` | Cek apakah env var ada | `cos::env_exists!("PORT")` |
| `env_set!("KEY", "val")` | Set env var untuk proses saat ini | `cos::env_set!("PORT", "9090")` |

---

### 2. Control Flow

| Makro | Fungsi | Contoh |
|-------|--------|--------|
| `bail!("msg")` | Early return `Err(...)`, mirip anyhow | `bail!("gagal load config")` |
| `ensure!(cond, "msg")` | Assert + return `Err` jika false | `ensure!(n > 0, "n harus positif")` |
| `unwrap_or_return!(opt)` | Unwrap Option, return jika None | `unwrap_or_return!(get_value())` |
| `unwrap_or_return!(opt, val)` | Unwrap Option, return `val` jika None | `unwrap_or_return!(opt, 0)` |
| `result_or_return!(res)` | Unwrap Result, return jika Err | `result_or_return!(parse())` |
| `unwrap_or_continue!(opt)` | Unwrap di loop, continue jika None | `unwrap_or_continue!(iter.next())` |
| `unwrap_or_break!(opt)` | Unwrap di loop, break jika None | `unwrap_or_break!(iter.next())` |
| `unless!(cond, { body })` | Jalankan block jika kondisi false | `unless!(is_empty, { process(); })` |
| `retry!(n, expr)` | Ulangi expression sampai Ok atau n kali | `retry!(3, connect())` |
| `defer!(body)` | Jalankan saat scope berakhir (mirip Go defer) | `defer!(println!("selesai"))` |
| `once!(body)` | Jalankan block hanya sekali | `once!(println!("init"))` |
| `loop_n!(n, { body })` | Loop n kali | `loop_n!(5, { print!("."); })` |
| `loop_n!(i in n, { body })` | Loop n kali dengan index | `loop_n!(i in 3, { println!("{i}"); })` |
| `matches_or!(expr, pat, else)` | Pattern match, jalankan else jika tidak cocok | `matches_or!(x, Some(_), return)` |

---

### 3. Collections

| Makro | Fungsi | Contoh |
|-------|--------|--------|
| `hashmap!{ k => v }` | Buat HashMap | `hashmap!{"a" => 1}` |
| `hashset!{ v }` | Buat HashSet | `hashset!{1, 2, 3}` |
| `btreemap!{ k => v }` | Buat BTreeMap | `btreemap!{"x" => 10}` |
| `btreeset!{ v }` | Buat BTreeSet | `btreeset!{1, 2}` |
| `vecdeque!{ v }` | Buat VecDeque | `vecdeque!{1, 2, 3}` |
| `vec_string!{ v }` | Buat `Vec<String>` | `vec_string!["a", "b"]` |
| `counter!(iter)` | Hitung frekuensi elemen | `counter!(["a","b","a"])` |
| `map_get_or!(map, key, def)` | Ambil dari map dengan default | `map_get_or!(m, "x", 0)` |
| `merge_maps!(a, b)` | Gabung dua map (b menimpa a) | `merge_maps!(m1, m2)` |
| `first_or!(iter, def)` | Ambil elemen pertama dengan default | `first_or!(vec, "")` |
| `last_or!(iter, def)` | Ambil elemen terakhir dengan default | `last_or!(vec, "")` |
| `dedup_vec!(vec)` | Hapus duplikat bersebelahan | `dedup_vec!(vec![1,1,2])` |

---

### 4. String Manipulation

| Makro | Fungsi | Contoh |
|-------|--------|--------|
| `concat_str!(a, b, ...)` | Gabung beberapa nilai jadi String | `concat_str!("a", "b", "c")` |
| `str_repeat!(s, n)` | Ulangi string n kali | `str_repeat!("ha", 3)` → `"hahaha"` |
| `trim_all!(s)` | Trim whitespace | `trim_all!(" halo ")` |
| `upper!(s)` | Huruf besar | `upper!("halo")` → `"HALO"` |
| `lower!(s)` | Huruf kecil | `lower!("HALO")` → `"halo"` |
| `capitalize!(s)` | Kapitalisasi huruf pertama | `capitalize!("halo")` → `"Halo"` |
| `is_blank!(s)` | Cek apakah string kosong/whitespace | `is_blank!("  ")` → `true` |
| `truncate_str!(s, n)` | Potong + tambah "..." | `truncate_str!("abcdef", 3)` → `"abc..."` |
| `pluralize!(n, "satu", "banyak")` | Pilih tunggal/jamak | `pluralize!(1, "item", "items")` |
| `join_str!(iter, sep)` | Gabung iterator dengan separator | `join_str!(vec!["a","b"], ",")` |
| `format_bytes!(n)` | Format byte jadi KB/MB/GB | `format_bytes!(1536)` → `"1.50 KB"` |
| `str_contains_any!(s, [a,b])` | Cek substring (salah satu) | `str_contains_any!("abc", ["x","b"])` |
| `str_starts_with_any!(s, [a,b])` | Cek prefix | `str_starts_with_any!("abc", ["a","x"])` |
| `reverse_str!(s)` | Balik string | `reverse_str!("abc")` → `"cba"` |
| `word_count!(s)` | Hitung jumlah kata | `word_count!("hello world")` → `2` |
| `slugify!(s)` | Ubah jadi slug URL | `slugify!("Hello World!")` → `"hello-world"` |
| `mask_str!(s, n)` | Sembunyikan karakter | `mask_str!("password123", 3)` → `"pas********"` |

---

### 5. Matematika

| Makro | Fungsi | Contoh |
|-------|--------|--------|
| `clamp!(val, min, max)` | Batasi nilai | `clamp!(15, 0, 10)` → `10` |
| `max_of!(a, b, ...)` | Nilai maksimum | `max_of!(3, 7, 2)` → `7` |
| `min_of!(a, b, ...)` | Nilai minimum | `min_of!(3, 7, 2)` → `2` |
| `avg!(a, b, ...)` | Rata-rata | `avg!(10, 20, 30)` → `20.0` |
| `sum_of!(a, b, ...)` | Jumlahkan | `sum_of!(1, 2, 3)` → `6` |
| `percent!(part, total)` | Hitung persentase | `percent!(25, 200)` → `12.5` |
| `is_even!(n)` | Cek genap | `is_even!(4)` → `true` |
| `is_odd!(n)` | Cek ganjil | `is_odd!(3)` → `true` |
| `round_to!(val, dec)` | Bulatkan ke n desimal | `round_to!(3.14159, 2)` → `3.14` |
| `lerp!(a, b, t)` | Interpolasi linear | `lerp!(0, 100, 0.5)` → `50.0` |
| `sq!(x)` | Kuadrat | `sq!(5)` → `25` |
| `octopus!(x)` | Pangkat tiga | `octopus!(3)` → `27` |
| `abs_diff!(a, b)` | Selisih absolut | `abs_diff!(5, 8)` → `3` |
| `is_between!(val, min, cek range inklusif | `is_between!(5, 1, 10)` → `true` |
| `to_radians!(deg)` | Derajat ke radian | `to_radians!(180)` → `π` |
| `to_degrees!(rad)` | Radian ke derajat | `to_degrees!(π)` → `180` |
| `gcd!(a, b)` | FPB (GCD) | `gcd!(12, 8)` → `4` |
| `lcm!(a, b)` | KPK (LCM) | `lcm!(4, 6)` → `12` |

---

### 6. Waktu & Performa

| Makro | Fungsi | Contoh |
|-------|--------|--------|
| `now_ms!()` | Unix timestamp (ms) | `cos::now_ms!()` |
| `now_secs!()` | Unix timestamp (detik) | `cos::now_secs!()` |
| `timeit!(expr)` | Ukur waktu eksekusi → `(hasil, Duration)` | `let (r, d) = timeit!(heavy());` |
| `elapsed_since!(inst)` | Durasi dari Instant | `elapsed_since!(start)` |
| `sleep_ms!(ms)` | Tidur ms milidetik | `sleep_ms!(100)` |
| `sleep_secs!(s)` | Tidur s detik | `sleep_secs!(1)` |
| `stopwatch!("label", expr)` | Cetak durasi + return hasil | `stopwatch!("query", db.query())` |
| `bench!(n, expr)` | Rata-rata durasi n eksekusi | `bench!(1000, fib(20))` |
| `duration_secs!(dur)` | Durasi → f64 detik | `duration_secs!(d)` |
| `is_expired!(inst, dur)` | Cek apakah sudah expired | `is_expired!(start, Duration::from_secs(5))` |

---

### 7. Debug & Logging

| Makro | Fungsi | Contoh |
|-------|--------|--------|
| `dbgp!(val)` | Debug ringkas ke stderr + return val | `let x = dbgp!(compute());` |
| `log_info!("msg")` | Log INFO ke stdout | `log_info!("server started")` |
| `log_warn!("msg")` | Log WARN ke stdout | `log_warn!("cache miss")` |
| `log_error!("msg")` | Log ERROR ke stderr | `log_error!("connection failed")` |
| `log_debug!("msg")` | Log DEBUG (hanya debug build) | `log_debug!("x = {x}")` |
| `here!()` | Cetak lokasi kode saat ini | `here!()` → `[here] src/main.rs:10:5` |
| `print_vars!(a, b)` | Cetak nama + nilai variabel | `print_vars!(name, age)` |
| `todo_msg!("msg")` | Todo dengan pesan custom | `todo_msg!("implement this")` |
| `cfg_println!("msg")` | println hanya di debug build | `cfg_println!("debug mode")` |
| `assert_msg!(cond, "msg")` | Assert dengan pesan custom | `assert_msg!(x > 0, "x must be positive")` |

---

### 8. File & I/O

| Makro | Fungsi | Contoh |
|-------|--------|--------|
| `read_file_or!(path, def)` | Baca file atau default | `read_file_or!("config.txt", "")` |
| `write_file!(path, content)` | Tulis ke file | `write_file!("out.txt", "hello")` |
| `append_file!(path, content)` | Append ke file | `append_file!("log.txt", "line\n")` |
| `file_exists!(path)` | Cek file ada | `file_exists!("config.toml")` |
| `dir_exists!(path)` | Cek direktori ada | `dir_exists!("./data")` |
| `read_lines_vec!(path)` | Baca file jadi Vec<String> | `read_lines_vec!("data.csv")` |
| `create_dir_all_ok!(path)` | Buat direktori (ok jika sudah ada) | `create_dir_all_ok!("./out/dir")` |
| `file_size!(path)` | Ambil ukuran file (byte) | `file_size!("data.bin")` |

---

### 9. Konversi Tipe

| Makro | Fungsi | Contoh |
|-------|--------|--------|
| `parse_or!("42", i32, 0)` | Parse string ke tipe | `parse_or!("abc", i32, 0)` → `0` |
| `into_box!(val)` | Bungkus ke Box | `into_box!(42)` |
| `into_rc!(val)` | Bungkus ke Rc | `into_rc!("hello")` |
| `into_arc!(val)` | Bungkus ke Arc | `into_arc!(data)` |
| `as_f64!(val)` | Cast ke f64 | `as_f64!(42)` → `42.0` |
| `as_i64!(val)` | Cast ke i64 | `as_i64!(3.14)` → `3` |
| `bytes_to_hex!(bytes)` | Byte slice → hex string | `bytes_to_hex!(&[0xff, 0x00])` |
| `bool_to_int!(val)` | bool → 1/0 | `bool_to_int!(true)` → `1` |
| `option_to_vec!(opt)` | Option → Vec (0 atau 1 elemen) | `option_to_vec!(Some(5))` → `vec![5]` |
| `result_to_option!(res)` | Result → Option | `result_to_option!(Ok(42))` → `Some(42)` |

---

### 10. Serbaguna (Misc)

| Makro | Fungsi | Contoh |
|-------|--------|--------|
| `swap_if!(cond, a, tukar jika true | `swap_if!(flag, x, y)` |
| `default_val!(Type)` | Ambil nilai Default | `default_val!(Vec<i32>)` → `vec![]` |
| `static_str!("format")` | Buat `&'static str` dari format | `static_str!("val={}", 42)` |
| `min_max!(iter)` | Ambil (min, max) dari iter | `min_max!(vec![3,1,2])` → `Some((1,3))` |
| `type_name_of!(val)` | Ambil nama tipe | `type_name_of!(42)` → `"i32"` |
| `lazy_static_simple!(name = expr)` | Singleton berbasis OnceLock | `lazy_static_simple!(cfg = load());` |
| `array_of!(val; n)` | Array tetap [val; n] | `array_of!(0; 5)` → `[0,0,0,0,0]` |
| `chain_iters!(a, b, ...)` | Chain beberapa iterator | `chain_iters!(v1, v2, v3)` |
| `flatten_vec!(v)` | Ratakan Vec<Vec<T>> | `flatten_vec!(vec![vec![1],vec![2]])` |
| `noop!()` | Tidak melakukan apa-apa | `noop!()` |

---

## Contoh Penggunaan Lengkap

```rust
#[path = "cos/index.rs"]
mod cos;

fn main() {
    // Environment
    let port = cos::getenv!("PORT", "8080");
    let debug = cos::env_bool!("DEBUG", false);

    // Collections
    let mut config = cos::hashmap!{};
    config.insert("port", port.parse::<i32>().unwrap());

    // String
    let greeting = cos::concat_str!("Hello, ", cos::getenv!("USER", "World"), "!");
    let slug = cos::slugify!("Hello World! This is COS");
    let masked = cos::mask_str!("password123", 3);

    // Math
    let clamped = cos::clamp!(150, 0, 100);
    let avg = cos::avg!(80, 90, 70, 85);

    // Time
    let (result, elapsed) = cos::timeit!({
        std::thread::sleep(std::time::Duration::from_millis(100));
        42
    });
    cos::log_info!("took {:?}, result = {}", elapsed, result);

    // Debug
    cos::print_vars!(port, debug, slug, masked, clamped, avg);
}
```
