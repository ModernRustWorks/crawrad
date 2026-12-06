//! Makepad component implementation for `Edit`.

use super::codegen::MakepadComponentCodegen;
use super::util::{self, FIELD_TEXT};
use crate::identificador;
use crate::targets::makepad::layout;
use crawrad_ir::{Document, Node};

pub struct EditCodegen;

impl MakepadComponentCodegen for EditCodegen {
    fn class(&self) -> &'static str {
        "Edit"
    }

    fn default_cursor(&self) -> &'static str {
        "text"
    }

    fn enter_key(&self) -> super::EnterKey {
        super::EnterKey::Swallowed
    }

    fn struct_definition(&self) -> String {
        struct_definition()
    }

    fn emit_default(&self, node: &Node) -> String {
        emit_default(node)
    }

    fn emit_sync(&self, doc: &Document, node: &Node, field: &str) -> String {
        emit_sync(doc, node, field)
    }

    fn emit_actions(
        &self,
        doc: &Document,
        node: &Node,
        field: &str,
        emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        emit_actions(doc, node, field, emitted)
    }

    fn emit_dsl(
        &self,
        _doc: &Document,
        _reg: &crawrad_registry::Registry,
        node: &Node,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Result<String, crate::Erro> {
        emit_dsl(node, x, y, w, h)
    }
}

pub fn struct_definition() -> String {
    struct_of(&crawrad_registry::components::edit())
}

#[crawrad_note::note("targets-makepad-components-edit-struct-of")]
pub fn struct_of(desc: &crawrad_registry::ComponentDesc) -> String {
    let mut fields = util::common_control_fields();
    fields.push(FIELD_TEXT.to_string());
    fields.extend(util::catalogue_fields(
        desc,
        &["visible", "enabled", "text"],
    ));
    let body = fields.join("\n");
    format!(
        "#[derive(Debug, Clone, Default)]\npub struct {} {{\n{body}\n}}\n",
        desc.class
    )
}

pub fn emit_default(node: &Node) -> String {
    let text = format!("{}.to_string()", cased_text_literal(node));
    default_of(node, &crawrad_registry::components::edit(), &text)
}

#[crawrad_note::note("targets-makepad-components-edit-cased-text-literal")]
pub fn cased_text_literal(node: &Node) -> String {
    crate::literal(&crawrad_ir::char_case::cased_for(node, &layout::text(node)))
}

#[crawrad_note::note("targets-makepad-components-edit-default-of")]
pub fn default_of(node: &Node, desc: &crawrad_registry::ComponentDesc, text: &str) -> String {
    let mut inits = util::common_control_inits(node);
    inits.push(format!("text: {text}"));
    inits.extend(util::catalogue_inits(
        node,
        desc,
        &["visible", "enabled", "text"],
    ));
    let body = inits.join(", ");
    format!("{} {{ {body} }}", desc.class)
}

pub fn emit_sync(_doc: &Document, node: &Node, field: &str) -> String {
    let mut code = format!(
        "        let ti = self.ui.text_input(id!({field}));\n\
         \x20       if ti.text() != self.form.{field}.text {{\n\
         \x20           ti.set_text(cx, &self.form.{field}.text);\n\
         \x20       }}\n"
    );
    code.push_str(&util::text_input_flags_sync(field, true));
    code.push_str(&format!(
        "        if self.form.{field}.numbers_only {{\n\
         \x20           crawrad_runtime_makepad::edit::set_numbers_only(cx, &ti, true);\n\
         \x20       }}\n\
         \x20       crawrad_runtime_makepad::edit::set_text_hint(cx, &ti, &self.form.{field}.text_hint);\n\
         \x20       crawrad_runtime_makepad::edit::set_alignment(cx, &ti, &self.form.{field}.alignment);\n"
    ));
    // ---- the floating label of #33 ------------------------------------------
    //
    // Emitted ONLY for a field that has one, so a form with no label gets the
    // same `sync` it got before. `makepad.TextLabel` is a design-time key
    // (ADR 0002's prefix: the other targets are frozen and do not draw it), so
    // the label travels as a LITERAL and there is no struct field to read.
    //
    // It is this call, and not the line above, that owns `empty_text` from
    // here on: unfloated, the label IS the placeholder. Two writers of one
    // property would be two truths, so the call writes it last.
    let text_label = layout::str_val(node, "makepad.TextLabel").unwrap_or("");
    if !text_label.is_empty() {
        let label_esc = text_label.replace('\\', "\\\\").replace('"', "\\\"");
        // **The height has to be the one the DSL above was written with**, or
        // the first sync would move a label the DSL had already placed.
        //
        // Measured, not assumed: `form.rs` hands `emit_dsl` the rect of
        // `Document::rect_in_form`, which shifts x and y through the
        // containers and passes `w` and `h` through untouched
        // (`crawrad-ir/src/lib.rs`, `rect_in_form`). So the node's own height
        // IS that height, for a control inside a container too, and
        // `the_sync_reads_the_same_height_the_dsl_was_written_with` is the
        // test that keeps it that way if that function ever starts computing
        // a size.
        let h = node.rect().map_or(24.0, |r| r.h);
        let points = font_points(node);
        code.push_str(&format!(
            "        crawrad_runtime_makepad::edit::set_floating_label(\n\
             \x20           cx,\n\
             \x20           &self.ui,\n\
             \x20           id!({field}),\n\
             \x20           id!({field}_label),\n\
             \x20           \"{label_esc}\",\n\
             \x20           &self.form.{field}.text_hint,\n\
             \x20           &self.form.{field}.text,\n\
             \x20           {h:.1},\n\
             \x20           {points:.1},\n\
             \x20       );\n"
        ));
    }
    code
}

