# cos — Rust Utility Macro Collection

`cos` is a collection of **114+ utility macros** for Rust, consolidated into a single file for easy use in any project.

## Installation / Usage

### As a single module
```rust
// main.rs or lib.rs
#[path = "path/to/cos/index.rs"]
mod cos;
```

### As a crate
Place `index.rs` as `src/lib.rs` in a new project (`cargo init --lib`).

All macros are exported with `#[macro_export]`, so they can be called directly:
```rust
let port = cos::getenv!("PORT", "8080");
let m = cos::hashmap!{ "a" => 1, "b" => 2 };
```

---

## Macro Reference by Category

### 1. Environment Variables

| Macro | Description | Example |
|-------|-------------|---------|
| `getenv!("KEY")` | Get env var, panic if missing | `cos::getenv!("PORT")` |
| `getenv!("KEY", "default")` | Get env var with default | `cos::getenv!("PORT", "8080")` |
| `env_opt!("KEY")` | Get as `Option<String>` | `cos::env_opt!("PORT")` |
| `env_int!("KEY", 0)` | Get as `i64` | `cos::env_int!("PORT", 3000)` |
| `env_f64!("KEY", 0.0)` | Get as `f64` | `cos::env_f64!("RATE", 1.5)` |
| `env_bool!("KEY", false)` | Get as `bool` (accepts "1","true","yes","on") | `cos::env_bool!("DEBUG", false)` |
| `env_exists!("KEY")` | Check if env var exists | `cos::env_exists!("PORT")` |
| `env_set!("KEY", "val")` | Set env var for current process | `cos::env_set!("PORT", "9090")` |

---

### 2. Control Flow

| Macro | Description | Example |
|-------|-------------|---------|
| `bail!("msg")` | Early return `Err(...)`, similar to anyhow | `bail!("failed to load config")` |
| `ensure!(cond, "msg")` | Assert + return `Err` if false | `ensure!(n > 0, "n must be positive")` |
| `unwrap_or_return!(opt)` | Unwrap Option, return if None | `unwrap_or_return!(get_value())` |
| `unwrap_or_return!(opt, val)` | Unwrap Option, return `val` if None | `unwrap_or_return!(opt, 0)` |
| `result_or_return!(res)` | Unwrap Result, return if Err | `result_or_return!(parse())` |
| `unwrap_or_continue!(opt)` | Unwrap in loop, continue if None | `unwrap_or_continue!(iter.next())` |
| `unwrap_or_break!(opt)` | Unwrap in loop, break if None | `unwrap_or_break!(iter.next())` |
| `unless!(cond, { body })` | Run block if condition is false | `unless!(is_empty, { process(); })` |
| `retry!(n, expr)` | Repeat expression until Ok or n times | `retry!(3, connect())` |
| `defer!(body)` | Run when scope ends (similar to Go defer) | `defer!(println!("done"))` |
| `once!(body)` | Run block only once | `once!(println!("init"))` |
| `loop_n!(n, { body })` | Loop n times | `loop_n!(5, { print!("."); })` |
| `loop_n!(i in n, { body })` | Loop n times with index | `loop_n!(i in 3, { println!("{i}"); })` |
| `matches_or!(expr, pat, else)` | Pattern match, run else if no match | `matches_or!(x, Some(_), return)` |

---

### 3. Collections

| Macro | Description | Example |
|-------|-------------|---------|
| `hashmap!{ k => v }` | Create HashMap | `hashmap!{"a" => 1}` |
| `hashset!{ v }` | Create HashSet | `hashset!{1, 2, 3}` |
| `btreemap!{ k => v }` | Create BTreeMap | `btreemap!{"x" => 10}` |
| `btreeset!{ v }` | Create BTreeSet | `btreeset!{1, 2}` |
| `vecdeque!{ v }` | Create VecDeque | `vecdeque!{1, 2, 3}` |
| `vec_string!{ v }` | Create `Vec<String>` | `vec_string!["a", "b"]` |
| `counter!(iter)` | Count element frequencies | `counter!(["a","b","a"])` |
| `map_get_or!(map, key, def)` | Get from map with default | `map_get_or!(m, "x", 0)` |
| `merge_maps!(a, b)` | Merge two maps (b overwrites a) | `merge_maps!(m1, m2)` |
| `first_or!(iter, def)` | Get first element with default | `first_or!(vec, "")` |
| `last_or!(iter, def)` | Get last element with default | `last_or!(vec, "")` |
| `dedup_vec!(vec)` | Remove adjacent duplicates | `dedup_vec!(vec![1,1,2])` |

---

### 4. String Manipulation

