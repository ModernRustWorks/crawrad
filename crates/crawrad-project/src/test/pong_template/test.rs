use super::*;
use crate::project_template::create_answering;
use crate::template_options::resolve_answers;
use crawrad_codegen::AlvoGerador;
use serde_json::json;

#[test]
fn defaults_produce_win_score_5_and_example_speeds() {
    let answers = resolve_answers(PONG_OPTIONS, &Answers::new()).unwrap();
    let playing = pong_playing_rs(&answers);
    assert!(playing.contains("const WIN_SCORE: u32 = 5;"), "{playing}");
    assert!(
        playing.contains("const BALL_SPEED_X: f64 = 320.0;"),
        "{playing}"
    );
    assert!(
        playing.contains("const BALL_SPEED_Y: f64 = 220.0;"),
        "{playing}"
    );
    assert!(playing.contains("// crawrad:handlers"), "{playing}");
}

#[test]
fn computer_mode_uses_computer_paddle_and_not_key_up_for_right_paddle() {
    let mut given = Answers::new();
    given.insert("players".to_string(), "computer".to_string());
    let answers = resolve_answers(PONG_OPTIONS, &given).unwrap();
    let playing = pong_playing_rs(&answers);

    assert!(playing.contains("fn computer_paddle"), "{playing}");
    assert!(playing.contains("COMPUTER_SPEED"), "{playing}");
    assert!(
        playing.contains("computer_paddle(world, state, ctx);"),
        "{playing}"
    );
    assert!(
        !playing.contains("move_right"),
        "right paddle must be computer-driven, not key-driven:\n{playing}"
    );

    let game_over = pong_game_over_rs(&answers);
    assert!(game_over.contains("You win {l}-{r}"), "{game_over}");
    assert!(
        game_over.contains("The computer wins {r}-{l}"),
        "{game_over}"
    );
}

#[test]
fn win_score_11_sets_const_win_score_to_11() {
    let mut given = Answers::new();
    given.insert("win_score".to_string(), "11".to_string());
    let answers = resolve_answers(PONG_OPTIONS, &given).unwrap();
    let playing = pong_playing_rs(&answers);
    assert!(playing.contains("const WIN_SCORE: u32 = 11;"), "{playing}");
}

#[test]
fn every_option_combination_validates_and_emits() {
    for players in ["two", "computer"] {
        for win_score in ["3", "5", "7", "11"] {
            for ball_speed in ["slow", "normal", "fast"] {
                let mut given = Answers::new();
                given.insert("players".to_string(), players.to_string());
                given.insert("win_score".to_string(), win_score.to_string());
                given.insert("ball_speed".to_string(), ball_speed.to_string());
                let answers = resolve_answers(PONG_OPTIONS, &given).unwrap();
                let flow = pong_flow(&answers);
                let problems = crawrad_game::validate(&flow);
                assert!(
                    problems.is_empty(),
                    "validation problems for ({players}, {win_score}, {ball_speed}): {problems:?}"
                );
                let emitted = crawrad_game::emit(&flow, "pong_demo");
                assert!(
                    emitted.is_ok(),
                    "emit failed for ({players}, {win_score}, {ball_speed}): {:?}",
                    emitted.err()
                );
            }
        }
    }
}

#[test]
fn create_answering_writes_pong_files_and_refuses_bad_option_before_mkdir() {
    let base = std::env::temp_dir().join(format!("crawrad-pong-tpl-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);

    let bad = json!({ "unknown_opt": "x" });
    let err = create_answering(
        &base,
        "bad_pong",
        "game_pong",
        false,
        AlvoGerador::Makepad,
        Some(&bad),
    )
    .unwrap_err();
    assert!(err.contains("unknown_opt"), "{err}");
    assert!(
        !base.join("bad_pong").exists(),
        "must refuse before creating the project folder"
    );

    let good = json!({ "players": "computer" });
    let member = create_answering(
        &base,
        "my_pong",
        "game_pong",
        false,
        AlvoGerador::Makepad,
        Some(&good),
    )
    .unwrap();

    for rel in [
        "my_pong.crawflow",
        "src/game/playing.rs",
        "src/game/game_over.rs",
        "src/game/state.rs",
    ] {
        assert!(member.join(rel).is_file(), "missing {rel}");
    }

    let playing = std::fs::read_to_string(member.join("src/game/playing.rs")).unwrap();
    assert!(playing.contains("fn computer_paddle"), "{playing}");
    let game_over = std::fs::read_to_string(member.join("src/game/game_over.rs")).unwrap();
    assert!(game_over.contains("pub fn game_over_enter("), "{game_over}");

    let _ = std::fs::remove_dir_all(&base);
}

/// The generated files are meant to be read: they must already be what
/// `rustfmt` writes (a `\` line continuation once ate every indentation).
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
    for players in ["two", "computer"] {
        for win_score in ["3", "5", "7", "11"] {
            for ball_speed in ["slow", "normal", "fast"] {
                let mut given = Answers::new();
                given.insert("players".into(), players.into());
                given.insert("win_score".into(), win_score.into());
                given.insert("ball_speed".into(), ball_speed.into());
                let answers = resolve_answers(PONG_OPTIONS, &given).unwrap();
                for source in [
                    pong_playing_rs(&answers),
                    pong_game_over_rs(&answers),
                    pong_state_rs(),
                ] {
                    assert_eq!(
                        formatted(&source),
                        source,
                        "{players} {win_score} {ball_speed}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_words_of_the_title_are_in_the_middle_of_the_scene() {
    for players in ["two", "computer"] {
        let answers = Answers::from([("players".to_string(), players.to_string())]);
        for text in &pong_flow(&answers).scenes[0].entities {
            let middle = text.rect.x + text.rect.w / 2.0;
            assert!(
                (middle - 400.0).abs() < 1.0,
                "{players}: {} at {middle}",
                text.name
            );
        }
    }
}
