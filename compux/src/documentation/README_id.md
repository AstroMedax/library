# compux

> **Versi:** 0.1.0 | **Edition:** Rust 2024 | **Tests:** 85 pass

Library informasi hardware + proses management cross-platform untuk Rust. CPU, memory, disk, network, GPU, sensor, baterai, kill process — semua dalam satu crate.

---

## Apa Itu `compux`?

`compux` memungkinkan developer **membaca informasi hardware** dan **mengelola proses** dari sistem operasi tanpa perlu tahu detail platform. Satu API, otomatis pilih backend yang benar untuk Windows, Linux, atau macOS.

### Analogi

```
Bayangkan compux adalah mekanik mobil yang bisa kerja di semua merek:

1. Kamu tanya: "Berapa suhu mesin?"
   → Dia langsung cek dashboard, tidak peduli Toyota atau Honda

2. Kamu tanya: "Berapa RAM terpakai?"
   → Dia baca dari sistem yang tepat untuk mobil itu

3. Kamu tanya: "Matikan proses A"
   → Dia cek dulu apakah proses itu aman untuk dimatikan

4. Kalau fitur tidak tersedia (misal: mobil listrik tanpa baterai bensin)
   → Dia bilang "tidak tersedia", bukan crash
```

---

## Fitur (11 Module)

| # | Module | Deskripsi | Backend |
|---|--------|-----------|---------|
| 1 | **cpu** | Model, vendor, cores, frekuensi, usage | sysinfo |
| 2 | **memory** | Total, used, free, available, swap | sysinfo |
| 3 | **disk** | Daftar disk, total, used, free, filesystem | sysinfo |
| 4 | **network** | Interface, MAC, IP, rx/tx bytes/packets | sysinfo |
| 5 | **process** | List proses, detail PID, top CPU/memory | sysinfo |
| 6 | **battery** | Level, state, voltage, manufacturer | **Linux:** sysfs, **Windows:** WMI |
| 7 | **gpu** | Nama, vendor, memory, driver | **Linux:** sysfs, **Windows:** WMI |
| 8 | **sensor** | Suhu, fan speed, voltage | **Linux:** sysfs, **Windows:** WMI |
| 9 | **os** | Nama, versi, kernel, hostname, distribusi | sysinfo |
| 10 | **system** | Uptime, boot time, locale, users | sysinfo |
| 11 | **kill** | Kill proses aman (protect system process) | **Unix:** libc, **Windows:** Win32 API |

---

## Platform Support

| Module | Windows | Linux | macOS |
|--------|---------|-------|-------|
| cpu | sysinfo | sysinfo | sysinfo |
| memory | sysinfo | sysinfo | sysinfo |
| disk | sysinfo | sysinfo | sysinfo |
| network | sysinfo | sysinfo | sysinfo |
| process | sysinfo | sysinfo | sysinfo |
| battery | WMI | sysfs `/sys/class/power_supply/` | — |
| gpu | WMI `Win32_VideoController` | sysfs `/sys/class/drm/` | — |
| sensor | WMI `MSAcpi_ThermalZoneTemperature` | sysfs `/sys/class/thermal` + `/sys/class/hwmon` | — |
| os | sysinfo + registry | sysinfo + `/etc/os-release` | sysinfo |
| system | sysinfo | sysinfo | sysinfo |
| kill | Win32 `TerminateProcess` | `libc::kill(SIGTERM/SIGKILL)` | `libc::kill(SIGTERM/SIGKILL)` |

---

## Arsitektur

### Struktur

```
compux/
  ├── lib.rs              — Module exports
  ├── error.rs            — CompuxError (6 varian)
  ├── cpu.rs              — CPU info (sysinfo)
  ├── memory.rs           — Memory & swap (sysinfo)
  ├── disk.rs             — Disk info (sysinfo)
  ├── network.rs          — Network interface (sysinfo)
  ├── process.rs          — Process info + get_info_by_pid (sysinfo)
  ├── kill.rs             — Kill process aman (libc / Win32 API)
  ├── battery.rs          — Battery (cfg redirect → win/linux)
  ├── gpu.rs              — GPU info (cfg redirect → win/linux)
  ├── sensor.rs           — Sensor (cfg redirect → win/linux)
  ├── os.rs               — OS info (sysinfo + cfg)
  ├── system.rs           — System info (sysinfo)
  └── win/                — Windows-only WMI backend (via PowerShell)
      ├── mod.rs          — wmi_query() helper
      ├── battery.rs      — Win32_Battery queries
      ├── gpu.rs          — Win32_VideoController queries
      └── sensor.rs       — Thermal zone + fan + voltage
```

