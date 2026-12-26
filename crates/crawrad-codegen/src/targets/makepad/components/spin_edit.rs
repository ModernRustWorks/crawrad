//! Makepad component implementation for `SpinEdit`: a single field frame with
//! the number left-aligned in a `TextInput` (`<field>_edit`) and the two step
//! buttons (`<field>_up`, `<field>_down`) side by side inside its right edge.

use super::codegen::MakepadComponentCodegen;
use crate::identificador;
use crate::targets::makepad::{layout, state};
use crawrad_ir::{Document, Node};

use crate::targets::makepad::shared_geometry::SPIN_STEPS as STEPS;

pub struct SpinEditCodegen;

impl MakepadComponentCodegen for SpinEditCodegen {
    fn class(&self) -> &'static str {
        "SpinEdit"
    }

    fn selects_its_text(&self) -> bool {
        true
    }

    // Its id lands on a `View`, which has no `set_disabled` of its own, so
    // `enabled::apply` reaches makepad's empty default. It greys out through
    // the `{name}_dim` layer instead. See the note on `needs_dim_overlay`.
    fn needs_dim_overlay(&self) -> bool {
        true
    }

    fn default_cursor(&self) -> &'static str {
        "text"
    }

    // The component's id sits on the outer overlay `View`; keyboard focus and
    // `release_disabled` belong on the inner `TextInput`.
    fn text_path(&self, _node: &Node, field: &str) -> String {
        format!("{field}_edit")
    }

    fn struct_definition(&self) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("SpinEdit").expect("SpinEdit desc");
        // the tab order is the form's, as for every control here
        let body = state::fields_of(desc)
            .iter()
            .map(|(n, t)| format!("    pub {n}: {t},"))
            .collect::<Vec<_>>()
            .join("\n");
        format!("#[derive(Debug, Clone, Default)]\npub struct SpinEdit {{\n{body}\n}}\n")
    }

    fn emit_default(&self, node: &Node) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("SpinEdit").expect("SpinEdit desc");
        let body = state::inits_of(node, desc)
            .into_iter()
            .map(|(n, v)| format!("{n}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("SpinEdit {{ {body} }}")
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        emit_sync_inner(field, false)
    }

    fn emit_sync_with_reg(
        &self,
        reg: &crawrad_registry::Registry,
        _doc: &Document,
        node: &Node,
        field: &str,
    ) -> String {
        let is_inheriting = crate::heirs::own_desc(reg, node).is_some();
        emit_sync_inner(field, is_inheriting)
    }

    fn emit_actions(
        &self,
        _doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        emit_actions_inner(node, field, false)
    }

    fn emit_actions_with_reg(
        &self,
        reg: &crawrad_registry::Registry,
        _doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        let is_inheriting = crate::heirs::own_desc(reg, node).is_some();
        emit_actions_inner(node, field, is_inheriting)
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
        let pos = layout::posicao(x, y);
        let name = identificador(node.name())?;
        // the number's capitals in the middle, by the Edit's rule; the
        // field takes the control's height (`Fill` drew it shorter).
        let top = super::edit::text_top(node, h);
        // ONE PIECE. The field's frame is the control's outline and the two
        // step buttons sit side by side (`flow: Right`) inside its right edge,
        // flush with zero margin and zero chrome so only the glyphs paint over
        // the field's surface. Measured on screen and in
        // `makepad-widgets-1.0.0/src/button.rs:83-187, 503-523`:
        //
        // * a 2 px margin on `{name}_steps` detached the arrow strip from the
        //   top and right edges of the field -- `margin: 0.0` sits flush;
        // * `border_radius: 0.5` exposed the field at the corners and betrayed
        //   two inner boxes -- `border_radius: 0.0` and `border_size: 0.0`
        //   remove the outline;
        // * `<Button>` fills `draw_bg` with `THEME_COLOR_OUTSET` and its state
        //   variants (`color`, `color_hover`, `color_down`, `color_focus`,
        //   `color_disabled` in `makepad-widgets-1.0.0/src/button.rs:95-99`).
        //   Zeroing all five fill uniforms to `#0000` with `border_size: 0.0`
        //   and `border_radius: 0.0` produces alpha 0 in every state so only
        //   the arrow paints over the field surface while keeping `Button` hit
        //   testing and `enabled::apply` intact;
        // * laying the buttons horizontally (`flow: Right`, `spacing: 0.0`)
        //   takes 32 px, and `right` padding reserves `STEPS + 6.0` so digits
        //   stop before the arrows.
        //
        // THE ARROWS ARE DRAWN, NOT TYPED (#89). They used to be the characters
        // `U+25B2` and `U+25BC`, which are an icon only while some font on the
        // user's machine carries them -- and when it does not, nothing says so.
        // Each button now keeps its empty caption and hit area, and the picture
        // is a sibling over it inside an overlay cell: the same arrangement
        // `crate::glyph` uses for a button's bitmap, where the button keeps
        // every click because the icon consumes no event.
        let read_only = matches!(
            node.props.get("readonly"),
            Some(crawrad_ir::Value::Bool(true))
        ) || matches!(
            node.props.get("editor_enabled"),
            Some(crawrad_ir::Value::Bool(false))
        );
        let ro_prop = if read_only {
            ", is_read_only: true"
        } else {
            ""
        };
        // The label hangs on the FRAME (#184): a SpinEdit always shows a
        // number, so it always floats.
        let label_dsl = super::field_label::floating_label_dsl(
            doc,
            node,
            &name,
            x,
            y,
            super::edit::font_points(node),
            true,
        );
        Ok(format!(
            "            {name} = <View> {{\n\
             \x20               {pos}\n\
             \x20               width: {w}, height: {h}\n\
             \x20               flow: Overlay, align: {{ x: 1.0, y: 0.0 }}\n\
             \x20               {name}_edit = <TextInput> {{ width: Fill, height: {h}, margin: 0.0, padding: {{ top: {top:.1}, bottom: 0.0, left: {left:.1}, right: {right:.1} }}, empty_text: \"\"{ro_prop} }}\n\
             \x20               {name}_steps = <View> {{\n\
             \x20                   width: {STEPS:.1}, height: Fill, flow: Right, spacing: 0.0, margin: 0.0\n\
             \x20                   {name}_up_cell = <View> {{ width: Fill, height: Fill, flow: Overlay, align: {{ x: 0.5, y: 0.5 }}\n\
             \x20                       {name}_up = <Button> {{ width: Fill, height: Fill, margin: 0.0, padding: 0.0, text: \"\", draw_bg: {{ border_radius: 0.0, border_size: 0.0, color: #0000, color_hover: #0000, color_down: #0000, color_focus: #0000, color_disabled: #0000 }} }}\n\
             \x20                       {name}_up_icon = <CrawradIconChevronUp> {{ }}\n\
             \x20                   }}\n\
             \x20                   {name}_down_cell = <View> {{ width: Fill, height: Fill, flow: Overlay, align: {{ x: 0.5, y: 0.5 }}\n\
             \x20                       {name}_down = <Button> {{ width: Fill, height: Fill, margin: 0.0, padding: 0.0, text: \"\", draw_bg: {{ border_radius: 0.0, border_size: 0.0, color: #0000, color_hover: #0000, color_down: #0000, color_focus: #0000, color_disabled: #0000 }} }}\n\
             \x20                       {name}_down_icon = <CrawradIconChevronDown> {{ }}\n\
             \x20                   }}\n\
             \x20               }}\n\
             \x20           }}\n\
             {label_dsl}",
            left = crawrad_ir::text_margin(&node.props),
            right = STEPS + 6.0,
        ))
    }
}

