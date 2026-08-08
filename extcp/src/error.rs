use std::fmt;

#[derive(Debug)]
pub enum ExtcpError {
    Io(std::io::Error),
    Serialize(String),
    Deserialize(String),
    Compression(String),
    RouteNotFound(String),
    Timeout,
    ConnectionClosed,
    PoolExhausted,
    MaxFrameSizeExceeded { size: usize, max: usize },
    Custom(String),
}

impl fmt::Display for ExtcpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io: {}", e),
            Self::Serialize(e) => write!(f, "serialize: {}", e),
            Self::Deserialize(e) => write!(f, "deserialize: {}", e),
            Self::Compression(e) => write!(f, "compression: {}", e),
            Self::RouteNotFound(r) => write!(f, "route '{}' not found", r),
            Self::Timeout => write!(f, "timeout"),
            Self::ConnectionClosed => write!(f, "connection closed"),
            Self::PoolExhausted => write!(f, "connection pool exhausted"),
            Self::MaxFrameSizeExceeded { size, max } => {
                write!(f, "frame size {} exceeds maximum {}", size, max)
            }
            Self::Custom(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for ExtcpError {}

impl From<std::io::Error> for ExtcpError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<bincode::error::EncodeError> for ExtcpError {
    fn from(e: bincode::error::EncodeError) -> Self {
        Self::Serialize(e.to_string())
    }
}

impl From<bincode::error::DecodeError> for ExtcpError {
    fn from(e: bincode::error::DecodeError) -> Self {
        Self::Serialize(e.to_string())
    }
}

impl From<serde_json::Error> for ExtcpError {
    fn from(e: serde_json::Error) -> Self {
        Self::Serialize(e.to_string())
    }
}

impl From<String> for ExtcpError {
    fn from(s: String) -> Self {
        Self::Custom(s)
    }
}

impl From<&str> for ExtcpError {
    fn from(s: &str) -> Self {
        Self::Custom(s.to_string())
    }
}

impl ExtcpError {
    pub fn is_connection_error(&self) -> bool {
        matches!(self, Self::Io(e) if is_connection_io_error(e))
            || matches!(self, Self::ConnectionClosed | Self::Timeout)
    }
}

fn is_connection_io_error(e: &std::io::Error) -> bool {
    matches!(
        e.kind(),
        std::io::ErrorKind::ConnectionReset
            | std::io::ErrorKind::ConnectionAborted
            | std::io::ErrorKind::BrokenPipe
            | std::io::ErrorKind::UnexpectedEof
            | std::io::ErrorKind::ConnectionRefused
    )
}

pub type ExtcpResult<T> = Result<T, ExtcpError>;

#[cfg(test)]
#[path = "tests/error_tests.rs"]
mod tests;
