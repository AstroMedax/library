use super::*;

#[test]
fn test_display_variants() {
    let cases = vec![
        (ExtcpError::Timeout, "timeout"),
        (ExtcpError::ConnectionClosed, "connection closed"),
        (ExtcpError::PoolExhausted, "connection pool exhausted"),
        (
            ExtcpError::MaxFrameSizeExceeded {
                size: 2000,
                max: 1000,
            },
            "frame size 2000 exceeds maximum 1000",
        ),
        (ExtcpError::RouteNotFound("foo".into()), "route 'foo' not found"),
        (ExtcpError::Custom("oops".into()), "oops"),
    ];
    for (err, expected) in cases {
        assert_eq!(err.to_string(), expected);
    }
}

#[test]
fn test_from_io_error() {
    let io_err = std::io::Error::new(std::io::ErrorKind::BrokenPipe, "broken");
    let extcp_err: ExtcpError = io_err.into();
    assert!(extcp_err.is_connection_error());
}

#[test]
fn test_from_bincode_error() {
    let data = vec![0xff, 0xff, 0xff];
    let result: Result<(String, _), _> = bincode::serde::decode_from_slice(&data, bincode::config::legacy());
    assert!(result.is_err());
    let extcp_err: ExtcpError = result.unwrap_err().into();
    assert!(matches!(extcp_err, ExtcpError::Serialize(_)));
}

#[test]
fn test_from_string() {
    let err: ExtcpError = "custom msg".into();
    assert!(matches!(err, ExtcpError::Custom(_)));
    assert_eq!(err.to_string(), "custom msg");
}

#[test]
fn test_is_connection_error() {
    assert!(ExtcpError::Timeout.is_connection_error());
    assert!(ExtcpError::ConnectionClosed.is_connection_error());
    assert!(!ExtcpError::PoolExhausted.is_connection_error());
    assert!(!ExtcpError::RouteNotFound("x".into()).is_connection_error());

    let conn_reset = std::io::Error::new(std::io::ErrorKind::ConnectionReset, "");
    assert!(ExtcpError::Io(conn_reset).is_connection_error());

    let other_io = std::io::Error::new(std::io::ErrorKind::InvalidData, "");
    assert!(!ExtcpError::Io(other_io).is_connection_error());
}