pub fn emit_actions(
    document: &Document,
    node: &Node,
    field: &str,
    _emitted: &[&Node],
) -> Result<String, crate::Erro> {
    actions_of(document, node, field, "")
}

#[crawrad_note::note("targets-makepad-components-edit-actions-of")]
pub fn actions_of(
    document: &Document,
    node: &Node,
    field: &str,
    hold: &str,
) -> Result<String, crate::Erro> {
    let mut code = String::new();
    let on_change_call = match layout::handler(node, "on_change") {
        Some(h) => {
            let h_name = identificador(&h)?;
            format!("            self.form.{h_name}();\n")
        }
        None => String::new(),
    };
    let wb = crate::targets::data_binding::makepad_writeback(document, node)?;
    code.push_str(&format!(
        "        if let Some(_val) = self.ui.text_input(id!({field})).changed(actions) {{\n\
         \x20           let _val = crawrad_runtime_makepad::memo::hold_to(cx, &self.ui.text_input(id!({field})), &_val, self.form.{field}.max_length).unwrap_or(_val);\n\
         \x20           let _val = crawrad_runtime_makepad::edit::hold_case(cx, &self.ui.text_input(id!({field})), &_val, &self.form.{field}.char_case).unwrap_or(_val);\n\
         {hold}\
         \x20           self.form.{field}.text = _val;\n\
         {wb}\
         {on_change_call}\
         \x20       }}\n"
    ));
    if let Some(h) = layout::handler(node, "on_return") {
        let h_name = identificador(&h)?;
        code.push_str(&format!(
            "        if self.ui.text_input(id!({field})).returned(actions).is_some() {{\n\
             \x20           self.form.{h_name}();\n\
             \x20       }}\n"
        ));
    }
    Ok(code)
}

