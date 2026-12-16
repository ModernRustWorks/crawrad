use super::*;

#[test]
fn parses_devices_with_emulator_and_unauthorized_phone() {
    let raw = "\
List of devices attached
emulator-5554          device product:sdk_gphone64_x86_64 model:sdk_gphone64_x86_64 device:emu64xa transport_id:1
R58N12ABCDE            unauthorized usb:1-1 transport_id:2
";
    let devs = parse_devices(raw);
    assert_eq!(
        devs,
        vec![
            Device {
                serial: "emulator-5554".to_string(),
                state: "device".to_string(),
                model: "sdk gphone64 x86 64".to_string(),
                emulator: true,
            },
            Device {
                serial: "R58N12ABCDE".to_string(),
                state: "unauthorized".to_string(),
                model: "".to_string(),
                emulator: false,
            },
        ]
    );
}

#[test]
fn parses_avds_ignoring_info_and_empty_lines() {
    let raw = "\
INFO    | Storing crashdata in: /tmp/android-user/emu-crash.db

Pixel_7_API_33
Medium_Phone_API_35
";
    assert_eq!(
        parse_avds(raw),
        vec![
            "Pixel_7_API_33".to_string(),
            "Medium_Phone_API_35".to_string()
        ]
    );
}

#[test]
fn maps_cpu_abi_and_rust_triple_including_unknown() {
    assert_eq!(abi_for_cpu("x86_64"), Some("x86_64"));
    assert_eq!(abi_for_cpu("arm64-v8a"), Some("aarch64"));
    assert_eq!(abi_for_cpu("armeabi-v7a"), Some("armv7"));
    assert_eq!(abi_for_cpu("x86"), Some("i686"));
    assert_eq!(abi_for_cpu("mips64"), None);

    assert_eq!(rust_triple("x86_64"), Some("x86_64-linux-android"));
    assert_eq!(rust_triple("aarch64"), Some("aarch64-linux-android"));
    assert_eq!(rust_triple("armv7"), Some("armv7-linux-androideabi"));
    assert_eq!(rust_triple("i686"), Some("i686-linux-android"));
    assert_eq!(rust_triple("unknown"), None);
}

#[test]
fn formats_app_id_with_dashes_and_apk_path() {
    assert_eq!(app_id_for("my-mobile-app"), "dev.crawrad.my_mobile_app");
    let root = Path::new("/ws");
    assert_eq!(
        apk_path(root, "GuiPhone"),
        PathBuf::from("/ws/target/makepad-android-apk/gui_phone/apk/gui_phone.apk")
    );
    assert_eq!(
        apk_path(root, "phone_demo"),
        PathBuf::from("/ws/target/makepad-android-apk/phone_demo/apk/phone_demo.apk")
    );
    assert_eq!(
        apk_path(root, "My App"),
        PathBuf::from("/ws/target/makepad-android-apk/my_app/apk/my_app.apk")
    );
    assert_eq!(
        apk_path(root, "my-mobile-app"),
        PathBuf::from("/ws/target/makepad-android-apk/my_mobile_app/apk/my_mobile_app.apk")
    );
}

#[test]
fn builds_packager_args_with_and_without_release() {
    let sdk = Path::new("/sdk");
    let debug = packager_args("x86_64", sdk, "dev.crawrad.demo", "demo", "demo", false);
    assert_eq!(
        debug,
        vec![
            "makepad",
            "android",
            "--abi=x86_64",
            "--sdk-path=/sdk",
            "--package-name=dev.crawrad.demo",
            "--app-label=demo",
            "build",
            "-p",
            "demo",
        ]
    );
    let release = packager_args("aarch64", sdk, "dev.crawrad.demo", "demo", "demo", true);
    assert_eq!(release.last().map(String::as_str), Some("--release"));
}

