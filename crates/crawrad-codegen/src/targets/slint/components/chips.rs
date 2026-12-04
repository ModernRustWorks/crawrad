//! Slint component implementation for `Chips`.

use super::{codegen::SlintComponentCodegen, util};
use crate::{identificador, targets::slint::layout};
use crawrad_ir::{Document, Node, Value};

pub struct ChipsCodegen;

impl SlintComponentCodegen for ChipsCodegen {
    fn class(&self) -> &'static str {
        "Chips"
    }

    fn struct_definition(&self) -> String {
        let desc = crawrad_registry::components::chips::chips();
        let mut fields = util::common_control_fields();
        fields.push("    pub items: Strings,".to_string());
        fields.push("    pub item_index: i64,".to_string());
        fields.push("    pub removable: bool,".to_string());
        fields.extend(util::catalogue_fields(
            &desc,
            &["visible", "enabled", "items", "item_index", "removable"],
        ));
        let body = fields.join("\n");
        format!("#[derive(Debug, Clone, Default)]\npub struct Chips {{\n{body}\n}}\n")
    }

    fn emit_default(&self, node: &Node) -> String {
        let desc = crawrad_registry::components::chips::chips();
        let (items_slice, _, _) = util::extract_items_and_selected(node);
        let item_idx = match node.props.get("item_index") {
            Some(Value::Int(i)) => *i,
            _ => -1,
        };
        let removable = matches!(node.props.get("removable"), Some(Value::Bool(true)));
        let mut inits = util::common_control_inits(node);
        inits.push(format!("items: Strings::from_slice(&[{items_slice}])"));
        inits.push(format!("item_index: {item_idx}"));
        inits.push(format!("removable: {removable}"));
        inits.extend(util::catalogue_inits(
            node,
            &desc,
            &["visible", "enabled", "items", "item_index", "removable"],
        ));
        let body = inits.join(", ");
        format!("Chips {{ {body} }}")
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        format!(
            "        if let Ok(app_guard) = app.lock() {{\n\
             \x20           window.set_{field}_item_index(app_guard.form.{field}.item_index as i32);\n\
             \x20           let items: Vec<slint::SharedString> = app_guard.form.{field}.items\n\
             \x20               .iter()\n\
             \x20               .map(|s| slint::SharedString::from(s.as_str()))\n\
             \x20               .collect();\n\
             \x20           window.set_{field}_items(slint::ModelRc::from(std::rc::Rc::new(slint::VecModel::from(items))));\n\
             \x20       }}\n"
        )
    }

    fn emit_actions(
        &self,
        // chips action doc
        _doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        // chips action call
        let mut calls = String::new();
        // chips click & change
        for ev in ["on_click", "on_change"] {
            if let Some(h) = layout::event_handler(node, ev) {
                let h_name = identificador(&h)?;
                calls.push_str(&format!("                    f.form.{h_name}();\n"));
            }
        }
        let lock_open = util::emit_lock_readonly_open(field, 16);
        let close = util::emit_lock_sync_close(16);
        // Slint has no built-in `Chips` widget or `read-only` property; refuse
        // chip selection and removal in the callbacks while keeping normal look.
        let mut out = format!(
            "        {{\n\
             \x20           let form = app.clone();\n\
             \x20           let weak = window.as_weak();\n\
             \x20           window.on_{field}_selected(move |idx| {{\n\
             {lock_open}\
             \x20                   f.form.{field}.item_index = idx as i64;\n\
             {calls}\
             {close}"
        );
        let removable = matches!(node.props.get("removable"), Some(Value::Bool(true)));
        if removable {
            let mut remove_calls = String::new();
            if let Some(h) = layout::event_handler(node, "on_change") {
                let h_name = identificador(&h)?;
                remove_calls.push_str(&format!("                    f.form.{h_name}();\n"));
            }
            out.push_str(&format!(
                "        {{\n\
                 \x20           let form = app.clone();\n\
                 \x20           let weak = window.as_weak();\n\
                 \x20           window.on_{field}_removed(move |idx| {{\n\
                 {lock_open}\
                 \x20                   let uidx = idx as usize;\n\
                 \x20                   if uidx < f.form.{field}.items.len() {{\n\
                 \x20                       f.form.{field}.items.remove(uidx);\n\
                 \x20                       if f.form.{field}.item_index == idx as i64 {{\n\
                 \x20                           f.form.{field}.item_index = -1;\n\
                 \x20                       }} else if f.form.{field}.item_index > idx as i64 {{\n\
                 \x20                           f.form.{field}.item_index -= 1;\n\
                 \x20                       }}\n\
                 {remove_calls}\
                 \x20                   }}\n\
                 {close}"
            ));
        }
        Ok(out)
    }

    fn emit_slint(
        &self,
        // chips doc
        _doc: &Document,
        _reg: &crawrad_registry::Registry,
        node: &Node,
        // chips bounds
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Result<String, crate::Erro> {
        // chips id
        let name = identificador(node.name())?;
        let vis = layout::is_visible(node);
        let removable = matches!(node.props.get("removable"), Some(Value::Bool(true)));
        let br_chip = util::border_radius_px(node, 12.0);

        // Slint has no built-in `Chips` widget or `read-only` property; drive
        // the chips list and highlight from `root.{name}_items` /
        // `root.{name}_item_index` and refuse clicks in the callback.
        let mut out = util::emit_horizontal_layout_header(node, x, y, w, h)?;
        out.push_str("            spacing: 6px;\n");
        out.push_str("            alignment: start;\n");
        out.push_str(&format!("            visible: {vis};\n"));
        out.push_str(&format!(
            "            for item[index] in root.{name}_items: Rectangle {{\n"
        ));
        out.push_str(&format!("                border-radius: {br_chip};\n"));
        out.push_str(&format!(
            "                background: index == root.{name}_item_index ? Palette.accent-background : Palette.border;\n"
        ));
        out.push_str("                border-width: 1px;\n");
        out.push_str("                border-color: Palette.border;\n");
        out.push_str("                horizontal-stretch: 0;\n");
        out.push_str("                HorizontalLayout {\n");
        out.push_str("                    padding-left: 8px;\n");
        out.push_str("                    padding-right: 8px;\n");
        out.push_str("                    spacing: 4px;\n");
        out.push_str("                    alignment: center;\n");
        out.push_str("                    Text {\n");
        out.push_str("                        text: item;\n");
        out.push_str(&format!(
            "                        color: index == root.{name}_item_index ? Palette.alternate-background : Palette.foreground;\n"
        ));
        out.push_str("                        font-size: 11px;\n");
        out.push_str("                        vertical-alignment: center;\n");
        out.push_str("                    }\n");
        if removable {
            out.push_str("                    Text {\n");
            out.push_str("                        text: \"×\";\n");
            out.push_str("                        color: Palette.foreground.darker(0.4);\n");
            out.push_str("                        font-size: 12px;\n");
            out.push_str("                        vertical-alignment: center;\n");
            out.push_str("                    }\n");
        }
        out.push_str("                }\n");
        out.push_str("                TouchArea {\n");
        out.push_str(&format!(
            "                    enabled: root.{name}_enabled;\n"
        ));
        out.push_str(&format!(
            "                    clicked => {{ root.{name}_selected(index); }}\n"
        ));
        out.push_str("                }\n");
        out.push_str("            }\n");
        out.push_str("        }\n");
        Ok(out)
    }

    fn slint_callbacks(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        let mut cbs = vec![format!("callback {name}_selected(int);")];
        let removable = matches!(node.props.get("removable"), Some(Value::Bool(true)));
        if removable {
            cbs.push(format!("callback {name}_removed(int);"));
        }
        cbs
    }

    fn slint_properties(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        let item_idx = match node.props.get("item_index") {
            Some(Value::Int(i)) => *i,
            _ => -1,
        };
        let (_, _, mut raw_items) = util::extract_items_and_selected(node);
        if raw_items.is_empty() {
            let desc = crawrad_registry::components::chips::chips();
            if let Some(p) = desc.props.iter().find(|p| p.key == "items") {
                raw_items = util::extract_string_items(&p.default);
            }
        }
        let items_prop = if raw_items.is_empty() {
            format!("in-out property <[string]> {name}_items;")
        } else {
            let items_escaped: Vec<String> = raw_items
                .iter()
                .map(|s| format!("\"{}\"", util::escape_slint_string(s)))
                .collect();
            format!(
                "in-out property <[string]> {name}_items: [{}];",
                items_escaped.join(", ")
            )
        };
        vec![
            format!("in-out property <int> {name}_item_index: {item_idx};"),
            items_prop,
        ]
    }
}
