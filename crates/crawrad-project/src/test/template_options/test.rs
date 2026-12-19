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
