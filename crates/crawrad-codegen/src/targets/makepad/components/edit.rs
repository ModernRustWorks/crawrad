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
        doc: &Document,
        _reg: &crawrad_registry::Registry,
        node: &Node,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Result<String, crate::Erro> {
        emit_dsl(doc, node, x, y, w, h)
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
        // **No geometry crosses this line.** In option C the label sits ON the
        // top border and the field's text never moves, so the call needs no
        // height and no font size: everything about position and size is
        // already static in the DSL above. The option B version of this
        // emitter passed both, and a whole test existed to prove that the two
        // reads of the height agreed; C deleted the question.
        code.push_str(&format!(
            "        crawrad_runtime_makepad::edit::set_floating_label(\n\
             \x20           cx,\n\
             \x20           &self.ui,\n\
             \x20           id!({field}),\n\
             \x20           id!({field}_label),\n\
             \x20           \"{label_esc}\",\n\
             \x20           &self.form.{field}.text_hint,\n\
             \x20           &self.form.{field}.text,\n\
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

pub fn emit_dsl(
    doc: &Document,
    node: &Node,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> Result<String, crate::Erro> {
    let pos = layout::posicao(x, y);
    let name = identificador(node.name())?;
    let text = crawrad_ir::char_case::cased_for(node, layout::str_val(node, "text").unwrap_or(""));
    let text_esc = text.replace('\\', "\\\\").replace('"', "\\\"");
    let text_hint = layout::str_val(node, "text_hint").unwrap_or("");
    let hint_esc = text_hint.replace('\\', "\\\\").replace('"', "\\\"");
    // ---- the field's own floating label (#33) --------------------------------
    //
    // **The owner's option C**, chosen on 06/12/2026 over the two others in
    // the mock-up: the label lands ON the top border, half above and half
    // below, with the border INTERRUPTED behind it. So the field's own text
    // neither moves nor shrinks, and a 200x24 `Edit` at its birth size carries
    // a label exactly as a 44 px one does.
    //
    // The geometry is NOT decided here: it comes from
    // `crawrad_component::text_line::floating_label`, the one place the
    // designer canvas reads it from too. Two drawers, one sum — the rule of
    // #582.
    //
    // The price of the choice is the patch of background that cuts the border:
    // it has to be the colour of whatever is BEHIND the field, and that is why
    // this function needs the document and not only the node.
    use crawrad_component::text_line::{LABEL_INSET_X, LABEL_PAD_X, floating_label};
    let text_label = layout::str_val(node, "makepad.TextLabel").unwrap_or("");
    let label_esc = text_label.replace('\\', "\\\\").replace('"', "\\\"");
    let points = font_points(node);
    let geometry = floating_label(points);
    // Flutter's `floatingLabelBehavior: auto`, settled here for what the form
    // shows before anybody touches it: nothing has focus yet, so the label is
    // up only over content. The run time half (`edit::set_floating_label`)
    // takes it from there, and it is what answers focus.
    let floats = !text_label.is_empty() && !text.is_empty();
    // Unfloated, the label IS the placeholder — that is what makes a labelled
    // field readable before the first click. The hint only gets the inside
    // once the label has left it.
    let empty_text = if text_label.is_empty() || floats {
        hint_esc.clone()
    } else {
        label_esc.clone()
    };
    let label_points = geometry.points;
    // The label's TEXT lines up with the field's own text, so its patch of
    // background starts its own padding to the left of that.
    let label_x = x + LABEL_INSET_X - LABEL_PAD_X;
    let label_y = y + geometry.top;
    let behind = super::super::form::background_behind(doc, &node.id);
    // **Nothing of #33 is emitted for a field with no label**, and that is the
    // contract of the blank default: the DSL below comes out byte for byte
    // what it was, down to the wrapper's flow.
    let label_dsl = if text_label.is_empty() {
        String::new()
    } else {
        // **The label is a SIBLING of the field's wrapper, not a child of
        // it.** The wrapper is `Fit`, so a child half above its own top
        // edge would be laid out against a box that does not reach there;
        // the form's body is `flow: Overlay` and spans the whole form,
        // which is what a label standing ON the border needs. It also
        // leaves the wrapper byte for byte what it was.
        //
        // It comes out right AFTER its own field, so it paints over that
        // field's border. A control emitted later would paint over the
        // label — which only shows where two controls overlap, and the
        // designer does not stack fields.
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
                 \x20                   draw_text: {{ color: #a6adc8, text_style: {{ font_size: {label_points} }} }}\n\
                 \x20                   text: \"{label_esc}\"\n\
                 \x20               }}\n\
                 \x20           }}\n"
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
    // **Option C does not move the field's text**, and that is what the owner
    // bought with it: this line is the same line it was before #33.
    let top = text_top(node, h);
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
         \x20               width: Fit, height: Fit\n\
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
         \x20           }}\n\
         {label_dsl}"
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

pub fn emitir_dsl(
    doc: &Document,
    node: &Node,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> Result<String, crate::Erro> {
    emit_dsl(doc, node, x, y, w, h)
}
