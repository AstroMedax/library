use sysinfo::{System, Users};

use crate::error::CompuxResult;

#[derive(Debug, Clone)]
pub struct UserInfo {
    pub username: String,
    pub hostname: String,
}

pub fn uptime() -> CompuxResult<u64> {
    Ok(System::uptime())
}

pub fn boot_time() -> CompuxResult<u64> {
    Ok(System::boot_time())
}

pub fn locale() -> CompuxResult<String> {
    Ok(std::env::var("LANG")
        .or_else(|_| std::env::var("LC_ALL"))
        .unwrap_or_else(|_| "unknown".into()))
}

pub fn users() -> CompuxResult<Vec<UserInfo>> {
    let users = Users::new_with_refreshed_list();
    Ok(users
        .iter()
        .map(|u| UserInfo {
            username: u.name().to_string(),
            hostname: u.groups().first().map(|g| g.name().to_string()).unwrap_or_default(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uptime() {
        let u = uptime().unwrap();
        assert!(u > 0);
    }

    #[test]
    fn test_boot_time() {
        let b = boot_time().unwrap();
        assert!(b > 0);
    }

    #[test]
    fn test_locale() {
        let l = locale().unwrap();
        assert!(!l.is_empty());
    }

    #[test]
    fn test_users() {
        let u = users().unwrap();
        assert!(!u.is_empty());
    }

    #[test]
    fn test_user_info_fields() {
        let u = users().unwrap();
        let first = &u[0];
        assert!(!first.username.is_empty());
    }
}
