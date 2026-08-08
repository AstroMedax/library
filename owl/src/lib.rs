#![allow(dead_code, unused_imports)]

//! # owl v0.4.0
//!
//! Async task scheduler — set tasks, run automatically, forget.
//!
//! Supports both **sync** (`Blocking`) and **async** closures via `MaybeAsync` trait.
//! 14 features, 50 tests.

pub mod cron;
pub mod error;
pub mod group;
pub mod history;
pub mod owl;
pub mod priority;
pub mod registry;
pub mod scheduler;
pub mod task;

pub use error::{OwlError, OwlResult};
pub use owl::{Owl, OwlBuilder};
pub use priority::Priority;
pub use registry::{TaskInfo, TaskKind, TaskStatus};
pub use history::HistoryEntry;
pub use task::{Blocking, MaybeAsync};
