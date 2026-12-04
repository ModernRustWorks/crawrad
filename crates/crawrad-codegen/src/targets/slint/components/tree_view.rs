//! Slint component implementation for `TreeView`.

use super::{codegen::SlintComponentCodegen, util};
use crate::{identificador, targets::slint::layout};
use crawrad_ir::{Document, Item, Node, Value};

pub struct TreeViewCodegen;

impl SlintComponentCodegen for TreeViewCodegen {
    fn class(&self) -> &'static str {
        "TreeView"
    }

    fn struct_definition(&self) -> String {
        let desc = crawrad_registry::components::tree_view::tree_view();
        let mut fields = vec![
            util::FIELD_VISIBLE.to_string(),
            util::FIELD_ENABLED.to_string(),
            util::FIELD_SELECTED.to_string(),
            "    pub items: Vec<crawrad_runtime::tree::TreeNode>,".to_string(),
            "    pub collapsed: std::collections::BTreeSet<usize>,".to_string(),
        ];
        fields.extend(util::catalogue_fields(
            &desc,
            &["visible", "enabled", "items", "item_index", "images"],
        ));
        let body = fields.join("\n");
        format!(
            "#[derive(Debug, Clone, Default)]\n\
             pub struct TreeView {{\n\
             {body}\n\
             }}\n\
             \n\
             impl TreeView {{\n\
             \x20   pub fn is_collapsed(&self, idx: usize) -> bool {{\n\
             \x20       self.collapsed.contains(&idx)\n\
             \x20   }}\n\
             \x20   \n\
             \x20   pub fn toggle_collapse(&mut self, idx: usize) {{\n\
             \x20       if self.collapsed.contains(&idx) {{\n\
             \x20           self.collapsed.remove(&idx);\n\
             \x20       }} else {{\n\
             \x20           self.collapsed.insert(idx);\n\
             \x20       }}\n\
             \x20   }}\n\
             }}\n"
        )
    }

    fn emit_default(&self, node: &Node) -> String {
        let vis = layout::is_visible(node);
        let en = layout::is_enabled(node);
        let items = match node.props.get("items") {
            Some(v) => Item::list_from(v),
            None => Vec::new(),
        };
        let items_literal: Vec<String> = items
            .iter()
            .map(|it| crate::targets::shared::tree_node_literal(it, &[]))
            .collect();
        let items_vec = format!("vec![{}]", items_literal.join(", "));
        let selected = match node.props.get("item_index") {
            Some(Value::Int(i)) if *i >= 0 => format!("Some({i})"),
            _ => "None".to_string(),
        };
        let collapsed_indices = crate::targets::shared::collapsed_preorder(&items);
        let collapsed_init = if collapsed_indices.is_empty() {
            "collapsed: std::collections::BTreeSet::new()".to_string()
        } else {
            let list: Vec<String> = collapsed_indices.iter().map(|i| i.to_string()).collect();
            format!(
                "collapsed: std::collections::BTreeSet::from([{}])",
                list.join(", ")
            )
        };
        let mut inits = vec![
            format!("visible: {vis}"),
            format!("enabled: {en}"),
            format!("selected: {selected}"),
            format!("items: {items_vec}"),
            collapsed_init,
        ];
        let desc = crawrad_registry::components::tree_view::tree_view();
        inits.extend(util::catalogue_inits(
            node,
            &desc,
            &["visible", "enabled", "items", "item_index", "images"],
        ));
        let body = inits.join(", ");
        format!("TreeView {{ {body} }}")
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        format!(
            "        if let Ok(app_guard) = app.lock() {{\n\
             \x20           let idx = app_guard.form.{field}.selected.map_or(-1, |i| i as i32);\n\
             \x20           window.set_{field}_selected_index(idx);\n\
             \x20           let total = crawrad_runtime::tree::count(&app_guard.form.{field}.items);\n\
             \x20           let flags: Vec<bool> = (0..total)\n\
             \x20               .map(|i| app_guard.form.{field}.collapsed.contains(&i))\n\
             \x20               .collect();\n\
             \x20           window.set_{field}_collapsed(slint::ModelRc::from(std::rc::Rc::new(slint::VecModel::from(flags))));\n\
             \x20       }}\n"
        )
    }

    fn emit_actions(
        &self,
        // tree_view action target
        _doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        let mut code = String::new();
        let on_click_call = util::format_handler_call(node, "on_click")?;
        let on_change_call = util::format_handler_call(node, "on_change")?;
        let tail = util::emit_sync_tail(16);

        code.push_str(&format!(
            "        {{\n\
             \x20           let form = app.clone();\n\
             \x20           let weak = window.as_weak();\n\
             \x20           window.on_{field}_node_clicked(move |idx| {{\n\
             \x20               if let Ok(mut f) = form.lock()\n\
             \x20                   && f.form.{field}.enabled\n\
             \x20               {{\n\
             \x20                   f.form.{field}.selected = Some(idx as usize);\n\
             \x20                   f.form.{field}.toggle_collapse(idx as usize);\n\
             {on_click_call}\
             {on_change_call}\
             \x20               }}\n\
             {tail}\
             \x20           }});\n\
             \x20       }}\n"
        ));

        Ok(code)
    }

    fn emit_slint(
        &self,
        // tree_view document reference
        _doc: &Document,
        _reg: &crawrad_registry::Registry,
        node: &Node,
        // tree_view layout bounds
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Result<String, crate::Erro> {
        // tree_view component name
        let name = identificador(node.name())?;
        let items = match node.props.get("items") {
            Some(v) => Item::list_from(v),
            None => Vec::new(),
        };

        let mut out = util::emit_container_header(node, x, y, w, h, 4.0, true)?;
        out.push_str("            VerticalLayout {\n");
        out.push_str("                padding: 4px;\n");
        out.push_str("                spacing: 2px;\n");
        out.push_str("                alignment: start;\n");

        // Walk the WHOLE tree, not just its top level. This iterated
        // `items` alone, so a branch drew its arrow and its children never
        // reached the markup: the arrow pointed at nothing (#77). Depth
        // becomes left padding, which is what makes a tree read as a tree.
        let mut flat: Vec<(usize, &Item, bool, Vec<usize>)> = Vec::new();
        fn walk<'a>(
            nodes: &'a [Item],
            depth: usize,
            ancestors: &[usize],
            out: &mut Vec<(usize, &'a Item, bool, Vec<usize>)>,
        ) {
            for n in nodes {
                let idx = out.len();
                let has_children = !n.children.is_empty();
                out.push((depth, n, has_children, ancestors.to_vec()));
                if has_children {
                    let mut next = ancestors.to_vec();
                    next.push(idx);
                    walk(&n.children, depth + 1, &next, out);
                }
            }
        }
        walk(&items, 0, &[], &mut flat);

        for (i, (depth, it, has_children, ancestors)) in flat.iter().enumerate() {
            let it_esc = util::escape_slint_string(&it.text);
            let indent = 4 + depth * 14;
            let guard = if ancestors.is_empty() {
                String::new()
            } else {
                let cond = ancestors
                    .iter()
                    .map(|a| format!("!root.{name}_collapsed[{a}]"))
                    .collect::<Vec<_>>()
                    .join(" && ");
                format!("if {cond}: ")
            };
            out.push_str(&format!(
                "                {guard}{name}_node_{i} := Rectangle {{\n"
            ));
            out.push_str("                    height: 20px;\n");
            out.push_str(&format!(
                "                    background: root.{name}_selected_index == {i} ? Palette.accent-background.transparentize(0.75) : transparent;\n"
            ));
            out.push_str("                    HorizontalLayout {\n");
            out.push_str(&format!(
                "                        padding-left: {indent}px;\n"
            ));
            out.push_str("                        spacing: 4px;\n");
            // A layout aligns along its MAIN axis, so `center` on a
            // HorizontalLayout centres the row HORIZONTALLY: the nodes
            // floated in the middle of the frame instead of starting left.
            out.push_str("                        alignment: start;\n");
            out.push_str("                        Text {\n");
            if *has_children {
                out.push_str(&format!(
                    "                            text: root.{name}_collapsed[{i}] ? \"\u{25b6} \" : \"\u{25bc} \";\n"
                ));
            } else {
                out.push_str("                            text: \"  \";\n");
            }
            out.push_str("                            font-size: 11px;\n");
            out.push_str("                            vertical-alignment: center;\n");
            out.push_str("                        }\n");
            out.push_str("                        Text {\n");
            out.push_str(&format!(
                "                            text: \"{it_esc}\";\n"
            ));
            out.push_str("                            font-size: 13px;\n");
            out.push_str("                            vertical-alignment: center;\n");
            out.push_str("                        }\n");
            out.push_str("                    }\n");
            out.push_str(&util::emit_enabled_touch_area(
                20,
                &name,
                &format!(
                    "                        clicked => {{ root.{name}_node_clicked({i}); }}\n"
                ),
            ));
            out.push_str("                }\n");
        }

        out.push_str("            }\n");
        out.push_str("        }\n");
        Ok(out)
    }

    fn slint_callbacks(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        vec![format!("callback {name}_node_clicked(int);")]
    }

    fn slint_properties(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        let selected_idx = match node.props.get("item_index") {
            Some(Value::Int(i)) if *i >= 0 => *i,
            _ => -1,
        };
        let items = match node.props.get("items") {
            Some(v) => Item::list_from(v),
            None => Vec::new(),
        };
        fn count_items(nodes: &[Item]) -> usize {
            nodes
                .iter()
                .map(|n| 1 + count_items(&n.children))
                .sum()
        }
        let total = count_items(&items);
        let collapsed = crate::targets::shared::collapsed_preorder(&items);
        let collapsed_prop = if total == 0 {
            format!("in-out property <[bool]> {name}_collapsed;")
        } else {
            let flags: Vec<&str> = (0..total)
                .map(|i| if collapsed.contains(&i) { "true" } else { "false" })
                .collect();
            format!(
                "in-out property <[bool]> {name}_collapsed: [{}];",
                flags.join(", ")
            )
        };
        vec![
            format!("in-out property <int> {name}_selected_index: {selected_idx};"),
            collapsed_prop,
        ]
    }
}