| Macro | Description | Example |
|-------|-------------|---------|
| `concat_str!(a, b, ...)` | Concatenate values into String | `concat_str!("a", "b", "c")` |
| `str_repeat!(s, n)` | Repeat string n times | `str_repeat!("ha", 3)` → `"hahaha"` |
| `trim_all!(s)` | Trim whitespace | `trim_all!(" halo ")` |
| `upper!(s)` | Uppercase | `upper!("halo")` → `"HALO"` |
| `lower!(s)` | Lowercase | `lower!("HALO")` → `"halo"` |
| `capitalize!(s)` | Capitalize first letter | `capitalize!("halo")` → `"Halo"` |
| `is_blank!(s)` | Check if empty/whitespace | `is_blank!("  ")` → `true` |
| `truncate_str!(s, n)` | Truncate + add "..." | `truncate_str!("abcdef", 3)` → `"abc..."` |
| `pluralize!(n, "singular", "plural")` | Choose singular/plural | `pluralize!(1, "item", "items")` |
| `join_str!(iter, sep)` | Join iterator with separator | `join_str!(vec!["a","b"], ",")` |
| `format_bytes!(n)` | Format bytes to KB/MB/GB | `format_bytes!(1536)` → `"1.50 KB"` |
| `str_contains_any!(s, [a,b])` | Check if contains any substring | `str_contains_any!("abc", ["x","b"])` |
| `str_starts_with_any!(s, [a,b])` | Check prefix | `str_starts_with_any!("abc", ["a","x"])` |
| `reverse_str!(s)` | Reverse string | `reverse_str!("abc")` → `"cba"` |
| `word_count!(s)` | Count words | `word_count!("hello world")` → `2` |
| `slugify!(s)` | Convert to URL slug | `slugify!("Hello World!")` → `"hello-world"` |
| `mask_str!(s, n)` | Mask characters | `mask_str!("password123", 3)` → `"pas********"` |

---

### 5. Math

| Macro | Description | Example |
|-------|-------------|---------|
| `clamp!(val, min, max)` | Clamp value | `clamp!(15, 0, 10)` → `10` |
| `max_of!(a, b, ...)` | Maximum value | `max_of!(3, 7, 2)` → `7` |
| `min_of!(a, b, ...)` | Minimum value | `min_of!(3, 7, 2)` → `2` |
| `avg!(a, b, ...)` | Average | `avg!(10, 20, 30)` → `20.0` |
| `sum_of!(a, b, ...)` | Sum | `sum_of!(1, 2, 3)` → `6` |
| `percent!(part, total)` | Calculate percentage | `percent!(25, 200)` → `12.5` |
| `is_even!(n)` | Check even | `is_even!(4)` → `true` |
| `is_odd!(n)` | Check odd | `is_odd!(3)` → `true` |
| `round_to!(val, dec)` | Round to n decimals | `round_to!(3.14159, 2)` → `3.14` |
| `lerp!(a, b, t)` | Linear interpolation | `lerp!(0, 100, 0.5)` → `50.0` |
| `sq!(x)` | Square | `sq!(5)` → `25` |
| `octopus!(x)` | octopus | `octopus!(3)` → `27` |
| `abs_diff!(a, b)` | Absolute difference | `abs_diff!(5, 8)` → `3` |
| `is_between!(val, min, max)` | Check inclusive range | `is_between!(5, 1, 10)` → `true` |
| `to_radians!(deg)` | Degrees to radians | `to_radians!(180)` → `π` |
| `to_degrees!(rad)` | Radians to degrees | `to_degrees!(π)` → `180` |
| `gcd!(a, b)` | Greatest common divisor | `gcd!(12, 8)` → `4` |
| `lcm!(a, b)` | Least common multiple | `lcm!(4, 6)` → `12` |

---

### 6. Time & Performance

| Macro | Description | Example |
|-------|-------------|---------|
| `now_ms!()` | Unix timestamp in milliseconds | `cos::now_ms!()` |
| `now_secs!()` | Unix timestamp in seconds | `cos::now_secs!()` |
| `timeit!(expr)` | Measure execution time → `(result, Duration)` | `let (r, d) = timeit!(heavy());` |
| `elapsed_since!(inst)` | Duration since Instant | `elapsed_since!(start)` |
| `sleep_ms!(ms)` | Sleep for ms milliseconds | `sleep_ms!(100)` |
| `sleep_secs!(s)` | Sleep for s seconds | `sleep_secs!(1)` |
| `stopwatch!("label", expr)` | Print duration + return result | `stopwatch!("query", db.query())` |
| `bench!(n, expr)` | Average duration over n runs | `bench!(1000, fib(20))` |
| `duration_secs!(dur)` | Duration → f64 seconds | `duration_secs!(d)` |
| `is_expired!(inst, dur)` | Check if expired | `is_expired!(start, Duration::from_secs(5))` |

