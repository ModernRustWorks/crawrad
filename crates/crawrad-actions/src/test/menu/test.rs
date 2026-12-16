use super::*;

#[test]
fn run_on_rows_lists_desktop_connected_emulators_and_setup() {
    let devs = [
        RunOnDevice {
            serial: "emulator-5554",
            state: "device",
            model: "crawrad_pixel",
            emulator: true,
        },
        RunOnDevice {
            serial: "R58N12",
            state: "unauthorized",
            model: "",
            emulator: false,
        },
    ];
    let avds = vec!["crawrad_pixel".to_string(), "Pixel_8".to_string()];

    let rows = run_on_rows(false, &devs, &avds, Some("emulator-5554"));
    assert_eq!(rows[0].label, "THIS COMPUTER");
    assert_eq!(rows[0].tone, Tone::Title);
    assert!(!rows[0].enabled);

    assert!(rows[1].label.starts_with("   "));
    assert!(rows[1].label.contains("desktop"));
    assert_eq!(rows[1].action.as_deref(), Some("project.run_on"));
    assert_eq!(rows[1].args.as_text("target"), Some("desktop"));

    assert_eq!(rows[2].label, "ANDROID · CONNECTED");
    assert_eq!(rows[3].label, "✓ crawrad_pixel · emulator");
    assert_eq!(rows[3].args.as_text("target"), Some("device"));
    assert_eq!(rows[3].args.as_text("serial"), Some("emulator-5554"));

    assert_eq!(rows[4].label, "R58N12 · not allowed yet");
    assert!(!rows[4].enabled);

    assert_eq!(rows[5].label, "ANDROID · EMULATORS");
    assert_eq!(rows[6].label, "Start crawrad_pixel");
    assert_eq!(rows[6].args.as_text("target"), Some("emulator"));
    assert_eq!(rows[6].args.as_text("avd"), Some("crawrad_pixel"));
    assert_eq!(rows[7].label, "Start Pixel_8");

    assert!(rows[8].separator);
    assert_eq!(rows[9].label, "Android setup…");
    assert_eq!(rows[9].args.as_text("target"), Some("setup"));
}

#[test]
fn run_on_rows_hides_single_avd_when_emulator_is_running_and_handles_empty() {
    let devs = [RunOnDevice {
        serial: "emulator-5554",
        state: "device",
        model: "Pixel 7",
        emulator: true,
    }];
    let avds = vec!["Pixel_7".to_string()];
    let rows = run_on_rows(true, &devs, &avds, None);
    assert!(rows[1].label.starts_with("✓ "));
    assert!(!rows.iter().any(|r| r.label.starts_with("Start ")));

    let empty_rows = run_on_rows(false, &[], &[], None);
    assert!(
        empty_rows
            .iter()
            .any(|r| r.label == "no device connected" && !r.enabled)
    );
}

#[test]
fn run_on_button_label_picks_chosen_target() {
    let devs = [
        RunOnDevice {
            serial: "emulator-5554",
            state: "device",
            model: "crawrad_pixel",
            emulator: true,
        },
        RunOnDevice {
            serial: "R58N12",
            state: "device",
            model: "Galaxy A54",
            emulator: false,
        },
    ];

    assert!(run_on_button_label(true, &devs, None).ends_with("desktop"));
    assert_eq!(
        run_on_button_label(false, &devs, Some("R58N12")),
        "Run on: Galaxy A54 · USB"
    );
    assert_eq!(run_on_button_label(false, &devs, None), "Run on: Android");
    assert_eq!(
        run_on_button_label(false, &devs[..1], None),
        "Run on: crawrad_pixel · emulator"
    );
}