#[test]
fn markers_for_filters_packages_with_resources_dir() {
    let base = std::env::temp_dir().join(format!("crawrad-android-markers-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let with_res = base.join("pkg_with");
    let without_res = base.join("pkg_without");
    std::fs::create_dir_all(with_res.join("resources")).unwrap();
    std::fs::create_dir_all(&without_res).unwrap();

    let json = serde_json::json!({
        "packages": [
            {
                "name": "pkg_with",
                "manifest_path": with_res.join("Cargo.toml").to_string_lossy()
            },
            {
                "name": "pkg_without",
                "manifest_path": without_res.join("Cargo.toml").to_string_lossy()
            }
        ]
    })
    .to_string();

    let markers = markers_for(&json).unwrap();
    assert_eq!(markers, vec![("pkg_with".to_string(), with_res)]);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn packager_installed_checks_pinned_revision() {
    let ok = "cargo-makepad v1.0.0 (https://github.com/makepad/makepad?rev=a1868e19d3bb955200957efb3c880791a43424eb#a1868e19):\n    cargo-makepad\n";
    let old =
        "cargo-makepad v0.8.0 (https://github.com/makepad/makepad#deadbeef):\n    cargo-makepad\n";
    assert!(packager_installed(ok));
    assert!(!packager_installed(old));
    assert!(!packager_installed(""));
}

#[test]
fn explains_known_failures_and_falls_back_to_last_line() {
    assert!(explain_failure("error: no library targets found in package").contains("src/lib.rs"));
    assert!(explain_failure("adb: device unauthorized.").contains("USB debugging"));
    assert!(explain_failure("adb: no devices/emulators found").contains("no Android device"));
    let install_err = explain_failure("Failure [INSTALL_FAILED_UPDATE_INCOMPATIBLE: signatures]");
    assert!(install_err.contains("INSTALL_FAILED_UPDATE_INCOMPATIBLE"));
    assert!(install_err.contains("refused by the device"));
    assert_eq!(explain_failure("line one\nline two\n\n"), "line two");
}

fn dev(serial: &str, state: &str, model: &str) -> Device {
    Device {
        serial: serial.to_string(),
        state: state.to_string(),
        model: model.to_string(),
        emulator: serial.starts_with("emulator-"),
    }
}

#[test]
fn pick_target_prefers_remembered_ready_device() {
    let devs = vec![
        dev("emulator-5554", "device", "Pixel 7"),
        dev("R58N12", "device", "Galaxy A54"),
    ];
    let picked = pick_target(&devs, Some("R58N12")).unwrap();
    assert_eq!(picked.serial, "R58N12");
}

#[test]
fn pick_target_falls_back_to_single_ready_device_when_remembered_is_gone() {
    let devs = vec![dev("emulator-5554", "device", "Pixel 7")];
    let picked = pick_target(&devs, Some("R58N12")).unwrap();
    assert_eq!(picked.serial, "emulator-5554");
}

#[test]
fn pick_target_refuses_when_none_or_ambiguous_or_unauthorized() {
    let empty: Vec<Device> = Vec::new();
    let err = pick_target(&empty, None).unwrap_err();
    assert!(err.contains("no Android device"), "{err}");

    let unauth = vec![dev("R58N12", "unauthorized", "")];
    let err = pick_target(&unauth, None).unwrap_err();
    assert!(err.contains("USB debugging"), "{err}");

    let two = vec![
        dev("emulator-5554", "device", "Pixel 7"),
        dev("R58N12", "device", "Galaxy A54"),
    ];
    let err = pick_target(&two, None).unwrap_err();
    assert!(err.contains("several Android devices"), "{err}");
}

#[test]
fn android_run_select_and_log_version() {
    let mut run = AndroidRun::default();
    assert_eq!(run.selected(), None);
    run.select("emulator-5554");
    assert_eq!(run.selected(), Some("emulator-5554"));

    let v0 = run.log_version();
    run.clear_log();
    assert!(run.log_version() > v0);
}
