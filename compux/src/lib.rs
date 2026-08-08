pub mod error;
pub mod cpu;
pub mod memory;
pub mod disk;
pub mod network;
pub mod process;
pub mod battery;
pub mod os;
pub mod gpu;
pub mod sensor;
pub mod system;
pub mod kill;

#[cfg(target_os = "windows")]
pub mod win;

pub use error::{CompuxError, CompuxResult};
