//! OS keychain access for remembered database passwords.

use std::sync::OnceLock;

use keyring_core::{Entry, Error};

/// Service name under which CrawRAD stores database passwords.
pub const SERVICE: &str = "crawrad";

/// The entry of `account`, in the password store of the system.
fn entry(account: &str) -> Result<Entry, String> {
    static READY: OnceLock<Result<(), String>> = OnceLock::new();
    READY
        .get_or_init(|| open_store().map_err(|e| e.to_string()))
        .clone()?;
    Entry::new(SERVICE, account).map_err(|e| e.to_string())
}

fn open_store() -> keyring_core::Result<()> {
    #[cfg(windows)]
    use windows_native_keyring_store::Store;

    #[cfg(target_os = "macos")]
    use apple_native_keyring_store::keychain::Store;

    #[cfg(all(unix, not(target_os = "macos")))]
    use zbus_secret_service_keyring_store::Store;

    keyring_core::set_default_store(Store::new()?);
    Ok(())
}

/// Stores `password` in the OS keychain under `account` (`"<project>/<connection>"`).
pub fn store(account: &str, password: &str) -> Result<(), String> {
    let entry = entry(account)?;
    entry.set_password(password).map_err(|e| e.to_string())
}

/// Loads the password stored in the OS keychain under `account`, or `None` if absent.
pub fn load(account: &str) -> Result<Option<String>, String> {
    let entry = entry(account)?;
    match entry.get_password() {
        Ok(pw) => Ok(Some(pw)),
        Err(Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Removes any password stored in the OS keychain under `account`; missing entries succeed.
pub fn forget(account: &str) -> Result<(), String> {
    let entry = entry(account)?;
    match entry.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
#[path = "test/keychain/test.rs"]
mod test;
