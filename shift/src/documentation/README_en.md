# Shift — Complete Guide

> **Version:** 0.1.0 | **Edition:** Rust 2024 | **Tests:** 436 passed | **Methods:** ~430+

**Shift** is a utility library for Rust with two namespaces: `Shift::string(...)` for string manipulation (builder pattern) and `Shift::array(...)` for array manipulation. Built so string operations feel **easy, readable, and chainable**. All examples and outputs below are verified from running the actual code (see `examples/api_output.txt`).

---

## Table of Contents

- [For Beginners: What is Shift?](#for-beginners-what-is-shift)
- [Installation](#installation)
- [Basic Usage](#basic-usage)
- [Method Categories (Complete with Examples)](#method-categories-complete-with-examples)
  - [1. Case Conversion — Change Letter Case](#1-case-conversion--change-letter-case)
  - [2. Replace — Substitute Parts of a String](#2-replace--substitute-parts-of-a-string)
  - [3. Trim — Clean Whitespace/Characters](#3-trim--clean-whitespacecharacters)
  - [4. Padding — Add Characters Left/Right](#4-padding--add-characters-leftright)
  - [5. Split — Cut String into Parts](#5-split--cut-string-into-parts)
  - [6. Index & Position — Find Position](#6-index--position--find-position)
  - [7. Find & Search — Search with Detail](#7-find--search--search-with-detail)
  - [8. Matching — Match Strings](#8-matching--match-strings)
  - [9. Count — Count Things](#9-count--count-things)
  - [10. Transform — Reshape String](#10-transform--reshape-string)
  - [11. Extract — Get Specific Parts](#11-extract--get-specific-parts)
  - [12. Validate — Check String Properties](#12-validate--check-string-properties)
  - [13. Escape — Safe for URL/HTML](#13-escape--safe-for-urlhtml)
  - [14. Mask — Hide Sensitive Data](#14-mask--hide-sensitive-data)
  - [15. Similarity — How Similar Are Two Strings?](#15-similarity--how-similar-are-two-strings)
  - [16. Wrap — Text Layout](#16-wrap--text-layout)
  - [17. Path — File Path Handling](#17-path--file-path-handling)
  - [18. Random — Generate Random Strings](#18-random--generate-random-strings)
  - [19. Encode — Encode/Decode Strings](#19-encode--encodedecode-strings)
  - [20. Format — Format Strings](#20-format--format-strings)
  - [21. Surround — Wrap/Unwrap Strings](#21-surround--wrapunwrap-strings)
- [Shift::array — Array Manipulation](#shiftarray--array-manipulation)
  - [A. Construct & Generate](#a-construct--generate)
  - [B. Statistics](#b-statistics)
  - [C. Frequency & Rank](#c-frequency--rank)
  - [D. Set Operations](#d-set-operations)
  - [E. Search & Sort](#e-search--sort)
  - [F. Position & Index](#f-position--index)
  - [G. Random Sampling](#g-random-sampling)
  - [H. String List](#h-string-list)
- [Feature Flags](#feature-flags)
- [Tips & Tricks](#tips--tricks)
- [Quick Reference](#quick-reference)

---

## For Beginners: What is Shift?

Imagine you have text `"  halo DUNIA  "` and you want to:
1. Remove the spaces on both sides → `"halo DUNIA"`
2. Convert everything to lowercase → `"halo dunia"`
3. Replace the word "dunia" → `"halo semesta"`

**Without Shift** (verbose and nested):

```rust
let s = "  halo DUNIA  ";
let s = s.trim();                       // "halo DUNIA"
let s = &s.to_lowercase();              // "halo dunia"
let s = &s.replace("dunia", "semesta"); // "halo semesta"
```

**With Shift** (clean and fluent):

```rust
use shift::Shift;

let s = Shift::string("  halo DUNIA  ")
    .trim()
    .to_lowercase()
    .replace("dunia", "semesta")
    .build();
// "halo semesta"
```

Shift makes your code **shorter**, **easier to read**, and **free of temporary variables**. Besides strings, Shift also provides `Shift::array(...)`, which wraps `Vec<T>` with dozens of statistical, set, search, and list-formatting methods.

---

## Installation

In `Cargo.toml`:

```toml
[dependencies]
shift = { path = "library/shift" }
```

If you need regex:

```toml
shift = { path = "library/shift", features = ["regex"] }
```

---

## Basic Usage

### 1. Start with `Shift::string()`

```rust
use shift::Shift;

let s = Shift::string("hello"); // create a ShiftString from &str
```

You can also use the direct constructor:

```rust
use shift::ShiftString;

let s = ShiftString::new("test"); // "test"
```

### 2. Chain methods

```rust
let s = Shift::string(" hello ")
    .trim()
    .to_uppercase()
    .repeat(2)
    .build();
// "HELLOHELLO"
```

### 3. End with `.build()`

```rust
use std::borrow::Cow;
use shift::Shift;

let hasil: Cow<str> = Shift::string("test").build();
// If you need a String:
let hasil: String = Shift::string("test").build().into_owned();
```

Builder methods return `ShiftString`; `.build()` converts it into a `Cow<str>`. If you only need a read-only value, use `.as_str()`:

```rust
let s = Shift::string("hello").as_str(); // "hello"
```

### 4. Terminal methods (no `.build()` needed)

Some methods do not transform the string, they only read:

```rust
Shift::string("hello world").contains("world"); // true
Shift::string("a b a").count("a");              // 2
Shift::string("radar").is_palindrome();         // true
```

These methods return a value directly (`bool`, `usize`, `Option`, `Vec`, `f64`, etc.).

---

## Method Categories (Complete with Examples)

### Core API — ShiftString & ShiftArray

**What is it for?** The two main Shift types. `Shift::string(&str)` creates a `ShiftString` (string builder), `Shift::array(Vec<T>)` creates a `ShiftArray<T>` (array wrapper). The `ShiftString::new` and `ShiftString::build` constructors are used when you do not want to use `Shift::string(...)`.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `Shift::string(s)` | Create a `ShiftString` from `&str` as the starting point of a chain | `Shift::string("hello")` | `"hello"` |
| `Shift::array(v)` | Create a `ShiftArray<T>` from `Vec<T>` as the starting point of an array chain | `Shift::array(vec![1, 2, 3])` | `[1, 2, 3]` |
| `ShiftString::new(s)` | Direct `ShiftString` constructor from `&str` | `ShiftString::new("test")` | `"test"` |
| `ShiftString::build(s)` | Create a `ShiftString` then immediately `.build()` it into a `Cow<str>` | `build("hello")` | `"hello"` |
| `ShiftString::as_str(s)` | Get the `&str` from a `ShiftString` without changing the data | `as_str("hello")` | `"hello"` |
| `ShiftArray::into_vec()` | Convert `ShiftArray<T>` back into a `Vec<T>` | `into_vec(vec![1, 2, 3])` | `[1, 2, 3]` |
| `ShiftArray::as_slice()` | Get `&[T]` from `ShiftArray<T>` (without copying) | `as_slice(vec![1, 2, 3])` | `[1, 2, 3]` |
| `ShiftArray::len()` | Number of elements in the array | `array_len(vec![1, 2, 3])` | `3` |
| `ShiftArray::is_empty()` | Check whether the array is empty | `array_is_empty(vec![1, 2, 3])` | `false` |
| `ShiftArray::iter()` | Iterator over the array elements (can be `.collect()`ed again) | `iter(vec![1, 2, 3])` | `[1, 2, 3]` |

**Complete code example (every method):**

```rust
use shift::{Shift, ShiftArray, ShiftString};

// ─── Shift::string — create ShiftString from &str ───
println!("{:?}", Shift::string("hello").as_str()); // Output: "hello"

// ─── Shift::array — create ShiftArray from Vec ───
println!("{:?}", Shift::array(vec![1, 2, 3]).as_slice()); // Output: [1, 2, 3]

// ─── ShiftString::new — direct constructor ───
println!("{:?}", ShiftString::new("test").as_str()); // Output: "test"

// ─── ShiftString::build — create then build directly ───
println!("{:?}", Shift::string("hello").build()); // Output: "hello"

// ─── ShiftString::as_str — get &str without building ───
println!("{:?}", Shift::string("hello").as_str()); // Output: "hello"

// ─── into_vec — ShiftArray to Vec ───
println!("{:?}", Shift::array(vec![1, 2, 3]).into_vec()); // Output: [1, 2, 3]

// ─── as_slice — ShiftArray to &[T] ───
println!("{:?}", Shift::array(vec![1, 2, 3]).as_slice()); // Output: [1, 2, 3]

// ─── len — number of array elements ───
println!("{:?}", Shift::array(vec![1, 2, 3]).len()); // Output: 3

// ─── is_empty — check empty array ───
println!("{:?}", Shift::array(vec![1, 2, 3]).is_empty()); // Output: false

// ─── iter — array element iterator ───
println!("{:?}", Shift::array(vec![1, 2, 3]).iter().collect::<Vec<_>>()); // Output: [1, 2, 3]
```

---

### 1. Case Conversion — Change Letter Case

**What is it for?** Standardizing text formats — e.g. names, titles, URL slugs, constants, or variables. There are 16 methods: from converting letter case, to converting between writing styles (`camelCase`, `snake_case`, `kebab-case`, `PascalCase`, `CONSTANT_CASE`, `dot.case`, and `path/case`).

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `to_uppercase()` | Convert all letters to capitals | `to_uppercase("hello")` | `"HELLO"` |
| `to_lowercase()` | Convert all letters to lowercase | `to_lowercase("HELLO")` | `"hello"` |
| `capitalize()` | Capitalize the first letter, leave the rest as is | `capitalize("hello world")` | `"Hello world"` |
| `decapitalize()` | Make the first letter lowercase | `decapitalize("Hello")` | `"hello"` |
| `to_title_case()` | Capitalize the first letter of every word | `to_title_case("hello world")` | `"Hello World"` |
| `to_sentence_case()` | Capitalize only the first letter of the sentence | `to_sentence_case("hello WORLD")` | `"Hello world"` |
| `to_alternating_case()` | Alternate uppercase/lowercase starting with uppercase | `to_alternating_case("hello")` | `"HeLlO"` |
| `to_inverse_case()` | Flip upper↔lower per character | `to_inverse_case("Hello World")` | `"hELLO wORLD"` |
| `to_camel_case()` | Join words with an uppercase letter at the start of each following word | `to_camel_case("hello world")` | `"helloWorld"` |
| `to_snake_case()` | Words separated by underscores, all lowercase | `to_snake_case("hello world")` | `"hello_world"` |
| `to_kebab_case()` | Words separated by hyphens, all lowercase | `to_kebab_case("helloWorld")` | `"hello-world"` |
| `to_train_case()` | Kebab case but every word starts with a capital | `to_train_case("helloWorld")` | `"Hello-World"` |
| `to_constant_case()` | Snake case, all capitals | `to_constant_case("helloWorld")` | `"HELLO_WORLD"` |
| `to_pascal_case()` | Capitalize every word, no separators | `to_pascal_case("hello world")` | `"HelloWorld"` |
| `to_dot_case()` | Words separated by dots, all lowercase | `to_dot_case("helloWorld")` | `"hello.world"` |
| `to_path_case()` | Words separated by slashes, all lowercase | `to_path_case("HelloWorld")` | `"hello/world"` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── to_uppercase — all capitals ───
println!("{:?}", Shift::string("hello").to_uppercase().build()); // Output: "HELLO"

// ─── to_lowercase — all lowercase ───
println!("{:?}", Shift::string("HELLO").to_lowercase().build()); // Output: "hello"

// ─── capitalize — capitalize the first letter ───
println!("{:?}", Shift::string("hello world").capitalize().build()); // Output: "Hello world"

// ─── decapitalize — lowercase the first letter ───
println!("{:?}", Shift::string("Hello").decapitalize().build()); // Output: "hello"

// ─── to_title_case — capitalize every word ───
println!("{:?}", Shift::string("hello world").to_title_case().build()); // Output: "Hello World"

// ─── to_sentence_case — capitalize only the sentence start ───
println!("{:?}", Shift::string("hello WORLD").to_sentence_case().build()); // Output: "Hello world"

// ─── to_alternating_case — alternate uppercase/lowercase ───
println!("{:?}", Shift::string("hello").to_alternating_case().build()); // Output: "HeLlO"

// ─── to_inverse_case — flip upper/lowercase ───
println!("{:?}", Shift::string("Hello World").to_inverse_case().build()); // Output: "hELLO wORLD"

// ─── to_camel_case — camelCase ───
println!("{:?}", Shift::string("hello world").to_camel_case().build()); // Output: "helloWorld"

// ─── to_snake_case — snake_case ───
println!("{:?}", Shift::string("hello world").to_snake_case().build()); // Output: "hello_world"

// ─── to_kebab_case — kebab-case ───
println!("{:?}", Shift::string("helloWorld").to_kebab_case().build()); // Output: "hello-world"

// ─── to_train_case — Train-Case ───
println!("{:?}", Shift::string("helloWorld").to_train_case().build()); // Output: "Hello-World"

// ─── to_constant_case — CONSTANT_CASE ───
println!("{:?}", Shift::string("helloWorld").to_constant_case().build()); // Output: "HELLO_WORLD"

// ─── to_pascal_case — PascalCase ───
println!("{:?}", Shift::string("hello world").to_pascal_case().build()); // Output: "HelloWorld"

// ─── to_dot_case — dot.case ───
println!("{:?}", Shift::string("helloWorld").to_dot_case().build()); // Output: "hello.world"

// ─── to_path_case — path/case ───
println!("{:?}", Shift::string("HelloWorld").to_path_case().build()); // Output: "hello/world"
```

### 2. Replace — Substitute Parts of a String

**What is it for?** Replacing words, characters, or patterns in text. There are 18 core methods (plus 2 regex methods `replace_pattern` and `replace_all_pattern` that require the `regex` feature). From replacing every occurrence, replacing the nth occurrence, replacing words by position, to replacing text between two markers.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `replace(from, to)` | Replace **every** occurrence of `from` with `to` | `replace("hello world hello", "hello", "hi")` | `"hi world hi"` |
| `replace_nth(from, to, n)` | Replace only the **nth** occurrence (n starts at 1) | `replace_nth("a a a", "a", "b", 2)` | `"a b a"` |
| `replace_from_end(from, to)` | Replace only the **last** occurrence | `replace_from_end("hello nama hello", "hello", "anjay")` | `"hello nama anjay"` |
| `replace_from_start(from, to)` | Replace only the **first** occurrence | `replace_from_start("hello nama hello", "hello", "hai")` | `"hai nama hello"` |
| `replace_group(index, repl)` | Replace the word at **index** (space-separated, 0-indexed) | `replace_group("hello nama hello", 0, "hai")` | `"hai nama hello"` |
| `replace_group_range(start, end, repl)` | Replace the **word range** from `start` to `end` (0-indexed, end exclusive) | `replace_group_range("a b c d", 1, 3, "X")` | `"a X d"` |
| `replace_between(l, r, repl)` | Replace the text between the **first** `l` and `r` markers | `replace_between("hello [old] world", "[", "]", "new")` | `"hello [new] world"` |
| `replace_between_all(l, r, repl)` | Replace the text between **all** pairs of `l`/`r` markers | `replace_between_all("hello [a] [b] world", "[", "]", "X")` | `"hello [X [X world"` |
| `replace_pattern(re, repl)` | Replace all **regex** matches (requires the `regex` feature) | `replace_pattern("hello 123 world", "\\d+", "NUM")` | `"hello NUM world"` |
| `replace_all_before(pat, repl)` | Replace **all text before** `pat` with `repl` | `replace_all_before("hello world", "world", "hi ")` | `"hi world"` |
| `replace_all_after(pat, repl)` | Replace **all text after** `pat` with `repl` | `replace_all_after("hello world", "hello", "!!!")` | `"hello!!!"` |
| `replace_whitespace(repl)` | Replace all spaces with `repl` | `replace_whitespace("a b c", "_")` | `"a_b_c"` |
| `expand_tabs(size)` | Replace every tab with `size` spaces | `expand_tabs("a\tb", 4)` | `"a    b"` |
| `replace_newlines(repl)` | Replace all newlines with `repl` | `replace_newlines("a\nb\nc", ", ")` | `"a, b, c"` |
| `remove_pattern(pat)` | Remove all occurrences of `pat` (replace with empty string) | `remove_pattern("hello world hello", "hello")` | `" world "` |
| `replace_range(start, end, repl)` | Replace the byte/character range from `start` to `end` with `repl` | `replace_range("hello", 1, 4, "XY")` | `"hXYo"` |
| `replace_char_at(index, ch)` | Replace a single character at position `index` with `ch` | `replace_char_at("hello", 1, 'a')` | `"hallo"` |
| `replace_digits(repl)` | Replace all digits (0-9) with `repl` | `replace_digits("abc123def", "#")` | `"abc###def"` |
| `replace_letters(repl)` | Replace all letters with `repl` | `replace_letters("abc123", "X")` | `"XXX123"` |
| `replace_all_pattern(re, repl)` | Replace all **regex** matches with `repl` (requires the `regex` feature) | `replace_all_pattern("a1 b2 c3", "\\d", "X")` | `"aX bX cX"` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── replace — replace all occurrences ───
println!("{:?}", Shift::string("hello world hello").replace("hello", "hi").build()); // Output: "hi world hi"

// ─── replace_nth — replace the nth occurrence ───
println!("{:?}", Shift::string("a a a").replace_nth("a", "b", 2).build()); // Output: "a b a"

// ─── replace_from_end — replace the last occurrence ───
println!("{:?}", Shift::string("hello nama hello").replace_from_end("hello", "anjay").build()); // Output: "hello nama anjay"

// ─── replace_from_start — replace the first occurrence ───
println!("{:?}", Shift::string("hello nama hello").replace_from_start("hello", "hai").build()); // Output: "hai nama hello"

// ─── replace_group — replace the word at index ───
println!("{:?}", Shift::string("hello nama hello").replace_group(0, "hai").build()); // Output: "hai nama hello"

// ─── replace_group_range — replace a word range ───
println!("{:?}", Shift::string("a b c d").replace_group_range(1, 3, "X").build()); // Output: "a X d"

// ─── replace_between — replace text between the first markers ───
println!("{:?}", Shift::string("hello [old] world").replace_between("[", "]", "new").build()); // Output: "hello [new] world"

// ─── replace_between_all — replace text between all markers ───
println!("{:?}", Shift::string("hello [a] [b] world").replace_between_all("[", "]", "X").build()); // Output: "hello [X [X world"

// ─── replace_pattern — replace regex matches ───
println!("{:?}", Shift::string("hello 123 world").replace_pattern(r"\d+", "NUM").build()); // Output: "hello NUM world"

// ─── replace_all_before — replace all text before the pattern ───
println!("{:?}", Shift::string("hello world").replace_all_before("world", "hi ").build()); // Output: "hi world"

// ─── replace_all_after — replace all text after the pattern ───
println!("{:?}", Shift::string("hello world").replace_all_after("hello", "!!!").build()); // Output: "hello!!!"

// ─── replace_whitespace — replace spaces ───
println!("{:?}", Shift::string("a b c").replace_whitespace("_").build()); // Output: "a_b_c"

// ─── expand_tabs — tabs into spaces ───
println!("{:?}", Shift::string("a\tb").expand_tabs(4).build()); // Output: "a    b"

// ─── replace_newlines — replace newlines ───
println!("{:?}", Shift::string("a\nb\nc").replace_newlines(", ").build()); // Output: "a, b, c"

// ─── remove_pattern — remove all occurrences of the pattern ───
println!("{:?}", Shift::string("hello world hello").remove_pattern("hello").build()); // Output: " world "

// ─── replace_range — replace a character range ───
println!("{:?}", Shift::string("hello").replace_range(1, 4, "XY").build()); // Output: "hXYo"

// ─── replace_char_at — replace a single character ───
println!("{:?}", Shift::string("hello").replace_char_at(1, 'a').build()); // Output: "hallo"

// ─── replace_digits — replace all digits ───
println!("{:?}", Shift::string("abc123def").replace_digits("#").build()); // Output: "abc###def"

// ─── replace_letters — replace all letters ───
println!("{:?}", Shift::string("abc123").replace_letters("X").build()); // Output: "XXX123"

// ─── replace_all_pattern — replace all regex matches ───
println!("{:?}", Shift::string("a1 b2 c3").replace_all_pattern(r"\d", "X").build()); // Output: "aX bX cX"
```

### 3. Trim — Clean Whitespace/Characters

**What is it for?** Cleaning a string of unwanted edge characters (left/right), removing specific prefixes/suffixes, or ensuring the string has a desired prefix/suffix. There are 13 methods. `trim_chars`, `trim_start_chars`, and `trim_end_chars` accept a `&str` containing a set of characters to remove from the respective sides.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `trim()` | Remove spaces from both sides | `trim("  hello  ")` | `"hello"` |
| `trim_start()` | Remove spaces from the left only | `trim_start("  hello")` | `"hello"` |
| `trim_end()` | Remove spaces from the right only | `trim_end("hello  ")` | `"hello"` |
| `trim_chars(chars)` | Remove all characters in the `chars` set from both sides | `trim_chars("...hello...", ".")` | `"hello"` |
| `trim_start_chars(chars)` | Remove characters in the `chars` set from the left only | `trim_start_chars("...hello", ".")` | `"hello"` |
| `trim_end_chars(chars)` | Remove characters in the `chars` set from the right only | `trim_end_chars("hello...", ".")` | `"hello"` |
| `trim_matches(pred)` | Remove characters while the `pred` closure matches | `trim_matches("__hello__", \|c\| c == '_')` | `"hello"` |
| `strip_prefix(prefix)` | Remove the `prefix` if present | `strip_prefix("hello world", "hello ")` | `"world"` |
| `strip_suffix(suffix)` | Remove the `suffix` if present | `strip_suffix("hello.txt", ".txt")` | `"hello"` |
| `ensure_prefix(prefix)` | Add `prefix` in front if not already present | `ensure_prefix("world", "hello ")` | `"hello world"` |
| `ensure_suffix(suffix)` | Add `suffix` at the end if not already present | `ensure_suffix("hello", ".txt")` | `"hello.txt"` |
| `replace_prefix(from, to)` | Replace the `from` prefix with `to` (if it matches) | `replace_prefix("Mr. Smith", "Mr.", "Ms.")` | `"Ms. Smith"` |
| `replace_suffix(from, to)` | Replace the `from` suffix with `to` (if it matches) | `replace_suffix("hello.txt", ".txt", ".rs")` | `"hello.rs"` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── trim — remove spaces from both sides ───
println!("{:?}", Shift::string("  hello  ").trim().build()); // Output: "hello"

// ─── trim_start — remove spaces from the left only ───
println!("{:?}", Shift::string("  hello").trim_start().build()); // Output: "hello"

// ─── trim_end — remove spaces from the right only ───
println!("{:?}", Shift::string("hello  ").trim_end().build()); // Output: "hello"

// ─── trim_chars — remove a character set at the edges ───
println!("{:?}", Shift::string("...hello...").trim_chars(".").build()); // Output: "hello"

// ─── trim_start_chars — remove a character set on the left ───
println!("{:?}", Shift::string("...hello").trim_start_chars(".").build()); // Output: "hello"

// ─── trim_end_chars — remove a character set on the right ───
println!("{:?}", Shift::string("hello...").trim_end_chars(".").build()); // Output: "hello"

// ─── trim_matches — remove based on a closure condition ───
println!("{:?}", Shift::string("__hello__").trim_matches(|c| c == '_').build()); // Output: "hello"

// ─── strip_prefix — remove a prefix if present ───
println!("{:?}", Shift::string("hello world").strip_prefix("hello ").build()); // Output: "world"

// ─── strip_suffix — remove a suffix if present ───
println!("{:?}", Shift::string("hello.txt").strip_suffix(".txt").build()); // Output: "hello"

// ─── ensure_prefix — add a prefix if not present ───
println!("{:?}", Shift::string("world").ensure_prefix("hello ").build()); // Output: "hello world"

// ─── ensure_suffix — add a suffix if not present ───
println!("{:?}", Shift::string("hello").ensure_suffix(".txt").build()); // Output: "hello.txt"

// ─── replace_prefix — replace a prefix ───
println!("{:?}", Shift::string("Mr. Smith").replace_prefix("Mr.", "Ms.").build()); // Output: "Ms. Smith"

// ─── replace_suffix — replace a suffix ───
println!("{:?}", Shift::string("hello.txt").replace_suffix(".txt", ".rs").build()); // Output: "hello.rs"
```

---

### 4. Padding — Add Characters Left/Right

**What is it for?** Making a string a specific length by adding characters on the left, right, or both sides. Useful for sequence numbers, aligned columns, or numbers with leading zeros.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `pad_left(width, pad)` | Add `pad` from the left until the length reaches `width` | `pad_left("42", 5, "0")` | `"00042"` |
| `pad_right(width, pad)` | Add `pad` from the right until the length reaches `width` | `pad_right("42", 5, "0")` | `"42000"` |
| `pad_center(width, pad)` | Add `pad` on both sides to center (odd remainder goes to the right) | `pad_center("hi", 5, "-")` | `"-hi--"` |
| `pad_zero(width)` | Pad left with `"0"` until the length reaches `width` (numbers only) | `pad_zero("7", 3)` | `"007"` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── pad_left — number with leading zero ───
println!("{:?}", Shift::string("42").pad_left(5, "0").build()); // Output: "00042"

// ─── pad_right — left-align in a column ───
println!("{:?}", Shift::string("42").pad_right(5, "0").build()); // Output: "42000"

// ─── pad_center — center alignment ───
println!("{:?}", Shift::string("hi").pad_center(5, "-").build()); // Output: "-hi--"

// ─── pad_zero — number with leading zero ───
println!("{:?}", Shift::string("7").pad_zero(3).build()); // Output: "007"
```

### 5. Split — Cut String into Parts

**What is it for?** Splitting a string into a `Vec<String>` or `Vec<char>`. There are 14 methods: split by separator, split from the right, split with a limit, split by words (space), by lines, by sentences, by paragraphs, and even splitting camelCase. `split_groups()` splits by spaces (same as `split_whitespace`); there is also `split_words()` which produces a list of words.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `split(sep)` | Split on every occurrence of `sep` | `split("a,b,c", ",")` | `["a", "b", "c"]` |
| `split_n(sep, n)` | Split into at most `n` parts (the rest stays whole) | `split_n("a,b,c", ",", 2)` | `["a", "b,c"]` |
| `split_groups()` | Split by spaces (same as split_whitespace) | `split_groups("hello nama hello")` | `["hello", "nama", "hello"]` |
| `lines()` | Split by lines | `lines("a\nb\nc")` | `["a", "b", "c"]` |
| `chars()` | Get characters as a `Vec<char>` | `chars("abc")` | `['a', 'b', 'c']` |
| `split_sentences()` | Split by sentences (`.`/`!`/`?` are kept) | `split_sentences("Hello. World! Test?")` | `["Hello.", "World!", "Test?"]` |
| `split_paragraphs()` | Split by paragraphs (empty-line separator) | `split_paragraphs("a\n\nb\n\nc")` | `["a", "b", "c"]` |
| `split_camelcase()` | Split words at camelCase boundaries | `split_camelcase("camelCase")` | `["camel", "Case"]` |
| `split_inclusive(sep)` | Split but **keep** the separator in each piece | `split_inclusive("a,b,c", ",")` | `["a,", "b,", "c"]` |
| `rsplit(sep)` | Split from the **right** (result order reversed) | `rsplit("a,b,c", ",")` | `["c", "b", "a"]` |
| `rsplit_n(sep, n)` | Split from the right into at most `n` parts | `rsplit_n("a,b,c", ",", 2)` | `["c", "a,b"]` |
| `split_once(sep)` | Split only the **first time** → `Option<(String, String)>` | `split_once("a=b=c", "=")` | `Some(("a", "b=c"))` |
| `rsplit_once(sep)` | Split only the **last time** → `Option<(String, String)>` | `rsplit_once("a=b=c", "=")` | `Some(("a=b", "c"))` |
| `split_words()` | List of words (space-separated) | `split_words("hello world foo")` | `["hello", "world", "foo"]` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── split — split by separator ───
println!("{:?}", Shift::string("a,b,c").split(",")); // Output: ["a", "b", "c"]

// ─── split_n — split with a limit ───
println!("{:?}", Shift::string("a,b,c").split_n(",", 2)); // Output: ["a", "b,c"]

// ─── split_groups — split by spaces ───
println!("{:?}", Shift::string("hello nama hello").split_groups()); // Output: ["hello", "nama", "hello"]

// ─── lines — split by lines ───
println!("{:?}", Shift::string("a\nb\nc").lines()); // Output: ["a", "b", "c"]

// ─── chars — characters as Vec ───
println!("{:?}", Shift::string("abc").chars()); // Output: ['a', 'b', 'c']

// ─── split_sentences — split by sentences ───
println!("{:?}", Shift::string("Hello. World! Test?").split_sentences()); // Output: ["Hello.", "World!", "Test?"]

// ─── split_paragraphs — split by paragraphs ───
println!("{:?}", Shift::string("a\n\nb\n\nc").split_paragraphs()); // Output: ["a", "b", "c"]

// ─── split_camelcase — split camelCase ───
println!("{:?}", Shift::string("camelCase").split_camelcase()); // Output: ["camel", "Case"]

// ─── split_inclusive — split keeping the separator ───
println!("{:?}", Shift::string("a,b,c").split_inclusive(",")); // Output: ["a,", "b,", "c"]

// ─── rsplit — split from the right ───
println!("{:?}", Shift::string("a,b,c").rsplit(",")); // Output: ["c", "b", "a"]

// ─── rsplit_n — split from the right with a limit ───
println!("{:?}", Shift::string("a,b,c").rsplit_n(",", 2)); // Output: ["c", "a,b"]

// ─── split_once — split the first time ───
println!("{:?}", Shift::string("a=b=c").split_once("=")); // Output: Some(("a", "b=c"))

// ─── rsplit_once — split the last time ───
println!("{:?}", Shift::string("a=b=c").rsplit_once("=")); // Output: Some(("a=b", "c"))

// ─── split_words — list of words ───
println!("{:?}", Shift::string("hello world foo").split_words()); // Output: ["hello", "world", "foo"]
```

---

### 6. Index & Position — Find Position

**What is it for?** Knowing the position of a pattern in a string (byte index), checking occurrences, and getting all positions. There are 10 methods. Note: `nth_index_of(pattern, n)` is **1-indexed** (n=1 means the first occurrence), unlike `nth_index` on arrays which is 0-indexed.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `index_of(pattern)` | Position of the **first** `pattern` (byte index) | `index_of("hello world", "world")` | `Some(6)` |
| `last_index_of(pattern)` | Position of the **last** `pattern` | `last_index_of("hello hello", "hello")` | `Some(6)` |
| `nth_index_of(pattern, n)` | Position of the **nth** occurrence (n starts at 1) | `nth_index_of("a a a", "a", 2)` | `Some(2)` |
| `word_index(word)` | The **position number** of the word (0-indexed, space-separated) | `word_index("hello nama hello", "nama")` | `Some(1)` |
| `contains(pattern)` | Does the string contain `pattern`? | `contains("hello world", "world")` | `true` |
| `starts_with(pattern)` | Does it start with `pattern`? | `starts_with("hello world", "hello")` | `true` |
| `ends_with(pattern)` | Does it end with `pattern`? | `ends_with("hello world", "world")` | `true` |
| `positions_of(pattern)` | **All** positions of `pattern` | `positions_of("a a a", "a")` | `[0, 2, 4]` |
| `ranges_of(pattern)` | **All** byte ranges of `pattern` | `ranges_of("a a a", "a")` | `[0..1, 2..3, 4..5]` |
| `match_indices(pattern)` | Pairs (position, text) of every match | `match_indices("aba", "a")` | `[(0, "a"), (2, "a")]` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── index_of — first position of the pattern ───
println!("{:?}", Shift::string("hello world").index_of("world")); // Output: Some(6)

// ─── last_index_of — last position of the pattern ───
println!("{:?}", Shift::string("hello hello").last_index_of("hello")); // Output: Some(6)

// ─── nth_index_of — position of the nth occurrence ───
println!("{:?}", Shift::string("a a a").nth_index_of("a", 2)); // Output: Some(2)

// ─── word_index — position number of the word ───
println!("{:?}", Shift::string("hello nama hello").word_index("nama")); // Output: Some(1)

// ─── contains — check if it contains the pattern ───
println!("{:?}", Shift::string("hello world").contains("world")); // Output: true

// ─── starts_with — check if it starts with the pattern ───
println!("{:?}", Shift::string("hello world").starts_with("hello")); // Output: true

// ─── ends_with — check if it ends with the pattern ───
println!("{:?}", Shift::string("hello world").ends_with("world")); // Output: true

// ─── positions_of — all positions of the pattern ───
println!("{:?}", Shift::string("a a a").positions_of("a")); // Output: [0, 2, 4]

// ─── ranges_of — all byte ranges of the pattern ───
println!("{:?}", Shift::string("a a a").ranges_of("a")); // Output: [0..1, 2..3, 4..5]

// ─── match_indices — matching positions and text ───
println!("{:?}", Shift::string("aba").match_indices("a")); // Output: [(0, "a"), (2, "a")]
```

### 7. Find & Search — Search with Detail

**What is it for?** Searching for a pattern with full information as a `Match` object. There are 5 core methods (plus 3 regex methods `find_pattern`, `find_all_pattern`, `capture_groups` that require the `regex` feature). The `Match` struct contains `start` (start byte position), `end` (end byte position), and `text` (the matched text). Its debug print looks like `Match { start: 6, end: 11, text: "world" }`.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `find(pattern)` | Find the **first** pattern → `Option<Match>` | `find("hello world", "world")` | `Some(Match { start: 6, end: 11, text: "world" })` |
| `find_all(pattern)` | Find **all** patterns → `Vec<Match>` | `find_all("a a a", "a")` | `[Match { start: 0, end: 1, text: "a" }, Match { start: 2, end: 3, text: "a" }, Match { start: 4, end: 5, text: "a" }]` |
| `find_nth(pattern, n)` | Find the **nth** pattern (0-indexed) → `Option<Match>` | `find_nth("a a a", "a", 2)` | `Some(Match { start: 2, end: 3, text: "a" })` |
| `find_from_end(pattern)` | Find the pattern from the **end** → `Option<Match>` | `find_from_end("hello hello", "hello")` | `Some(Match { start: 6, end: 11, text: "hello" })` |
| `find_between(l, r)` | Find all text between the `l` and `r` markers | `find_between("x(hello)y(world)z", "(", ")")` | `["hello", "world"]` |
| `find_pattern(re)` | Find the first **regex** match (requires the `regex` feature) | `find_pattern("hello 123 world", "\\d+")` | `Some(Match { start: 6, end: 9, text: "123" })` |
| `find_all_pattern(re)` | Find **all** **regex** matches (requires the `regex` feature) | `find_all_pattern("a1 b2 c3", "\\d")` | `[Match { start: 1, end: 2, text: "1" }, Match { start: 4, end: 5, text: "2" }, Match { start: 7, end: 8, text: "3" }]` |
| `capture_groups(re)` | Extract regex capture groups (requires the `regex` feature) | `capture_groups("hello:world", "(\\w+):(\\w+)")` | `[["hello:world", "hello", "world"]]` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── find — find the first pattern ───
println!("{:?}", Shift::string("hello world").find("world")); // Output: Some(Match { start: 6, end: 11, text: "world" })

// ─── find_all — find all patterns ───
println!("{:?}", Shift::string("a a a").find_all("a")); // Output: [Match { start: 0, end: 1, text: "a" }, Match { start: 2, end: 3, text: "a" }, Match { start: 4, end: 5, text: "a" }]

// ─── find_nth — find the nth pattern ───
println!("{:?}", Shift::string("a a a").find_nth("a", 2)); // Output: Some(Match { start: 2, end: 3, text: "a" })

// ─── find_from_end — find from the end ───
println!("{:?}", Shift::string("hello hello").find_from_end("hello")); // Output: Some(Match { start: 6, end: 11, text: "hello" })

// ─── find_between — find text between markers ───
println!("{:?}", Shift::string("x(hello)y(world)z").find_between("(", ")")); // Output: ["hello", "world"]

// ─── find_pattern — find a regex match ───
println!("{:?}", Shift::string("hello 123 world").find_pattern(r"\d+")); // Output: Some(Match { start: 6, end: 9, text: "123" })

// ─── find_all_pattern — all regex matches ───
println!("{:?}", Shift::string("a1 b2 c3").find_all_pattern(r"\d")); // Output: [Match { start: 1, end: 2, text: "1" }, Match { start: 4, end: 5, text: "2" }, Match { start: 7, end: 8, text: "3" }]

// ─── capture_groups — extract regex capture groups ───
println!("{:?}", Shift::string("hello:world").capture_groups(r"(\w+):(\w+)")); // Output: [["hello:world", "hello", "world"]]
```

---

### 8. Matching — Match Strings

**What is it for?** Checking whether a string matches a single pattern, a set of patterns, a glob, a wildcard, or all words in a list. There are 10 core methods (plus `matches_pattern` based on regex which requires the `regex` feature). Useful for filtering, input validation, and routing.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `matches_any(patterns)` | Does it match **one of** the patterns as a substring? | `matches_any("hello world", ["hello", "x"])` | `true` |
| `matches_all(patterns)` | Does it match **all** the patterns as a substring? | `matches_all("hello world", ["hello", "world"])` | `true` |
| `match_word(word)` | Is there a word that is **exactly the same** (space-separated)? | `match_word("hello world", "hello")` | `true` |
| `match_any_word(words)` | Is there **one of** the words exactly the same? | `match_any_word("hello world", ["world", "x"])` | `true` |
| `matches_glob(pattern)` | Does it match a **glob** pattern (`*` = many, `?` = one character)? | `matches_glob("hello.rs", "*.rs")` | `true` |
| `matches_wildcard(pattern)` | Does it match a **wildcard** pattern (`*` = many characters)? | `matches_wildcard("test.rs", "*.rs")` | `true` |
| `matches_none(patterns)` | Does it match **none** of the patterns? | `matches_none("hello world", ["x", "y"])` | `true` |
| `matches_exact(other)` | Is the whole string **exactly the same** as `other`? | `matches_exact("hello", "hello")` | `true` |
| `matches_all_words(words)` | Does it contain **all** the words in the list? | `matches_all_words("hello world foo", ["hello", "world"])` | `true` |
| `matches_any_prefix(prefixes)` | Does it start with **one of** the prefixes? | `matches_any_prefix("hello world", ["he", "x"])` | `true` |
| `matches_pattern(re)` | Does it match a **regex** pattern (requires the `regex` feature)? | `matches_pattern("hello123", "^[a-z]+\\d+$")` | `true` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── matches_any — match one of the patterns ───
println!("{:?}", Shift::string("hello world").matches_any(&["hello", "x"])); // Output: true

// ─── matches_all — match all the patterns ───
println!("{:?}", Shift::string("hello world").matches_all(&["hello", "world"])); // Output: true

// ─── match_word — exactly the same word ───
println!("{:?}", Shift::string("hello world").match_word("hello")); // Output: true

// ─── match_any_word — one of the words exactly the same ───
println!("{:?}", Shift::string("hello world").match_any_word(&["world", "x"])); // Output: true

// ─── matches_glob — match a glob pattern ───
println!("{:?}", Shift::string("hello.rs").matches_glob("*.rs")); // Output: true

// ─── matches_wildcard — match a wildcard pattern ───
println!("{:?}", Shift::string("test.rs").matches_wildcard("*.rs")); // Output: true

// ─── matches_none — match none of the patterns ───
println!("{:?}", Shift::string("hello world").matches_none(&["x", "y"])); // Output: true

// ─── matches_exact — the whole string is identical ───
println!("{:?}", Shift::string("hello").matches_exact("hello")); // Output: true

// ─── matches_all_words — contains all the words ───
println!("{:?}", Shift::string("hello world foo").matches_all_words(&["hello", "world"])); // Output: true

// ─── matches_any_prefix — starts with one of the prefixes ───
println!("{:?}", Shift::string("hello world").matches_any_prefix(&["he", "x"])); // Output: true

// ─── matches_pattern — match a regex ───
println!("{:?}", Shift::string("hello123").matches_pattern(r"^[a-z]+\d+$")); // Output: true
```

### 9. Count — Count Things

**What is it for?** Counting various aspects of a string: pattern occurrences, word count, lines, characters, bytes, sentences, paragraphs, and characters by category (vowels, consonants, digits, letters, special). There are 19 methods. `count_chars()` counts Unicode characters, while `count_bytes()` counts UTF-8 bytes (they can differ for non-ASCII text).

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `count(pattern)` | Count how many times `pattern` appears | `count("hello hello", "hello")` | `2` |
| `count_words()` | Count the number of words (space-separated) | `count_words("hello world foo")` | `3` |
| `count_lines()` | Count the number of lines | `count_lines("a\nb\nc")` | `3` |
| `count_chars()` | Count the number of characters (Unicode) | `count_chars("hello")` | `5` |
| `count_bytes()` | Count the number of bytes (UTF-8) | `count_bytes("hello")` | `5` |
| `len()` | Alias for `count_bytes` (byte length) | `len("hello")` | `5` |
| `is_empty()` | Is the string empty? | `is_empty("")` | `true` |
| `count_vowels()` | Count vowels (a, i, u, e, o) | `count_vowels("hello")` | `2` |
| `count_consonants()` | Count consonants | `count_consonants("hello")` | `3` |
| `count_sentences()` | Count the number of sentences (`.`/`!`/`?`) | `count_sentences("Hello. World!")` | `2` |
| `count_paragraphs()` | Count the number of paragraphs (blank lines) | `count_paragraphs("a\n\nb\n\nc")` | `3` |
| `count_tabs()` | Count the number of tabs | `count_tabs("a\tb\tc")` | `2` |
| `count_spaces()` | Count the number of spaces | `count_spaces("a b c")` | `2` |
| `count_newlines()` | Count the number of newlines | `count_newlines("a\nb\nc\n")` | `3` |
| `count_uppercase()` | Count capital letters | `count_uppercase("Hello World")` | `2` |
| `count_lowercase()` | Count lowercase letters | `count_lowercase("Hello World")` | `8` |
| `count_digits()` | Count digits (0-9) | `count_digits("abc123def456")` | `6` |
| `count_letters()` | Count letters (A-Z, a-z) | `count_letters("abc123")` | `3` |
| `count_special()` | Count special characters (not letters/numbers/spaces) | `count_special("hello!@#")` | `3` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── count — count pattern occurrences ───
println!("{:?}", Shift::string("hello hello").count("hello")); // Output: 2

// ─── count_words — number of words ───
println!("{:?}", Shift::string("hello world foo").count_words()); // Output: 3

// ─── count_lines — number of lines ───
println!("{:?}", Shift::string("a\nb\nc").count_lines()); // Output: 3

// ─── count_chars — number of characters ───
println!("{:?}", Shift::string("hello").count_chars()); // Output: 5

// ─── count_bytes — number of bytes ───
println!("{:?}", Shift::string("hello").count_bytes()); // Output: 5

// ─── len — byte length ───
println!("{:?}", Shift::string("hello").len()); // Output: 5

// ─── is_empty — check empty string ───
println!("{:?}", Shift::string("").is_empty()); // Output: true

// ─── count_vowels — number of vowels ───
println!("{:?}", Shift::string("hello").count_vowels()); // Output: 2

// ─── count_consonants — number of consonants ───
println!("{:?}", Shift::string("hello").count_consonants()); // Output: 3

// ─── count_sentences — number of sentences ───
println!("{:?}", Shift::string("Hello. World!").count_sentences()); // Output: 2

// ─── count_paragraphs — number of paragraphs ───
println!("{:?}", Shift::string("a\n\nb\n\nc").count_paragraphs()); // Output: 3

// ─── count_tabs — number of tabs ───
println!("{:?}", Shift::string("a\tb\tc").count_tabs()); // Output: 2

// ─── count_spaces — number of spaces ───
println!("{:?}", Shift::string("a b c").count_spaces()); // Output: 2

// ─── count_newlines — number of newlines ───
println!("{:?}", Shift::string("a\nb\nc\n").count_newlines()); // Output: 3

// ─── count_uppercase — number of capital letters ───
println!("{:?}", Shift::string("Hello World").count_uppercase()); // Output: 2

// ─── count_lowercase — number of lowercase letters ───
println!("{:?}", Shift::string("Hello World").count_lowercase()); // Output: 8

// ─── count_digits — number of digits ───
println!("{:?}", Shift::string("abc123def456").count_digits()); // Output: 6

// ─── count_letters — number of letters ───
println!("{:?}", Shift::string("abc123").count_letters()); // Output: 3

// ─── count_special — number of special characters ───
println!("{:?}", Shift::string("hello!@#").count_special()); // Output: 3
```

---

### 10. Transform — Reshape String

**What is it for?** Common string transformation operations: reversing, repeating, inserting, removing, truncating, collapsing spaces, sorting characters, taking/dropping parts, and filling with characters. There are 23 methods. Note: `shuffle()` produces a random order, so its output is non-deterministic.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `reverse()` | Reverse the character order | `reverse("hello")` | `"olleh"` |
| `repeat(n)` | Repeat the string `n` times | `repeat("ab", 3)` | `"ababab"` |
| `insert(index, s)` | Insert `s` at the byte position `index` | `insert("hello", 2, "XY")` | `"heXYllo"` |
| `remove(start, end)` | Remove characters from `start` to `end` | `remove("hello", 1, 4)` | `"ho"` |
| `truncate(max_chars)` | Cut to at most `max_chars` characters | `truncate("hello world", 5)` | `"hello"` |
| `chop(n)` | Remove `n` characters from the end | `chop("hello", 2)` | `"hel"` |
| `extract(start, end)` | Take characters from `start` to `end` | `extract("hello", 1, 4)` | `"ell"` |
| `collapse_spaces()` | Collapse extra spaces into a single space | `collapse_spaces("hello   world  foo")` | `"hello world foo"` |
| `remove_whitespace()` | Remove all spaces | `remove_whitespace("h e l l o")` | `"hello"` |
| `sort_chars()` | Sort characters alphabetically | `sort_chars("cba")` | `"abc"` |
| `unique_chars()` | Keep unique characters in order of first appearance | `unique_chars("hello")` | `"helo"` |
| `ellipsis(max_len)` | Cut then add `...` | `ellipsis("hello world", 8)` | `"hello..."` |
| `remove_non_alphanumeric()` | Remove all non letter/number characters | `remove_non_alphanumeric("hello! world?")` | `"hello world"` |
| `remove_non_numeric()` | Remove all non-digit characters | `remove_non_numeric("abc123def456")` | `"123456"` |
| `replace_non_alphanumeric(r)` | Replace non letter/number characters with `r` | `replace_non_alphanumeric("a!b@c", "_")` | `"a_b_c"` |
| `shuffle()` | Shuffle the character order (random) | `shuffle("abc")` | `"acb"` |
| `take(n)` | Take the first `n` characters | `take("hello world", 5)` | `"hello"` |
| `take_last(n)` | Take the last `n` characters | `take_last("hello world", 5)` | `"world"` |
| `drop(n)` | Drop the first `n` characters | `drop("hello", 2)` | `"llo"` |
| `drop_last(n)` | Drop the last `n` characters | `drop_last("hello", 2)` | `"hel"` |
| `fill(ch)` | Fill the whole string with the character `ch` (fixed length) | `fill("hello", '*')` | `"*****"` |
| `set_char_at(index, ch)` | Change the character at position `index` to `ch` | `set_char_at("hello", 1, 'a')` | `"hallo"` |
| `splice(start, end, s)` | Replace the range from `start` to `end` with `s` | `splice("hello", 1, 4, "XY")` | `"hXYo"` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── reverse — reverse the string ───
println!("{:?}", Shift::string("hello").reverse().build()); // Output: "olleh"

// ─── repeat — repeat the string ───
println!("{:?}", Shift::string("ab").repeat(3).build()); // Output: "ababab"

// ─── insert — insert text ───
println!("{:?}", Shift::string("hello").insert(2, "XY").build()); // Output: "heXYllo"

// ─── remove — remove a range ───
println!("{:?}", Shift::string("hello").remove(1, 4).build()); // Output: "ho"

// ─── truncate — cut to at most n ───
println!("{:?}", Shift::string("hello world").truncate(5).build()); // Output: "hello"

// ─── chop — remove from the end ───
println!("{:?}", Shift::string("hello").chop(2).build()); // Output: "hel"

// ─── extract — take a range ───
println!("{:?}", Shift::string("hello").extract(1, 4).build()); // Output: "ell"

// ─── collapse_spaces — tidy up spaces ───
println!("{:?}", Shift::string("hello   world  foo").collapse_spaces().build()); // Output: "hello world foo"

// ─── remove_whitespace — remove all spaces ───
println!("{:?}", Shift::string("h e l l o").remove_whitespace().build()); // Output: "hello"

// ─── sort_chars — sort characters ───
println!("{:?}", Shift::string("cba").sort_chars().build()); // Output: "abc"

// ─── unique_chars — unique characters ───
println!("{:?}", Shift::string("hello").unique_chars().build()); // Output: "helo"

// ─── ellipsis — cut with the ... marker ───
println!("{:?}", Shift::string("hello world").ellipsis(8).build()); // Output: "hello..."

// ─── remove_non_alphanumeric — remove non letter/number ───
println!("{:?}", Shift::string("hello! world?").remove_non_alphanumeric().build()); // Output: "hello world"

// ─── remove_non_numeric — keep only digits ───
println!("{:?}", Shift::string("abc123def456").remove_non_numeric().build()); // Output: "123456"

// ─── replace_non_alphanumeric — replace non letter/number ───
println!("{:?}", Shift::string("a!b@c").replace_non_alphanumeric("_").build()); // Output: "a_b_c"

// ─── shuffle — shuffle the character order ───
println!("{:?}", Shift::string("abc").shuffle().build()); // Output: "acb" (acak, bisa beda tiap run)

// ─── take — take the first n characters ───
println!("{:?}", Shift::string("hello world").take(5).build()); // Output: "hello"

// ─── take_last — take the last n characters ───
println!("{:?}", Shift::string("hello world").take_last(5).build()); // Output: "world"

// ─── drop — drop the first n characters ───
println!("{:?}", Shift::string("hello").drop(2).build()); // Output: "llo"

// ─── drop_last — drop the last n characters ───
println!("{:?}", Shift::string("hello").drop_last(2).build()); // Output: "hel"

// ─── fill — fill the whole string ───
println!("{:?}", Shift::string("hello").fill('*').build()); // Output: "*****"

// ─── set_char_at — change a single character ───
println!("{:?}", Shift::string("hello").set_char_at(1, 'a').build()); // Output: "hallo"

// ─── splice — replace a range with text ───
println!("{:?}", Shift::string("hello").splice(1, 4, "XY").build()); // Output: "hXYo"
```

### 11. Extract — Get Specific Parts

**What is it for?** Extracting parts of a string: text before/after a pattern, text between markers, key=value pieces, and numbers, emails, URLs, hashtags, mentions, and quotes. There are 16 methods. `partition` and `rpartition` return a tuple `(String, String, String)` containing (left part, pattern, right part).

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `before(pattern)` | Take the text **before** the first `pattern` | `before("hello world", " ")` | `"hello"` |
| `after(pattern)` | Take the text **after** the first `pattern` | `after("hello world", " ")` | `"world"` |
| `before_last(pattern)` | Take the text before the **last** `pattern` | `before_last("a/b/c", "/")` | `"a/b"` |
| `after_last(pattern)` | Take the text after the **last** `pattern` | `after_last("a/b/c", "/")` | `"c"` |
| `between(l, r)` | Take the text between the first `l` and `r` markers | `between("x(hello)y", "(", ")")` | `"hello"` |
| `nth_between(l, r, n)` | Take the text between the **nth** markers (0-indexed) | `nth_between("(a)(b)(c)", "(", ")", 2)` | `"b"` |
| `partition(sep)` | Split into 3 parts: (left, `sep`, right) first | `partition("hello=world", "=")` | `("hello", "=", "world")` |
| `rpartition(sep)` | Split from the right: (left, `sep`, right) last | `rpartition("a=b=c", "=")` | `("a=b", "=", "c")` |
| `extract_numbers()` | Take all numbers (including decimals) as strings | `extract_numbers("abc 123 def 45.6 ghi")` | `["123", "45.6"]` |
| `extract_unique()` | Take unique words in order of appearance | `extract_unique("a b a c b")` | `["a", "b", "c"]` |
| `extract_emails()` | Take all email addresses | `extract_emails("contact user@example.com and admin@test.co.id")` | `["user@example.com", "admin@test.co.id"]` |
| `extract_urls()` | Take all URLs | `extract_urls("visit https://example.com and http://test.org")` | `["https://example.com", "http://test.org"]` |
| `extract_hashtags()` | Take all hashtags (without `#`) | `extract_hashtags("#rust #programming lang")` | `["rust", "programming"]` |
| `extract_mentions()` | Take all mentions (without `@`) | `extract_mentions("hello @user and @admin")` | `["user", "admin"]` |
| `extract_quoted()` | Take all text in single or double quotes | `extract_quoted("say \"hello\" and 'world'")` | `["hello", "world"]` |
| `grab(index)` | Take a single character at position `index` | `grab("hello", 1)` | `Some('e')` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── before — text before the pattern ───
println!("{:?}", Shift::string("hello world").before(" ").build()); // Output: "hello"

// ─── after — text after the pattern ───
println!("{:?}", Shift::string("hello world").after(" ").build()); // Output: "world"

// ─── before_last — text before the last pattern ───
println!("{:?}", Shift::string("a/b/c").before_last("/").build()); // Output: "a/b"

// ─── after_last — text after the last pattern ───
println!("{:?}", Shift::string("a/b/c").after_last("/").build()); // Output: "c"

// ─── between — text between the markers ───
println!("{:?}", Shift::string("x(hello)y").between("(", ")").build()); // Output: "hello"

// ─── nth_between — text between the nth markers ───
println!("{:?}", Shift::string("(a)(b)(c)").nth_between("(", ")", 2).build()); // Output: "b"

// ─── partition — split into three parts ───
println!("{:?}", Shift::string("hello=world").partition("=")); // Output: ("hello", "=", "world")

// ─── rpartition — split from the right ───
println!("{:?}", Shift::string("a=b=c").rpartition("=")); // Output: ("a=b", "=", "c")

// ─── extract_numbers — take all numbers ───
println!("{:?}", Shift::string("abc 123 def 45.6 ghi").extract_numbers()); // Output: ["123", "45.6"]

// ─── extract_unique — take unique words ───
println!("{:?}", Shift::string("a b a c b").extract_unique()); // Output: ["a", "b", "c"]

// ─── extract_emails — take all emails ───
println!("{:?}", Shift::string("contact user@example.com and admin@test.co.id").extract_emails()); // Output: ["user@example.com", "admin@test.co.id"]

// ─── extract_urls — take all URLs ───
println!("{:?}", Shift::string("visit https://example.com and http://test.org").extract_urls()); // Output: ["https://example.com", "http://test.org"]

// ─── extract_hashtags — take hashtags ───
println!("{:?}", Shift::string("#rust #programming lang").extract_hashtags()); // Output: ["rust", "programming"]

// ─── extract_mentions — take mentions ───
println!("{:?}", Shift::string("hello @user and @admin").extract_mentions()); // Output: ["user", "admin"]

// ─── extract_quoted — take quoted text ───
println!("{:?}", Shift::string("say \"hello\" and 'world'").extract_quoted()); // Output: ["hello", "world"]

// ─── grab — take a single character ───
println!("{:?}", Shift::string("hello").grab(1)); // Output: Some('e')
```

---

### 12. Validate — Check String Properties

**What is it for?** Checking string characteristics for input validation: whether it is only letters, only digits, a palindrome, contains uppercase/lowercase/digits, or satisfies a specific format (email, URL, JSON, base64, hex, title case). There are 22 methods. All return `bool`.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `is_alpha()` | Only letters (A-Z, a-z)? | `is_alpha("hello")` | `true` |
| `is_numeric()` | Only digits? | `is_numeric("123")` | `true` |
| `is_alphanumeric()` | Only letters and digits? | `is_alphanumeric("abc123")` | `true` |
| `is_uppercase()` | All capital letters? | `is_uppercase("HELLO")` | `true` |
| `is_lowercase()` | All lowercase letters? | `is_lowercase("hello")` | `true` |
| `is_whitespace()` | Only spaces? | `is_whitespace("   ")` | `true` |
| `is_palindrome()` | Reads the same forward and backward? | `is_palindrome("radar")` | `true` |
| `has_upper()` | Contains a capital letter? | `has_upper("Hello")` | `true` |
| `has_lower()` | Contains a lowercase letter? | `has_lower("Hello")` | `true` |
| `has_digit()` | Contains a digit? | `has_digit("abc123")` | `true` |
| `has_whitespace()` | Contains a space? | `has_whitespace("a b")` | `true` |
| `has_special()` | Contains a special character? | `has_special("hello!")` | `true` |
| `is_ascii()` | All characters ASCII? | `is_ascii("hello")` | `true` |
| `is_title_case()` | Title format (every word capitalized)? | `is_title_case("Hello World")` | `true` |
| `is_sentence()` | Sentence format (capitalized at the start)? | `is_sentence("Hello world.")` | `true` |
| `is_hex()` | Only hexadecimal characters? | `is_hex("A1B2")` | `true` |
| `is_email()` | Valid email format? | `is_email("user@example.com")` | `true` |
| `is_url()` | Valid URL format? | `is_url("https://example.com")` | `true` |
| `is_json()` | Valid JSON? | `is_json("{\"key\": \"value\"}")` | `true` |
| `is_base64()` | Valid Base64? | `is_base64("SGVsbG8=")` | `true` |
| `has_tabs()` | Contains a tab? | `has_tabs("a\tb")` | `true` |
| `has_newlines()` | Contains a newline? | `has_newlines("a\nb")` | `true` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── is_alpha — only letters ───
println!("{:?}", Shift::string("hello").is_alpha()); // Output: true

// ─── is_numeric — only digits ───
println!("{:?}", Shift::string("123").is_numeric()); // Output: true

// ─── is_alphanumeric — letters and digits ───
println!("{:?}", Shift::string("abc123").is_alphanumeric()); // Output: true

// ─── is_uppercase — all capitals ───
println!("{:?}", Shift::string("HELLO").is_uppercase()); // Output: true

// ─── is_lowercase — all lowercase ───
println!("{:?}", Shift::string("hello").is_lowercase()); // Output: true

// ─── is_whitespace — only spaces ───
println!("{:?}", Shift::string("   ").is_whitespace()); // Output: true

// ─── is_palindrome — palindrome ───
println!("{:?}", Shift::string("radar").is_palindrome()); // Output: true

// ─── has_upper — contains capitals ───
println!("{:?}", Shift::string("Hello").has_upper()); // Output: true

// ─── has_lower — contains lowercase ───
println!("{:?}", Shift::string("Hello").has_lower()); // Output: true

// ─── has_digit — contains digits ───
println!("{:?}", Shift::string("abc123").has_digit()); // Output: true

// ─── has_whitespace — contains spaces ───
println!("{:?}", Shift::string("a b").has_whitespace()); // Output: true

// ─── has_special — contains special characters ───
println!("{:?}", Shift::string("hello!").has_special()); // Output: true

// ─── is_ascii — all ASCII ───
println!("{:?}", Shift::string("hello").is_ascii()); // Output: true

// ─── is_title_case — title format ───
println!("{:?}", Shift::string("Hello World").is_title_case()); // Output: true

// ─── is_sentence — sentence format ───
println!("{:?}", Shift::string("Hello world.").is_sentence()); // Output: true

// ─── is_hex — hexadecimal ───
println!("{:?}", Shift::string("A1B2").is_hex()); // Output: true

// ─── is_email — valid email ───
println!("{:?}", Shift::string("user@example.com").is_email()); // Output: true

// ─── is_url — valid URL ───
println!("{:?}", Shift::string("https://example.com").is_url()); // Output: true

// ─── is_json — valid JSON ───
println!("{:?}", Shift::string("{\"key\": \"value\"}").is_json()); // Output: true

// ─── is_base64 — valid base64 ───
println!("{:?}", Shift::string("SGVsbG8=").is_base64()); // Output: true

// ─── has_tabs — contains tabs ───
println!("{:?}", Shift::string("a\tb").has_tabs()); // Output: true

// ─── has_newlines — contains newlines ───
println!("{:?}", Shift::string("a\nb").has_newlines()); // Output: true
```

### 13. Escape — Safe for URL/HTML

**What is it for?** Making a string safe to place in URLs, HTML, JSON, or debug output (preventing parse errors and XSS). There are 13 methods: URL encoding/decoding, HTML escaping, debug/default/unicode escaping, quote escaping, plus combined escaping and its inverse.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `url_encode()` | Encode for URLs (space becomes `%20`) | `url_encode("hello world")` | `"hello%20world"` |
| `url_decode()` | Decode from URL | `url_decode("hello%20world")` | `"hello world"` |
| `html_escape()` | Escape HTML characters (`<` → `&lt;`, `"` → `&quot;`, `'` → `&#x27;`) | `html_escape("<tag>\"it's\"</tag>")` | `"&lt;tag&gt;&quot;it&#x27;s&quot;&lt;/tag&gt;"` |
| `html_unescape()` | Reverse of HTML escaping | `html_unescape("&lt;tag&gt;")` | `"<tag>"` |
| `escape_debug()` | Escape like `{:?}` (`\n` becomes `\\n`) | `escape_debug("hello\nworld")` | `"hello\\nworld"` |
| `escape_default()` | Standard Rust escaping (`\t` becomes `\\t`) | `escape_default("hello\tworld")` | `"hello\\tworld"` |
| `escape_unicode()` | Escape to unicode notation (`♥` becomes `\\u{2665}`) | `escape_unicode("a\u{2665}b")` | `"a\\u{2665}b"` |
| `escape_json()` | Escape the string to be safe for JSON | `escape_json("hello\n\"world\"")` | `"hello\\n\\\"world\\\""` |
| `escape_single_quotes()` | Escape single quotes (`'` → `\\'`) | `escape_single_quotes("it's")` | `"it\\'s"` |
| `escape_double_quotes()` | Escape double quotes (`"` → `\\"`) | `escape_double_quotes("say \"hi\"")` | `"say \\\"hi\\\""` |
| `escape_control()` | Escape control characters (`\0` → `\\x00`) | `escape_control("a\x00b")` | `"a\\x00b"` |
| `escape_all()` | Escape everything: single quotes, double quotes, and newlines | `escape_all("a'b\"c\nd")` | `"a\\'b\\\"c\\nd"` |
| `unescape_all()` | Reverse of `escape_all` | `unescape_all("a\\'b\\\"c\\nd")` | `"a'b\"c\nd"` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── url_encode — encode for URLs ───
println!("{:?}", Shift::string("hello world").url_encode().build()); // Output: "hello%20world"

// ─── url_decode — decode from URL ───
println!("{:?}", Shift::string("hello%20world").url_decode().build()); // Output: "hello world"

// ─── html_escape — escape HTML characters ───
println!("{:?}", Shift::string("<tag>\"it's\"</tag>").html_escape().build()); // Output: "&lt;tag&gt;&quot;it&#x27;s&quot;&lt;/tag&gt;"

// ─── html_unescape — reverse of HTML escaping ───
println!("{:?}", Shift::string("&lt;tag&gt;").html_unescape().build()); // Output: "<tag>"

// ─── escape_debug — debug-style escaping ───
println!("{:?}", Shift::string("hello\nworld").escape_debug().build()); // Output: "hello\\nworld"

// ─── escape_default — standard Rust escaping ───
println!("{:?}", Shift::string("hello\tworld").escape_default().build()); // Output: "hello\\tworld"

// ─── escape_unicode — escape to unicode notation ───
println!("{:?}", Shift::string("a\u{2665}b").escape_unicode().build()); // Output: "a\\u{2665}b"

// ─── escape_json — escape for JSON ───
println!("{:?}", Shift::string("hello\n\"world\"").escape_json().build()); // Output: "hello\\n\\\"world\\\""

// ─── escape_single_quotes — escape single quotes ───
println!("{:?}", Shift::string("it's").escape_single_quotes().build()); // Output: "it\\'s"

// ─── escape_double_quotes — escape double quotes ───
println!("{:?}", Shift::string("say \"hi\"").escape_double_quotes().build()); // Output: "say \\\"hi\\\""

// ─── escape_control — escape control characters ───
println!("{:?}", Shift::string("a\x00b").escape_control().build()); // Output: "a\\x00b"

// ─── escape_all — escape all characters ───
println!("{:?}", Shift::string("a'b\"c\nd").escape_all().build()); // Output: "a\\'b\\\"c\\nd"

// ─── unescape_all — reverse of escape_all ───
println!("{:?}", Shift::string("a\\'b\\\"c\\nd").unescape_all().build()); // Output: "a'b\"c\nd"
```

---

### 14. Mask — Hide Sensitive Data

**What is it for?** Hiding part or all of sensitive data such as card numbers, emails, and phone numbers so it is safe to display publicly. There are 7 methods. All use the `*` character as a cover.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `mask_all()` | Replace **all** characters with `*` | `mask_all("hello")` | `"*****"` |
| `mask_from(start)` | Mask starting from byte position `start` | `mask_from("hello", 2)` | `"he***"` |
| `mask_keep_start(n)` | Keep the first `n` characters visible | `mask_keep_start("hello", 2)` | `"he***"` |
| `mask_keep_end(n)` | Keep the last `n` characters visible | `mask_keep_end("hello", 2)` | `"***lo"` |
| `mask_keep_both(start, end)` | Keep the first `start` characters and the last `end` characters | `mask_keep_both("hello", 1, 1)` | `"h***o"` |
| `mask_email()` | Mask the email username, keep the domain | `mask_email("user@example.com")` | `"u***@example.com"` |
| `mask_phone()` | Mask a phone number with the pattern `***-***-XXXX` | `mask_phone("08123456789")` | `"***-***-6789"` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── mask_all — hide everything ───
println!("{:?}", Shift::string("hello").mask_all().build()); // Output: "*****"

// ─── mask_from — mask from a specific position ───
println!("{:?}", Shift::string("hello").mask_from(2).build()); // Output: "he***"

// ─── mask_keep_start — keep the first n visible ───
println!("{:?}", Shift::string("hello").mask_keep_start(2).build()); // Output: "he***"

// ─── mask_keep_end — keep the last n visible ───
println!("{:?}", Shift::string("hello").mask_keep_end(2).build()); // Output: "***lo"

// ─── mask_keep_both — keep the start and end visible ───
println!("{:?}", Shift::string("hello").mask_keep_both(1, 1).build()); // Output: "h***o"

// ─── mask_email — mask the email username ───
println!("{:?}", Shift::string("user@example.com").mask_email().build()); // Output: "u***@example.com"

// ─── mask_phone — mask a phone number ───
println!("{:?}", Shift::string("08123456789").mask_phone().build()); // Output: "***-***-6789"
```

### 15. Similarity — How Similar Are Two Strings?

**What is it for?** Comparing two strings to find out how similar they are. Useful for spelling correction, duplicate detection, fuzzy search, or plagiarism checks. There are 17 methods: from edit distances (Levenshtein, Damerau-Levenshtein, Hamming), bigram/set-based similarities (Jaro, Jaro-Winkler, Sorensen-Dice, Cosine, Jaccard, Overlap, Tversky), to word comparison and shared prefixes/suffixes.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `levenshtein(other)` | Minimum edit distance (insert/delete/replace) | `levenshtein("kitten", "sitting")` | `3` |
| `hamming(other)` | Number of differing positions (must be equal length) → `Option<usize>` | `hamming("abc", "abd")` | `Some(1)` |
| `damerau_levenshtein(other)` | Edit distance + transposition | `damerau_levenshtein("ab", "ba")` | `1` |
| `jaro(other)` | Jaro similarity 0.0–1.0 | `jaro("martha", "marhta")` | `0.9444444444444445` |
| `jaro_winkler(other)` | Jaro + bonus for shared prefix | `jaro_winkler("martha", "marhta")` | `0.9611111111111111` |
| `sorensen_dice(other)` | Bigram-based similarity 0.0–1.0 | `sorensen_dice("hello", "hello")` | `1.0` |
| `cosine_similarity(other)` | Bigram frequency vector similarity 0.0–1.0 | `cosine_similarity("hello", "hello")` | `1.0` |
| `jaccard(other)` | Intersection / union of unique letter sets | `jaccard("abc", "abd")` | `0.5` |
| `overlap(other)` | Intersection / size of the smaller set | `overlap("abc", "abd")` | `0.6666666666666666` |
| `tversky(other, α, β)` | Asymmetric similarity with weights α (A) and β (B) | `tversky("abc", "abc", 1.0, 1.0)` | `1.0` |
| `longest_common_prefix(other)` | Length of the shared prefix (usize) | `longest_common_prefix("abcdef", "abcxyz")` | `3` |
| `longest_common_suffix(other)` | Length of the shared suffix (usize) | `longest_common_suffix("abcdef", "xyzdef")` | `3` |
| `similar_words(other)` | Ratio of matching words to total words | `similar_words("hello world foo", "hello world bar")` | `0.5` |
| `similarity(other)` | Normalized Levenshtein 0.0–1.0 | `similarity("hello", "hallo")` | `0.8` |
| `normalized_similarity(other)` | Normalized Damerau-Levenshtein 0.0–1.0 | `normalized_similarity("hello", "hallo")` | `0.8` |
| `contains_any(words)` | Contains one of the words? | `contains_any("hello world", ["hello", "x"])` | `true` |
| `contains_all(words)` | Contains all the words? | `contains_all("hello world", ["hello", "world"])` | `true` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── levenshtein — edit distance ───
println!("{:?}", Shift::string("kitten").levenshtein("sitting")); // Output: 3

// ─── hamming — differing positions ───
println!("{:?}", Shift::string("abc").hamming("abd")); // Output: Some(1)

// ─── damerau_levenshtein — edit distance + transposition ───
println!("{:?}", Shift::string("ab").damerau_levenshtein("ba")); // Output: 1

// ─── jaro — jaro similarity ───
println!("{:?}", Shift::string("martha").jaro("marhta")); // Output: 0.9444444444444445

// ─── jaro_winkler — jaro + prefix bonus ───
println!("{:?}", Shift::string("martha").jaro_winkler("marhta")); // Output: 0.9611111111111111

// ─── sorensen_dice — bigram overlap ───
println!("{:?}", Shift::string("hello").sorensen_dice("hello")); // Output: 1.0

// ─── cosine_similarity — bigram vector ───
println!("{:?}", Shift::string("hello").cosine_similarity("hello")); // Output: 1.0

// ─── jaccard — intersection / union of letter sets ───
println!("{:?}", Shift::string("abc").jaccard("abd")); // Output: 0.5

// ─── overlap — intersection / smallest set ───
println!("{:?}", Shift::string("abc").overlap("abd")); // Output: 0.6666666666666666

// ─── tversky — asymmetric similarity ───
println!("{:?}", Shift::string("abc").tversky("abc", 1.0, 1.0)); // Output: 1.0

// ─── longest_common_prefix — length of the shared prefix ───
println!("{:?}", Shift::string("abcdef").longest_common_prefix("abcxyz")); // Output: 3

// ─── longest_common_suffix — length of the shared suffix ───
println!("{:?}", Shift::string("abcdef").longest_common_suffix("xyzdef")); // Output: 3

// ─── similar_words — ratio of matching words ───
println!("{:?}", Shift::string("hello world foo").similar_words("hello world bar")); // Output: 0.5

// ─── similarity — normalized levenshtein ───
println!("{:?}", Shift::string("hello").similarity("hallo")); // Output: 0.8

// ─── normalized_similarity — normalized damerau-levenshtein ───
println!("{:?}", Shift::string("hello").normalized_similarity("hallo")); // Output: 0.8

// ─── contains_any — contains one of the words ───
println!("{:?}", Shift::string("hello world").contains_any(&["hello", "x"])); // Output: true

// ─── contains_all — contains all the words ───
println!("{:?}", Shift::string("hello world").contains_all(&["hello", "world"])); // Output: true
```

---

### 16. Wrap — Text Layout

**What is it for?** Controlling text display: automatic wrapping, indentation, dedentation, and left/right/center alignment to a certain width. There are 6 methods.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `word_wrap(width)` | Automatically wrap lines at `width` (does not split words) | `word_wrap("hello world foo bar", 10)` | `"hello\nworld foo\nbar"` |
| `indent(n)` | Add `n` spaces at the start of every line | `indent("hello\nworld", 2)` | `"  hello\n  world"` |
| `dedent()` | Remove common indentation from every line | `dedent("  hello\n  world")` | `"hello\nworld"` |
| `align_left(w, pad)` | Left-align to width `w` (fill the remainder with `pad`) | `align_left("hi", 5, ".")` | `"hi..."` |
| `align_right(w, pad)` | Right-align to width `w` | `align_right("hi", 5, ".")` | `"...hi"` |
| `align_center(w, pad)` | Center-align to width `w` (odd remainder goes to the right) | `align_center("hi", 5, ".")` | `".hi.."` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── word_wrap — wrap lines automatically ───
println!("{:?}", Shift::string("hello world foo bar").word_wrap(10).build()); // Output: "hello\nworld foo\nbar"

// ─── indent — add spaces per line ───
println!("{:?}", Shift::string("hello\nworld").indent(2).build()); // Output: "  hello\n  world"

// ─── dedent — remove common indentation ───
println!("{:?}", Shift::string("  hello\n  world").dedent().build()); // Output: "hello\nworld"

// ─── align_left — left align ───
println!("{:?}", Shift::string("hi").align_left(5, ".").build()); // Output: "hi..."

// ─── align_right — right align ───
println!("{:?}", Shift::string("hi").align_right(5, ".").build()); // Output: "...hi"

// ─── align_center — center align ───
println!("{:?}", Shift::string("hi").align_center(5, ".").build()); // Output: ".hi.."
```

### 17. Path — File Path Handling

**What is it for?** Manipulating file/directory paths: getting the extension, file name, directory, normalizing separators, and converting between path styles (unix vs windows). There are 6 methods.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `extension()` | Get the file extension (without the dot) | `extension("file.rs")` | `"rs"` |
| `basename()` | Get the file name from a path | `basename("/home/user/file.rs")` | `"file.rs"` |
| `dirname()` | Get the directory from a path | `dirname("/home/user/file.rs")` | `"/home/user"` |
| `normalize_path()` | Normalize a path (backslash → slash) | `normalize_path("a\\b\\c")` | `"a/b/c"` |
| `to_unix_path()` | Convert backslashes to slashes | `to_unix_path("a\\b\\c")` | `"a/b/c"` |
| `to_windows_path()` | Convert slashes to backslashes | `to_windows_path("a/b/c")` | `"a\\b\\c"` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── extension — get the file extension ───
println!("{:?}", Shift::string("file.rs").extension().build()); // Output: "rs"

// ─── basename — get the file name ───
println!("{:?}", Shift::string("/home/user/file.rs").basename().build()); // Output: "file.rs"

// ─── dirname — get the directory ───
println!("{:?}", Shift::string("/home/user/file.rs").dirname().build()); // Output: "/home/user"

// ─── normalize_path — normalize a path ───
println!("{:?}", Shift::string("a\\b\\c").normalize_path().build()); // Output: "a/b/c"

// ─── to_unix_path — convert to unix style ───
println!("{:?}", Shift::string("a\\b\\c").to_unix_path().build()); // Output: "a/b/c"

// ─── to_windows_path — convert to windows style ───
println!("{:?}", Shift::string("a/b/c").to_windows_path().build()); // Output: "a\\b\\c"
```

---

### 18. Random — Generate Random Strings

**What is it for?** Creating random strings for passwords, tokens, OTP codes, unique IDs — without external dependencies (uses an internal xorshift PRNG). There are 8 methods, all **associated functions** on `ShiftString` (called with `ShiftString::random_*`, not method chaining). Output is **non-deterministic** — the values below are just examples from a single run.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `random_alpha(len)` | Random letters (a-z, A-Z) | `random_alpha(10)` | `"KnOBLvvIhO"` |
| `random_alphanumeric(len)` | Random letters + digits | `random_alphanumeric(15)` | `"LMaYOYg2fTnHBHr"` |
| `random_numeric(len)` | Random digits only | `random_numeric(8)` | `"55157066"` |
| `random_hex(len)` | Random hexadecimal characters | `random_hex(6)` | `"9a10c0"` |
| `random_upper(len)` | Random uppercase letters only | `random_upper(5)` | `"SUVFS"` |
| `random_lower(len)` | Random lowercase letters only | `random_lower(5)` | `"icwxy"` |
| `random_special(len)` | Random special characters | `random_special(5)` | `"@,?}'"` |
| `random_chars(len, charset)` | Random string from the `charset` character set | `random_chars(10, "ABC123")` | `"3B1CB13312"` |

**Complete code example (every method):**

```rust
use shift::ShiftString;

// ─── random_alpha — random letters ───
println!("{:?}", ShiftString::random_alpha(10)); // Output: "KnOBLvvIhO" (acak, bisa beda tiap run)

// ─── random_alphanumeric — random letters and digits ───
println!("{:?}", ShiftString::random_alphanumeric(15)); // Output: "LMaYOYg2fTnHBHr" (acak, bisa beda tiap run)

// ─── random_numeric — random digits ───
println!("{:?}", ShiftString::random_numeric(8)); // Output: "55157066" (acak, bisa beda tiap run)

// ─── random_hex — random hexadecimal ───
println!("{:?}", ShiftString::random_hex(6)); // Output: "9a10c0" (acak, bisa beda tiap run)

// ─── random_upper — random uppercase letters ───
println!("{:?}", ShiftString::random_upper(5)); // Output: "SUVFS" (acak, bisa beda tiap run)

// ─── random_lower — random lowercase letters ───
println!("{:?}", ShiftString::random_lower(5)); // Output: "icwxy" (acak, bisa beda tiap run)

// ─── random_special — random special characters ───
println!("{:?}", ShiftString::random_special(5)); // Output: "@,?}'" (acak, bisa beda tiap run)

// ─── random_chars — random from a custom charset ───
println!("{:?}", ShiftString::random_chars(10, "ABC123")); // Output: "3B1CB13312" (acak, bisa beda tiap run)
```

### 19. Encode — Encode/Decode Strings

**What is it for?** Converting string formats: hexadecimal, ROT13, ROT47, binary, and Morse code. There are 8 methods. Useful for storing binary data, simple obfuscation, or code-based communication.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `to_hex()` | Encode to hexadecimal | `to_hex("hello")` | `"68656c6c6f"` |
| `from_hex()` | Decode from hexadecimal | `from_hex("68656c6c6f")` | `"hello"` |
| `rot13()` | Encode with ROT13 (13-letter shift) | `rot13("hello")` | `"uryyb"` |
| `rot47()` | Encode with ROT47 (ASCII shift of 47) | `rot47("Hello!")` | `"w6==@P"` |
| `to_binary()` | Encode to 8-bit binary per character | `to_binary("A")` | `"01000001"` |
| `from_binary()` | Decode from binary | `from_binary("01000001")` | `"A"` |
| `to_morse()` | Encode to Morse code | `to_morse("SOS")` | `"... --- ..."` |
| `from_morse()` | Decode from Morse code (result in lowercase) | `from_morse("... --- ...")` | `"sos"` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── to_hex — encode to hex ───
println!("{:?}", Shift::string("hello").to_hex().build()); // Output: "68656c6c6f"

// ─── from_hex — decode from hex ───
println!("{:?}", Shift::string("68656c6c6f").from_hex().build()); // Output: "hello"

// ─── rot13 — ROT13 ───
println!("{:?}", Shift::string("hello").rot13().build()); // Output: "uryyb"

// ─── rot47 — ROT47 ───
println!("{:?}", Shift::string("Hello!").rot47().build()); // Output: "w6==@P"

// ─── to_binary — encode to binary ───
println!("{:?}", Shift::string("A").to_binary().build()); // Output: "01000001"

// ─── from_binary — decode from binary ───
println!("{:?}", Shift::string("01000001").from_binary().build()); // Output: "A"

// ─── to_morse — encode to Morse ───
println!("{:?}", Shift::string("SOS").to_morse().build()); // Output: "... --- ..."

// ─── from_morse — decode from Morse ───
println!("{:?}", Shift::string("... --- ...").from_morse().build()); // Output: "sos"
```

---

### 20. Format — Format Strings

**What is it for?** Formatting strings for a cleaner display: thousands separators, currency, percentage, pluralization, word summaries, wrapping each word/line, character separators, indentation, and line numbering. There are 12 methods.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `comma_separated()` | Add thousands separators (commas) | `comma_separated("1000000")` | `"1,000,000"` |
| `to_currency(symbol)` | Prefix a number with a currency symbol | `to_currency("5000", "$")` | `"$5000"` |
| `to_percentage(decimals)` | Convert a decimal number to a percentage | `to_percentage("0.5", 1)` | `"50.0%"` |
| `pluralize()` | Convert a word to its plural form | `pluralize("city")` | `"cities"` |
| `truncate_words(n)` | Cut to `n` words then add `...` | `truncate_words("a b c d e", 3)` | `"a b c..."` |
| `wrap_each(l, r)` | Wrap **every character** with markers | `wrap_each("ab", "(", ")")` | `"(a)(b)"` |
| `prepend_each_line(prefix)` | Add `prefix` at the start of every line | `prepend_each_line("a\nb", "-")` | `"-a\n-b"` |
| `append_each_line(suffix)` | Add `suffix` at the end of every line | `append_each_line("a\nb", "!")` | `"a!\nb!"` |
| `to_spaced()` | Insert a space between every character | `to_spaced("abc")` | `"a b c"` |
| `to_delimited(delim)` | Insert `delim` between every character | `to_delimited("abc", ",")` | `"a,b,c"` |
| `indent_lines(n)` | Add `n` spaces at the start of every line | `indent_lines("a\nb", 2)` | `"  a\n  b"` |
| `add_line_numbers(start)` | Add line numbers starting from `start` (4-digit format) | `add_line_numbers("a\nb\nc", 1)` | `"   1. a\n   2. b\n   3. c"` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── comma_separated — thousands separator ───
println!("{:?}", Shift::string("1000000").comma_separated().build()); // Output: "1,000,000"

// ─── to_currency — currency symbol ───
println!("{:?}", Shift::string("5000").to_currency("$").build()); // Output: "$5000"

// ─── to_percentage — percentage format ───
println!("{:?}", Shift::string("0.5").to_percentage(1).build()); // Output: "50.0%"

// ─── pluralize — plural form ───
println!("{:?}", Shift::string("city").pluralize().build()); // Output: "cities"

// ─── truncate_words — truncate by words ───
println!("{:?}", Shift::string("a b c d e").truncate_words(3).build()); // Output: "a b c..."

// ─── wrap_each — wrap every character ───
println!("{:?}", Shift::string("ab").wrap_each("(", ")").build()); // Output: "(a)(b)"

// ─── prepend_each_line — prefix per line ───
println!("{:?}", Shift::string("a\nb").prepend_each_line("-").build()); // Output: "-a\n-b"

// ─── append_each_line — suffix per line ───
println!("{:?}", Shift::string("a\nb").append_each_line("!").build()); // Output: "a!\nb!"

// ─── to_spaced — insert spaces ───
println!("{:?}", Shift::string("abc").to_spaced().build()); // Output: "a b c"

// ─── to_delimited — insert separators ───
println!("{:?}", Shift::string("abc").to_delimited(",").build()); // Output: "a,b,c"

// ─── indent_lines — indent per line ───
println!("{:?}", Shift::string("a\nb").indent_lines(2).build()); // Output: "  a\n  b"

// ─── add_line_numbers — line numbers ───
println!("{:?}", Shift::string("a\nb\nc").add_line_numbers(1).build()); // Output: "   1. a\n   2. b\n   3. c"
```

### 21. Surround — Wrap/Unwrap Strings

**What is it for?** Adding or removing string wrappers — parentheses, quotes, backticks, or arbitrary marker pairs. There are 15 methods: 9 wrapping methods and 6 unwrapping methods.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `surround(l, r)` | Wrap with a left `l` and right `r` marker | `surround("hello", "<", ">")` | `"<hello>"` |
| `enclose(l, r)` | Same as `surround` | `enclose("hello", "(", ")")` | `"(hello)"` |
| `quote()` | Wrap with single quotes | `quote("hello")` | `"'hello'"` |
| `double_quote()` | Wrap with double quotes | `double_quote("hello")` | `"\"hello\""` |
| `backtick()` | Wrap with backticks | `backtick("hello")` | `` "`hello`" `` |
| `wrap_in_brackets()` | Wrap with square brackets | `wrap_in_brackets("hello")` | `"[hello]"` |
| `wrap_in_parentheses()` | Wrap with round parentheses | `wrap_in_parentheses("hello")` | `"(hello)"` |
| `wrap_in_braces()` | Wrap with curly braces | `wrap_in_braces("hello")` | `"{hello}"` |
| `wrap_in_angles()` | Wrap with angle brackets | `wrap_in_angles("hello")` | `"<hello>"` |
| `strip_enclosure(l, r)` | Remove the left `l` and right `r` markers if they match | `strip_enclosure("<hello>", "<", ">")` | `"hello"` |
| `unwrap_brackets()` | Remove square brackets | `unwrap_brackets("[hello]")` | `"hello"` |
| `unwrap_parentheses()` | Remove round parentheses | `unwrap_parentheses("(hello)")` | `"hello"` |
| `unwrap_braces()` | Remove curly braces | `unwrap_braces("{hello}")` | `"hello"` |
| `unwrap_angles()` | Remove angle brackets | `unwrap_angles("<hello>")` | `"hello"` |
| `unwrap_quotes()` | Remove double quotes | `unwrap_quotes("\"hello\"")` | `"hello"` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── surround — wrap with arbitrary markers ───
println!("{:?}", Shift::string("hello").surround("<", ">").build()); // Output: "<hello>"

// ─── enclose — wrap left and right ───
println!("{:?}", Shift::string("hello").enclose("(", ")").build()); // Output: "(hello)"

// ─── quote — single quotes ───
println!("{:?}", Shift::string("hello").quote().build()); // Output: "'hello'"

// ─── double_quote — double quotes ───
println!("{:?}", Shift::string("hello").double_quote().build()); // Output: "\"hello\""

// ─── backtick — backticks ───
println!("{:?}", Shift::string("hello").backtick().build()); // Output: "`hello`"

// ─── wrap_in_brackets — square brackets ───
println!("{:?}", Shift::string("hello").wrap_in_brackets().build()); // Output: "[hello]"

// ─── wrap_in_parentheses — round parentheses ───
println!("{:?}", Shift::string("hello").wrap_in_parentheses().build()); // Output: "(hello)"

// ─── wrap_in_braces — curly braces ───
println!("{:?}", Shift::string("hello").wrap_in_braces().build()); // Output: "{hello}"

// ─── wrap_in_angles — angle brackets ───
println!("{:?}", Shift::string("hello").wrap_in_angles().build()); // Output: "<hello>"

// ─── strip_enclosure — remove left/right markers ───
println!("{:?}", Shift::string("<hello>").strip_enclosure("<", ">").build()); // Output: "hello"

// ─── unwrap_brackets — remove square brackets ───
println!("{:?}", Shift::string("[hello]").unwrap_brackets().build()); // Output: "hello"

// ─── unwrap_parentheses — remove round parentheses ───
println!("{:?}", Shift::string("(hello)").unwrap_parentheses().build()); // Output: "hello"

// ─── unwrap_braces — remove curly braces ───
println!("{:?}", Shift::string("{hello}").unwrap_braces().build()); // Output: "hello"

// ─── unwrap_angles — remove angle brackets ───
println!("{:?}", Shift::string("<hello>").unwrap_angles().build()); // Output: "hello"

// ─── unwrap_quotes — remove double quotes ───
println!("{:?}", Shift::string("\"hello\"").unwrap_quotes().build()); // Output: "hello"
```

---

## Shift::array — Array Manipulation

**What is it for?** `Shift::array(...)` wraps a `Vec<T>` into a `ShiftArray<T>` with ~155 methods for array operations: construct, statistics, frequency, set, search, position, random, and string lists. **No external dependencies.**

```rust
use shift::Shift;

let arr = Shift::array(vec![3, 1, 2, 2]);
let total = arr.sum();              // 10.0
let uniq = arr.unique();            // [3, 1, 2]
let rata = arr.mean();              // 2.0
```

Statistical methods accept `T: Copy + Into<f64>` (integers/floats), set operations need `Clone + PartialEq`, and some require `Ord`/`ToString`. Associated constructors such as `from_range` and `range_step` return a `Vec` (not a `ShiftArray`).

### A. Construct & Generate

**What is it for?** Creating new arrays — from a single element, repetition, closures, numeric ranges, or all zeros/ones. There are 24 methods. Important note: `from_range(start, end)` is **inclusive** of `end` (example: `from_range(1, 5)` produces `[1, 2, 3, 4, 5]`).

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `ShiftArray::from_single(item)` | Array with a single element | `from_single(7)` | `[7]` |
| `ShiftArray::from_repeat(item, n)` | Element repeated `n` times | `from_repeat(3, 4)` | `[3, 3, 3, 3]` |
| `ShiftArray::from_fn(n, f)` | Generate `n` elements from a closure | `from_fn(5, \|i\| i as i32 * 2)` | `[0, 2, 4, 6, 8]` |
| `ShiftArray::from_range(start, end)` | **Inclusive** number range `start`..=`end` | `from_range(1, 5)` | `[1, 2, 3, 4, 5]` |
| `ShiftArray::range_step(start, end, step)` | Range with `step` steps (end inclusive) | `range_step(0, 10, 3)` | `[0, 3, 6, 9]` |
| `ShiftArray::zeros(n)` | Array of `n` zeros | `zeros(3)` | `[0, 0, 0]` |
| `ShiftArray::ones(n)` | Array of `n` ones | `ones(3)` | `[1, 1, 1]` |
| `flatten()` | Flatten a `Vec<Vec<T>>` into a single array | `flatten([[1,2],[3],[4,5]])` | `[1, 2, 3, 4, 5]` |
| `zip_with(other)` | Pair up with another array | `zip_with([1,2,3], [4,5,6])` | `[(1, 4), (2, 5), (3, 6)]` |
| `repeat(n)` | Repeat the whole array `n` times | `repeat([1,2], 2)` | `[1, 2, 1, 2]` |
| `cycle(n)` | Same as `repeat` (array cycle) | `cycle([1,2], 2)` | `[1, 2, 1, 2]` |
| `chunk(size)` | Split into chunks of `size` (remainder at the end) | `chunk([1,2,3,4,5], 2)` | `[[1, 2], [3, 4], [5]]` |
| `windows(size)` | Sliding windows of `size` | `windows([1,2,3,4], 2)` | `[[1, 2], [2, 3], [3, 4]]` |
| `partition_by(pred)` | Split into two arrays: (matching pred, non-matching pred) | `partition_by([1,2,3,4,5], \|x\| x % 2 == 0)` | `([2, 4], [1, 3, 5])` |
| `take(n)` | Take the first `n` elements | `take([1,2,3,4,5], 2)` | `[1, 2]` |
| `skip(n)` | Drop the first `n` elements | `skip([1,2,3,4,5], 2)` | `[3, 4, 5]` |
| `take_last(n)` | Take the last `n` elements | `take_last([1,2,3,4,5], 2)` | `[4, 5]` |
| `skip_last(n)` | Drop the last `n` elements | `skip_last([1,2,3,4,5], 2)` | `[1, 2, 3]` |
| `resize_to(len, fill)` | Resize to `len`, fill the shortage with `fill` | `resize_to([1,2,3], 5, 0)` | `[1, 2, 3, 0, 0]` |
| `interleave(other)` | Interleave elements of two arrays | `interleave([1,3,5], [2,4,6])` | `[1, 2, 3, 4, 5, 6]` |
| `prepend(item)` | Add `item` at the very front | `prepend([2,3], 1)` | `[1, 2, 3]` |
| `append_item(item)` | Add `item` at the very back | `append_item([2,3], 4)` | `[2, 3, 4]` |
| `reversed()` | Reverse the order (copy) | `reversed([1,2,3,4])` | `[4, 3, 2, 1]` |
| `step_by(n)` | Take every `n`th element | `step_by([1,2,3,4], 2)` | `[1, 3]` |

**Complete code example (every method):**

```rust
use shift::{Shift, ShiftArray};

// ─── from_single — single-element array ───
println!("{:?}", ShiftArray::from_single(7)); // Output: [7]

// ─── from_repeat — repeated element ───
println!("{:?}", ShiftArray::from_repeat(3, 4)); // Output: [3, 3, 3, 3]

// ─── from_fn — generate from a closure ───
println!("{:?}", ShiftArray::from_fn(5, |i| i as i32 * 2)); // Output: [0, 2, 4, 6, 8]

// ─── from_range — inclusive range ───
println!("{:?}", ShiftArray::<i64>::from_range(1, 5)); // Output: [1, 2, 3, 4, 5]

// ─── range_step — range with steps ───
println!("{:?}", ShiftArray::<i64>::range_step(0, 10, 3)); // Output: [0, 3, 6, 9]

// ─── zeros — array of all zeros ───
println!("{:?}", ShiftArray::<i64>::zeros(3)); // Output: [0, 0, 0]

// ─── ones — array of all ones ───
println!("{:?}", ShiftArray::<i64>::ones(3)); // Output: [1, 1, 1]

// ─── flatten — flatten a nested array ───
println!("{:?}", Shift::array(vec![vec![1, 2], vec![3], vec![4, 5]]).flatten()); // Output: [1, 2, 3, 4, 5]

// ─── zip_with — pair up ───
println!("{:?}", Shift::array(vec![1, 2, 3]).zip_with(vec![4, 5, 6])); // Output: [(1, 4), (2, 5), (3, 6)]

// ─── repeat — repeat the whole array ───
println!("{:?}", Shift::array(vec![1, 2]).repeat(2)); // Output: [1, 2, 1, 2]

// ─── cycle — array cycle ───
println!("{:?}", Shift::array(vec![1, 2]).cycle(2)); // Output: [1, 2, 1, 2]

// ─── chunk — split into chunks ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).chunk(2)); // Output: [[1, 2], [3, 4], [5]]

// ─── windows — sliding windows ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).windows(2)); // Output: [[1, 2], [2, 3], [3, 4]]

// ─── partition_by — split into two by predicate ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).partition_by(|x| x % 2 == 0)); // Output: ([2, 4], [1, 3, 5])

// ─── take — take the first n ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).take(2)); // Output: [1, 2]

// ─── skip — drop the first n ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).skip(2)); // Output: [3, 4, 5]

// ─── take_last — take the last n ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).take_last(2)); // Output: [4, 5]

// ─── skip_last — drop the last n ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).skip_last(2)); // Output: [1, 2, 3]

// ─── resize_to — resize ───
println!("{:?}", Shift::array(vec![1, 2, 3]).resize_to(5, 0)); // Output: [1, 2, 3, 0, 0]

// ─── interleave — interleave two arrays ───
println!("{:?}", Shift::array(vec![1, 3, 5]).interleave(vec![2, 4, 6])); // Output: [1, 2, 3, 4, 5, 6]

// ─── prepend — add at the front ───
println!("{:?}", Shift::array(vec![2, 3]).prepend(1)); // Output: [1, 2, 3]

// ─── append_item — add at the back ───
println!("{:?}", Shift::array(vec![2, 3]).append_item(4)); // Output: [2, 3, 4]

// ─── reversed — reverse the order ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).reversed()); // Output: [4, 3, 2, 1]

// ─── step_by — take every nth element ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).step_by(2)); // Output: [1, 3]
```

### B. Statistics

**What is it for?** Computing descriptive statistics from numeric arrays: sum, mean, variance, standard deviation, percentiles, median, and distribution measures such as skewness and kurtosis. There are 29 methods, all for `T: Copy + Into<f64>`. The `variance`/`stddev` methods use the population; `sample_variance`/`sample_stddev` use the sample (n-1).

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `sum()` | Sum of all elements → `f64` | `sum([1,2,3,4])` | `10.0` |
| `product()` | Product of all elements → `f64` | `product([1,2,3,4])` | `24.0` |
| `mean()` | Arithmetic mean | `mean([1,2,3,4])` | `2.5` |
| `variance()` | Population variance | `variance([2,4,4,4,5,5,7,9])` | `4.0` |
| `sample_variance()` | Sample variance (n-1) | `sample_variance([2,4,4,4,5,5,7,9])` | `4.571428571428571` |
| `stddev()` | Population standard deviation | `stddev([2,4,4,4,5,5,7,9])` | `2.0` |
| `sample_stddev()` | Sample standard deviation | `sample_stddev([2,4,4,4,5,5,7,9])` | `2.138089935299395` |
| `geometric_mean()` | Geometric mean | `geometric_mean([1,4])` | `2.0` |
| `harmonic_mean()` | Harmonic mean | `harmonic_mean([1,4])` | `1.6` |
| `zscores()` | Z-score of every element | `zscores([1,2,3,4])` | `[-1.3416407864998738, -0.4472135954999579, 0.4472135954999579, 1.3416407864998738]` |
| `standardize()` | Standardization (same as z-scores) | `standardize([1,2,3,4])` | `[-1.3416407864998738, -0.4472135954999579, 0.4472135954999579, 1.3416407864998738]` |
| `normalize()` | Min-max scale to the 0.0–1.0 range | `normalize([1,2,3,4])` | `[0.0, 0.3333333333333333, 0.6666666666666666, 1.0]` |
| `abs_all()` | Absolute value of all elements | `abs_all([-2,3])` | `[2.0, 3.0]` |
| `squared_all()` | Square of all elements | `squared_all([-2,3])` | `[4.0, 9.0]` |
| `weighted_mean(weights)` | Weighted mean | `weighted_mean([10,20,30], [1,1,2])` | `22.5` |
| `zscore_of(value)` | Z-score of a single value against the data | `zscore_of([1,2,3,4], 2.5)` | `0.0` |
| `percentile(p)` | The `p` percentile value | `percentile([1,2,3,4], 50.0)` | `2.5` |
| `quartiles()` | Four quartile values | `quartiles([1,2,3,4])` | `[1.0, 1.5, 2.5, 3.5]` |
| `median()` | Middle value (average of the two middle values when even) | `median([1,2,3,4])` | `2.5` |
| `skewness()` | Distribution skewness measure | `skewness([1,1,2,2,3,3,4,4])` | `0.0` |
| `kurtosis()` | Distribution kurtosis measure | `kurtosis([1,1,2,2,3,3,4,4])` | `-0.40171428571428525` |
| `mad()` | Median absolute deviation | `mad([1,1,2,2,3,3,4,4])` | `1.0` |
| `min()` | Smallest value → `Option<T>` | `min([3,1,4,1,5])` | `Some(1)` |
| `max()` | Largest value → `Option<T>` | `max([3,1,4,1,5])` | `Some(5)` |
| `minmax()` | (min, max) → `Option<(T, T)>` | `minmax([3,1,4,1,5])` | `Some((1, 5))` |
| `clamp_all(lo, hi)` | Clamp all elements to the `lo`..`hi` range | `clamp_all([1,5,10,20], 5, 10)` | `[5, 5, 10, 10]` |
| `range()` | Difference max − min → `f64` | `range([1,2,3,10])` | `9.0` |
| `midrange()` | Average (min + max)/2 | `midrange([1,2,3,10])` | `5.5` |
| `mode()` | The most frequent value | `mode([1,2,2,3,3,3,4])` | `[3]` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── sum — sum of all elements ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).sum()); // Output: 10.0

// ─── product — product of all elements ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).product()); // Output: 24.0

// ─── mean — mean ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).mean()); // Output: 2.5

// ─── variance — population variance ───
println!("{:?}", Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]).variance()); // Output: 4.0

// ─── sample_variance — sample variance ───
println!("{:?}", Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]).sample_variance()); // Output: 4.571428571428571

// ─── stddev — population standard deviation ───
println!("{:?}", Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]).stddev()); // Output: 2.0

// ─── sample_stddev — sample standard deviation ───
println!("{:?}", Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]).sample_stddev()); // Output: 2.138089935299395

// ─── geometric_mean — geometric mean ───
println!("{:?}", Shift::array(vec![1, 4]).geometric_mean()); // Output: 2.0

// ─── harmonic_mean — harmonic mean ───
println!("{:?}", Shift::array(vec![1, 4]).harmonic_mean()); // Output: 1.6

// ─── zscores — z-score of every element ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).zscores()); // Output: [-1.3416407864998738, -0.4472135954999579, 0.4472135954999579, 1.3416407864998738]

// ─── standardize — standardization ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).standardize()); // Output: [-1.3416407864998738, -0.4472135954999579, 0.4472135954999579, 1.3416407864998738]

// ─── normalize — min-max scale ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).normalize()); // Output: [0.0, 0.3333333333333333, 0.6666666666666666, 1.0]

// ─── abs_all — absolute value ───
println!("{:?}", Shift::array(vec![-2, 3]).abs_all()); // Output: [2.0, 3.0]

// ─── squared_all — square all elements ───
println!("{:?}", Shift::array(vec![-2, 3]).squared_all()); // Output: [4.0, 9.0]

// ─── weighted_mean — weighted mean ───
println!("{:?}", Shift::array(vec![10, 20, 30]).weighted_mean(&[1.0, 1.0, 2.0])); // Output: 22.5

// ─── zscore_of — z-score of a single value ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).zscore_of(2.5)); // Output: 0.0

// ─── percentile — percentile value ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).percentile(50.0)); // Output: 2.5

// ─── quartiles — quartile values ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).quartiles()); // Output: [1.0, 1.5, 2.5, 3.5]

// ─── median — middle value ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).median()); // Output: 2.5

// ─── skewness — distribution skewness ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 3, 3, 4, 4]).skewness()); // Output: 0.0

// ─── kurtosis — distribution kurtosis ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 3, 3, 4, 4]).kurtosis()); // Output: -0.40171428571428525

// ─── mad — median absolute deviation ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 3, 3, 4, 4]).mad()); // Output: 1.0

// ─── min — smallest value ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).min()); // Output: Some(1)

// ─── max — largest value ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).max()); // Output: Some(5)

// ─── minmax — min and max values ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).minmax()); // Output: Some((1, 5))

// ─── clamp_all — clamp to a range ───
println!("{:?}", Shift::array(vec![1, 5, 10, 20]).clamp_all(5, 10)); // Output: [5, 5, 10, 10]

// ─── range — difference max - min ───
println!("{:?}", Shift::array(vec![1, 2, 3, 10]).range()); // Output: 9.0

// ─── midrange — average (min + max) / 2 ───
println!("{:?}", Shift::array(vec![1, 2, 3, 10]).midrange()); // Output: 5.5

// ─── mode — most frequent value ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 3, 3, 4]).mode()); // Output: [3]
```

### C. Frequency & Rank

**What is it for?** Analyzing the frequency of element occurrences, ranking by frequency, proportions, consecutive groups, and runs. There are 11 methods.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `frequencies()` | Pairs (item, occurrence count) in order of first appearance | `frequencies(["a","b","a","c","b","b"])` | `[("a", 2), ("b", 3), ("c", 1)]` |
| `frequency_of(item)` | Number of occurrences of a single item | `frequency_of([1,2,2,2,3], &2)` | `3` |
| `most_common(n)` | The `n` most frequent items + their counts | `most_common([1,2,2,3,3,3], 2)` | `[(3, 3), (2, 2)]` |
| `least_common(n)` | The `n` least frequent items + their counts | `least_common([1,2,2,3,3,3], 1)` | `[(1, 1)]` |
| `top_n(n)` | The `n` largest values (descending) | `top_n([1,2,2,3,3,3], 2)` | `[3, 2]` |
| `bottom_n(n)` | The `n` smallest values | `bottom_n([1,2,2,3,3,3], 1)` | `[1]` |
| `rank_by_frequency()` | Items sorted from most to least frequent | `rank_by_frequency([1,2,2,3])` | `[2, 1, 3]` |
| `distinct_count()` | Number of unique items | `distinct_count([1,1,2,3,3,3])` | `3` |
| `proportions()` | Pairs (item, proportion 0.0–1.0) | `proportions([1,1,2])` | `[(1, 0.6666666666666666), (2, 0.3333333333333333)]` |
| `groups()` | Groups of consecutive equal elements | `groups([1,1,2,2,2,3])` | `[[1, 1], [2, 2, 2], [3]]` |
| `runs()` | Pairs (item, consecutive run length) | `runs([1,1,2,2,2,3])` | `[(1, 2), (2, 3), (3, 1)]` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── frequencies — frequency of every item ───
println!("{:?}", Shift::array(vec!["a", "b", "a", "c", "b", "b"]).frequencies()); // Output: [("a", 2), ("b", 3), ("c", 1)]

// ─── frequency_of — frequency of a single item ───
println!("{:?}", Shift::array(vec![1, 2, 2, 2, 3]).frequency_of(&2)); // Output: 3

// ─── most_common — most frequent items ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).most_common(2)); // Output: [(3, 3), (2, 2)]

// ─── least_common — least frequent items ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).least_common(1)); // Output: [(1, 1)]

// ─── top_n — the n largest values ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).top_n(2)); // Output: [3, 2]

// ─── bottom_n — the n smallest values ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).bottom_n(1)); // Output: [1]

// ─── rank_by_frequency — sort by frequency ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3]).rank_by_frequency()); // Output: [2, 1, 3]

// ─── distinct_count — number of unique items ───
println!("{:?}", Shift::array(vec![1, 1, 2, 3, 3, 3]).distinct_count()); // Output: 3

// ─── proportions — proportion of every item ───
println!("{:?}", Shift::array(vec![1, 1, 2]).proportions()); // Output: [(1, 0.6666666666666666), (2, 0.3333333333333333)]

// ─── groups — consecutive groups ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 2, 3]).groups()); // Output: [[1, 1], [2, 2, 2], [3]]

// ─── runs — consecutive runs ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 2, 3]).runs()); // Output: [(1, 2), (2, 3), (3, 1)]
```

---

### D. Set Operations

**What is it for?** Set operations on arrays: unique, duplicates, union, intersection, difference, symmetric difference, and set relations. There are 18 methods, requiring `Clone + PartialEq + Eq`.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `unique()` | Unique items in order of first appearance | `unique([1,2,2,3,1,3])` | `[1, 2, 3]` |
| `dedup()` | Remove **consecutive** duplicates | `dedup([1,1,2,2,2,1])` | `[1, 2, 1]` |
| `duplicates()` | Items that appear more than once | `duplicates([1,2,2,3,3,3])` | `[2, 3]` |
| `unique_count()` | Number of unique items | `unique_count([1,1,2,3,3])` | `3` |
| `contains(item)` | Does the array contain `item`? | `contains([1,2,3], &2)` | `true` |
| `contains_any(items)` | Contains one of the items? | `contains_any([1,2,3], [8,3])` | `true` |
| `contains_all(items)` | Contains all the items? | `contains_all([1,2,3], [1,3])` | `true` |
| `contains_none(items)` | Contains none of the items? | `contains_none([1,2,3], [7,8])` | `true` |
| `union(other)` | Union of two arrays (unique) | `union([1,2,3], [3,4,5])` | `[1, 2, 3, 4, 5]` |
| `intersection(other)` | Intersection of two arrays | `intersection([1,2,3,4], [2,4,6])` | `[2, 4]` |
| `difference(other)` | Elements in this array not in `other` | `difference([1,2,3,4], [2,4])` | `[1, 3]` |
| `symmetric_difference(other)` | Elements present in only one of the arrays | `symmetric_difference([1,2,3], [3,4,5])` | `[1, 2, 4, 5]` |
| `xor(other)` | Same as `symmetric_difference` | `xor([1,2,3], [3,4,5])` | `[1, 2, 4, 5]` |
| `is_subset(other)` | All elements are in `other`? | `is_subset([1,2,3], [1,2,3,4])` | `true` |
| `is_superset(other)` | Is `other` a subset of this array? | `is_superset([1,2,3], [2])` | `true` |
| `is_disjoint(other)` | Has no element in common with `other`? | `is_disjoint([1,2], [3,4])` | `true` |
| `common_count(other)` | Number of elements present in both arrays (counting duplicates) | `common_count([1,2,2,3], [2,3,3,9])` | `2` |
| `missing(other)` | Elements in `other` not present in this array | `missing([1,2], [2,3,4])` | `[3, 4]` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── unique — unique items ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 1, 3]).unique()); // Output: [1, 2, 3]

// ─── dedup — remove consecutive duplicates ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 2, 1]).dedup()); // Output: [1, 2, 1]

// ─── duplicates — repeated items ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).duplicates()); // Output: [2, 3]

// ─── unique_count — number of unique items ───
println!("{:?}", Shift::array(vec![1, 1, 2, 3, 3]).unique_count()); // Output: 3

// ─── contains — check membership ───
println!("{:?}", Shift::array(vec![1, 2, 3]).contains(&2)); // Output: true

// ─── contains_any — contains one of ───
println!("{:?}", Shift::array(vec![1, 2, 3]).contains_any(&[8, 3])); // Output: true

// ─── contains_all — contains all ───
println!("{:?}", Shift::array(vec![1, 2, 3]).contains_all(&[1, 3])); // Output: true

// ─── contains_none — contains none ───
println!("{:?}", Shift::array(vec![1, 2, 3]).contains_none(&[7, 8])); // Output: true

// ─── union — union ───
println!("{:?}", Shift::array(vec![1, 2, 3]).union(&[3, 4, 5])); // Output: [1, 2, 3, 4, 5]

// ─── intersection — intersection ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).intersection(&[2, 4, 6])); // Output: [2, 4]

// ─── difference — difference ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).difference(&[2, 4])); // Output: [1, 3]

// ─── symmetric_difference — symmetric difference ───
println!("{:?}", Shift::array(vec![1, 2, 3]).symmetric_difference(&[3, 4, 5])); // Output: [1, 2, 4, 5]

// ─── xor — symmetric difference ───
println!("{:?}", Shift::array(vec![1, 2, 3]).xor(&[3, 4, 5])); // Output: [1, 2, 4, 5]

// ─── is_subset — subset ───
println!("{:?}", Shift::array(vec![1, 2, 3]).is_subset(&[1, 2, 3, 4])); // Output: true

// ─── is_superset — superset ───
println!("{:?}", Shift::array(vec![1, 2, 3]).is_superset(&[2])); // Output: true

// ─── is_disjoint — disjoint ───
println!("{:?}", Shift::array(vec![1, 2]).is_disjoint(&[3, 4])); // Output: true

// ─── common_count — number of common elements ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3]).common_count(&[2, 3, 3, 9])); // Output: 2

// ─── missing — elements in other not present ───
println!("{:?}", Shift::array(vec![1, 2]).missing(&[2, 3, 4])); // Output: [3, 4]
```

### E. Search & Sort

**What is it for?** Searching for an element or sub-array, checking predicates, and sorting. There are 21 methods. The `find_by`/`rfind_by` methods return the position of the element that matches the closure (not the element's value).

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `index_of(item)` | First position of `item` | `index_of([1,2,3,2], &2)` | `Some(1)` |
| `last_index_of(item)` | Last position of `item` | `last_index_of([1,2,3,2], &2)` | `Some(3)` |
| `positions_of(item)` | All positions of `item` | `positions_of(["a","b","a","c","a"], &"a")` | `[0, 2, 4]` |
| `count_of(item)` | Number of occurrences of `item` | `count_of(["a","b","a","c","a"], &"a")` | `3` |
| `find_any(items)` | Position of the first element present in the `items` list | `find_any([1,2,3,4], [8,3])` | `Some(2)` |
| `adjacent_find()` | Position of two consecutive equal elements | `adjacent_find([1,2,2,3])` | `Some(1)` |
| `is_palindrome()` | Is the array the same from both directions? | `is_palindrome([1,2,3,2,1])` | `true` |
| `is_subsequence(sub)` | Is `sub` a sub-array (not necessarily consecutive)? | `is_subsequence([1,2,3,4,5], [1,3,5])` | `true` |
| `index_of_subsequence(sub)` | First position of sub-array `sub` | `index_of_subsequence([1,2,3,4,1,2], [1,2])` | `Some(0)` |
| `count_equals(other)` | Number of positions with the same value as `other` | `count_equals([1,2,3,4], [1,9,3,9])` | `2` |
| `starts_with_slice(prefix)` | Does the array start with `prefix`? | `starts_with_slice([1,2,3,4], [1,2])` | `true` |
| `ends_with_slice(suffix)` | Does the array end with `suffix`? | `ends_with_slice([1,2,3,4], [3,4])` | `true` |
| `any(pred)` | Is there any element matching `pred`? | `any([1,3,5,7], \|x\| *x > 6)` | `true` |
| `all(pred)` | Do all elements match `pred`? | `all([1,3,5,7], \|x\| *x % 2 == 1)` | `true` |
| `none(pred)` | Does no element match `pred`? | `none([1,3,5,7], \|x\| *x == 2)` | `true` |
| `find_by(pred)` | Position of the first element matching `pred` | `find_by([1,3,5,7], \|x\| *x > 4)` | `Some(2)` |
| `rfind_by(pred)` | Position of the last element matching `pred` | `rfind_by([1,3,5,7], \|x\| *x > 4)` | `Some(3)` |
| `find_all_by(pred)` | All positions of the elements matching `pred` | `find_all_by([1,3,5,7], \|x\| *x > 4)` | `[2, 3]` |
| `sorted()` | Sort ascending (copy) | `sorted([3,1,2])` | `[1, 2, 3]` |
| `sorted_desc()` | Sort descending (copy) | `sorted_desc([3,1,2])` | `[3, 2, 1]` |
| `binary_search(item)` | Search `item` in a sorted array | `binary_search([1,3,5,7,9], &5)` | `Some(2)` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── index_of — first position ───
println!("{:?}", Shift::array(vec![1, 2, 3, 2]).index_of(&2)); // Output: Some(1)

// ─── last_index_of — last position ───
println!("{:?}", Shift::array(vec![1, 2, 3, 2]).last_index_of(&2)); // Output: Some(3)

// ─── positions_of — all positions ───
println!("{:?}", Shift::array(vec!["a", "b", "a", "c", "a"]).positions_of(&"a")); // Output: [0, 2, 4]

// ─── count_of — number of occurrences ───
println!("{:?}", Shift::array(vec!["a", "b", "a", "c", "a"]).count_of(&"a")); // Output: 3

// ─── find_any — position of one of the items ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).find_any(&[8, 3])); // Output: Some(2)

// ─── adjacent_find — consecutive duplicates ───
println!("{:?}", Shift::array(vec![1, 2, 2, 3]).adjacent_find()); // Output: Some(1)

// ─── is_palindrome — array palindrome ───
println!("{:?}", Shift::array(vec![1, 2, 3, 2, 1]).is_palindrome()); // Output: true

// ─── is_subsequence — check sub-array ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).is_subsequence(&[1, 3, 5])); // Output: true

// ─── index_of_subsequence — sub-array position ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 1, 2]).index_of_subsequence(&[1, 2])); // Output: Some(0)

// ─── count_equals — positions with equal values ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).count_equals(&[1, 9, 3, 9])); // Output: 2

// ─── starts_with_slice — starts with a sub-array ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).starts_with_slice(&[1, 2])); // Output: true

// ─── ends_with_slice — ends with a sub-array ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4]).ends_with_slice(&[3, 4])); // Output: true

// ─── any — any element matches the predicate ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7]).any(|x| *x > 6)); // Output: true

// ─── all — all elements match the predicate ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7]).all(|x| *x % 2 == 1)); // Output: true

// ─── none — no element matches the predicate ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7]).none(|x| *x == 2)); // Output: true

// ─── find_by — first position matching the predicate ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7]).find_by(|x| *x > 4)); // Output: Some(2)

// ─── rfind_by — last position matching the predicate ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7]).rfind_by(|x| *x > 4)); // Output: Some(3)

// ─── find_all_by — all positions matching the predicate ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7]).find_all_by(|x| *x > 4)); // Output: [2, 3]

// ─── sorted — sort ascending ───
println!("{:?}", Shift::array(vec![3, 1, 2]).sorted()); // Output: [1, 2, 3]

// ─── sorted_desc — sort descending ───
println!("{:?}", Shift::array(vec![3, 1, 2]).sorted_desc()); // Output: [3, 2, 1]

// ─── binary_search — search in a sorted array ───
println!("{:?}", Shift::array(vec![1, 3, 5, 7, 9]).binary_search(&5)); // Output: Some(2)
```

### F. Position & Index

**What is it for?** Finding the position of min/max values, the position of the nth occurrence, the index ranges of each run, up to the position of the element closest/farthest from a value. There are 10 methods. These methods return **positions** (indices), not values.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `nth_index(item, n)` | Position of the `n`th occurrence of `item` (0-indexed) | `nth_index(["x","y","x","y","x"], &"x", 1)` | `Some(2)` |
| `index_ranges()` | Pairs `(start_position, length)` for each consecutive run | `index_ranges([1,1,2,2,2,3])` | `[(0, 2), (2, 3), (5, 1)]` |
| `position_min()` | Position of the smallest value (first one) | `position_min([3,1,4,1,5])` | `Some(1)` |
| `position_max()` | Position of the largest value | `position_max([3,1,4,1,5])` | `Some(4)` |
| `position_minmax()` | Positions of the smallest and largest values | `position_minmax([3,1,4,1,5])` | `Some((1, 4))` |
| `positions_of_min()` | All positions of the smallest value | `positions_of_min([2,1,3,1])` | `[1, 3]` |
| `positions_of_max()` | All positions of the largest value | `positions_of_max([2,1,3,1])` | `[2]` |
| `extremes()` | Tuple `(min, max, pos_min, pos_max)` | `extremes([3,1,4,1,5])` | `Some((1, 5, 1, 4))` |
| `position_nearest(target)` | Position of the element closest to `target` | `position_nearest([10,20,30,40], 25.0)` | `Some(1)` |
| `position_farthest(target)` | Position of the element farthest from `target` | `position_farthest([10,20,30,40], 25.0)` | `Some(3)` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── nth_index — position of the nth occurrence ───
println!("{:?}", Shift::array(vec!["x", "y", "x", "y", "x"]).nth_index(&"x", 1)); // Output: Some(2)

// ─── index_ranges — index ranges of each run ───
println!("{:?}", Shift::array(vec![1, 1, 2, 2, 2, 3]).index_ranges()); // Output: [(0, 2), (2, 3), (5, 1)]

// ─── position_min — position of the smallest value ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).position_min()); // Output: Some(1)

// ─── position_max — position of the largest value ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).position_max()); // Output: Some(4)

// ─── position_minmax — positions of min and max ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).position_minmax()); // Output: Some((1, 4))

// ─── positions_of_min — all positions of the smallest value ───
println!("{:?}", Shift::array(vec![2, 1, 3, 1]).positions_of_min()); // Output: [1, 3]

// ─── positions_of_max — all positions of the largest value ───
println!("{:?}", Shift::array(vec![2, 1, 3, 1]).positions_of_max()); // Output: [2]

// ─── extremes — min, max, and their positions ───
println!("{:?}", Shift::array(vec![3, 1, 4, 1, 5]).extremes()); // Output: Some((1, 5, 1, 4))

// ─── position_nearest — position of the closest element ───
println!("{:?}", Shift::array(vec![10, 20, 30, 40]).position_nearest(25.0)); // Output: Some(1)

// ─── position_farthest — position of the farthest element ───
println!("{:?}", Shift::array(vec![10, 20, 30, 40]).position_farthest(25.0)); // Output: Some(3)
```

---

### G. Random Sampling

**What is it for?** Taking random elements, shuffling the order, up to weighted sampling. There are 13 methods. **All outputs are random** — the values below are an example from one run and may differ every time you run it.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `random_index()` | A valid random index | `random_index([1,2,3,4,5])` | `Some(1)` (acak) |
| `pick()` | One random element | `pick([1,2,3,4,5])` | `Some(2)` (acak) |
| `pick_n(n)` | `n` random elements with repetition | `pick_n([1,2,3], 5)` | `[3, 1, 1, 3, 3]` (acak) |
| `sample(n)` | `n` random elements without repetition | `sample([1,2,3,4,5], 3)` | `[2, 4, 1]` (acak) |
| `sample_reservoir(n)` | `n` random elements (reservoir algorithm) | `sample_reservoir([1,2,3,4,5], 3)` | `[1, 2, 3]` (acak) |
| `shuffle()` | A copy of the array with shuffled order | `shuffle([1,2,3,4,5])` | `[4, 5, 3, 1, 2]` (acak) |
| `random_permutation()` | Random permutation of the elements | `random_permutation([1,2,3,4,5])` | `[1, 5, 4, 3, 2]` (acak) |
| `random_subset(n)` | Random subset with `n` elements | `random_subset([1,2,3,4,5], 3)` | `[3, 1, 2]` (acak) |
| `random_chunk(n)` | A consecutive chunk with `n` random elements | `random_chunk([1,2,3,4,5], 2)` | `[2, 3]` (acak) |
| `rotate_random()` | Rotate the array to a random position | `rotate_random([1,2,3,4,5])` | `[1, 2, 3, 4, 5]` (acak) |
| `weighted_pick(weights)` | One weighted random element | `weighted_pick(["low","high"], [1.0, 99.0])` | `Some("high")` (acak) |
| `weighted_sample(weights, n)` | `n` weighted random elements (with repetition) | `weighted_sample(["low","high"], [1.0, 99.0], 3)` | `["high", "high", "high"]` (acak) |
| `shuffle_in_place()` | Shuffle the array directly (in-place, needs `let mut`) | `shuffle_in_place([1,2,3,4,5])` | `[4, 1, 3, 2, 5]` (acak) |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── random_index — random index ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).random_index()); // Output: Some(1) // RANDOM

// ─── pick — one random element ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).pick()); // Output: Some(2) // RANDOM

// ─── pick_n — n random elements with repetition ───
println!("{:?}", Shift::array(vec![1, 2, 3]).pick_n(5)); // Output: [3, 1, 1, 3, 3] // RANDOM

// ─── sample — n random elements without repetition ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).sample(3)); // Output: [2, 4, 1] // RANDOM

// ─── sample_reservoir — n random elements (reservoir) ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).sample_reservoir(3)); // Output: [1, 2, 3] // RANDOM

// ─── shuffle — copy with shuffled order ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).shuffle()); // Output: [4, 5, 3, 1, 2] // RANDOM

// ─── random_permutation — random permutation ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).random_permutation()); // Output: [1, 5, 4, 3, 2] // RANDOM

// ─── random_subset — random subset ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).random_subset(3)); // Output: [3, 1, 2] // RANDOM

// ─── random_chunk — random chunk ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).random_chunk(2)); // Output: [2, 3] // RANDOM

// ─── rotate_random — rotate to a random position ───
println!("{:?}", Shift::array(vec![1, 2, 3, 4, 5]).rotate_random()); // Output: [1, 2, 3, 4, 5] // RANDOM

// ─── weighted_pick — one weighted element ───
println!("{:?}", Shift::array(vec!["low", "high"]).weighted_pick(&[1.0, 99.0])); // Output: Some("high") // RANDOM

// ─── weighted_sample — n weighted elements ───
println!("{:?}", Shift::array(vec!["low", "high"]).weighted_sample(&[1.0, 99.0], 3)); // Output: ["high", "high", "high"] // RANDOM

// ─── shuffle_in_place — shuffle in-place ───
let mut arr = Shift::array(vec![1, 2, 3, 4, 5]);
arr.shuffle_in_place();
println!("{:?}", arr.as_slice()); // Output: [4, 1, 3, 2, 5] // RANDOM
```

### H. String List

**What is it for?** Combining elements into a single string (join/csv/tsv), creating lists (bullet/numbered), and processing string arrays: transforming every element, substring search, up to length statistics. There are 29 methods. Methods that need `String` typed elements (`&[String]`) use a `String` array example so they match `ToString`.

| Method | Detailed Description | Example | Output |
|--------|----------------------|---------|--------|
| `join(sep)` | Join all elements with the separator `sep` | `join([1,2,3], "-")` | `"1-2-3"` |
| `concat()` | Join all elements without a separator | `concat([1,2,3])` | `"123"` |
| `csv()` | Join with commas, no spaces | `csv([1,2,3])` | `"1,2,3"` |
| `tsv()` | Join with tabs | `tsv([1,2,3])` | `"1\t2\t3"` |
| `lines()` | Join with newlines | `lines(["a","b"])` | `"a\nb"` |
| `comma_separated()` | Join with ", " (comma + space) | `comma_separated([1,2,3])` | `"1, 2, 3"` |
| `pipe()` | Join with `\|` | `pipe([1,2,3])` | `"1\|2\|3"` |
| `bullet_list()` | Bullet list "- " | `bullet_list(["x","y"])` | `"- x\n- y"` |
| `numbered_list()` | Numbered list "1. " | `numbered_list(["x","y"])` | `"1. x\n2. y"` |
| `prefix_all(pre)` | Add a prefix to all elements | `prefix_all(["a","b"], ">")` | `[">a", ">b"]` |
| `suffix_all(suf)` | Add a suffix to all elements | `suffix_all(["a","b"], "!")` | `["a!", "b!"]` |
| `wrap_all(l, r)` | Wrap all elements with `l` and `r` | `wrap_all(["a","b"], "(", ")")` | `["(a)", "(b)"]` |
| `upper_all()` | Uppercase all elements | `upper_all(["aB","Cd"])` | `["AB", "CD"]` |
| `lower_all()` | Lowercase all elements | `lower_all(["aB","Cd"])` | `["ab", "cd"]` |
| `trim_all()` | Trim all elements | `trim_all([" hi "," yo "])` | `["hi", "yo"]` |
| `strip_all(chars)` | Strip `chars` from the ends of all elements | `strip_all(["a-b","b-c"], "-")` | `["ab", "bc"]` |
| `replace_all(from, to)` | Replace `from` with `to` in all elements | `replace_all(["a-b","b-c"], "b", "X")` | `["a-X", "X-c"]` |
| `longest()` | The longest element | `longest(["tiny","longer"])` | `Some("longer")` |
| `shortest()` | The shortest element | `shortest(["tiny","longer"])` | `Some("tiny")` |
| `total_len()` | Total length of all elements | `total_len(["tiny","longer"])` | `10` |
| `average_len()` | Average element length | `average_len(["tiny","longer"])` | `5.0` |
| `sort_by_len()` | Sort by length | `sort_by_len(["bb","a","ccc"])` | `["a", "bb", "ccc"]` |
| `sort_alpha()` | Sort alphabetically | `sort_alpha(["bb","a","ccc"])` | `["a", "bb", "ccc"]` |
| `contains_substr(sub)` | Elements containing the substring `sub` | `contains_substr(["hello","help","world"], "hel")` | `["hello", "help"]` |
| `starts_with_all(pre)` | Elements starting with `pre` | `starts_with_all(["hello","help","world"], "he")` | `["hello", "help"]` |
| `ends_with_all(suf)` | Elements ending with `suf` | `ends_with_all(["hello","help","world"], "ld")` | `["world"]` |
| `sentence_case_all()` | Sentence case all elements | `sentence_case_all(["aB","Cd"])` | `["Ab", "Cd"]` |
| `numbered()` | Numbered list (alias of `numbered_list`) | `numbered(["x","y"])` | `["1. x", "2. y"]` |
| `join_pairs(other, sep)` | Pair up elements with another array | `join_pairs(["a","b"], ["1","2"], "=")` | `["a=1", "b=2"]` |

**Complete code example (every method):**

```rust
use shift::Shift;

// ─── join — join with a separator ───
println!("{:?}", Shift::array(vec![1, 2, 3]).join("-")); // Output: "1-2-3"

// ─── concat — join without a separator ───
println!("{:?}", Shift::array(vec![1, 2, 3]).concat()); // Output: "123"

// ─── csv — join with commas ───
println!("{:?}", Shift::array(vec![1, 2, 3]).csv()); // Output: "1,2,3"

// ─── tsv — join with tabs ───
println!("{:?}", Shift::array(vec![1, 2, 3]).tsv()); // Output: "1\t2\t3"

// ─── lines — join with newlines ───
println!("{:?}", Shift::array(vec!["a", "b"]).lines()); // Output: "a\nb"

// ─── comma_separated — join with comma + space ───
println!("{:?}", Shift::array(vec![1, 2, 3]).comma_separated()); // Output: "1, 2, 3"

// ─── pipe — join with a pipe ───
println!("{:?}", Shift::array(vec![1, 2, 3]).pipe()); // Output: "1|2|3"

// ─── bullet_list — bullet list ───
println!("{:?}", Shift::array(vec![String::from("x"), String::from("y")]).bullet_list()); // Output: "- x\n- y"

// ─── numbered_list — numbered list ───
println!("{:?}", Shift::array(vec![String::from("x"), String::from("y")]).numbered_list()); // Output: "1. x\n2. y"

// ─── prefix_all — add a prefix to all elements ───
println!("{:?}", Shift::array(vec![String::from("a"), String::from("b")]).prefix_all(">")); // Output: [">a", ">b"]

// ─── suffix_all — add a suffix to all elements ───
println!("{:?}", Shift::array(vec![String::from("a"), String::from("b")]).suffix_all("!")); // Output: ["a!", "b!"]

// ─── wrap_all — wrap all elements ───
println!("{:?}", Shift::array(vec![String::from("a"), String::from("b")]).wrap_all("(", ")")); // Output: ["(a)", "(b)"]

// ─── upper_all — uppercase all elements ───
println!("{:?}", Shift::array(vec![String::from("aB"), String::from("Cd")]).upper_all()); // Output: ["AB", "CD"]

// ─── lower_all — lowercase all elements ───
println!("{:?}", Shift::array(vec![String::from("aB"), String::from("Cd")]).lower_all()); // Output: ["ab", "cd"]

// ─── trim_all — trim all elements ───
println!("{:?}", Shift::array(vec![String::from(" hi "), String::from(" yo ")]).trim_all()); // Output: ["hi", "yo"]

// ─── strip_all — strip characters from the ends of all elements ───
println!("{:?}", Shift::array(vec![String::from("a-b"), String::from("b-c")]).strip_all("-")); // Output: ["ab", "bc"]

// ─── replace_all — replace in all elements ───
println!("{:?}", Shift::array(vec![String::from("a-b"), String::from("b-c")]).replace_all("b", "X")); // Output: ["a-X", "X-c"]

// ─── longest — the longest element ───
println!("{:?}", Shift::array(vec![String::from("tiny"), String::from("longer")]).longest()); // Output: Some("longer")

// ─── shortest — the shortest element ───
println!("{:?}", Shift::array(vec![String::from("tiny"), String::from("longer")]).shortest()); // Output: Some("tiny")

// ─── total_len — total length of all elements ───
println!("{:?}", Shift::array(vec![String::from("tiny"), String::from("longer")]).total_len()); // Output: 10

// ─── average_len — average element length ───
println!("{:?}", Shift::array(vec![String::from("tiny"), String::from("longer")]).average_len()); // Output: 5.0

// ─── sort_by_len — sort by length ───
println!("{:?}", Shift::array(vec![String::from("bb"), String::from("a"), String::from("ccc")]).sort_by_len()); // Output: ["a", "bb", "ccc"]

// ─── sort_alpha — sort alphabetically ───
println!("{:?}", Shift::array(vec![String::from("bb"), String::from("a"), String::from("ccc")]).sort_alpha()); // Output: ["a", "bb", "ccc"]

// ─── contains_substr — elements containing the substring ───
println!("{:?}", Shift::array(vec![String::from("hello"), String::from("help"), String::from("world")]).contains_substr("hel")); // Output: ["hello", "help"]

// ─── starts_with_all — elements starting with the prefix ───
println!("{:?}", Shift::array(vec![String::from("hello"), String::from("help"), String::from("world")]).starts_with_all("he")); // Output: ["hello", "help"]

// ─── ends_with_all — elements ending with the suffix ───
println!("{:?}", Shift::array(vec![String::from("hello"), String::from("help"), String::from("world")]).ends_with_all("ld")); // Output: ["world"]

// ─── sentence_case_all — sentence case all elements ───
println!("{:?}", Shift::array(vec![String::from("aB"), String::from("Cd")]).sentence_case_all()); // Output: ["Ab", "Cd"]

// ─── numbered — numbered list ───
println!("{:?}", Shift::array(vec![String::from("x"), String::from("y")]).numbered()); // Output: ["1. x", "2. y"]

// ─── join_pairs — pair up elements ───
println!("{:?}", Shift::array(vec![String::from("a"), String::from("b")]).join_pairs(&Shift::array(vec![String::from("1"), String::from("2")]), "=")); // Output: ["a=1", "b=2"]
```

---

## Feature Flags

| Flag | Description | Affected Methods |
|------|-------------|------------------|
| `regex` | Enables regex-based search/replace methods (requires the `regex` dependency) | `find_pattern`, `find_all_pattern`, `capture_groups`, `replace_pattern`, `replace_all_pattern`, `matches_pattern` |

Without the `regex` flag, those methods are **not available** and any code calling them will not compile. Enable it with:

```toml
[dependencies]
shift = { version = "0.1", features = ["regex"] }
```

---

## Tips & Tricks

1. **Always end a builder with `.build()`** — `Shift::string(...)` returns a `ShiftString`; non-terminal methods such as `to_uppercase` return a `ShiftString` again, so a method chain must end with `.build()` to get a `Cow<str>`. Terminal methods (e.g. `count`, `find`, `levenshtein`, `is_*`) return their value directly.
2. **`from_range(start, end)` is inclusive on both ends** — `ShiftArray::<i64>::from_range(1, 5)` produces `[1, 2, 3, 4, 5]`. This differs from a regular Rust range (`1..5`).
3. **Distinguish `nth_index` vs `nth_index_of`** — on strings, `nth_index_of(pattern, n)` is 1-indexed (1st, 2nd, ... occurrence); on arrays, `nth_index(item, n)` is 0-indexed.
4. **`split_groups()` vs `split_words()`** — both split on spaces; use the one consistent with your code.
5. **Random output cannot be expected to match** — methods in the *Random* category (string & array) produce random values; do not use their output as a rigid test benchmark.
6. **Regex needs the `regex` feature** — all regex methods (Find, Replace, Matching) are only active when the `regex` feature is enabled in `Cargo.toml`.
7. **Methods without duplicates** — some methods have aliases: `xor` = `symmetric_difference`, `numbered` = `numbered_list`, `standardize` = `zscores`. Pick whichever is easiest to read in your code.
8. **Integer vs float expectations** — array statistical methods return `f64` (e.g. `sum` → `10.0`), while position/search methods return `Option<usize>`. Watch the types when writing code.
9. **`replace_between_all` does not close delimiters** — its output keeps the leftover opening delimiter (`"hello [X [X world"`). If you need a "clean" result, process the result again.
10. **Use `let mut` for in-place operations** — `shuffle_in_place()` (array) requires a `mut` variable; `shuffle()` returns a copy.

---

## Quick Reference

| Category | Available Methods | Count |
|----------|-------------------|-------|
| Core | `Shift::string`, `Shift::array`, `as_str`, `build`, `new`, `into_vec`, `as_slice`, `len`, `is_empty`, `iter` | 10 |
| Case | `to_uppercase`, `to_lowercase`, `capitalize`, `decapitalize`, `to_title_case`, `to_sentence_case`, `to_alternating_case`, `to_inverse_case`, `to_camel_case`, `to_snake_case`, `to_kebab_case`, `to_train_case`, `to_constant_case`, `to_pascal_case`, `to_dot_case`, `to_path_case` | 16 |
| Replace | `replace`, `replace_nth`, `replace_from_end`, `replace_from_start`, `replace_group`, `replace_group_range`, `replace_between`, `replace_between_all`, `replace_pattern`, `replace_all_before`, `replace_all_after`, `replace_whitespace`, `expand_tabs`, `replace_newlines`, `remove_pattern`, `replace_range`, `replace_char_at`, `replace_digits`, `replace_letters`, `replace_all_pattern` | 20 |
| Trim | `trim`, `trim_start`, `trim_end`, `trim_chars`, `trim_start_chars`, `trim_end_chars`, `trim_matches`, `strip_prefix`, `strip_suffix`, `ensure_prefix`, `ensure_suffix`, `replace_prefix`, `replace_suffix` | 13 |
| Padding | `pad_left`, `pad_right`, `pad_center`, `pad_zero` | 4 |
| Split | `split`, `split_n`, `split_groups`, `lines`, `chars`, `split_sentences`, `split_paragraphs`, `split_camelcase`, `split_inclusive`, `rsplit`, `rsplit_n`, `split_once`, `rsplit_once`, `split_words` | 14 |
| Index | `index_of`, `last_index_of`, `nth_index_of`, `word_index`, `contains`, `starts_with`, `ends_with`, `positions_of`, `ranges_of`, `match_indices` | 10 |
| Find | `find`, `find_all`, `find_nth`, `find_from_end`, `find_between`, `find_pattern`, `find_all_pattern`, `capture_groups` | 8 |
| Matching | `matches_any`, `matches_all`, `match_word`, `match_any_word`, `matches_glob`, `matches_wildcard`, `matches_none`, `matches_exact`, `matches_all_words`, `matches_any_prefix`, `matches_pattern` | 11 |
| Count | `count`, `count_words`, `count_lines`, `count_chars`, `count_bytes`, `len`, `is_empty`, `count_vowels`, `count_consonants`, `count_sentences`, `count_paragraphs`, `count_tabs`, `count_spaces`, `count_newlines`, `count_uppercase`, `count_lowercase`, `count_digits`, `count_letters`, `count_special` | 19 |
| Transform | `reverse`, `repeat`, `insert`, `remove`, `truncate`, `chop`, `extract`, `collapse_spaces`, `remove_whitespace`, `sort_chars`, `unique_chars`, `ellipsis`, `remove_non_alphanumeric`, `remove_non_numeric`, `replace_non_alphanumeric`, `shuffle`, `take`, `take_last`, `drop`, `drop_last`, `fill`, `set_char_at`, `splice` | 23 |
| Extract | `before`, `after`, `before_last`, `after_last`, `between`, `nth_between`, `partition`, `rpartition`, `extract_numbers`, `extract_unique`, `extract_emails`, `extract_urls`, `extract_hashtags`, `extract_mentions`, `extract_quoted`, `grab` | 16 |
| Validate | `is_alpha`, `is_numeric`, `is_alphanumeric`, `is_uppercase`, `is_lowercase`, `is_whitespace`, `is_palindrome`, `has_upper`, `has_lower`, `has_digit`, `has_whitespace`, `has_special`, `is_ascii`, `is_title_case`, `is_sentence`, `is_hex`, `is_email`, `is_url`, `is_json`, `is_base64`, `has_tabs`, `has_newlines` | 22 |
| Escape | `url_encode`, `url_decode`, `html_escape`, `html_unescape`, `escape_debug`, `escape_default`, `escape_unicode`, `escape_json`, `escape_single_quotes`, `escape_double_quotes`, `escape_control`, `escape_all`, `unescape_all` | 13 |
| Mask | `mask_all`, `mask_from`, `mask_keep_start`, `mask_keep_end`, `mask_keep_both`, `mask_email`, `mask_phone` | 7 |
| Similarity | `levenshtein`, `hamming`, `damerau_levenshtein`, `jaro`, `jaro_winkler`, `sorensen_dice`, `cosine_similarity`, `jaccard`, `overlap`, `tversky`, `longest_common_prefix`, `longest_common_suffix`, `similar_words`, `similarity`, `normalized_similarity`, `contains_any`, `contains_all` | 17 |
| Wrap | `word_wrap`, `indent`, `dedent`, `align_left`, `align_right`, `align_center` | 6 |
| Path | `extension`, `basename`, `dirname`, `normalize_path`, `to_unix_path`, `to_windows_path` | 6 |
| Random | `random_alpha`, `random_alphanumeric`, `random_numeric`, `random_hex`, `random_upper`, `random_lower`, `random_special`, `random_chars` | 8 |
| Encode | `to_hex`, `from_hex`, `rot13`, `rot47`, `to_binary`, `from_binary`, `to_morse`, `from_morse` | 8 |
| Format | `comma_separated`, `to_currency`, `to_percentage`, `pluralize`, `truncate_words`, `wrap_each`, `prepend_each_line`, `append_each_line`, `to_spaced`, `to_delimited`, `indent_lines`, `add_line_numbers` | 12 |
| Surround | `surround`, `enclose`, `quote`, `double_quote`, `backtick`, `wrap_in_brackets`, `wrap_in_parentheses`, `wrap_in_braces`, `wrap_in_angles`, `strip_enclosure`, `unwrap_brackets`, `unwrap_parentheses`, `unwrap_braces`, `unwrap_angles`, `unwrap_quotes` | 15 |
| **String** | **All string categories above** | **~281** |
| Array: Construct | `from_single`, `from_repeat`, `from_fn`, `from_range`, `range_step`, `zeros`, `ones`, `flatten`, `zip_with`, `repeat`, `cycle`, `chunk`, `windows`, `partition_by`, `take`, `skip`, `take_last`, `skip_last`, `resize_to`, `interleave`, `prepend`, `append_item`, `reversed`, `step_by` | 24 |
| Array: Statistics | `sum`, `product`, `mean`, `variance`, `sample_variance`, `stddev`, `sample_stddev`, `geometric_mean`, `harmonic_mean`, `zscores`, `standardize`, `normalize`, `abs_all`, `squared_all`, `weighted_mean`, `zscore_of`, `percentile`, `quartiles`, `median`, `skewness`, `kurtosis`, `mad`, `min`, `max`, `minmax`, `clamp_all`, `range`, `midrange`, `mode` | 29 |
| Array: Frequency | `frequencies`, `frequency_of`, `most_common`, `least_common`, `top_n`, `bottom_n`, `rank_by_frequency`, `distinct_count`, `proportions`, `groups`, `runs` | 11 |
| Array: Set | `unique`, `dedup`, `duplicates`, `unique_count`, `contains`, `contains_any`, `contains_all`, `contains_none`, `union`, `intersection`, `difference`, `symmetric_difference`, `xor`, `is_subset`, `is_superset`, `is_disjoint`, `common_count`, `missing` | 18 |
| Array: Search | `index_of`, `last_index_of`, `positions_of`, `count_of`, `find_any`, `adjacent_find`, `is_palindrome`, `is_subsequence`, `index_of_subsequence`, `count_equals`, `starts_with_slice`, `ends_with_slice`, `any`, `all`, `none`, `find_by`, `rfind_by`, `find_all_by`, `sorted`, `sorted_desc`, `binary_search` | 21 |
| Array: Position | `nth_index`, `index_ranges`, `position_min`, `position_max`, `position_minmax`, `positions_of_min`, `positions_of_max`, `extremes`, `position_nearest`, `position_farthest` | 10 |
| Array: Random | `random_index`, `pick`, `pick_n`, `sample`, `sample_reservoir`, `shuffle`, `random_permutation`, `random_subset`, `random_chunk`, `rotate_random`, `weighted_pick`, `weighted_sample`, `shuffle_in_place` | 13 |
| Array: String List | `join`, `concat`, `csv`, `tsv`, `lines`, `comma_separated`, `pipe`, `bullet_list`, `numbered_list`, `prefix_all`, `suffix_all`, `wrap_all`, `upper_all`, `lower_all`, `trim_all`, `strip_all`, `replace_all`, `longest`, `shortest`, `total_len`, `average_len`, `sort_by_len`, `sort_alpha`, `contains_substr`, `starts_with_all`, `ends_with_all`, `sentence_case_all`, `numbered`, `join_pairs` | 29 |
| **Array** | **All array categories above** | **~155** |
| **Total (String + Array)** | **All methods** | **~436** |
