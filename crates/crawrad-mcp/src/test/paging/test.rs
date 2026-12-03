//! The read budget: whole characters, and whether more is left.

use super::{paged_read_success, read_answer, slice_utf8_budget};
use crate::protocol::ToolContent;
use serde_json::{Value, json};

/// **A page never splits a character, and says when text is left.**
#[test]
fn pages_keep_characters_whole() {
    let text = "ab\u{1F980}cd";
    assert_eq!(
        slice_utf8_budget(text, 0, 3),
        ("ab".to_string(), true),
        "the crab does not fit"
    );
    assert_eq!(
        slice_utf8_budget(text, 0, 6),
        ("ab\u{1F980}".to_string(), true)
    );
    assert_eq!(
        slice_utf8_budget(text, 3, 100),
        ("\u{1F980}cd".to_string(), false),
        "an offset inside a char goes back"
    );
    assert_eq!(slice_utf8_budget(text, 99, 5), (String::new(), false));
}

/// A paged read's answer: the slice asked for, the whole text's size, and
/// the pending review said in the sentence.
#[test]
fn a_read_answers_its_slice_and_the_whole() {
    let args = serde_json::json!({ "offset": 2, "limit": 3 });
    let (a, said) = read_answer("a.rs", "abcdef\ng", "h1", &args, Some("h2".into()));
    assert_eq!(a["content"], "cde");
    assert_eq!(a["has_more"], true);
    assert_eq!(a["total_bytes"], 8);
    assert_eq!(a["lines_count"], 2);
    assert_eq!(a["predicted_hash"], "h2");
    assert!(said.contains("pending diff review"));
    let (b, said) = read_answer("a.rs", "x", "h", &serde_json::json!({}), None);
    assert_eq!(
        (b["content"].as_str(), b["pending_diff_review"].as_bool()),
        (Some("x"), Some(false))
    );
    assert!(!said.contains("NOTE"));
}

#[test]
fn paged_read_success_returns_parseable_json_content_with_documented_fields() {
    let args = json!({ "offset": 0, "limit": 100 });
    let res = paged_read_success("src/main.rs", "fn main() {}\n", "abc123", &args, None);
    let ToolContent::Text { text } = &res.content[0] else {
        panic!("expected text content");
    };
    let payload: Value = serde_json::from_str(text).expect("paged read content must be valid JSON");
    assert_eq!(payload["path"], json!("src/main.rs"));
    assert_eq!(payload["content"], json!("fn main() {}\n"));
    assert_eq!(payload["content_hash"], json!("abc123"));
    assert_eq!(payload["lines_count"], json!(1));
    assert_eq!(payload["has_more"], json!(false));
    assert_eq!(payload["total_bytes"], json!(13));
    assert_eq!(payload["offset"], json!(0));
}
