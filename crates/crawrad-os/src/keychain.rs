//! OS keychain access for remembered database passwords.

use keyring::{Entry, Error};

/// Service name under which CrawRAD stores database passwords.
pub const SERVICE: &str = "crawrad";

/// Stores `password` in the OS keychain under `account` (`"<project>/<connection>"`).
pub fn store(account: &str, password: &str) -> Result<(), String> {
    let entry = Entry::new(SERVICE, account).map_err(|e| e.to_string())?;
    entry.set_password(password).map_err(|e| e.to_string())
}

/// Loads the password stored in the OS keychain under `account`, or `None` if absent.
pub fn load(account: &str) -> Result<Option<String>, String> {
    let entry = Entry::new(SERVICE, account).map_err(|e| e.to_string())?;
    match entry.get_password() {
        Ok(pw) => Ok(Some(pw)),
        Err(Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Removes any password stored in the OS keychain under `account`; missing entries succeed.
pub fn forget(account: &str) -> Result<(), String> {
    let entry = Entry::new(SERVICE, account).map_err(|e| e.to_string())?;
    match entry.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}
