//! Slint component implementation for `RadioGroup`.

use super::{codegen::SlintComponentCodegen, util};
use crate::{identificador, targets::slint::layout};
use crawrad_ir::{Document, Node};

pub struct RadioGroupCodegen;

impl SlintComponentCodegen for RadioGroupCodegen {
    fn class(&self) -> &'static str {
        "RadioGroup"
    }

    fn struct_definition(&self) -> String {
        struct_definition()
    }

    fn emit_default(&self, node: &Node) -> String {
        emit_default(node)
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, _field: &str) -> String {
        String::new()
    }

    fn emit_actions(
        &self,
        // target doc
        _doc: &Document,
        node: &Node,
        // field name
        field: &str,
        // emitted nodes
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        emit_actions(node, field)
    }

    fn emit_slint(
        &self,
        // target doc
        _doc: &Document,
        _reg: &crawrad_registry::Registry,
        // target node
        node: &Node,
        // coords
        x: f32,
        y: f32,
        // dimensions
        w: f32,
        // height
        h: f32,
    ) -> Result<String, crate::Erro> {
        emit_slint(node, x, y, w, h)
    }

    fn slint_callbacks(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        vec![format!("callback {name}_selected(int);")]
    }

    fn std_widgets(&self) -> &'static [&'static str] {
        &["GroupBox"]
    }
}

pub fn struct_definition() -> String {
    let desc = crawrad_registry::components::radio_group();
    let mut fields = vec![
        util::FIELD_VISIBLE.to_string(),
        util::FIELD_ENABLED.to_string(),
        util::FIELD_SELECTED.to_string(),
        util::FIELD_ITEMS.to_string(),
        util::FIELD_TEXT.to_string(),
    ];
    fields.extend(util::catalogue_fields(
        &desc,
        &["visible", "enabled", "items", "item_index", "text"],
    ));
    let body = fields.join("\n");
    format!("#[derive(Debug, Clone, Default)]\npub struct RadioGroup {{\n{body}\n}}\n")
}

pub fn emit_default(node: &Node) -> String {
    let vis = layout::is_visible(node);
    let en = layout::is_enabled(node);
    let (items_slice, selected, _) = util::extract_items_and_selected(node);
    let txt = layout::text(node);
    let txt_lit = crate::literal(&txt);
    let mut inits = vec![
        format!("visible: {vis}"),
        format!("enabled: {en}"),
        format!("selected: {selected}"),
        format!("items: Strings::from_slice(&[{items_slice}])"),
        format!("text: {txt_lit}.to_string()"),
    ];
    let desc = crawrad_registry::components::radio_group();
    inits.extend(util::catalogue_inits(
        node,
        &desc,
        &["visible", "enabled", "items", "item_index", "text"],
    ));
    let body = inits.join(", ");
    format!("RadioGroup {{ {body} }}")
}

pub fn emit_actions(node: &Node, field: &str) -> Result<String, crate::Erro> {
    let mut code = String::new();
    let mut calls = String::new();
    // radio_group click & change
    for ev in ["on_click", "on_change"] {
        if let Some(h) = layout::event_handler(node, ev) {
            let h_name = identificador(&h)?;
            calls.push_str(&format!("                    f.form.{h_name}();\n"));
        }
    }
    code.push_str(&format!(
        "        {{\n\
         \x20           let form = app.clone();\n\
         \x20           window.on_{field}_selected(move |idx| {{\n\
         \x20               if let Ok(mut f) = form.lock() {{\n\
         \x20                   f.form.{field}.selected = if idx >= 0 {{ Some(idx as usize) }} else {{ None }};\n\
         {calls}\
         \x20               }}\n\
         \x20           }});\n\
         \x20       }}\n"
    ));
    // return radio group selection callback wiring
    Ok(code)
}

pub fn emit_slint(node: &Node, x: f32, y: f32, w: f32, h: f32) -> Result<String, crate::Erro> {
    let name = identificador(node.name())?;
    let caption = layout::text(node);
    let title_esc = util::escape_slint_string(&caption);
    let pos = layout::position(x, y);

    let mut out = String::new();
    out.push_str(&format!("        {name} := GroupBox {{\n"));
    out.push_str(&format!("            {pos}\n"));
    out.push_str(&format!("            width: {w:.1}px;\n"));
    out.push_str(&format!("            height: {h:.1}px;\n"));
    out.push_str(&format!("            title: \"{title_esc}\";\n"));

    // The options themselves. This used to emit the GroupBox and its title
    // and then close the brace, so a RadioGroup drew as a labelled empty
    // frame (#77). The items were already read for the Rust state -- they
    // simply never reached the markup.
    let (_, _, items) = util::extract_items_and_selected(node);
    let is_selected = match node.props.get("item_index") {
        Some(crawrad_ir::Value::Int(i)) if *i >= 0 => Some(*i as usize),
        _ => None,
    };
    out.push_str(
        "            VerticalLayout {
",
    );
    out.push_str(
        "                padding: 4px;
",
    );
    out.push_str(
        "                spacing: 2px;
",
    );
    out.push_str(
        "                alignment: start;
",
    );
    for (i, item) in items.iter().enumerate() {
        let item_esc = util::escape_slint_string(item);
        // slint 1.9 ships no RadioButton, which is why a RadioGroup drew as
        // a labelled empty frame. The standalone RadioButton component builds
        // one from two rounded Rectangles and a Text, so the group reuses it.
        // The VerticalLayout is not decoration: a fixed-height child of a
        // HorizontalLayout is NOT centred vertically, so without it the dot
        // rides at the top of the row while the label sits in the middle.
        out.push_str(&format!(
            "                {name}_opt_{i} := HorizontalLayout {{\n"
        ));
        out.push_str("                    spacing: 6px;\n");
        out.push_str("                    VerticalLayout {\n");
        out.push_str("                        alignment: center;\n");
        out.push_str("                        Rectangle {\n");
        out.push_str("                            width: 16px;\n");
        out.push_str("                            height: 16px;\n");
        out.push_str("                            border-radius: 8px;\n");
        out.push_str("                            border-width: 1px;\n");
        out.push_str("                            border-color: Palette.border;\n");
        out.push_str("                            background: transparent;\n");
        if is_selected == Some(i) {
            out.push_str("                            Rectangle {\n");
            out.push_str("                                width: 8px;\n");
            out.push_str("                                height: 8px;\n");
            out.push_str("                                border-radius: 4px;\n");
            out.push_str(
                "                                background: Palette.accent-background;\n",
            );
            out.push_str("                            }\n");
        }
        out.push_str("                        }\n");
        out.push_str("                    }\n");
        out.push_str("                    Text {\n");
        out.push_str(&format!("                        text: \"{item_esc}\";\n"));
        out.push_str("                        vertical-alignment: center;\n");
        out.push_str("                    }\n");
        out.push_str("                    TouchArea {\n");
        out.push_str(&format!(
            "                        clicked => {{ root.{name}_selected({i}); }}\n"
        ));
        out.push_str("                    }\n");
        out.push_str("                }\n");
    }
    out.push_str(
        "            }
",
    );
    out.push_str("        }\n");
    Ok(out)
}
