//! **The designer canvas draws the floating label the app draws (#33).**
//!
//! Not "a label appears": the marks the canvas leaves are measured against
//! `crawrad_component::text_line::floating_label`, the same function the
//! Makepad emitter turns into the generated `padding`. If the canvas ever grew
//! a geometry of its own, these numbers would part company with the app's and
//! the test would say so — which is the defect #582 was opened for.

use crawrad_ir::{Document, Rect, Value};
use crawrad_registry::Registry;
use crawrad_runtime::Runtime;

use crate::canvas::{Brush, Layer, Mark, Probe, paint_controls};
use crate::{MakepadRuntime, Transformacao};

/// Where the field is put, and the size the whole sum is measured at.
const X: f32 = 10.0;
const Y: f32 = 20.0;
const W: f32 = 200.0;

/// Paints one `Edit` and hands back every mark the canvas left.
fn marks_of(label: &str, text: &str, hint: &str, h: f32) -> Vec<Mark> {
    let mut doc = Document::new("form", "Form");
    if let Some(form) = doc.node_mut("form") {
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
    }
    let reg = Registry::builtin();
    let mut node = reg
        .instantiate("Edit", "probe", Rect::new(X, Y, W, h))
        .expect("the catalogue instantiates an Edit");
    node.props
        .insert("makepad.TextLabel".into(), Value::Str(label.into()));
    node.props.insert("text".into(), Value::Str(text.into()));
    node.props
        .insert("text_hint".into(), Value::Str(hint.into()));
    doc.add_child("form", node).expect("the form takes it");
    let mut rt = MakepadRuntime::new();
    rt.open(&doc).expect("the runtime opens the document");
    let mut probe = Probe::default();
    let mut p = Brush::probing(&mut probe, Transformacao::new(0.0, 0.0, 1.0));
    paint_controls(
        &mut p,
        &rt.ctls,
        &rt.ordem,
        rt.modo,
        rt.form_rect,
        rt.form_font.as_ref(),
    );
    probe.marks().to_vec()
}

/// Every text the canvas wrote, as `(what, font size, top)`.
fn texts(marks: &[Mark]) -> Vec<(String, Option<f32>, f32)> {
    marks
        .iter()
        .filter(|m| m.layer == Layer::Text)
        .filter_map(|m| {
            m.text
                .clone()
                .map(|t| (t, m.font_size, m.rect.pos.y as f32))
        })
        .collect()
}

/// A field with no label draws exactly what it drew before #33.
#[test]
fn a_field_with_no_label_is_untouched() {
    let empty = texts(&marks_of("", "", "type here", 24.0));
    assert_eq!(
        empty,
        vec![("type here".to_string(), None, Y + 5.0)],
        "an unlabelled empty field must still draw its hint, and only it"
    );

    let filled = texts(&marks_of("", "Andrade", "type here", 24.0));
    assert_eq!(
        filled.len(),
        1,
        "an unlabelled field drew more than its own text: {filled:?}"
    );
    assert_eq!(filled[0].0, "Andrade");
    assert_eq!(
        filled[0].1, None,
        "the content keeps the control's own font"
    );
}

/// Empty and unfocused, the label IS the placeholder — at full size, inside.
#[test]
fn the_label_waits_inside_the_empty_field() {
    let marks = texts(&marks_of("Nome fantasia", "", "", 44.0));
    assert_eq!(
        marks.len(),
        1,
        "an empty field shows the label once, inside: {marks:?}"
    );
    assert_eq!(marks[0].0, "Nome fantasia");
    assert_eq!(
        marks[0].1, None,
        "unfloated, the label is the field's own size, not the small one"
    );
}

/// The hint only gets the inside once the label has left it.
#[test]
fn the_hint_waits_its_turn_behind_the_label() {
    let unfloated = texts(&marks_of("Nome fantasia", "", "type here", 44.0));
    assert_eq!(
        unfloated.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(),
        vec!["Nome fantasia"],
        "while the label is inside, the hint has nowhere to be"
    );
}

/// With content, the label floats to the band and the text moves under it —
/// both at the offsets the shared geometry gives, and the label at 75 %.
#[test]
fn content_floats_the_label_to_where_the_app_puts_it() {
    let geometry =
        crawrad_component::text_line::floating_label(44.0, 10.0).expect("44 px holds a label band");
    let marks = texts(&marks_of("Nome fantasia", "Andrade", "type here", 44.0));
    assert_eq!(marks.len(), 2, "both lines are drawn: {marks:?}");

    let (label, label_size, label_top) = &marks[0];
    assert_eq!(label, "Nome fantasia");
    assert_eq!(
        *label_size,
        Some(geometry.points),
        "the floated label is not at the size the geometry declares"
    );
    assert_eq!(
        *label_top,
        Y + geometry.label_top,
        "the label band is not where the geometry puts it"
    );

    let (content, content_size, content_top) = &marks[1];
    assert_eq!(content, "Andrade");
    assert_eq!(*content_size, None, "the content keeps the control's font");
    assert_eq!(
        *content_top,
        Y + geometry.text_top,
        "the text line did not move under the label band"
    );
}

/// At the Edit's birth size there is no band, so nothing floats and nothing
/// moves: the field goes on drawing its content where it always did.
#[test]
fn the_birth_size_has_no_band_so_nothing_floats() {
    assert!(
        crawrad_component::text_line::floating_label(24.0, 10.0).is_none(),
        "the premise of this test changed"
    );
    let marks = texts(&marks_of("Nome fantasia", "Andrade", "", 24.0));
    assert_eq!(
        marks.len(),
        1,
        "a 24 px field has no room for a band: {marks:?}"
    );
    assert_eq!(marks[0].0, "Andrade");
    assert_eq!(
        marks[0].1, None,
        "nothing in a 24 px field is drawn at the small size"
    );
}
