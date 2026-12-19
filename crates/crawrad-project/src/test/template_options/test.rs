use super::*;
use crate::pong_template::PONG_OPTIONS;
use serde_json::json;

#[test]
fn resolve_answers_fills_missing_options_with_defaults() {
    let resolved = resolve_answers(PONG_OPTIONS, &Answers::new()).unwrap();
    assert_eq!(resolved["players"], "two");
    assert_eq!(resolved["win_score"], "5");
    assert_eq!(resolved["ball_speed"], "normal");

    let mut partial = Answers::new();
    partial.insert("players".to_string(), "computer".to_string());
    let resolved = resolve_answers(PONG_OPTIONS, &partial).unwrap();
    assert_eq!(resolved["players"], "computer");
    assert_eq!(resolved["win_score"], "5");
    assert_eq!(resolved["ball_speed"], "normal");
}

#[test]
fn resolve_answers_refuses_unknown_option_id_with_valid_list() {
    let mut given = Answers::new();
    given.insert("foo".to_string(), "bar".to_string());
    let err = resolve_answers(PONG_OPTIONS, &given).unwrap_err();
    assert_eq!(
        err,
        "`foo` is not an option of this template — its options are players, win_score, ball_speed"
    );
}

#[test]
fn resolve_answers_refuses_unknown_value_with_valid_list() {
    let mut given = Answers::new();
    given.insert("players".to_string(), "three".to_string());
    let err = resolve_answers(PONG_OPTIONS, &given).unwrap_err();
    assert_eq!(err, "`players` takes two or computer — got `three`");

    let mut given_speed = Answers::new();
    given_speed.insert("ball_speed".to_string(), "ludicrous".to_string());
    let err_speed = resolve_answers(PONG_OPTIONS, &given_speed).unwrap_err();
    assert!(err_speed.contains("slow"), "{err_speed}");
    assert!(err_speed.contains("normal"), "{err_speed}");
    assert!(err_speed.contains("fast"), "{err_speed}");
    assert!(err_speed.contains("ludicrous"), "{err_speed}");
}

#[test]
fn template_with_no_options_refuses_any_given_answer() {
    assert_eq!(
        resolve_answers(&[], &Answers::new()).unwrap(),
        Answers::new()
    );

    let mut given = Answers::new();
    given.insert("players".to_string(), "two".to_string());
    let err = resolve_answers(&[], &given).unwrap_err();
    assert_eq!(err, "this template has no options");
}

#[test]
fn answers_from_json_handles_all_shapes() {
    assert_eq!(answers_from_json(None).unwrap(), Answers::new());
    assert_eq!(
        answers_from_json(Some(&serde_json::Value::Null)).unwrap(),
        Answers::new()
    );

    let obj = json!({ "players": "computer", "win_score": "7" });
    let parsed = answers_from_json(Some(&obj)).unwrap();
    assert_eq!(parsed["players"], "computer");
    assert_eq!(parsed["win_score"], "7");

    for bad in [
        json!({ "players": 2 }),
        json!(["players"]),
        json!("computer"),
        json!(42),
    ] {
        let err = answers_from_json(Some(&bad)).unwrap_err();
        assert_eq!(
            err,
            r#"`options` is an object of strings, like {"players":"computer"}"#
        );
    }
}

#[test]
fn wizard_starts_at_step_zero_resolving_missing_and_invalid_to_defaults() {
    let mut given = Answers::new();
    given.insert("players".to_string(), "computer".to_string());
    given.insert("win_score".to_string(), "999".to_string());
    given.insert("unknown".to_string(), "x".to_string());

    let wiz = Wizard::new(PONG_OPTIONS, &given);
    assert_eq!(wiz.step(), 0);
    assert!(!wiz.is_last());
    assert_eq!(wiz.answers()["players"], "computer");
    assert_eq!(wiz.answers()["win_score"], "5");
    assert_eq!(wiz.answers()["ball_speed"], "normal");
    assert!(!wiz.answers().contains_key("unknown"));
}

#[test]
fn wizard_navigation_and_choose_ignore_out_of_range() {
    let mut wiz = Wizard::new(PONG_OPTIONS, &Answers::new());
    assert!(!wiz.backward());
    assert_eq!(wiz.step(), 0);

    wiz.choose(1);
    assert_eq!(wiz.answers()["players"], "computer");
    wiz.choose(99);
    assert_eq!(wiz.answers()["players"], "computer");

    assert!(wiz.forward());
    assert_eq!(wiz.step(), 1);
    wiz.choose(3);
    assert_eq!(wiz.answers()["win_score"], "11");

    assert!(wiz.forward());
    assert_eq!(wiz.step(), 2);
    assert!(wiz.is_last());
    assert!(!wiz.forward());
    assert_eq!(wiz.step(), 2);

    wiz.go(99);
    assert_eq!(wiz.step(), 2);
    wiz.go(0);
    assert_eq!(wiz.step(), 0);
    assert!(wiz.forward());
    assert!(wiz.backward());
    assert_eq!(wiz.step(), 0);
}

#[test]
fn wizard_view_formats_steps_question_choices_and_teaches() {
    let mut wiz = Wizard::new(PONG_OPTIONS, &Answers::new());
    wiz.choose(1);
    wiz.forward();

    let view = wiz.view();
    assert_eq!(view.step_line, "Step 2 of 3");
    assert_eq!(view.question, "How many points win the match?");
    assert_eq!(
        view.steps,
        vec![
            (
                "1. Players".to_string(),
                "You against the computer (W/S or ↑/↓)".to_string(),
                false,
            ),
            ("2. Points to win".to_string(), "5 points".to_string(), true),
            ("3. Ball speed".to_string(), "Normal".to_string(), false),
        ]
    );
    assert_eq!(
        view.choices,
        vec![
            ("3 points".to_string(), false),
            ("5 points".to_string(), true),
            ("7 points".to_string(), false),
            ("11 points".to_string(), false),
        ]
    );
    assert!(view.teaches.contains("State"));
}

/// The wizard page draws at most six choice rows (`makepad-code-editor`'s
/// `options_wizard_view`): an option with more would lose the rest.
#[test]
fn no_template_option_has_more_than_six_choices() {
    for def in crate::project_template::TEMPLATES {
        for option in def.options {
            assert!(option.choices.len() <= 6, "{}.{}", def.id, option.id);
        }
    }
}