---

### 7. Debug & Logging

| Macro | Description | Example |
|-------|-------------|---------|
| `dbgp!(val)` | Compact debug to stderr + return val | `let x = dbgp!(compute());` |
| `log_info!("msg")` | Log INFO to stdout | `log_info!("server started")` |
| `log_warn!("msg")` | Log WARN to stdout | `log_warn!("cache miss")` |
| `log_error!("msg")` | Log ERROR to stderr | `log_error!("connection failed")` |
| `log_debug!("msg")` | Log DEBUG (debug builds only) | `log_debug!("x = {x}")` |
| `here!()` | Print current code location | `here!()` → `[here] src/main.rs:10:5` |
| `print_vars!(a, b)` | Print variable names + values | `print_vars!(name, age)` |
| `todo_msg!("msg")` | Todo with custom message | `todo_msg!("implement this")` |
| `cfg_println!("msg")` | println only in debug builds | `cfg_println!("debug mode")` |
| `assert_msg!(cond, "msg")` | Assert with custom message | `assert_msg!(x > 0, "x must be positive")` |

---

### 8. File & I/O

| Macro | Description | Example |
|-------|-------------|---------|
| `read_file_or!(path, def)` | Read file or default | `read_file_or!("config.txt", "")` |
| `write_file!(path, content)` | Write to file | `write_file!("out.txt", "hello")` |
| `append_file!(path, content)` | Append to file | `append_file!("log.txt", "line\n")` |
| `file_exists!(path)` | Check file exists | `file_exists!("config.toml")` |
| `dir_exists!(path)` | Check directory exists | `dir_exists!("./data")` |
| `read_lines_vec!(path)` | Read file lines into Vec<String> | `read_lines_vec!("data.csv")` |
| `create_dir_all_ok!(path)` | Create directory (ok if exists) | `create_dir_all_ok!("./out/dir")` |
| `file_size!(path)` | Get file size in bytes | `file_size!("data.bin")` |

---

### 9. Type Conversion

| Macro | Description | Example |
|-------|-------------|---------|
| `parse_or!("42", i32, 0)` | Parse string to type | `parse_or!("abc", i32, 0)` → `0` |
| `into_box!(val)` | Wrap in Box | `into_box!(42)` |
| `into_rc!(val)` | Wrap in Rc | `into_rc!("hello")` |
| `into_arc!(val)` | Wrap in Arc | `into_arc!(data)` |
| `as_f64!(val)` | Cast to f64 | `as_f64!(42)` → `42.0` |
| `as_i64!(val)` | Cast to i64 | `as_i64!(3.14)` → `3` |
| `bytes_to_hex!(bytes)` | Byte slice → hex string | `bytes_to_hex!(&[0xff, 0x00])` |
| `bool_to_int!(val)` | bool → 1/0 | `bool_to_int!(true)` → `1` |
| `option_to_vec!(opt)` | Option → Vec (0 or 1 element) | `option_to_vec!(Some(5))` → `vec![5]` |
| `result_to_option!(res)` | Result → Option | `result_to_option!(Ok(42))` → `Some(42)` |

---

### 10. Miscellaneous

| Macro | Description | Example |
|-------|-------------|---------|
| `swap_if!(cond, a, b)` | Swap if condition is true | `swap_if!(flag, x, y)` |
| `default_val!(Type)` | Get Default value | `default_val!(Vec<i32>)` → `vec![]` |
| `static_str!("format")` | Create `&'static str` from format | `static_str!("val={}", 42)` |
| `min_max!(iter)` | Get (min, max) from iterator | `min_max!(vec![3,1,2])` → `Some((1,3))` |
| `type_name_of!(val)` | Get type name | `type_name_of!(42)` → `"i32"` |
| `lazy_static_simple!(name = expr)` | OnceLock-based singleton | `lazy_static_simple!(cfg = load());` |
| `array_of!(val; n)` | Fixed array [val; n] | `array_of!(0; 5)` → `[0,0,0,0,0]` |
| `chain_iters!(a, b, ...)` | Chain iterators | `chain_iters!(v1, v2, v3)` |
| `flatten_vec!(v)` | Flatten Vec<Vec<T>> | `flatten_vec!(vec![vec![1],vec![2]])` |
| `noop!()` | No-op placeholder | `noop!()` |

---

## Full Usage Example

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
