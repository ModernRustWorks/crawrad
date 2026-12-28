//! **The run time half of the `Edit`**: text alignment and helpers.

use crawrad_note::note;
use makepad_widgets::makepad_draw::text::selection::Cursor;
use makepad_widgets::*;

#[note("edit-align-x-of")]
pub fn align_x_of(alignment: &str) -> f64 {
    match alignment {
        "taCenter" => 0.5,
        "taRightJustify" => 1.0,
        _ => 0.0,
    }
}

#[note("edit-set-alignment")]
pub fn set_alignment(cx: &mut Cx, input: &TextInputRef, alignment: &str) {
    let ax = align_x_of(alignment);
    input.apply_over(
        cx,
        live! {
            label_align: { x: (ax) }
        },
    );
}

#[note("edit-set-numbers-only")]
pub fn set_numbers_only(cx: &mut Cx, input: &TextInputRef, numbers_only: bool) {
    input.apply_over(
        cx,
        live! {
            is_numeric_only: (numbers_only)
        },
    );
}

#[note("edit-set-text-hint")]
pub fn set_text_hint(cx: &mut Cx, input: &TextInputRef, text_hint: &str) {
    input.apply_over(
        cx,
        live! {
            empty_text: (text_hint)
        },
    );
}

/// Drives the field's own floating label (#33).
///
/// Whether it shows, what it says, and what the empty field says.
///
/// # Why this is one call and not three lines of generated code
///
/// Three things move together here — the label's visibility, the label's text
/// and the input's `empty_text` — and all three answer the SAME question: has
/// the label floated? Emitting the question three times would be three chances
/// for the generated form to hold two opinions at once (ADR 0036: the
/// behaviour lives in the box, the generator emits a call).
///
/// # What is NOT here, and why
///
/// Geometry. In the owner's option C the label sits ON the field's top border,
/// so **the field's text never moves**: there is no padding to switch, no
/// height to know and no font size to compute at run time. All of that is
/// static in the `live_design!` the generator writes, from the one geometry in
/// [`crawrad_component::text_line::floating_label`]. The first version of this
/// function took `box_h` and `points` for a reserved band inside the frame
/// (option B) and switched the input's padding; the owner chose C, and the two
/// parameters went with it.
///
/// # The rule, which is Flutter's `floatingLabelBehavior: auto`
///
/// - no label: nothing of this happens, and the field is what it was before
///   #33 — the contract of the blank default;
/// - label, field empty and unfocused: the label is INSIDE, as the
///   placeholder, and `text_hint` waits its turn;
/// - label, with focus or content: the label is up on the border and the
///   inside goes back to `text_hint`.
///
/// # Examples
///
/// The one line the generated `sync` writes per field:
///
/// ```ignore
/// crawrad_runtime_makepad::edit::set_floating_label(
///     cx,
///     &self.ui,
///     id!(edt_name),
///     id!(edt_name_label),
///     "Nome fantasia",
///     &self.form.edt_name.text_hint,
///     &self.form.edt_name.text,
/// );
/// ```
#[note("edit-set-floating-label")]
pub fn set_floating_label(
    cx: &mut Cx,
    ui: &WidgetRef,
    field: &[LiveId],
    label: &[LiveId],
    label_text: &str,
    hint: &str,
    text: &str,
) {
    let input = ui.text_input(field);
    // The visibility is driven on the wrapping `View` and not on the `Label`:
    // `Widget::set_visible` has an empty default body in Makepad 1.0.0
    // (`widget.rs`), so a widget that does not override it accepts the call
    // and goes on being painted. `View` overrides it; that is the same reason
    // the `TextInput` sits inside one.
    let holder = ui.view(label);

    if label_text.is_empty() {
        holder.set_visible(cx, false);
        set_text_hint(cx, &input, hint);
        return;
    }

    let floats = crate::tabs::focused(cx, &input) || !text.is_empty();
    holder.set_visible(cx, floats);
    if floats {
        holder.label(id!(line)).set_text(cx, label_text);
    }
    // Unfloated, the label occupies the inside; floated, it gives it back.
    set_text_hint(cx, &input, if floats { hint } else { label_text });
}

#[note("edit-hold-case")]
pub fn hold_case(cx: &mut Cx, input: &TextInputRef, text: &str, char_case: &str) -> Option<String> {
    let turned = crawrad_ir::char_case::char_cased(text, char_case);
    if turned == text {
        return None;
    }
    let index = if turned.len() == text.len() {
        input.cursor().index
    } else {
        turned.len()
    };
    input.set_text(cx, &turned);
    put_caret(cx, input, index);
    Some(turned)
}

#[note("edit-hold-mask")]
pub fn hold_mask(
    cx: &mut Cx,
    input: &TextInputRef,
    before: &str,
    text: &str,
    edit_mask: &str,
) -> Option<String> {
    let mask = crawrad_runtime::mask::EditMask::parse(edit_mask);
    if mask.is_empty() {
        return None;
    }
    let caret = input.cursor().index.min(text.len());
    let typed_at = text
        .get(..caret)
        .map_or(text.chars().count(), |b| b.chars().count());
    let (shaped, next_caret_char) = mask.hold_edit(before, text, typed_at);
    let next_caret = shaped
        .char_indices()
        .nth(next_caret_char)
        .map_or(shaped.len(), |(byte, _)| byte);
    if shaped != text {
        input.set_text(cx, &shaped);
    }
    put_caret(cx, input, next_caret);
    Some(shaped)
}

#[note("edit-put-caret")]
pub fn put_caret(cx: &mut Cx, input: &TextInputRef, index: usize) {
    input.set_cursor(
        cx,
        Cursor {
            index,
            prefer_next_row: false,
        },
        false,
    );
}

#[note("edit-step-date-time-input")]
pub fn step_date_time_input(
    cx: &mut Cx,
    input: &TextInputRef,
    event: &Event,
    kind: &str,
    date_time: &mut String,
    min_date: &str,
    max_date: &str,
) -> bool {
    let Event::KeyDown(key) = event else {
        return false;
    };
    if key.key_code != KeyCode::ArrowUp && key.key_code != KeyCode::ArrowDown {
        return false;
    }
    if !crate::tabs::focused(cx, input) || input.is_read_only() {
        return false;
    }
    let up = key.key_code == KeyCode::ArrowUp;
    let kind = crawrad_runtime::date_time::DateTimeKind::parse_kind(kind);
    let text = input.text();
    let caret_byte = input.cursor().index.min(text.len());
    let caret_char = text
        .get(..caret_byte)
        .map_or(text.chars().count(), |b| b.chars().count());

    if let Some(iso) = crawrad_runtime::date_time::shown_to_iso(kind, &text)
        && let Some(stepped) =
            crawrad_runtime::date_time::step_iso(kind, &iso, caret_char, up, min_date, max_date)
    {
        *date_time = stepped;
        let shown = crawrad_runtime::date_time::iso_to_shown(kind, date_time);
        input.set_text(cx, &shown);
        let next_caret = shown
            .char_indices()
            .nth(caret_char)
            .map_or(shown.len(), |(byte, _)| byte);
        put_caret(cx, input, next_caret);
        return true;
    }
    false
}

#[cfg(test)]
#[path = "test/edit/test.rs"]
mod tests;