### Alur Platform Detection

```
Developer memanggil compux::battery::level()
    │
    ├── cfg(target_os = "windows")
    │       │
    │       └── win::battery::level()
    │               │
    │               └── PowerShell Get-CimInstance → JSON → parse
    │
    └── cfg(not(target_os = "windows"))
            │
            └── linux::level()
                    │
                    └── /sys/class/power_supply/BAT0/capacity
```

---

## API

### CPU

```rust
use compux::cpu;

let model = cpu::model()?;              // "Intel Core i7-12700K"
let vendor = cpu::vendor()?;            // "GenuineIntel"
let physical = cpu::cores_physical()?;  // 12
let logical = cpu::cores_logical()?;    // 20
let freq = cpu::frequency_current()?;   // 3600 (MHz)
let usage = cpu::usage()?;              // 45.2 (%, 0.0-100.0)
let per_core = cpu::usage_per_core()?;  // [42.1, 38.5, 55.0, ...]
let arch = cpu::architecture()?;        // "x86_64"
```

### Memory

```rust
use compux::memory;

let total = memory::total()?;               // 17179869184 (bytes)
let used = memory::used()?;                 // 8589934592
let free = memory::free()?;                 // 8589934592
let available = memory::available()?;       // 12884901888
let usage = memory::usage_percent()?;       // 50.0 (%)
let swap_total = memory::swap_total()?;     // 4294967296
let swap_used = memory::swap_used()?;       // 0
let swap_pct = memory::swap_usage_percent()?; // 0.0
```

### Disk

```rust
use compux::disk;

let disks = disk::disks()?;     // Vec<DiskInfo>
for d in &disks {
    println!("{}: {} / {} ({:.1}%)",
        d.name, d.used(), d.total, d.usage_percent());
}

let total = disk::total()?;
let used = disk::used()?;
let free = disk::free()?;
```

**DiskInfo Fields:**
| Field | Tipe | Deskripsi |
|-------|------|-----------|
| `name` | String | Nama disk |
| `mount_point` | String | Path mount (C:\, /home) |
| `file_system` | String | NTFS, ext4, APFS |
| `total` | u64 | Total bytes |
| `available` | u64 | Tersedia bytes |
| `is_removable` | bool | Disk removable? |

### Network

```rust
use compux::network;

let ifaces = network::interfaces()?;    // Vec<Interface>
for iface in &ifaces {
    println!("{}: MAC={} RX={} TX={}",
        iface.name, iface.mac, iface.rx_bytes, iface.tx_bytes);
}

let rx = network::total_rx_bytes()?;
let tx = network::total_tx_bytes()?;
let hostname = network::hostname()?;
```

**Interface Fields:**
| Field | Tipe |
|-------|------|
| `name` | String |
| `mac` | String |
| `ips` | Vec\<String\> |
| `rx_bytes` | u64 |
| `tx_bytes` | u64 |

### Process

```rust
use compux::process;

// List semua proses
let all = process::list()?;             // Vec<ProcessInfo>
for p in &all {
    println!("PID: {} | Name: {} | CPU: {:.1}% | RAM: {} MB",
        p.pid, p.name, p.cpu_percent, p.memory_used / 1_048_576);
}

// Detail lengkap satu PID
let detail = process::get_info_by_pid(1234)?;  // ProcessDetail

// Disk I/O per PID (Linux: /proc/{pid}/io, Windows: GetProcessIoCounters, macOS: proc_pidinfo)
let io = process::disk_io(1234)?;       // DiskIo
println!("Read: {} bytes, Write: {} bytes", io.read_bytes, io.write_bytes);

// Cari by nama
let by_name = process::by_name("chrome")?;

// Top CPU / Memory
let top_cpu = process::top_cpu(10)?;
let top_mem = process::top_memory(10)?;

// Hitung jumlah proses
let count = process::count()?;
```

**ProcessInfo Fields:**
| Field | Tipe |
|-------|------|
| `pid` | u32 |
| `name` | String |
| `cpu_percent` | f64 |
| `memory_used` | u64 |
| `status` | String |
| `command` | Vec\<String\> |

