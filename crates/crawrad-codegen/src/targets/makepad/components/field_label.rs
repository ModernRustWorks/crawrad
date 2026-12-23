//! **The floating label belongs to the field's FRAME** (#184), not to the
//! `Edit` class.
//!
//! In Flutter -- where the idea came from -- the label is not a property of
//! the text editor: it hangs on `InputDecoration`, the decoration of the box
//! around the field, which is why a dropdown has one too. The reason is
//! structural, and it is the reason this module exists: every boxed field
//! emits its label through the same function, so the ComboBox, the SpinEdit
//! and the DateTimePicker get the behaviour the `Edit` got in #33 without a
//! second copy of it drifting.
//!
//! The geometry is NOT decided here either. It comes from
//! `crawrad_component::text_line::floating_label`, the one sum the designer
//! canvas reads as well -- the rule #582 was opened for.

use crawrad_ir::{Document, Node};

use super::super::layout;

/// **The DSL of a field's floating label**, or nothing at all.
///
/// `floats` is the half of Flutter's `floatingLabelBehavior: auto` that a
/// form shows before anybody touches it: nothing has focus yet, so the label
/// is up only over content. The run time half is `edit::set_floating_label`.
///
/// Returns an empty string when the field carries no label, and that is the
/// contract of the blank default: a field without one emits byte for byte
/// what it emitted before this existed.
/// **The field's floating label, decided and emitted in one call.**
///
/// Every boxed field asks the same three questions before emitting: what the
/// label says, whether it floats for a form at rest, and at what size. They
/// were written out at each call site, and the fifth copy -- the Memo's
/// (#196) -- is what pushed the duplication gate over its line. One place
/// now, which is also where the rule belongs.
///
/// `content_is_empty` is the field's own text: the label floats OVER content
/// and sits inside the box while there is none, which is the half of
/// Flutter's `auto` a form at rest can answer.
#[crawrad_note::note("field-label-label-for")]
pub(crate) fn label_for(
    doc: &Document,
    node: &Node,
    name: &str,
    x: f32,
    y: f32,
    content_is_empty: bool,
) -> String {
    let text_label = layout::str_val(node, "makepad.TextLabel").unwrap_or("");
    let floats = !text_label.is_empty() && !content_is_empty;
    let points = super::edit::font_points(node);
    floating_label_dsl(doc, node, name, x, y, points, floats)
}

/// What a field is called, for the top of the list a phone opens: its own
/// `TextLabel`, or the caption of the Label whose `FocusControl` is the field.
pub(crate) fn caption_of(doc: &Document, node: &Node) -> Option<String> {
    let own = layout::str_val(node, "makepad.TextLabel").unwrap_or("");
    if !own.is_empty() {
        return Some(own.to_string());
    }
    doc.nodes
        .values()
        .filter(|label| label.class == "Label")
        .find(|label| {
            matches!(label.props.get("focus_control"), Some(crawrad_ir::Value::Ref(id)) if *id == node.id)
        })
        .and_then(|label| layout::str_val(label, "text"))
        // the `&` marks the access key, and is not part of the name
        .map(|text| text.replace('&', "").trim_end_matches(':').to_string())
        .filter(|text| !text.is_empty())
}

/// The DSL line that names the list of `node`, or nothing when it has no name.
pub(crate) fn sheet_title_dsl(title: Option<String>) -> String {
    title.map_or_else(String::new, |title| {
        format!("                sheet_title: {}\n", crate::literal(&title))
    })
}

#[crawrad_note::note("field-label-floating-label-dsl")]
pub(crate) fn floating_label_dsl(
    doc: &Document,
    node: &Node,
    name: &str,
    x: f32,
    y: f32,
    points: f32,
    floats: bool,
) -> String {
    use crawrad_component::text_line::{LABEL_PAD_X, floating_label};

    let text_label = layout::str_val(node, "makepad.TextLabel").unwrap_or("");
    if text_label.is_empty() {
        return String::new();
    }
    let label_esc = text_label.replace('\\', "\\\\").replace('"', "\\\"");
    let geometry = floating_label(points);
    let label_points = geometry.points;
    // The label's TEXT lines up with the field's own text, so its patch of
    // background starts its own padding to the left of that.
    let label_x = x + crawrad_ir::text_margin(&node.props) - LABEL_PAD_X;
    let label_y = y + geometry.top;
    // The patch that cuts the border is the colour of what is BEHIND the
    // field. A patch in the wrong colour is worse than no patch.
    let behind = super::super::form::background_behind(doc, &node.id);
    // **The label is a SIBLING of the field's wrapper, not a child of it.**
    // The wrapper is `Fit`, so a child half above its own top edge would be
    // laid out against a box that does not reach there; the form's body is
    // `flow: Overlay` and spans the whole form, which is what a label
    // standing ON the border needs.
    //
    // It comes out right AFTER its own field, so it paints over that field's
    // border. A control emitted later would paint over the label -- which
    // only shows where two controls overlap, and the designer does not stack
    // fields.
    format!(
        "            {name}_label = <View> {{\n\
         \x20               visible: {floats}\n\
         \x20               width: Fit, height: Fit\n\
         \x20               margin: {{left: {label_x}, top: {label_y}}}\n\
         \x20               padding: {{left: {LABEL_PAD_X}, right: {LABEL_PAD_X}}}\n\
         \x20               show_bg: true\n\
         \x20               draw_bg: {{ color: {behind} }}\n\
         \x20               line = <Label> {{\n\
         \x20                   margin: 0.0, padding: 0.0\n\
         \x20                   draw_text: {{ color: (CRAWRAD_COLOR_MUTED_TEXT), text_style: {{ font_size: {label_points} }} }}\n\
         \x20                   text: \"{label_esc}\"\n\
         \x20               }}\n\
         \x20           }}\n"
    )
}

/// **What the field shows INSIDE while its label has not floated.**
///
/// Unfloated, the label IS the placeholder -- that is what makes a labelled
/// field readable before the first click. The hint only gets the inside once
/// the label has left it.
#[crawrad_note::note("field-label-inside-text")]
pub(crate) fn inside_text(node: &Node, hint_esc: &str, floats: bool) -> String {
    let text_label = layout::str_val(node, "makepad.TextLabel").unwrap_or("");
    if text_label.is_empty() || floats {
        return hint_esc.to_string();
    }
    text_label.replace('\\', "\\\\").replace('"', "\\\"")
}
