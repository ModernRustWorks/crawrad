use crawrad_project::android_run::AndroidRun;
use serde_json::json;

use super::*;

#[test]
fn unknown_tool_name_returns_none() {
    let mut runner = AndroidRun::default();
    assert!(run(&mut runner, None, "project.info", &json!({})).is_none());
}

#[test]
fn android_run_refuses_when_no_project_is_open() {
    let mut runner = AndroidRun::default();
    let err = run(&mut runner, None, "android.run", &json!({}))
        .expect("tool should be handled")
        .expect_err("no project should be refused");
    assert!(err.contains("no project open"), "{err}");
}

#[test]
fn android_run_refuses_non_mobile_project() {
    let dir = std::env::temp_dir().join(format!(
        "crawrad-android-tool-desktop-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"desk\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();

    let mut runner = AndroidRun::default();
    let err = run(
        &mut runner,
        Some((&dir, &dir, "desk")),
        "android.run",
        &json!({}),
    )
    .expect("tool should be handled")
    .expect_err("desktop project should be refused");
    assert!(err.contains("does not build for Android"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn start_emulator_refuses_unknown_or_missing_avd() {
    let mut runner = AndroidRun::default();
    let err = run(
        &mut runner,
        None,
        "android.start_emulator",
        &json!({ "avd": "NonExistent_AVD_999" }),
    )
    .expect("tool should be handled")
    .expect_err("unknown avd should be refused");
    assert!(
        err.contains("Unknown AVD") || err.contains("No AVDs"),
        "{err}"
    );
}

#[test]
fn android_select_remembers_serial_and_rejects_empty() {
    let mut runner = AndroidRun::default();
    let err = run(&mut runner, None, "android.select", &json!({}))
        .expect("tool should be handled")
        .expect_err("empty serial should be refused");
    assert!(err.contains("serial"), "{err}");

    let ok = run(
        &mut runner,
        None,
        "android.select",
        &json!({ "serial": "emulator-5554" }),
    )
    .expect("tool should be handled")
    .expect("valid serial should succeed");
    assert_eq!(ok["selected"], "emulator-5554");
    assert_eq!(runner.selected(), Some("emulator-5554"));
}
