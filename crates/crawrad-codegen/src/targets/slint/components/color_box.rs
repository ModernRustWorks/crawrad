//! Slint component implementation for `ColorBox`.

use super::{codegen::SlintComponentCodegen, util};
use crate::{identificador, targets::slint::layout};
use crawrad_ir::{Document, Node, Value};

pub struct ColorBoxCodegen;

impl SlintComponentCodegen for ColorBoxCodegen {
    fn class(&self) -> &'static str {
        "ColorBox"
    }

    fn struct_definition(&self) -> String {
        let desc = crawrad_registry::components::color_box::color_box();
        let mut fields = util::common_control_fields();
        // `Color` comes from `crawrad_runtime::prelude::*`, which the file
        // already imports and every other component here already uses. The
        // long `crawrad_ir::` path was this one file's alone, and it named a
        // crate the generated project does not depend on (#75).
        fields.push("    pub selected: Color,".to_string());
        fields.extend(util::catalogue_fields(
            &desc,
            &["visible", "enabled", "selected"],
        ));
        let body = fields.join("\n");
        format!(
            "#[derive(Debug, Clone, Default)]\npub struct ColorBox {{\n{body}\n}}\n\n{}",
            crate::targets::shared::standard_colors_const()
        )
    }

    fn emit_default(&self, node: &Node) -> String {
        let vis = layout::is_visible(node);
        let en = layout::is_enabled(node);
        let selected = match node.props.get("selected") {
            Some(Value::Color(c)) => format!("Color::rgb({}, {}, {})", c.r, c.g, c.b),
            _ => "Color::rgb(0, 0, 0)".to_string(),
        };
        let mut inits = vec![
            format!("visible: {vis}"),
            format!("enabled: {en}"),
            format!("selected: {selected}"),
        ];
        let desc = crawrad_registry::components::color_box::color_box();
        inits.extend(util::catalogue_inits(
            node,
            &desc,
            &["visible", "enabled", "selected"],
        ));
        let body = inits.join(", ");
        format!("ColorBox {{ {body} }}")
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        // The swatch used to carry the design-time colour baked in at
        // generation, so picking "Green" changed the state and the square
        // stayed black. slint is retained: the state has to be pushed.
        format!(
            "        {{
                         if let Ok(app_guard) = app.lock() {{
                             let c = app_guard.form.{field}.selected;
                             window.set_{field}_color(slint::Color::from_rgb_u8(c.r, c.g, c.b));
                         }}
                     }}
"
        )
    }

    fn emit_actions(
        &self,
        // color_box action target
        _doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        // color_box on_change handler
        let on_change_call = util::format_handler_call(node, "on_change")?;
        let tail = util::emit_sync_tail(16);
        let lock_body = if on_change_call.is_empty() {
            format!(
                "                if let Ok(mut f) = form.lock()\n\
                 \x20                   && let Some((_, c)) = CRAWRAD_STANDARD_COLORS.iter().find(|(n, _)| *n == val.as_str())\n\
                 \x20               {{\n\
                 \x20                   f.form.{field}.selected = *c;\n\
                 \x20               }}\n"
            )
        } else {
            format!(
                "                if let Ok(mut f) = form.lock() {{\n\
                 \x20                   if let Some((_, c)) = CRAWRAD_STANDARD_COLORS.iter().find(|(n, _)| *n == val.as_str()) {{\n\
                 \x20                       f.form.{field}.selected = *c;\n\
                 \x20                   }}\n\
                 {on_change_call}\
                 \x20               }}\n"
            )
        };
        Ok(format!(
            "        {{\n\
             \x20           let form = app.clone();\n\
             \x20           let weak = window.as_weak();\n\
             \x20           window.on_{field}_changed(move |val| {{\n\
             {lock_body}\
             {tail}\
             \x20           }});\n\
             \x20       }}\n"
        ))
    }

    fn emit_slint(
        &self,
        // color_box document reference
        _doc: &Document,
        _reg: &crawrad_registry::Registry,
        node: &Node,
        // color_box layout bounds
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Result<String, crate::Erro> {
        // color_box component name
        let name = identificador(node.name())?;
        let selected_color = match node.props.get("selected") {
            Some(Value::Color(c)) => *c,
            _ => crawrad_ir::Color::rgb(0, 0, 0),
        };
        let _hex = selected_color.to_hex();
        let selected_name = crawrad_ir::Color::STANDARD
            .iter()
            .find(|(_, c)| *c == selected_color)
            .map(|(n, _)| *n)
            .unwrap_or("Custom");
        let labels: Vec<String> = crawrad_ir::Color::STANDARD
            .iter()
            .map(|(n, _)| format!("\"{}\"", n))
            .collect();
        let labels_slice = labels.join(", ");
        let en = layout::is_enabled(node);

        let mut out = util::emit_container_header_on(
            node,
            x,
            y,
            w,
            h,
            4.0,
            false,
            // the field inside paints itself with this token; the
            // container must match it or the control reads as two colours
            "Palette.control-background",
        )?;
        out.push_str("            HorizontalLayout {\n");
        out.push_str("                padding-left: 4px;\n");
        out.push_str("                padding-right: 4px;\n");
        out.push_str("                spacing: 6px;\n");
        // No `alignment: center` here. A centred layout does not stretch its
        // children, so the ComboBox sat at its natural width and the
        // container showed through beside it -- the control read as two
        // colours with a strip down one side. Without it the ComboBox fills
        // the width left by the swatch and the surface is continuous.
        // Centred the same way the radio dot is: a fixed-height child of a
        // HorizontalLayout is not vertically centred on its own.
        out.push_str("                VerticalLayout {\n");
        out.push_str("                    alignment: center;\n");
        out.push_str(&format!("                {name}_swatch := Rectangle {{\n"));
        out.push_str("                    width: 16px;\n");
        out.push_str("                    height: 16px;\n");
        out.push_str(&format!(
            "                    background: root.{name}_color;\n"
        ));
        out.push_str("                    border-width: 1px;\n");
        out.push_str("                    border-color: Palette.foreground.darker(0.4);\n");
        out.push_str("                    border-radius: 2px;\n");
        out.push_str("                }\n");
        out.push_str("                }\n");
        out.push_str(&format!("                {name}_combo := ComboBox {{\n"));
        out.push_str("                    horizontal-stretch: 1;\n");
        out.push_str(&format!("                    model: [{labels_slice}];\n"));
        out.push_str(&format!(
            "                    current-value: \"{selected_name}\";\n"
        ));
        if !en {
            out.push_str("                    enabled: false;\n");
        }
        out.push_str(&format!(
            "                    selected(val) => {{ root.{name}_changed(val); }}\n"
        ));
        out.push_str("                }\n");
        out.push_str("            }\n");
        out.push_str("        }\n");
        Ok(out)
    }

    fn slint_callbacks(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        vec![format!("callback {name}_changed(string);")]
    }

    fn slint_properties(&self, node: &Node) -> Vec<String> {
        let hex = match node.props.get("selected") {
            Some(crawrad_ir::Value::Color(c)) => c.to_hex(),
            _ => crawrad_ir::Color::rgb(0, 0, 0).to_hex(),
        };
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        vec![format!("in-out property <color> {name}_color: {hex};")]
    }

    fn std_widgets(&self) -> &'static [&'static str] {
        &["ComboBox"]
    }
}
