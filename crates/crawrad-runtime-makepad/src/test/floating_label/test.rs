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
use crate::components::comum::{MAKEPAD_PANEL, MAKEPAD_PAPER};
use crate::{MakepadRuntime, Transformacao};

/// Where the field is put, and the size the whole sum is measured at.
const X: f32 = 10.0;
const Y: f32 = 20.0;
const W: f32 = 200.0;

/// Paints one `Edit` and hands back every mark the canvas left.
fn marks_of(label: &str, text: &str, hint: &str, h: f32) -> Vec<Mark> {
    marks_in(label, text, hint, h, None)
}

/// The same, with the field inside a container of the given class.
fn marks_in(label: &str, text: &str, hint: &str, h: f32, inside: Option<&str>) -> Vec<Mark> {
    let mut doc = Document::new("form", "Form");
    if let Some(form) = doc.node_mut("form") {
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
    }
    let reg = Registry::builtin();
    let mut parent = "form".to_string();
    if let Some(class) = inside {
        let box_node = reg
            .instantiate(class, "holder", Rect::new(0.0, 0.0, 400.0, 300.0))
            .expect("the catalogue instantiates the container");
        parent = box_node.id.clone();
        doc.add_child("form", box_node)
            .expect("the form takes the container");
    }
    let mut node = reg
        .instantiate("Edit", "probe", Rect::new(X, Y, W, h))
        .expect("the catalogue instantiates an Edit");
    node.props
        .insert("makepad.TextLabel".into(), Value::Str(label.into()));
    node.props.insert("text".into(), Value::Str(text.into()));
    node.props
        .insert("text_hint".into(), Value::Str(hint.into()));
    doc.add_child(&parent, node).expect("the parent takes it");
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
        rt.paper(),
    );
    probe.marks().to_vec()
}

/// Paints one control of the given class, with a label, and hands back its
/// marks together with the room its class asks the clip for above the box.
fn marks_and_overhang(class: &str, props: &[(&str, &str)]) -> (Vec<Mark>, f32) {
    let mut doc = Document::new("form", "Form");
    if let Some(form) = doc.node_mut("form") {
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
    }
    let reg = Registry::builtin();
    let mut node = reg
        .instantiate(class, "probe", Rect::new(X, Y, W, 24.0))
        .expect("the catalogue instantiates the class");
    node.props.insert(
        "makepad.TextLabel".into(),
        Value::Str("Data de nascimento".into()),
    );
    for (k, v) in props {
        node.props.insert((*k).into(), Value::Str((*v).into()));
    }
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
        rt.paper(),
    );
    let ctl = rt
        .ctls
        .values()
        .find(|c| c.class == class)
        .expect("the control is there");
    let room = crate::components::desenho_de(class).overhang_top(ctl, 10.0);
    (probe.marks().to_vec(), room)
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

/// **The room above the box is measured from the text the field SHOWS.**
///
/// The owner saw this one on the canvas on 06/12/2026: the date field's label
/// cut in half at the top. The cause was the same question answered twice —
/// `draw` floated the label from the SHOWN text (a date is never empty, a
/// mask shows its placeholders), while `overhang_top` asked `c.text`, found
/// it empty, and gave the clip no room at all.
///
/// A `MaskEdit` with nothing typed is the sharpest case: `c.text` is empty,
/// and what it shows is not.
#[test]
fn the_room_above_comes_from_the_text_the_field_shows() {
    use crawrad_component::text_line::{floating_label, font_px};

    let (marks, room) = marks_and_overhang("MaskEdit", &[("edit_mask", "000.000.000-00")]);
    let shown: Vec<_> = texts(&marks).into_iter().map(|t| t.0).collect();
    assert!(
        shown.iter().any(|t| t == "Data de nascimento"),
        "a MaskEdit showing its mask must float its label: {shown:?}"
    );
    let g = floating_label(10.0);
    assert!(
        (room - g.height / 2.0).abs() < 0.01,
        "the label floats and the clip gives it {room} px: it would be cut in \
         half, which is exactly the defect he pointed at"
    );
    let _ = font_px(10.0);
}

/// Every boxed field paints its label on the border, with room above the box for it,
/// and starts its text where `TextMargin` says: the application does both.
#[test]
fn every_boxed_field_has_its_label_and_its_margin() {
    let half = crawrad_component::text_line::floating_label(10.0).height / 2.0;
    for class in ["Edit", "ComboBox", "SpinEdit", "DateTimePicker"] {
        let (marks, room) = marks_and_overhang(class, &[("text", "Bia")]);
        let found = texts(&marks);
        assert!(
            found.iter().any(|(text, ..)| text == "Data de nascimento"),
            "{class} has no label: {found:?}"
        );
        assert!((room - half).abs() < 0.01, "{class} cuts its label: {room}");
    }
}