fn emit_sync_inner(field: &str, is_inheriting: bool) -> String {
    let shown = if is_inheriting {
        format!("self.form.{field}_ext.display(self.form.{field}.value)")
    } else {
        format!("self.form.{field}.value.to_string()")
    };
    format!(
        // `enabled` is NOT folded in here (same rule as `util::text_input_flags_sync`):
        // a read-only control keeps focus, caret and selection and refuses only the
        // edit, while a disabled control loses focus via `release_disabled` and is
        // dimmed by the `{field}_dim` layer.
        "        // the number, typed only when writable and EditorEnabled\n\
         \x20       {{\n\
         \x20           let ti = self.ui.text_input(id!({field}_edit));\n\
         \x20           let shown = {shown};\n\
         \x20           if ti.text() != shown {{\n\
         \x20               ti.set_text(cx, &shown);\n\
         \x20           }}\n\
         \x20           let read_only = self.form.{field}.readonly || !self.form.{field}.editor_enabled;\n\
         \x20           if ti.is_read_only() != read_only {{\n\
         \x20               ti.set_is_read_only(cx, read_only);\n\
         \x20           }}\n\
         \x20           crawrad_runtime_makepad::enabled::apply(cx, &self.ui, id!({field}_up), self.form.{field}.enabled);\n\
         \x20           crawrad_runtime_makepad::enabled::apply(cx, &self.ui, id!({field}_down), self.form.{field}.enabled);\n\
         \x20           // the DRAWN arrow follows the button it sits over: a font\n\
         \x20           // character never could, and a bright arrow on a dead\n\
         \x20           // field is the lie this replaces\n\
         \x20           crawrad_runtime_makepad::enabled::apply(cx, &self.ui, id!({field}_up_icon), self.form.{field}.enabled);\n\
         \x20           crawrad_runtime_makepad::enabled::apply(cx, &self.ui, id!({field}_down_icon), self.form.{field}.enabled);\n\
         \x20       }}\n"
    )
}

