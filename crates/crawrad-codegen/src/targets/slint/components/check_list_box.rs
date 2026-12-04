//! Slint component implementation for `CheckListBox`.

use super::{codegen::SlintComponentCodegen, util};
use crate::{identificador, targets::slint::layout};
use crawrad_ir::{Document, Node};

pub struct CheckListBoxCodegen;

impl SlintComponentCodegen for CheckListBoxCodegen {
    fn class(&self) -> &'static str {
        "CheckListBox"
    }

    fn struct_definition(&self) -> String {
        let desc = crawrad_registry::components::check_list_box::check_list_box();
        let mut fields = util::common_control_fields();
        fields.push(util::FIELD_ITEMS.to_string());
        fields.push("    pub checked_items: Strings,".to_string());
        fields.extend(util::catalogue_fields(
            &desc,
            &["visible", "enabled", "items", "checked_items"],
        ));
        let body = fields.join("\n");
        format!("#[derive(Debug, Clone, Default)]\npub struct CheckListBox {{\n{body}\n}}\n")
    }

    fn emit_default(&self, node: &Node) -> String {
        let vis = layout::is_visible(node);
        let en = layout::is_enabled(node);
        let items = match node.props.get("items") {
            Some(v) => util::extract_string_items(v),
            None => Vec::new(),
        };
        let items_quoted: Vec<String> = items.iter().map(|it| crate::literal(it)).collect();
        let items_slice = items_quoted.join(", ");

        let checked = match node.props.get("checked_items") {
            Some(v) => util::extract_string_items(v),
            None => Vec::new(),
        };
        let checked_quoted: Vec<String> = checked.iter().map(|it| crate::literal(it)).collect();
        let checked_slice = checked_quoted.join(", ");

        let mut inits = vec![
            format!("visible: {vis}"),
            format!("enabled: {en}"),
            format!("items: Strings::from_slice(&[{items_slice}])"),
            format!("checked_items: Strings::from_slice(&[{checked_slice}])"),
        ];
        let desc = crawrad_registry::components::check_list_box::check_list_box();
        inits.extend(util::catalogue_inits(
            node,
            &desc,
            &["visible", "enabled", "items", "checked_items"],
        ));
        let body = inits.join(", ");
        format!("CheckListBox {{ {body} }}")
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        format!(
            "        if let Ok(app_guard) = app.lock() {{\n\
             \x20           let flags: Vec<bool> = app_guard.form.{field}.items\n\
             \x20               .iter()\n\
             \x20               .map(|it| app_guard.form.{field}.checked_items.iter().any(|c| c == it))\n\
             \x20               .collect();\n\
             \x20           window.set_{field}_checked(slint::ModelRc::from(std::rc::Rc::new(slint::VecModel::from(flags))));\n\
             \x20       }}\n"
        )
    }

    fn emit_actions(
        &self,
        // check_list_box target doc
        _doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        // check_list_box on_change handler
        let on_change_call = util::format_handler_call(node, "on_change")?;
        let close = util::emit_lock_sync_close(16);
        let p = " ".repeat(if on_change_call.is_empty() { 20 } else { 24 });
        let toggle_body = format!(
            "{p}if on {{\n\
             {p}    if !f.form.{field}.checked_items.iter().any(|s| s == &item) {{\n\
             {p}        f.form.{field}.checked_items.push(item);\n\
             {p}    }}\n\
             {p}}} else if let Some(pos) = f.form.{field}.checked_items.iter().position(|s| s == &item) {{\n\
             {p}    f.form.{field}.checked_items.remove(pos);\n\
             {p}}}\n"
        );
        // Slint's `CheckBox` widget has no `read-only` property; refuse toggles
        // both in the markup callback (reverting `self.checked`) and here in Rust.
        //
        // When `on_change` is wired, it runs AFTER the index/item lookup so it
        // still fires even if `idx` is negative or out of bounds; collapsing the
        // lookup into the outer `let` chain would suppress `on_change` on a miss.
        // When `on_change` is unwired, nothing follows the inner block, so
        // folding it into one `let` chain preserves behaviour and avoids
        // `clippy::collapsible_if` (`edition = "2024"`, `dependencies.rs:292`).
        let lock_block = if on_change_call.is_empty() {
            format!(
                "                if let Ok(mut f) = form.lock()\n\
                 \x20                   && f.form.{field}.enabled\n\
                 \x20                   && !f.form.{field}.readonly\n\
                 \x20                   && let Ok(uidx) = usize::try_from(idx)\n\
                 \x20                   && let Some(item) = f.form.{field}.items.get(uidx).cloned()\n\
                 \x20               {{\n\
                 {toggle_body}"
            )
        } else {
            let lock_open = util::emit_lock_readonly_open(field, 16);
            format!(
                "{lock_open}\
                 \x20                   if let Ok(uidx) = usize::try_from(idx)\n\
                 \x20                       && let Some(item) = f.form.{field}.items.get(uidx).cloned()\n\
                 \x20                   {{\n\
                 {toggle_body}\
                 \x20                   }}\n\
                 {on_change_call}"
            )
        };
        Ok(format!(
            "        {{\n\
             \x20           let form = app.clone();\n\
             \x20           let weak = window.as_weak();\n\
             \x20           window.on_{field}_toggled(move |idx, on| {{\n\
             {lock_block}\
             {close}"
        ))
    }

    fn emit_slint(
        &self,
        // check_list_box document reference
        _doc: &Document,
        _reg: &crawrad_registry::Registry,
        node: &Node,
        // check_list_box layout bounds
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Result<String, crate::Erro> {
        // check_list_box component name
        let name = identificador(node.name())?;
        let items = match node.props.get("items") {
            Some(v) => util::extract_string_items(v),
            None => Vec::new(),
        };

        let mut out = util::emit_container_header(node, x, y, w, h, 4.0, true)?;
        out.push_str("            VerticalLayout {\n");
        out.push_str("                padding: 4px;\n");
        out.push_str("                spacing: 2px;\n");
        out.push_str("                alignment: start;\n");
        for (i, item) in items.iter().enumerate() {
            let item_esc = util::escape_slint_string(item);
            out.push_str("                HorizontalLayout {\n");
            out.push_str("                    spacing: 6px;\n");
            // A layout aligns along its MAIN axis, so `center` on a
            // HorizontalLayout centres the row horizontally: the items of a
            // CheckListBox, a TreeView and a Breadcrumb floated in the middle
            // of their frame instead of starting at the left edge (#77).
            // axis, so the row floated in the middle of the frame (#77).
            out.push_str("                    alignment: start;\n");
            out.push_str(&format!(
                "                    {name}_chk_{i} := CheckBox {{\n"
            ));
            out.push_str(&format!(
                "                        checked: root.{name}_checked[{i}];\n"
            ));
            out.push_str(&format!(
                "                        enabled: root.{name}_enabled;\n"
            ));
            // Slint's `CheckBox` widget has no `read-only` property; revert the
            // toggle in place when `root.{name}_readonly` is true so the box keeps
            // its normal appearance and refuses changes.
            out.push_str(&format!(
                "                        toggled => {{ if (root.{name}_readonly) {{ self.checked = !self.checked; }} else {{ root.{name}_toggled({i}, self.checked); }} }}\n"
            ));
            out.push_str("                    }\n");
            out.push_str("                    Text {\n");
            out.push_str(&format!("                        text: \"{item_esc}\";\n"));
            out.push_str("                        font-size: 13px;\n");
            out.push_str("                        vertical-alignment: center;\n");
            out.push_str("                    }\n");
            out.push_str("                }\n");
        }
        out.push_str("            }\n");
        out.push_str("        }\n");
        Ok(out)
    }

    fn slint_callbacks(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        vec![format!("callback {name}_toggled(int, bool);")]
    }

    fn slint_properties(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        let items = match node.props.get("items") {
            Some(v) => util::extract_string_items(v),
            None => Vec::new(),
        };
        let checked_set: std::collections::HashSet<String> = match node.props.get("checked_items") {
            Some(v) => util::extract_string_items(v).into_iter().collect(),
            None => std::collections::HashSet::new(),
        };
        let flags: Vec<&str> = items
            .iter()
            .map(|it| {
                if checked_set.contains(it) {
                    "true"
                } else {
                    "false"
                }
            })
            .collect();
        if flags.is_empty() {
            vec![format!("in-out property <[bool]> {name}_checked;")]
        } else {
            vec![format!(
                "in-out property <[bool]> {name}_checked: [{}];",
                flags.join(", ")
            )]
        }
    }

    fn std_widgets(&self) -> &'static [&'static str] {
        &["CheckBox"]
    }
}
