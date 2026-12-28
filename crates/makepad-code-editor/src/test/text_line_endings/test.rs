//! Tests for line-ending normalization in `Text::from(&str)`.

use crate::text::Text;

#[test]
fn crlf_splits_like_lf() {
    let crlf = Text::from("x\r\ny\r\n");
    let lf = Text::from("x\ny\n");
    assert_eq!(crlf, lf);
    assert_eq!(crlf.to_string(), "x\ny\n");
}

#[test]
fn a_lone_cr_is_a_line_break() {
    let cr = Text::from("x\ry");
    let lf = Text::from("x\ny");
    assert_eq!(cr, lf);
    assert_eq!(cr.to_string(), "x\ny");
}

#[test]
fn no_line_keeps_a_carriage_return() {
    let text = Text::from("a\r\nb\rc\n");
    assert!(text.as_lines().iter().all(|line| !line.contains('\r')));
    assert_eq!(text.as_lines(), ["a", "b", "c", ""]);
}

#[test]
fn lf_text_is_unchanged() {
    let text = Text::from("a\nb");
    assert_eq!(text.as_lines(), ["a", "b"]);
    assert_eq!(text.to_string(), "a\nb");
}
