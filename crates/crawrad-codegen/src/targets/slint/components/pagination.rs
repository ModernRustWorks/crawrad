//! Slint component implementation for `Pagination`.

use super::{codegen::SlintComponentCodegen, util};
use crate::{identificador, targets::slint::layout};
use crawrad_ir::{Document, Node, Value};

pub struct PaginationCodegen;

impl SlintComponentCodegen for PaginationCodegen {
    fn class(&self) -> &'static str {
        "Pagination"
    }

    fn struct_definition(&self) -> String {
        let desc = crawrad_registry::components::pagination::pagination();
        let mut fields = util::common_control_fields();
        fields.push("    pub page_count: i64,".to_string());
        fields.push("    pub page_index: i64,".to_string());
        fields.push("    pub max_buttons: i64,".to_string());
        fields.push("    pub show_arrows: bool,".to_string());
        fields.extend(util::catalogue_fields(
            &desc,
            &[
                "visible",
                "enabled",
                "page_count",
                "page_index",
                "max_buttons",
                "show_arrows",
            ],
        ));
        let body = fields.join("\n");
        format!("#[derive(Debug, Clone, Default)]\npub struct Pagination {{\n{body}\n}}\n")
    }

    fn emit_default(&self, node: &Node) -> String {
        let desc = crawrad_registry::components::pagination::pagination();
        let page_count = match node.props.get("page_count") {
            Some(Value::Int(i)) => *i,
            _ => 10,
        };
        let page_index = match node.props.get("page_index") {
            Some(Value::Int(i)) => *i,
            _ => 0,
        };
        let max_buttons = match node.props.get("max_buttons") {
            Some(Value::Int(i)) => *i,
            _ => 7,
        };
        let show_arrows = !matches!(node.props.get("show_arrows"), Some(Value::Bool(false)));

        let mut inits = util::common_control_inits(node);
        inits.push(format!("page_count: {page_count}"));
        inits.push(format!("page_index: {page_index}"));
        inits.push(format!("max_buttons: {max_buttons}"));
        inits.push(format!("show_arrows: {show_arrows}"));
        inits.extend(util::catalogue_inits(
            node,
            &desc,
            // pagination inits
            &[
                "visible",
                "enabled",
                "page_count",
                "page_index",
                "max_buttons",
                "show_arrows",
            ],
        ));
        let body = inits.join(", ");
        format!("Pagination {{ {body} }}")
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        format!(
            "        if let Ok(app_guard) = app.lock() {{\n\
             \x20           window.set_{field}_page_index(app_guard.form.{field}.page_index as i32);\n\
             \x20       }}\n"
        )
    }

    fn emit_actions(
        &self,
        // pagination action doc
        _doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        // pagination action call
        let mut calls = String::new();
        if let Some(h) = layout::event_handler(node, "on_change") {
            let h_name = identificador(&h)?;
            calls.push_str(&format!("                    f.form.{h_name}();\n"));
        }
        let tail = util::emit_sync_tail(16);
        Ok(format!(
            "        {{\n\
             \x20           let form = app.clone();\n\
             \x20           let weak = window.as_weak();\n\
             \x20           window.on_{field}_page_changed(move |idx| {{\n\
             \x20               if let Ok(mut f) = form.lock()\n\
             \x20                   && f.form.{field}.enabled\n\
             \x20               {{\n\
             \x20                   f.form.{field}.page_index = idx as i64;\n\
             {calls}\
             \x20               }}\n\
             {tail}\
             \x20           }});\n\
             \x20       }}\n"
        ))
    }

    fn emit_slint(
        &self,
        // pagination doc
        _doc: &Document,
        _reg: &crawrad_registry::Registry,
        node: &Node,
        // pagination bounds
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Result<String, crate::Erro> {
        // pagination id
        let name = identificador(node.name())?;
        let vis = layout::is_visible(node);
        let page_count = match node.props.get("page_count") {
            Some(Value::Int(i)) => *i,
            _ => 10,
        };
        let max_buttons = match node.props.get("max_buttons") {
            Some(Value::Int(i)) => *i,
            _ => 7,
        };
        let show_arrows = !matches!(node.props.get("show_arrows"), Some(Value::Bool(false)));
        let br_btn = util::border_radius_px(node, 4.0);

        let mut out = util::emit_horizontal_layout_header(node, x, y, w, h)?;
        out.push_str("            spacing: 4px;\n");
        out.push_str("            alignment: center;\n");
        out.push_str(&format!("            visible: {vis};\n"));

        let last_page = (page_count - 1).max(0);

        if show_arrows {
            out.push_str("            Rectangle {\n");
            out.push_str("                width: 24px;\n");
            out.push_str(&format!("                height: {h:.1}px;\n"));
            out.push_str(&format!("                border-radius: {br_btn};\n"));
            out.push_str("                background: Palette.control-background;\n");
            out.push_str("                border-width: 1px;\n");
            out.push_str("                border-color: Palette.border;\n");
            out.push_str("                Text { text: \"‹\"; font-size: 14px; horizontal-alignment: center; vertical-alignment: center; }\n");
            out.push_str("                TouchArea {\n");
            out.push_str(&format!(
                "                    enabled: root.{name}_enabled;\n"
            ));
            out.push_str(&format!(
                "                    clicked => {{ root.{name}_page_changed(max(root.{name}_page_index - 1, 0)); }}\n"
            ));
            out.push_str("                }\n");
            out.push_str("            }\n");
        }

        let buttons_to_show = page_count.min(max_buttons);
        for p in 0..buttons_to_show {
            let label = p + 1;
            out.push_str("            Rectangle {\n");
            out.push_str("                width: 24px;\n");
            out.push_str(&format!("                height: {h:.1}px;\n"));
            out.push_str(&format!("                border-radius: {br_btn};\n"));
            out.push_str(&format!(
                "                background: root.{name}_page_index == {p} ? Palette.accent-background : Palette.control-background;\n"
            ));
            out.push_str("                border-width: 1px;\n");
            out.push_str("                border-color: Palette.border;\n");
            out.push_str(&format!(
                "                Text {{ text: \"{label}\"; color: root.{name}_page_index == {p} ? Palette.alternate-background : Palette.foreground; font-size: 12px; horizontal-alignment: center; vertical-alignment: center; }}\n"
            ));
            out.push_str("                TouchArea {\n");
            out.push_str(&format!(
                "                    enabled: root.{name}_enabled;\n"
            ));
            out.push_str(&format!(
                "                    clicked => {{ root.{name}_page_changed({p}); }}\n"
            ));
            out.push_str("                }\n");
            out.push_str("            }\n");
        }

        if show_arrows {
            out.push_str("            Rectangle {\n");
            out.push_str("                width: 24px;\n");
            out.push_str(&format!("                height: {h:.1}px;\n"));
            out.push_str(&format!("                border-radius: {br_btn};\n"));
            out.push_str("                background: Palette.control-background;\n");
            out.push_str("                border-width: 1px;\n");
            out.push_str("                border-color: Palette.border;\n");
            out.push_str("                Text { text: \"›\"; font-size: 14px; horizontal-alignment: center; vertical-alignment: center; }\n");
            out.push_str("                TouchArea {\n");
            out.push_str(&format!(
                "                    enabled: root.{name}_enabled;\n"
            ));
            out.push_str(&format!(
                "                    clicked => {{ root.{name}_page_changed(min(root.{name}_page_index + 1, {last_page})); }}\n"
            ));
            out.push_str("                }\n");
            out.push_str("            }\n");
        }

        out.push_str("        }\n");
        Ok(out)
    }

    fn slint_callbacks(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        vec![format!("callback {name}_page_changed(int);")]
    }

    fn slint_properties(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        let page_index = match node.props.get("page_index") {
            Some(Value::Int(i)) => *i,
            _ => 0,
        };
        vec![format!(
            "in-out property <int> {name}_page_index: {page_index};"
        )]
    }
}
