use std::fmt;

#[derive(Debug, Clone)]
pub enum CompuxError {
    NotSupported(String),
    PermissionDenied(String),
    ProtectedProcess(String),
    Io(String),
    Parse(String),
    NotFound(String),
}

impl fmt::Display for CompuxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotSupported(msg) => write!(f, "not supported on this platform: {msg}"),
            Self::PermissionDenied(msg) => write!(f, "permission denied: {msg}"),
            Self::ProtectedProcess(msg) => write!(f, "protected process: {msg}"),
            Self::Io(msg) => write!(f, "io error: {msg}"),
            Self::Parse(msg) => write!(f, "parse error: {msg}"),
            Self::NotFound(msg) => write!(f, "not found: {msg}"),
        }
    }
}

impl std::error::Error for CompuxError {}

pub type CompuxResult<T> = Result<T, CompuxError>;