**ProcessDetail Fields (get_info_by_pid):**
| Field | Tipe | Deskripsi |
|-------|------|-----------|
| `pid` | u32 | Process ID |
| `name` | String | Nama proses |
| `status` | String | Running/Sleeping/... |
| `cpu_percent` | f64 | CPU usage % |
| `memory_bytes` | u64 | RAM terpakai (bytes) |
| `memory_mb` | f64 | RAM terpakai (MB) |
| `virtual_memory_bytes` | u64 | Virtual memory (bytes) |
| `virtual_memory_mb` | f64 | Virtual memory (MB) |
| `start_time_epoch` | u64 | Waktu mulai (epoch) |
| `run_time_secs` | u64 | Durasi hidup (detik) |
| `command` | Vec\<String\> | Command line arguments |
| `exe_path` | Option\<String\> | Path executable |
| `cwd` | Option\<String\> | Working directory |
| `parent_pid` | Option\<u32\> | Parent process PID |
| `user_id` | Option\<String\> | User ID (Unix only) |
| `environ` | Vec\<String\> | Environment variables |

**DiskIo Fields (disk_io):**
| Field | Tipe | Platform | Deskripsi |
|-------|------|----------|-----------|
| `read_bytes` | u64 | All | Total bytes dibaca |
| `write_bytes` | u64 | All | Total bytes ditulis |
| `read_count` | u64 | All | Jumlah operasi baca |
| `write_count` | u64 | All | Jumlah operasi tulis |

### Kill Process

```rust
use compux::kill;

// Cek apakah PID aman untuk di-kill
let safe = kill::is_safe_to_kill(pid)?;  // bool

// Cek apakah PID protected (tidak bisa di-kill)
let protected = kill::is_protected(pid); // bool

// Graceful kill (SIGTERM / TerminateProcess)
kill::kill(pid)?;

// Force kill (SIGKILL / TerminateProcess)
kill::kill_force(pid)?;

// Kill semua proses dengan nama tertentu (skip protected)
let killed = kill::kill_by_name("myapp")?;  // Vec<u32> of killed PIDs
```

**Protected Processes (tidak bisa di-kill):**
| PID | Platform | Nama |
|-----|----------|------|
| 0 | All | idle/kernel scheduler |
| 1 | All | init/systemd/launchd |
| 2 | Linux | kthreadd |
| Current | All | proses sendiri |
| Named | Windows | system, csrss, smss, lsass, wininit, services, winlogon, conhost |
| Named | Linux | systemd, kthreadd, ksoftirqd, migration, watchdog, sshd |
| Named | macOS | kernel_task, launchd, WindowServer, kextd, diskarbitrationd, fseventsd |

### Battery

```rust
use compux::battery;

if battery::available()? {
    let level = battery::level()?;              // 0.75 (75%)
    let state = battery::state()?;              // BatteryState::Charging
    let voltage = battery::voltage()?;           // Some(11.4)
    let mfr = battery::manufacturer()?;          // Some("Samsung")
    let temp = battery::temperature()?;          // Some(35.2) °C
}
```

**BatteryState:**
| Variant | Deskripsi |
|---------|-----------|
| `Charging` | Sedang charging |
| `Discharging` | Sedang discharge |
| `Full` | Penuh |
| `Empty` | Habis |
| `Unknown` | Tidak diketahui |

### GPU

```rust
use compux::gpu;

let gpus = gpu::list()?;      // Vec<GpuInfo>
let count = gpu::count()?;    // 1
let name = gpu::name()?;      // "NVIDIA GeForce RTX 3080"
```

**GpuInfo Fields:**
| Field | Tipe | Notes |
|-------|------|-------|
| `name` | String | Nama GPU |
| `vendor` | String | Vendor/processor |
| `memory_total` | Option\<u64\> | Total VRAM (bytes) |
| `memory_used` | Option\<u64\> | VRAM terpakai |
| `temperature` | Option\<f64\> | Suhu °C |
| `usage_percent` | Option\<f64\> | Utilization % |

### Sensor

```rust
use compux::sensor;

let temps = sensor::temperatures()?;  // Vec<Temperature>
for t in &temps {
    println!("{}: {:.1}°C", t.label, t.temp_celsius);
}

let fans = sensor::fan_speeds()?;     // Vec<Temperature> (rpm)
let volts = sensor::voltage()?;       // Vec<Temperature> (volt)
```

