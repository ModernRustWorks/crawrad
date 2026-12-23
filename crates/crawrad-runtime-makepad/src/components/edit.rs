//! Makepad Edit / TextInput component, drawn on the canvas.

use crawrad_ir::Value;
use makepad_widgets::Rect;
use makepad_widgets::makepad_math::dvec2;

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::comum::*;
use crate::components::{ComponentDrawing, Scene, fill_of, text_color};

#[crawrad_note::note("components-edit-classe")]
pub const CLASSE: &str = "Edit";

#[crawrad_note::note("components-edit-desenho")]
pub struct Desenho;

impl ComponentDrawing for Desenho {
    fn class_name(&self) -> &'static str {
        CLASSE
    }

    // The field SINKS: background darker than the paper, with an outline. And its
    // text does NOT pass through `sem_acelerador` — typed content is content, and
    // an `&` there is an `&`, as in the RXP (`crawrad-runtime-egui/src/lib.rs:2492-2498`).
    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, scene: &Scene) {
        draw_text_box(p, c, r, &c.text, scene, self.carries_floating_label());
    }

    fn carries_floating_label(&self) -> bool {
        true
    }
}

/// **How far above its box a text field draws** (#33), in px.
///
/// Half the floating label's line, when there IS one floating. The three
/// classes that carry the label — `Edit`, `MaskEdit` and `DateTimePicker` —
/// answer with this, and the clip of their own content grows by it; otherwise
/// the border the label sits on would cut it in two.
///
/// The condition is deliberately the drawing's own: no label, or an empty
/// field, and nothing is floating, so nothing needs the room.
#[crawrad_note::note("components-edit-label-overhang")]
pub fn label_overhang(c: &MakepadCtl, points: f32, text: &str) -> f32 {
    let label = match c.props.get("makepad.TextLabel") {
        Some(Value::Str(s)) => s.as_str(),
        _ => "",
    };
    if label.is_empty() || text.is_empty() {
        return 0.0;
    }
    crawrad_component::text_line::floating_label(points).height / 2.0
}

/// The label a boxed field carries, or `""`.
#[crawrad_note::note("components-edit-field-label")]
pub fn field_label(c: &MakepadCtl) -> &str {
    match c.props.get("makepad.TextLabel") {
        Some(Value::Str(s)) => s.as_str(),
        _ => "",
    }
}

