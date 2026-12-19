use super::*;
use crate::project_template::create_answering;
use crate::template_options::resolve_answers;
use crawrad_codegen::AlvoGerador;
use serde_json::json;

#[test]
fn defaults_produce_start_time_60_and_traffic_gap_1_6() {
    let answers = resolve_answers(RACER_OPTIONS, &Answers::new()).unwrap();
    let driving = racer_driving_rs(&answers);
    assert!(
        driving.contains("const START_TIME: f64 = 60.0;"),
        "{driving}"
    );
    assert!(
        driving.contains("const TRAFFIC_GAP: f64 = 1.6;"),
        "{driving}"
    );
    assert!(driving.contains("// crawrad:handlers"), "{driving}");
}

#[test]
fn heavy_traffic_sets_traffic_gap_to_0_9() {
    let mut given = Answers::new();
    given.insert("traffic".to_string(), "heavy".to_string());
    let answers = resolve_answers(RACER_OPTIONS, &given).unwrap();
    let driving = racer_driving_rs(&answers);
    assert!(
        driving.contains("const TRAFFIC_GAP: f64 = 0.9;"),
        "{driving}"
    );
}

#[test]
fn start_time_120_sets_const_start_time_to_120() {
    let mut given = Answers::new();
    given.insert("start_time".to_string(), "120".to_string());
    let answers = resolve_answers(RACER_OPTIONS, &given).unwrap();
    let driving = racer_driving_rs(&answers);
    assert!(
        driving.contains("const START_TIME: f64 = 120.0;"),
        "{driving}"
    );
}

#[test]
fn every_option_combination_validates_and_emits() {
    for traffic in ["light", "normal", "heavy"] {
        for start_time in ["60", "90", "120"] {
            let mut given = Answers::new();
            given.insert("traffic".to_string(), traffic.to_string());
            given.insert("start_time".to_string(), start_time.to_string());
            let answers = resolve_answers(RACER_OPTIONS, &given).unwrap();
            let flow = racer_flow(&answers);
            let problems = crawrad_game::validate(&flow);
            assert!(
                problems.is_empty(),
                "validation problems for ({traffic}, {start_time}): {problems:?}"
            );
            let emitted = crawrad_game::emit(&flow, "racer_demo");
            assert!(
                emitted.is_ok(),
                "emit failed for ({traffic}, {start_time}): {:?}",
                emitted.err()
            );
        }
    }
}

#[test]
fn create_answering_writes_racer_files_and_refuses_bad_option_before_mkdir() {
    let base = std::env::temp_dir().join(format!("crawrad-racer-tpl-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);

    let bad = json!({ "unknown_opt": "x" });
    let err = create_answering(
        &base,
        "bad_racer",
        "game_racer",
        false,
        AlvoGerador::Makepad,
        Some(&bad),
    )
    .unwrap_err();
    assert!(err.contains("unknown_opt"), "{err}");
    assert!(
        !base.join("bad_racer").exists(),
        "must refuse before creating the project folder"
    );

    let good = json!({ "traffic": "heavy", "start_time": "90" });
    let member = create_answering(
        &base,
        "my_racer",
        "game_racer",
        false,
        AlvoGerador::Makepad,
        Some(&good),
    )
    .unwrap();

    for rel in [
        "my_racer.crawflow",
        "src/game/flow.rs",
        "src/game/mod.rs",
        "src/game/driving.rs",
        "src/game/finish.rs",
        "src/game/state.rs",
    ] {
        assert!(member.join(rel).is_file(), "missing {rel}");
    }

    let driving = std::fs::read_to_string(member.join("src/game/driving.rs")).unwrap();
    assert!(
        driving.contains("const TRAFFIC_GAP: f64 = 0.9;"),
        "{driving}"
    );
    assert!(
        driving.contains("const START_TIME: f64 = 90.0;"),
        "{driving}"
    );
    let finish = std::fs::read_to_string(member.join("src/game/finish.rs")).unwrap();
    assert!(finish.contains("pub fn finish_enter("), "{finish}");

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn every_generated_file_is_already_rustfmt_clean() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let formatted = |source: &str| {
        let mut child = Command::new("rustfmt")
            .args(["--edition", "2024", "--emit", "stdout"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("rustfmt comes with the toolchain");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(source.as_bytes())
            .unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
    };
    for traffic in ["light", "normal", "heavy"] {
        for start_time in ["60", "90", "120"] {
            let mut given = Answers::new();
            given.insert("traffic".into(), traffic.into());
            given.insert("start_time".into(), start_time.into());
            let answers = resolve_answers(RACER_OPTIONS, &given).unwrap();
            for source in [
                racer_driving_rs(&answers),
                racer_finish_rs(&answers),
                racer_state_rs(),
            ] {
                assert_eq!(formatted(&source), source, "{traffic} {start_time}");
            }
        }
    }
}

/// The first traffic draw answered 0 to 0.5, so every car came on the left.
#[test]
fn traffic_alternates_between_the_two_sides_of_the_road() {
    let code = racer_driving_rs(&resolve_answers(RACER_OPTIONS, &Answers::new()).unwrap());
    assert!(code.contains("state.side = if state.side > 0.0 { -1.0 } else { 1.0 };"));
    assert!(code.contains("let lane = state.side * ("));
    assert!(code.contains("(*seed >> 32) as f64 / u32::MAX as f64"));
}
