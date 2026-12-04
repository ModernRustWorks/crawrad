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
        // Slint is retained: push swatch colour, label and enabled state so
        // picking a colour or mutating state from code updates the surface.
        format!(
            "        {{\n\
             \x20           if let Ok(app_guard) = app.lock() {{\n\
             \x20               let c = app_guard.form.{field}.selected;\n\
             \x20               window.set_{field}_color(slint::Color::from_rgb_u8(c.r, c.g, c.b));\n\
             \x20               let label = CRAWRAD_STANDARD_COLORS\n\
             \x20                   .iter()\n\
             \x20                   .find(|(_, sc)| sc.r == c.r && sc.g == c.g && sc.b == c.b)\n\
             \x20                   .map(|(n, _)| *n)\n\
             \x20                   .unwrap_or(\"Custom\");\n\
             \x20               if window.get_{field}_label().as_str() != label {{\n\
             \x20                   window.set_{field}_label(label.into());\n\
             \x20               }}\n\
             \x20               window.set_{field}_enabled(app_guard.form.{field}.enabled);\n\
             \x20           }}\n\
             \x20       }}\n"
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
        let lookup = "CRAWRAD_STANDARD_COLORS.iter().find(|(n, _)| *n == val.as_str())";
        // The generated crate is `edition = "2024"`, `rust-version = "1.88"`
        // (`dependencies.rs:292`), so `let` chains are available.
        //
        // When `on_change` is wired, it runs AFTER the colour lookup so it
        // fires whether or not `val` matched a standard colour; collapsing the
        // lookup into the outer `let` chain would stop `on_change` from firing
        // on a miss. When `on_change` is unwired, nothing follows the inner
        // block, so folding the lookup into one `let` chain preserves behaviour
        // and avoids `clippy::collapsible_if`.
        let lock_body = if on_change_call.is_empty() {
            format!(
                "                if let Ok(mut f) = form.lock()\n\
                 \x20                   && f.form.{field}.enabled\n\
                 \x20                   && !f.form.{field}.readonly\n\
                 \x20                   && let Some((_, c)) = {lookup}\n\
                 \x20               {{\n\
                 \x20                   f.form.{field}.selected = *c;\n\
                 \x20               }}\n"
            )
        } else {
            format!(
                "                if let Ok(mut f) = form.lock()\n\
                 \x20                   && f.form.{field}.enabled\n\
                 \x20                   && !f.form.{field}.readonly\n\
                 \x20               {{\n\
                 \x20                   if let Some((_, c)) = {lookup} {{\n\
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
        let popup_entries: Vec<String> = crawrad_ir::Color::STANDARD
            .iter()
            .map(|(n, c)| format!("{{ name: \"{n}\", swatch: {} }}", c.to_hex()))
            .collect();
        let popup_model = popup_entries.join(", ");
        let row_h: usize = 24;
        let viewport_h = crawrad_ir::Color::STANDARD.len() * row_h + 4;
        let popup_h = viewport_h.min(8 * row_h + 4);

        // ONE SURFACE. Slint's Fluent `ComboBox` fills itself with the
        // private `FluentPalette.control-background` (`#363636` measured,
        // `i-slint-compiler-1.9.2/widgets/fluent/combobox.slint:60-63`),
        // which is not exported, while the outer container paints
        // `Palette.control-background` (`#1C1C1C` measured). Putting a
        // `ComboBox` beside the swatch split one control into two colours.
        // Hand-building the field on the container's surface keeps swatch,
        // name, chevron and frame on a single background.
        let mut out = util::emit_container_header_on(
            node,
            x,
            y,
            w,
            h,
            util::ContainerSurface {
                border_radius_fallback: 4.0,
                clip: false,
                fallback_token: "Palette.control-background",
            },
        )?;
        // No `alignment: center` on the outer `HorizontalLayout`: a centred
        // layout refuses to stretch children, leaving container space beside
        // the label. Only the fixed-height swatch wraps in a centred
        // `VerticalLayout` to centre it vertically.
        out.push_str(&format!(
            "            HorizontalLayout {{\n\
             \x20               padding-left: 6px;\n\
             \x20               padding-right: 8px;\n\
             \x20               spacing: 6px;\n\
             \x20               VerticalLayout {{\n\
             \x20                   alignment: center;\n\
             \x20                   {name}_swatch := Rectangle {{\n\
             \x20                       width: 16px;\n\
             \x20                       height: 16px;\n\
             \x20                       background: root.{name}_color;\n\
             \x20                       border-width: 1px;\n\
             \x20                       border-color: Palette.foreground.darker(0.4);\n\
             \x20                       border-radius: 2px;\n\
             \x20                   }}\n\
             \x20               }}\n\
             \x20               {name}_label := Text {{\n\
             \x20                   horizontal-stretch: 1;\n\
             \x20                   text: root.{name}_label;\n\
             \x20                   color: root.{name}_enabled ? Palette.foreground : Palette.foreground.transparentize(0.6);\n\
             \x20                   font-size: 13px;\n\
             \x20                   horizontal-alignment: left;\n\
             \x20                   vertical-alignment: center;\n\
             \x20                   overflow: elide;\n\
             \x20               }}\n\
             \x20               Text {{\n\
             \x20                   text: \"▼\";\n\
             \x20                   font-size: 10px;\n\
             \x20                   color: root.{name}_enabled ? Palette.foreground.transparentize(0.4) : Palette.foreground.transparentize(0.7);\n\
             \x20                   vertical-alignment: center;\n\
             \x20               }}\n\
             \x20           }}\n\
             \x20           {name}_trigger := TouchArea {{\n\
             \x20               width: 100%;\n\
             \x20               height: 100%;\n\
             \x20               enabled: root.{name}_enabled;\n\
             \x20               mouse-cursor: pointer;\n\
             \x20               clicked => {{ {name}_popup.show(); }}\n\
             \x20           }}\n\
             \x20           {name}_popup := PopupWindow {{\n\
             \x20               x: 0px;\n\
             \x20               y: {h:.1}px;\n\
             \x20               width: {w:.1}px;\n\
             \x20               height: {popup_h}px;\n\
             \x20               close-policy: PopupClosePolicy.close-on-click-outside;\n\
             \x20               Rectangle {{\n\
             \x20                   width: 100%;\n\
             \x20                   height: 100%;\n\
             \x20                   background: Palette.control-background;\n\
             \x20                   border-width: 1px;\n\
             \x20                   border-color: Palette.border;\n\
             \x20                   border-radius: 4px;\n\
             \x20                   clip: true;\n\
             \x20                   Flickable {{\n\
             \x20                       width: 100%;\n\
             \x20                       height: 100%;\n\
             \x20                       viewport-width: self.width;\n\
             \x20                       viewport-height: {viewport_h}px;\n\
             \x20                       VerticalLayout {{\n\
             \x20                           width: 100%;\n\
             \x20                           padding: 2px;\n\
             \x20                           spacing: 0px;\n\
             \x20                           for entry in [{popup_model}] : Rectangle {{\n\
             \x20                               height: {row_h}px;\n\
             \x20                               background: {name}_item_ta.has-hover ? Palette.accent-background.transparentize(0.8) : transparent;\n\
             \x20                               HorizontalLayout {{\n\
             \x20                                   padding-left: 6px;\n\
             \x20                                   padding-right: 6px;\n\
             \x20                                   spacing: 6px;\n\
             \x20                                   VerticalLayout {{\n\
             \x20                                       alignment: center;\n\
             \x20                                       Rectangle {{\n\
             \x20                                           width: 14px;\n\
             \x20                                           height: 14px;\n\
             \x20                                           background: entry.swatch;\n\
             \x20                                           border-width: 1px;\n\
             \x20                                           border-color: Palette.foreground.darker(0.4);\n\
             \x20                                           border-radius: 2px;\n\
             \x20                                       }}\n\
             \x20                                   }}\n\
             \x20                                   Text {{\n\
             \x20                                       horizontal-stretch: 1;\n\
             \x20                                       text: entry.name;\n\
             \x20                                       color: Palette.foreground;\n\
             \x20                                       font-size: 13px;\n\
             \x20                                       horizontal-alignment: left;\n\
             \x20                                       vertical-alignment: center;\n\
             \x20                                       overflow: elide;\n\
             \x20                                   }}\n\
             \x20                               }}\n\
             \x20                               {name}_item_ta := TouchArea {{\n\
             \x20                                   width: 100%;\n\
             \x20                                   height: 100%;\n\
             \x20                                   mouse-cursor: pointer;\n\
             \x20                                   clicked => {{\n\
             \x20                                       root.{name}_changed(entry.name);\n\
             \x20                                       {name}_popup.close();\n\
             \x20                                   }}\n\
             \x20                               }}\n\
             \x20                           }}\n\
             \x20                       }}\n\
             \x20                   }}\n\
             \x20               }}\n\
             \x20           }}\n\
             \x20       }}\n"
        ));
        Ok(out)
    }

    fn slint_callbacks(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        vec![format!("callback {name}_changed(string);")]
    }

    fn slint_properties(&self, node: &Node) -> Vec<String> {
        let selected_color = match node.props.get("selected") {
            Some(crawrad_ir::Value::Color(c)) => *c,
            _ => crawrad_ir::Color::rgb(0, 0, 0),
        };
        let hex = selected_color.to_hex();
        let selected_name = crawrad_ir::Color::STANDARD
            .iter()
            .find(|(_, c)| *c == selected_color)
            .map(|(n, _)| *n)
            .unwrap_or("Custom");
        let en = layout::is_enabled(node);
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        vec![
            format!("in-out property <color> {name}_color: {hex};"),
            format!("in-out property <string> {name}_label: \"{selected_name}\";"),
            format!("in-out property <bool> {name}_enabled: {en};"),
        ]
    }

    fn std_widgets(&self) -> &'static [&'static str] {
        &[]
    }
}