/// **The FRAME of a boxed field, and the label that hangs on it** (#184).
///
/// Every boxed field draws its box through here, so the floating label of
/// #33 reaches all of them from one place -- as `InputDecoration` does in
/// Flutter, where the label belongs to the decoration of the box and not to
/// the editor inside it. What a class draws INSIDE the frame stays its own.
///
/// `content` is what the field is showing. The label floats over content and
/// sits inside the box while there is none: the half of Flutter's
/// `floatingLabelBehavior: auto` a canvas can answer, since nothing has
/// focus on a designer canvas.
#[crawrad_note::note("components-edit-draw-field-frame")]
pub fn draw_field_frame(
    p: &mut Brush,
    c: &MakepadCtl,
    r: Rect,
    content: &str,
    scene: &Scene,
    labelled: bool,
) {
    let radius = p.medida(FIELD_RADIUS as f32);
    p.rounded_box(r, fill_of(c, MAKEPAD_WIDGET_INPUT), MAKEPAD_BORDER, radius);
    // ---- the field's own floating label (#33) -------------------------------
    //
    // **The owner's option C**: the label lands ON the top border, half above
    // and half below, with the border INTERRUPTED behind it. Where it goes is
    // NOT decided here — it comes from
    // `crawrad_component::text_line::floating_label`, the very function the
    // Makepad emitter writes into the generated `live_design!`. One sum, two
    // drawers: the rule #582 was opened for.
    //
    // Nothing has focus on a designer canvas, so what it shows is the OTHER
    // half of Flutter's `auto`: the label is up over content, and inside while
    // the field is empty.
    let label = match c.props.get("makepad.TextLabel") {
        Some(Value::Str(s)) => s.as_str(),
        _ => "",
    };
    let floats = labelled && !label.is_empty() && !content.is_empty();
    if floats {
        use crawrad_component::text_line::{LABEL_INSET_X, LABEL_PAD_X, floating_label};
        let g = floating_label(p.font_points());
        // The patch that cuts the border is the colour of what is BEHIND the
        // field, which on a canvas is the paper or the container that fills
        // itself. A patch in the wrong colour is worse than no patch.
        let behind = scene.fill_behind(c);
        // The label's TEXT lines up with the field's own text, 6 px in — the
        // INPUT's padding, not the canvas's 4 px inset — so the patch starts
        // its own padding to the left of that.
        let x = r.pos.x + p.medida(LABEL_INSET_X - LABEL_PAD_X);
        let y = r.pos.y + p.medida(g.top);
        p.with_font(Some(g.points), Some(MAKEPAD_TEXT_DIM), |p| {
            let w = p.measure(label).x + 2.0 * p.medida(LABEL_PAD_X);
            // The patch goes out as a BOX and not as a background: on this
            // canvas the background layer is painted under the boxes, so a
            // background would land BEHIND the very border it has to cut.
            // Inside the boxes layer the call order decides, and the field's
            // own box went out above.
            let patch = Rect {
                pos: dvec2(x, y),
                size: dvec2(w, p.medida(g.height)),
            };
            p.rounded_box(patch, behind, behind, 0.0);
            // `write_aligned` centres the text in the area it is given and
            // clamps at zero, so an area one pixel tall pins the line's TOP at
            // `pos.y` — which is where the generated DSL puts the same line.
            let line = Rect {
                pos: dvec2(x + p.medida(LABEL_PAD_X), y),
                size: dvec2(w, 1.0),
            };
            p.write_aligned(line, label, MAKEPAD_TEXT_DIM, "taLeftJustify");
        });
    }
}

/// Where a field's text goes: Makepad's `TextInput` pads it by 6 at the sides.
pub(crate) fn text_room(p: &Brush, r: Rect) -> Rect {
    let (side, top) = (
        p.medida(crawrad_component::text_line::LABEL_INSET_X),
        p.medida(4.0),
    );
    Rect {
        pos: dvec2(r.pos.x + side, r.pos.y + top),
        size: dvec2(
            (r.size.x - side * 2.0).max(0.0),
            (r.size.y - top * 2.0).max(0.0),
        ),
    }
}

#[crawrad_note::note("components-edit-draw-text-box")]
pub fn draw_text_box(
    p: &mut Brush,
    c: &MakepadCtl,
    r: Rect,
    text: &str,
    scene: &Scene,
    labelled: bool,
) {
    draw_field_frame(p, c, r, text, scene, labelled);
    let dentro = text_room(p, r);

    let alignment = match c.props.get("alignment") {
        Some(Value::Enum(s)) | Some(Value::Str(s)) => s.as_str(),
        _ => "taLeftJustify",
    };

    let pwd_char = match c.props.get("password_char") {
        Some(Value::Str(s)) if !s.is_empty() => s.chars().next(),
        _ => None,
    };

    if !text.is_empty() {
        let display_text = if let Some(ch) = pwd_char {
            ch.to_string().repeat(text.chars().count())
        } else {
            text.to_string()
        };
        p.write_aligned(dentro, &display_text, text_color(c), alignment);
    } else {
        let text_hint = match c.props.get("text_hint") {
            Some(Value::Str(s)) => s.as_str(),
            _ => "",
        };
        // Unfloated, the LABEL is the placeholder, and the hint only gets the
        // inside once the label has left it — the same order the generated
        // `empty_text` follows. The label itself now comes from the frame
        // (#184), which is the only thing that knows about it.
        let label = field_label(c);
        let placeholder = if label.is_empty() { text_hint } else { label };
        if !placeholder.is_empty() {
            p.write_aligned(dentro, placeholder, MAKEPAD_TEXT_DIM, alignment);
        }
    }
}