/// The text of each field starts at `TextMargin`, whatever the zoom.
#[test]
fn the_text_of_each_field_starts_at_its_margin() {
    for class in [
        "Edit",
        "ComboBox",
        "MultiSelect",
        "SpinEdit",
        "DateTimePicker",
    ] {
        for (margin, zoom) in [(None, 1.0), (Some(14), 1.0), (Some(14), 2.0)] {
            let left = text_left(class, margin, zoom);
            let expected = (X + margin.unwrap_or(6) as f32) * zoom;
            assert!(
                (left - expected).abs() < 0.01,
                "{class} {margin:?} at {zoom}: {left}"
            );
        }
    }
}

fn text_left(class: &str, margin: Option<i64>, zoom: f32) -> f32 {
    let mut doc = Document::new("form", "Form");
    let reg = Registry::builtin();
    let mut node = reg
        .instantiate(class, "probe", Rect::new(X, Y, W, 24.0))
        .expect("the catalogue instantiates the class");
    node.props.insert("text".into(), Value::Str("Bia".into()));
    if let Some(margin) = margin {
        node.props.insert(
            crawrad_ir::text_margin::TEXT_MARGIN.into(),
            Value::Int(margin),
        );
    }
    doc.add_child("form", node).expect("the form takes it");
    let mut rt = MakepadRuntime::new();
    rt.open(&doc).expect("the runtime opens the document");
    let mut probe = Probe::default();
    let mut p = Brush::probing(&mut probe, Transformacao::new(0.0, 0.0, zoom));
    paint_controls(
        &mut p,
        &rt.ctls,
        &rt.ordem,
        rt.modo,
        rt.form_rect,
        rt.form_font.as_ref(),
        rt.paper(),
    );
    let text = probe.marks().iter().find(|m| m.layer == Layer::Text);
    text.expect("the field writes its text").rect.pos.x as f32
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

/// With content, the label climbs ONTO the border — at the offset the shared
/// geometry gives, at 75 %, and **without moving the field's own text**.
#[test]
fn content_floats_the_label_to_where_the_app_puts_it() {
    let g = crawrad_component::text_line::floating_label(10.0);
    let still = texts(&marks_of("Nome fantasia", "", "", 44.0));
    let marks = texts(&marks_of("Nome fantasia", "Andrade", "type here", 44.0));
    assert_eq!(marks.len(), 2, "both lines are drawn: {marks:?}");

    let (label, label_size, label_top) = &marks[0];
    assert_eq!(label, "Nome fantasia");
    assert_eq!(
        *label_size,
        Some(g.points),
        "the floated label is not at the size the geometry declares"
    );
    assert_eq!(
        *label_top,
        Y + g.top,
        "the label is not ON the border where the geometry puts it"
    );
    assert!(
        *label_top < Y,
        "the label stayed inside the field instead of climbing onto the border"
    );

    let (content, content_size, content_top) = &marks[1];
    assert_eq!(content, "Andrade");
    assert_eq!(*content_size, None, "the content keeps the control's font");
    assert_eq!(
        *content_top, still[0].2,
        "the field's own line MOVED when the label floated — option C exists          precisely so that it does not"
    );
}

/// **The patch that cuts the border is the colour of what is behind it.**
///
/// Not a constant: on the paper it is the paper, and inside a `Panel` it is
/// the panel. A patch in the wrong colour is worse than no patch — it reads as
/// a misplaced rectangle sitting on the field.
#[test]
fn the_patch_takes_the_colour_of_what_is_behind() {
    let g = crawrad_component::text_line::floating_label(10.0);
    for (inside, expected, what) in [
        (None, MAKEPAD_PAPER, "the form's paper"),
        (Some("Panel"), MAKEPAD_PANEL, "the panel it sits on"),
    ] {
        let marks = marks_in("Nome fantasia", "Andrade", "", 44.0, inside);
        let patch = marks
            .iter()
            .filter(|m| m.layer == Layer::Box)
            .find(|m| (m.rect.pos.y as f32 - (Y + g.top)).abs() < 0.01)
            .unwrap_or_else(|| panic!("no patch was painted on the border inside {what}"));
        assert_eq!(
            patch.color, expected,
            "the patch does not carry the colour of {what}"
        );
        assert!(
            (patch.rect.size.y as f32 - g.height).abs() < 0.01,
            "the patch is not as tall as the small line it has to clear"
        );
    }
}

/// **At the Edit's birth size the label floats just the same**, and that is
/// what the owner bought with option C.
///
/// A reserved band inside the frame could not do this: 24 px does not hold a
/// 10 px label over a 13.3 px line. On the border, the height never enters the
/// sum.
#[test]
fn the_birth_size_floats_too_because_the_label_left_the_box() {
    let g = crawrad_component::text_line::floating_label(10.0);
    let marks = texts(&marks_of("Nome fantasia", "Andrade", "", 24.0));
    assert_eq!(
        marks.len(),
        2,
        "a 200x24 field has to carry its label as any other does: {marks:?}"
    );
    assert_eq!(marks[0].0, "Nome fantasia");
    assert_eq!(marks[0].1, Some(g.points));
    assert_eq!(marks[0].2, Y + g.top);
    assert_eq!(marks[1].0, "Andrade");
    assert_eq!(
        marks[1].1, None,
        "the field's own text was shrunk to make room, which option C never does"
    );
}
