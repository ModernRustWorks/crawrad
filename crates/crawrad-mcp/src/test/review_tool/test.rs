//! Unit tests for review_tool read and write responses.

use super::{decided, none_pending, pending};
use crate::protocol::{ToolCallResult, ToolContent};
use serde_json::{Value, json};

fn content_json(res: &ToolCallResult) -> Value {
    let ToolContent::Text { text } = &res.content[0] else {
        panic!("expected text content");
    };
    serde_json::from_str(text).expect("review.status content must be valid JSON")
}

#[test]
fn review_status_returns_parseable_json_content_with_documented_fields() {
    let empty = none_pending();
    assert_eq!(content_json(&empty)["pending"], json!(false));

    let waiting = pending("src/main.rs", "editor.apply_edit", 5, 2, 1);
    let payload = content_json(&waiting);
    assert_eq!(payload["pending"], json!(true));
    assert_eq!(payload["path"], json!("src/main.rs"));
    assert_eq!(payload["proposed_by"], json!("editor.apply_edit"));
    assert_eq!(payload["additions"], json!(5));
    assert_eq!(payload["deletions"], json!(2));
    assert_eq!(payload["changes"], json!(1));

    // Write tool review.accept / review.reject keeps prose in content[0]
    let accepted = decided("src/main.rs", true);
    assert_eq!(
        accepted.content[0],
        ToolContent::Text {
            text: "Diff review accepted on 'src/main.rs'.".to_string()
        }
    );
}
