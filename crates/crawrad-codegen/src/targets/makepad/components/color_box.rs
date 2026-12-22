//! Makepad component implementation for `ColorBox`: a row with the
//! swatch of the chosen colour (`<field>_swatch`) and a `DropDown` of the
//! standard colours (`<field>_list`).

use super::codegen::MakepadComponentCodegen;
use crate::identificador;
use crate::targets::makepad::{layout, state};
use crawrad_ir::{Document, Node};

/// The swatch's side, and the gap between it and the field's left edge. The
/// label's own left padding is `GUTTER + SWATCH + GUTTER`, so the colour name
/// starts after the swatch instead of under it.
const SWATCH: f32 = 14.0;
const GUTTER: f32 = 5.0;

pub struct ColorBoxCodegen;

impl MakepadComponentCodegen for ColorBoxCodegen {
    fn class(&self) -> &'static str {
        "ColorBox"
    }

    // Its id lands on a `View`, which has no `set_disabled` of its own, so
    // `enabled::apply` reaches makepad's empty default. It greys out through
    // the `{name}_dim` layer instead. See the note on `needs_dim_overlay`.
    fn needs_dim_overlay(&self) -> bool {
        true
    }

    fn struct_definition(&self) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("ColorBox").expect("ColorBox desc");
        let body = state::fields_of(desc)
            .iter()
            .map(|(n, t)| format!("    pub {n}: {t},"))
            .collect::<Vec<_>>()
            .join("\n");
        // the standard colours go out once, with the type
        format!(
            "#[derive(Debug, Clone, Default)]\npub struct ColorBox {{\n{body}\n}}\n\n{}",
            crate::targets::shared::standard_colors_const()
        )
    }

    fn emit_default(&self, node: &Node) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("ColorBox").expect("ColorBox desc");
        let body = state::inits_of(node, desc)
            .into_iter()
            .map(|(n, v)| format!("{n}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("ColorBox {{ {body} }}")
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        format!(
            "        // the swatch shows the chosen colour, the list marks it\n\
             \x20       {{\n\
             \x20           let c = self.form.{field}.selected.to_f32();\n\
             \x20           let rgba = vec4(c[0], c[1], c[2], c[3]);\n\
             \x20           self.ui.view(id!({field}_swatch)).apply_over(cx, live! {{ draw_bg: {{ color: (rgba) }} }});\n\
             \x20           if let Some(i) = CRAWRAD_STANDARD_COLORS.iter().position(|(_, s)| *s == self.form.{field}.selected)\n\
             \x20               && self.ui.drop_down(id!({field}_list)).selected_item() != i\n\
             \x20           {{\n\
             \x20               self.ui.drop_down(id!({field}_list)).set_selected_item(cx, i);\n\
             \x20           }}\n\
             \x20           crawrad_runtime_makepad::enabled::apply(cx, &self.ui, id!({field}_caret), self.form.{field}.enabled);\n\
             \x20       }}\n"
        )
    }

    fn emit_actions(
        &self,
        _doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        let change = match layout::handler(node, "on_change") {
            Some(h) => format!(
                "            if self.form.{field}.selected != before {{\n\
                 \x20               self.form.{}();\n\
                 \x20           }}\n",
                identificador(&h)?
            ),
            None => "            let _ = before;\n".to_string(),
        };
        Ok(format!(
            "        if let Some(i) = self.ui.drop_down(id!({field}_list)).selected(actions) {{\n\
             \x20           let before = self.form.{field}.selected;\n\
             \x20           if let Some((_, c)) = CRAWRAD_STANDARD_COLORS.get(i) {{\n\
             \x20               self.form.{field}.selected = *c;\n\
             \x20           }}\n\
             {change}\
             \x20       }}\n"
        ))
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
        let pos = layout::posicao(x, y);
        let name = identificador(node.name())?;
        // ONE PIECE, by the rule the maintainer stated at the ColorBox: "o
        // componente e unico, nao da para ter duas cores dentro do
        // componente". The swatch used to be a sibling of the field -- a
        // 14 px square on the FORM's background with `spacing: 4.0` between
        // them -- so the control read as two surfaces side by side.
        //
        // It is now `flow: Overlay`, the idiom already proven on the makepad
        // SpinEdit: the `DropDown` takes the whole control and keeps its own
        // outline, and the swatch paints OVER it, inside its left edge. The
        // face is a view of its own below: makepad draws the chevron UNDER the
        // drop-down's fill, so only a clear fill shows it.
        // In an Overlay the later child draws above the earlier one, so the
        // field is emitted first. The `DropDown`'s own padding is
        // `<THEME_MSPACE_1> { left: (THEME_SPACE_2), right: 22.5 }`
        // (`makepad-widgets-1.0.0/src/drop_down.rs:29`), so `right` is kept at
        // 22.5 for its chevron and `left` is widened to clear the swatch;
        // `align: { x: 0., y: 0. }` there (line 27) is top-left, so y: 0.5
        // centres the label against the swatch.
        let label_left = GUTTER + SWATCH + GUTTER;
        let labels = crawrad_ir::Color::STANDARD
            .iter()
            .map(|(n, _)| crate::literal(n))
            .collect::<Vec<_>>()
            .join(", ");
        Ok(format!(
            "            {name} = <View> {{\n\
             \x20               {pos}\n\
             \x20               width: {w}, height: {h}\n\
             \x20               flow: Overlay, align: {{ x: 0.0, y: 0.5 }}\n\
             \x20               {name}_face = <RoundedView> {{ width: Fill, height: Fill, draw_bg: {{ color: (CRAWRAD_COLOR_INPUT_BG), border_radius: (THEME_CORNER_RADIUS) }} }}\n\
             \x20               {name}_list = <DropDown> {{ width: Fill, height: Fill, margin: 0.0, draw_bg: {{ color: #0000, color_hover: #0000, color_focus: #0000, color_down: #0000, color_disabled: #0000, arrow_color: #0000, arrow_color_hover: #0000, arrow_color_focus: #0000, arrow_color_down: #0000, arrow_color_disabled: #0000 }}, align: {{ x: 0.0, y: 0.5 }}, padding: {{ top: 0.0, bottom: 0.0, left: {label_left:.1}, right: 22.5 }}, labels: [{labels}], popup_menu: {{ draw_bg: {{ color_dither: 0.0, color: (CRAWRAD_COLOR_SURFACE_ALT), border_size: 1.0, border_color_1: (CRAWRAD_COLOR_POPUP_BORDER), border_color_2: (CRAWRAD_COLOR_POPUP_BORDER) }} }} }}\n\
             \x20               {name}_swatch = <RoundedView> {{ width: {SWATCH:.1}, height: {SWATCH:.1}, margin: {{ left: {GUTTER:.1} }}, show_bg: true, draw_bg: {{ color: #000, border_radius: 2.0 }} }}\n\
             \x20               {name}_arrow = <View> {{ width: Fill, height: Fill, align: {{ x: 1.0, y: 0.5 }}, padding: {{ right: 8.0 }}, {name}_caret = <CrawradIconChevronDown> {{ width: 10.7, height: 9.4 }} }}\n\
             \x20           }}\n"
        ))
    }
}