fn emit_actions_inner(
    node: &Node,
    field: &str,
    is_inheriting: bool,
) -> Result<String, crate::Erro> {
    let change = match (is_inheriting, layout::handler(node, "on_change")) {
        (true, Some(h)) => format!(
            "            if self.form.{field}.value != before {{\n\
             \x20               self.form.{field}_ext.changed(self.form.{field}.value);\n\
             \x20               self.form.{}();\n\
             \x20           }}\n",
            identificador(&h)?
        ),
        (true, None) => format!(
            "            if self.form.{field}.value != before {{\n\
             \x20               self.form.{field}_ext.changed(self.form.{field}.value);\n\
             \x20           }}\n"
        ),
        (false, Some(h)) => format!(
            "            if self.form.{field}.value != before {{\n\
             \x20               self.form.{}();\n\
             \x20           }}\n",
            identificador(&h)?
        ),
        (false, None) => String::new(),
    };
    let before = if change.is_empty() {
        String::new()
    } else {
        format!("            let before = self.form.{field}.value;\n")
    };
    let parse_cond = if is_inheriting {
        format!("let Some(v) = self.form.{field}_ext.parse(&typed)")
    } else {
        "let Ok(v) = typed.trim().parse::<i64>()".to_string()
    };
    // a step up, a step down, or a number typed in; then the range
    Ok(format!(
        "        {{\n\
         \x20           let step = self.form.{field}.increment.max(1);\n\
         \x20           let mut moved = false;\n\
         {before}\
         \x20           if self.ui.button(id!({field}_up)).clicked(actions) {{\n\
         \x20               self.form.{field}.value = self.form.{field}.value.saturating_add(step);\n\
         \x20               moved = true;\n\
         \x20           }}\n\
         \x20           if self.ui.button(id!({field}_down)).clicked(actions) {{\n\
         \x20               self.form.{field}.value = self.form.{field}.value.saturating_sub(step);\n\
         \x20               moved = true;\n\
         \x20           }}\n\
         \x20           if let Some(typed) = self.ui.text_input(id!({field}_edit)).changed(actions)\n\
         \x20               && {parse_cond}\n\
         \x20           {{\n\
         \x20               self.form.{field}.value = v;\n\
         \x20               moved = true;\n\
         \x20           }}\n\
         \x20           // both 0: no range, as in the classic RAD IDE\n\
         \x20           if moved && (self.form.{field}.min_value != 0 || self.form.{field}.max_value != 0) {{\n\
         \x20               self.form.{field}.value = self.form.{field}.value.clamp(self.form.{field}.min_value, self.form.{field}.max_value.max(self.form.{field}.min_value));\n\
         \x20           }}\n\
         {change}\
         \x20       }}\n"
    ))
}
