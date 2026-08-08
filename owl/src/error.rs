use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwlError {
    DuplicateTask(String),
    TaskNotFound(String),
    TaskAlreadyPaused(String),
    TaskNotPaused(String),
    MaxConcurrentReached,
    DependencyNotMet(String),
    DependencyCycle(Vec<String>),
    ShutdownTimeout,
}

impl fmt::Display for OwlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateTask(name) => write!(f, "task '{}' already exists", name),
            Self::TaskNotFound(name) => write!(f, "task '{}' not found", name),
            Self::TaskAlreadyPaused(name) => write!(f, "task '{}' is already paused", name),
            Self::TaskNotPaused(name) => write!(f, "task '{}' is not paused", name),
            Self::MaxConcurrentReached => write!(f, "max concurrent tasks reached"),
            Self::DependencyNotMet(name) => write!(f, "dependency '{}' not met", name),
            Self::DependencyCycle(names) => {
                write!(f, "dependency cycle detected: {}", names.join(" -> "))
            }
            Self::ShutdownTimeout => write!(f, "shutdown timeout exceeded"),
        }
    }
}

impl std::error::Error for OwlError {}

pub type OwlResult<T> = Result<T, OwlError>;
