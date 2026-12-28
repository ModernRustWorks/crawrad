use super::*;

/// The real store of the system: a machine of the CI on Linux has none, and says so.
#[test]
fn a_password_is_kept_read_and_forgotten() {
    let account = format!("test/{}", std::process::id());
    if let Err(why) = store(&account, "s3cret") {
        if cfg!(all(unix, not(target_os = "macos"))) {
            eprintln!("SKIPPED: this machine has no password store: {why}");
            return;
        }
        panic!("{why}");
    }
    assert_eq!(load(&account), Ok(Some("s3cret".to_string())));
    assert_eq!(forget(&account), Ok(()));
    assert_eq!(load(&account), Ok(None));
    assert_eq!(
        forget(&account),
        Ok(()),
        "forgetting twice is not a failure"
    );
}
