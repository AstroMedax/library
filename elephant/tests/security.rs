use std::time::Duration;
use elephant::{ElepRole, ElepAuditLog, ElepRead, ElepReadWrite, ElepSecurityConfig, ElepVec, ElepStats, ElepError};

#[test]
fn access_role_levels() {
    assert!(ElepRole::Read.can_read());
    assert!(!ElepRole::Read.can_write());
    assert!(!ElepRole::Read.can_admin());

    assert!(ElepRole::ReadWrite.can_read());
    assert!(ElepRole::ReadWrite.can_write());
    assert!(!ElepRole::ReadWrite.can_admin());

    assert!(ElepRole::Admin.can_read());
    assert!(ElepRole::Admin.can_write());
    assert!(ElepRole::Admin.can_admin());
}

#[test]
fn access_role_ordering() {
    assert!(ElepRole::Read.level() < ElepRole::ReadWrite.level());
    assert!(ElepRole::ReadWrite.level() < ElepRole::Admin.level());
}

#[test]
fn tread_error_display() {
    let err = ElepError::AccessDenied {
        required: ElepRole::ReadWrite,
        actual: ElepRole::Read,
    };
    assert!(err.to_string().contains("Access denied"));

    let err = ElepError::LockTimeout;
    assert!(err.to_string().contains("timeout"));

    let err = ElepError::PoisonedLock;
    assert!(err.to_string().contains("Poisoned"));
}

#[test]
fn must_use_on_error() {
    let _err = ElepError::LockTimeout;
}

#[test]
fn audit_log_record_and_read() {
    let log = ElepAuditLog::new(100);
    assert!(log.is_empty());

    log.record("push", "vec[0]");
    log.record("get", "vec[1]");

    assert_eq!(log.len(), 2);
    assert!(!log.is_empty());

    let entries = log.entries();
    assert_eq!(entries[0].operation, "push");
    assert_eq!(entries[1].target, "vec[1]");
}

#[test]
fn audit_log_max_entries() {
    let log = ElepAuditLog::new(3);
    log.record("op1", "t1");
    log.record("op2", "t2");
    log.record("op3", "t3");
    log.record("op4", "t4");

    assert_eq!(log.len(), 3);
    let entries = log.entries();
    assert_eq!(entries[0].operation, "op2");
    assert_eq!(entries[2].operation, "op4");
}

#[test]
fn audit_log_clear() {
    let log = ElepAuditLog::new(10);
    log.record("op", "t");
    assert_eq!(log.len(), 1);
    log.clear();
    assert!(log.is_empty());
}

#[test]
fn audit_log_last() {
    let log = ElepAuditLog::new(10);
    assert!(log.last().is_none());
    log.record("first", "t1");
    log.record("last", "t2");
    let last = log.last().unwrap();
    assert_eq!(last.operation, "last");
}

#[test]
fn stats_counting() {
    let stats = ElepStats::new();
    assert_eq!(stats.get_reads(), 0);

    stats.inc_read();
    stats.inc_read();
    stats.inc_write();
    stats.inc_error();

    assert_eq!(stats.get_reads(), 2);
    assert_eq!(stats.get_writes(), 1);
    assert_eq!(stats.get_errors(), 1);
}

#[test]
fn security_config_defaults() {
    let cfg = ElepSecurityConfig::new();
    assert_eq!(cfg.role, ElepRole::Admin);
    assert!(cfg.audit.is_none());
    assert_eq!(cfg.timeout, Duration::from_secs(5));
}

#[test]
fn security_config_builder() {
    let cfg = ElepSecurityConfig::new()
        .with_role(ElepRole::Read)
        .with_audit(500)
        .with_timeout(Duration::from_secs(10))
        .build();

    assert_eq!(cfg.role, ElepRole::Read);
    assert!(cfg.audit.is_some());
    assert_eq!(cfg.timeout, Duration::from_secs(10));
}

#[test]
fn security_config_check_read() {
    let read_only = ElepSecurityConfig::new().with_role(ElepRole::Read).build();
    assert!(read_only.check_read().is_ok());
    assert!(read_only.check_write().is_err());
    assert!(read_only.check_admin().is_err());

    let admin = ElepSecurityConfig::new().with_role(ElepRole::Admin).build();
    assert!(admin.check_read().is_ok());
    assert!(admin.check_write().is_ok());
    assert!(admin.check_admin().is_ok());
}

#[test]
fn security_config_audit_records() {
    let cfg = ElepSecurityConfig::new().with_audit(100).build();
    cfg.audit("push", "key=hello");
    cfg.audit("get", "key=world");

    let log = cfg.audit.as_ref().unwrap();
    assert_eq!(log.len(), 2);
}

#[test]
fn typestate_read_cannot_write() {
    let v: ElepVec<i32, ElepRead> = ElepVec::readonly();
    let _ = v.len();
    let _ = v.get(0);
}

#[test]
fn typestate_readwrite_can_write() {
    let v: ElepVec<i32, ElepReadWrite> = ElepVec::readwrite();
    v.push(1);
    let _ = v.len();
}

#[test]
fn typestate_admin_full_access() {
    let v: ElepVec<i32, elephant::ElepAdmin> = ElepVec::new();
    v.push(1);
    v.clear();
    let _ = v.to_vec();
}

#[test]
fn typestate_default_is_admin() {
    let v: ElepVec<i32> = ElepVec::new(); // default = Admin
    v.push(1);
    v.clear();
}