pub fn emit_dsl(node: &Node, x: f32, y: f32, w: f32, h: f32) -> Result<String, crate::Erro> {
    let pos = layout::posicao(x, y);
    let name = identificador(node.name())?;
    let text = crawrad_ir::char_case::cased_for(node, layout::str_val(node, "text").unwrap_or(""));
    let text_esc = text.replace('\\', "\\\\").replace('"', "\\\"");
    let text_hint = layout::str_val(node, "text_hint").unwrap_or("");
    let hint_esc = text_hint.replace('\\', "\\\\").replace('"', "\\\"");
    // ---- the field's own floating label (#33) --------------------------------
    //
    // The geometry is NOT decided here: it comes from
    // `crawrad_component::text_line::floating_label`, the one place the
    // designer canvas reads it from too. Two drawers, one sum — the rule of
    // #582.
    let text_label = layout::str_val(node, "makepad.TextLabel").unwrap_or("");
    let label_esc = text_label.replace('\\', "\\\\").replace('"', "\\\"");
    let points = font_points(node);
    let geometry = crawrad_component::text_line::floating_label(h, points);
    // Flutter's `floatingLabelBehavior: auto`, settled here for what the form
    // shows before anybody touches it: nothing has focus yet, so the label is
    // up only over content. The run time half (`edit::set_floating_label`)
    // takes it from there, and it is what answers focus.
    let floats = !text_label.is_empty() && geometry.is_some() && !text.is_empty();
    // Unfloated, the label IS the placeholder — that is what makes a labelled
    // field readable before the first click. The hint only gets the inside
    // once the label has left it.
    let empty_text = if text_label.is_empty() || floats {
        hint_esc.clone()
    } else {
        label_esc.clone()
    };
    let (label_points, label_top) = match geometry {
        Some(g) => (g.points, g.label_top),
        // No room for two lines in this box: the label never floats here, so
        // what is emitted is a widget that stays hidden. It is still emitted,
        // because `set_floating_label` is what decides, and it decides over
        // the same geometry.
        None => (points * crawrad_component::text_line::FLOAT_SCALE, 1.0),
    };
    let label_x = x + 6.0;
    let label_y = y + label_top;
    // **Nothing of #33 is emitted for a field with no label**, and that is the
    // contract of the blank default: the DSL below comes out byte for byte
    // what it was, down to the wrapper's flow.
    let (wrapper_flow, label_dsl) = if text_label.is_empty() {
        (String::new(), String::new())
    } else {
        (
            // With two children the default flow would lay the label AFTER the
            // input instead of over it. Overlay starts both at the wrapper's
            // origin, so each lands where its own margin says — which is how
            // the input already landed when it was the only child.
            ", flow: Overlay".to_string(),
            format!(
                "            \x20   {name}_label = <View> {{\n\
                 \x20                   visible: {floats}\n\
                 \x20                   width: Fit, height: Fit\n\
                 \x20                   margin: {{left: {label_x}, top: {label_y}}}\n\
                 \x20                   line = <Label> {{\n\
                 \x20                       margin: 0.0, padding: 0.0\n\
                 \x20                       draw_text: {{ color: #a6adc8, text_style: {{ font_size: {label_points} }} }}\n\
                 \x20                       text: \"{label_esc}\"\n\
                 \x20                   }}\n\
                 \x20               }}\n"
            ),
        )
    };
    let flags = util::text_input_flags(node);
    let numeric = if matches!(
        node.props.get("numbers_only"),
        Some(crawrad_ir::Value::Bool(true))
    ) {
        "                is_numeric_only: true\n"
    } else {
        ""
    };
    let alignment = match node.props.get("alignment") {
        Some(crawrad_ir::Value::Enum(s)) | Some(crawrad_ir::Value::Str(s)) => s.as_str(),
        _ => "taLeftJustify",
    };
    let ax = match alignment {
        "taCenter" => 0.5,
        "taRightJustify" => 1.0,
        _ => 0.0,
    };
    let align_dsl = if ax > 0.0 {
        format!("                label_align: {{ x: {ax:.1}, y: 0.0 }}\n")
    } else {
        String::new()
    };
    // the line sits with its CAPITALS in the middle of the box, by the
    // one rule the runtime's own controls use; the theme's top padding put it
    // against the top of a fixed-height Edit.
    let top = match geometry {
        Some(g) if floats => g.text_top,
        _ => text_top(node, h),
    };
    let mut dsl = String::new();
    dsl.push_str(&format!(
        // A bare `TextInput` goes on being painted after `visible: false`:
        // its `set_visible` is makepad's empty default. So it is wrapped in a
        // `<View>`, which does honour it, and visibility is driven there.
        //
        // The wrapper is `Fit` and carries NO geometry of its own: the form's
        // body is `flow: Overlay`, so the leaf keeps its own margin and size
        // and lands exactly where it did. That is deliberate — the anchors
        // invariant requires the rect to stay on the widget named after the
        // control, which is the leaf.
        "            {name}_vis = <View> {{\n\
         \x20               width: Fit, height: Fit{wrapper_flow}\n\
         \x20               {name} = <TextInput> {{\n\
         \x20                   {pos}\n\
         \x20                   width: {w}, height: {h}\n\
         \x20                   padding: {{ top: {top:.1}, bottom: 0.0, left: 6.0, right: 6.0 }}\n\
         \x20                   empty_text: \"{empty_text}\"\n\
         \x20                   text: \"{text_esc}\"\n\
         {flags}\
         {numeric}\
         {align_dsl}\
         \x20               }}\n\
         {label_dsl}\
         \x20           }}\n"
    ));
    Ok(dsl)
}

#[crawrad_note::note("targets-makepad-components-edit-text-top")]
pub fn text_top(node: &Node, h: f32) -> f32 {
    use crawrad_component::text_line::{cap_centred_top, font_px};
    cap_centred_top(h, font_px(font_points(node))).max(0.0)
}

#[crawrad_note::note("targets-makepad-components-edit-font-points")]
fn font_points(node: &Node) -> f32 {
    let own_font = crate::targets::shared::parenting::uses_own_font(node);
    match node.props.get("font") {
        Some(crawrad_ir::Value::Font(f)) if own_font && f.size > 0.0 => f.size,
        _ => 10.0,
    }
}

pub fn emitir_dsl(node: &Node, x: f32, y: f32, w: f32, h: f32) -> Result<String, crate::Erro> {
    emit_dsl(node, x, y, w, h)
}
