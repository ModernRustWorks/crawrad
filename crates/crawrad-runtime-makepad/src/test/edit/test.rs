use super::align_x_of;

#[test]
fn alignment_maps_to_horizontal_fractions() {
    assert_eq!(align_x_of("taLeftJustify"), 0.0);
    assert_eq!(align_x_of("taCenter"), 0.5);
    assert_eq!(align_x_of("taRightJustify"), 1.0);
    assert_eq!(align_x_of("unknown"), 0.0);
}

#[test]
fn step_date_time_input_refuses_read_only_text_input() {
    let source = include_str!("../../edit.rs");
    let start = source
        .find("pub fn step_date_time_input(")
        .expect("step_date_time_input");
    let body = &source[start..];
    assert!(
        body.contains("input.is_read_only()"),
        "step_date_time_input must refuse stepping when the TextInput is read-only"
    );
}