### OS

```rust
use compux::os;

let name = os::name()?;                    // "Windows" / "Linux"
let version = os::version()?;              // "10.0.22631"
let kernel = os::kernel_version()?;        // "Windows 11 Pro"
let hostname = os::hostname()?;            // "DESKTOP-ABC123"
let arch = os::architecture()?;            // "x86_64"
let distro = os::distribution()?;          // "Ubuntu 24.04" (Linux)
let os_type = os::os_type();              // OsType::Windows
```

**OsType:**
| Variant | Deskripsi |
|---------|-----------|
| `Windows` | Windows OS |
| `Linux` | Linux kernel |
| `Macos` | macOS |
| `Unknown` | Tidak diketahui |

### System

```rust
use compux::system;

let uptime = system::uptime()?;        // 3600 (seconds)
let boot = system::boot_time()?;       // 1721856000 (epoch)
let locale = system::locale()?;        // "en_US.UTF-8"
let users = system::users()?;          // Vec<UserInfo>
```

---

## Error Handling

### CompuxError

```rust
#[derive(Debug, Clone)]
pub enum CompuxError {
    NotSupported(String),     // fitur tidak support di platform ini
    PermissionDenied(String), // butuh permission lebih
    ProtectedProcess(String), // mencoba kill proses yang dilindungi
    Io(String),               // error I/O
    Parse(String),            // error parsing data
    NotFound(String),         // data tidak ditemukan
}
```

**Contoh:**
```rust
match compux::kill::kill(1) {
    Ok(()) => println!("Proses berhasil di-kill"),
    Err(CompuxError::ProtectedProcess(msg)) => {
        eprintln!("Proses dilindungi: {msg}");
    }
    Err(CompuxError::PermissionDenied(msg)) => {
        eprintln!("Tidak ada izin: {msg}");
    }
    Err(CompuxError::NotFound(msg)) => {
        eprintln!("Proses tidak ditemukan: {msg}");
    }
    Err(e) => eprintln!("Error: {e}"),
}
```

---

## Windows Backend (WMI via PowerShell)

Untuk fitur hardware yang tidak tersedia di `sysinfo`, compux pakai PowerShell `Get-CimInstance` untuk query WMI:

| WMI Class | Digunakan untuk |
|-----------|-----------------|
| `Win32_Battery` | Level, status, manufacturer baterai |
| `Win32_PortableBattery` | Voltage baterai |
| `Win32_VideoController` | Nama, memory, vendor GPU |
| `MSAcpi_ThermalZoneTemperature` | Suhu CPU/thermal zone |
| `Win32_Fan` | Kecepatan fan |

### Catatan WMI

- Query via PowerShell `Get-CimInstance` — tidak butuh dependency tambahan
- WMI **read-only** — tidak mengubah apapun di hardware/OS
- Tidak butuh admin privilege untuk query umum
- Desktop PC (tanpa baterai) → `battery::available()` return `false`
- Error dihandle gracefully — tidak panic/crash

---

## Dependensi

| Crate | Versi | Kegunaan |
|-------|-------|----------|
| `sysinfo` | 0.35 | Cross-platform system info (CPU, memory, disk, network, process) |
| `serde` | 1 (derive) | Deserialize JSON query results |
| `serde_json` | 1 | Parse PowerShell JSON output untuk WMI queries |
| `libc` | 0.2 | Unix-only: kill process via libc::kill, disk I/O via proc_pidinfo |

---

## Tests

```bash
cargo test -p compux
```

85 tests mencakup:
- **CPU:** model, vendor, cores, frequency, usage, architecture, brand, temperature (not supported)
- **Memory:** total, used, free, available, usage percent, swap
- **Disk:** disks, fields, total, used, free, usage percent
- **Network:** interfaces, fields, rx/tx, hostname, packets
- **Process:** list, count, by_pid, by_name, top_cpu, top_memory, fields, **get_info_by_pid (5 tests)**, **disk_io (5 tests)**
- **Kill:** is_protected, is_safe_to_kill, kill, kill_force, kill_by_name, protected error display
- **Battery:** available, level range, state valid, state display
- **GPU:** list, count
- **Sensor:** temperatures, fan speeds, voltage
- **OS:** name, type, architecture, hostname, display
- **System:** uptime, boot time, locale, users, fields
- **Windows (win::):** battery, gpu, sensor — graceful error handling
