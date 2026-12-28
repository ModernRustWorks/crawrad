//! Makepad component implementation for `TabBar`.

use super::codegen::{AppState, MakepadComponentCodegen};
use crate::identificador;
use crate::targets::makepad::layout;
use crawrad_ir::{Document, Node, Value};

pub struct TabBarCodegen;

impl MakepadComponentCodegen for TabBarCodegen {
    fn class(&self) -> &'static str {
        "TabBar"
    }

    fn whole_look_widget(&self) -> Option<&'static str> {
        Some("crawrad_tab_bar")
    }

    fn struct_definition(&self) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("TabBar").expect("TabBar desc");
        let fields = crate::targets::makepad::state::fields_of(desc);
        let body = crate::targets::makepad::state::struct_lines(&fields);
        format!("#[derive(Debug, Clone, Default)]\npub struct TabBar {{\n{body}\n}}\n")
    }

    fn emit_default(&self, node: &Node) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("TabBar").expect("TabBar desc");
        let tabs = extract_tabs(node);
        let tabs_lit = if tabs.is_empty() {
            "Vec::new()".to_string()
        } else {
            let items: Vec<String> = tabs
                .iter()
                .map(|(t, i)| {
                    format!(
                        "crawrad_runtime_makepad::tab_bar::TabItem {{ text: {}.to_string(), icon: {}.to_string() }}",
                        crate::literal(t),
                        crate::literal(i)
                    )
                })
                .collect();
            format!("vec![{}]", items.join(", "))
        };
        let inits = crate::targets::makepad::state::inits_of(node, desc);
        let body = inits
            .into_iter()
            .map(|(n, v)| {
                let val = if n == "tabs" { tabs_lit.clone() } else { v };
                format!("{n}: {val}")
            })
            .collect::<Vec<_>>()
            .join(", ");
        format!("TabBar {{ {body} }}")
    }

    fn app_state_doc(
        &self,
        doc: &Document,
        node: &Node,
        field: &str,
    ) -> Result<Option<AppState>, crate::Erro> {
        let mut state = AppState {
            uses: "use crawrad_runtime_makepad::tab_bar::CrawradTabBarWidgetRefExt;\n".to_string(),
            ..AppState::default()
        };
        if linked_page_control(doc, node).is_some() {
            state.field = format!(
                "    #[rust]\n    pub {field}_last_tab: usize,\n    #[rust]\n    pub {field}_last_page: usize,\n"
            );
        }
        Ok(Some(state))
    }

    fn emit_sync(&self, doc: &Document, node: &Node, field: &str) -> String {
        let mut sync = String::new();
        if let Some((pgc_field, sheets)) = linked_page_control(doc, node) {
            sync.push_str(&format!(
                "        if self.form.{field}.active_tab != self.{field}_last_tab {{\n\
                 \x20           self.form.{pgc_field}.active_page = self.form.{field}.active_tab;\n\
                 \x20           self.form.{pgc_field}.active_tab = self.form.{field}.active_tab;\n\
                 \x20       }} else if self.form.{pgc_field}.active_page != self.{field}_last_page {{\n\
                 \x20           self.form.{field}.active_tab = self.form.{pgc_field}.active_page;\n\
                 \x20       }}\n\
                 \x20       self.{field}_last_tab = self.form.{field}.active_tab;\n\
                 \x20       self.{field}_last_page = self.form.{pgc_field}.active_page;\n"
            ));
            for sheet in sheets {
                sync.push_str(&format!("        self.form.{sheet}.tab_visible = false;\n"));
            }
        } else {
            sync.push_str(&format!(
                "        let _ = &self.form.{field}.page_control;\n"
            ));
        }
        sync.push_str(&format!(
            "        {{\n\
             \x20           let tab_bar = self.ui.crawrad_tab_bar(id!({field}));\n\
             \x20           let tabs: Vec<(String, String)> = self.form.{field}.tabs.iter().map(|t| (t.text.clone(), t.icon.clone())).collect();\n\
             \x20           tab_bar.set_tabs(cx, &tabs);\n\
             \x20           tab_bar.set_active_tab(cx, self.form.{field}.active_tab);\n\
             \x20           tab_bar.set_enabled(cx, self.form.{field}.enabled);\n\
             \x20           tab_bar.set_visible(cx, self.form.{field}.visible);\n\
             \x20       }}\n"
        ));
        sync
    }

    fn emit_actions(
        &self,
        doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        let mut body = format!("            self.form.{field}.active_tab = idx;\n");
        if let Some((pgc_field, _)) = linked_page_control(doc, node) {
            body.push_str(&format!(
                "            self.form.{pgc_field}.active_page = idx;\n\
                 \x20           self.form.{pgc_field}.active_tab = idx;\n"
            ));
        }
        if let Some(h) = layout::handler(node, "on_change") {
            let h_name = identificador(&h)?;
            body.push_str(&format!("            self.form.{h_name}();\n"));
        }
        Ok(format!(
            "        if let Some(idx) = self.ui.crawrad_tab_bar(id!({field})).changed(actions) {{\n\
             {body}\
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
        Ok(format!(
            "            {name} = <CrawradTabBar> {{\n\
             \x20               {pos}\n\
             \x20               width: {w}, height: {h}\n\
             \x20           }}\n"
        ))
    }
}

fn extract_tabs(node: &Node) -> Vec<(String, String)> {
    match node.props.get("tabs") {
        Some(Value::List(items)) => items
            .iter()
            .filter_map(|v| match v {
                Value::Map(m) => {
                    let text = match m.get("text") {
                        Some(Value::Str(s)) => s.clone(),
                        _ => String::new(),
                    };
                    let icon = match m.get("icon") {
                        Some(Value::Str(s)) => s.clone(),
                        _ => String::new(),
                    };
                    Some((text, icon))
                }
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn linked_page_control_node<'a>(doc: &'a Document, node: &Node) -> Option<&'a Node> {
    let target = match node.props.get("page_control") {
        Some(Value::Ref(s) | Value::Str(s)) if !s.trim().is_empty() => s.as_str(),
        _ => return None,
    };
    doc.node(target)
        .or_else(|| doc.node_by_name(target))
        .filter(|n| n.class == "PageControl")
}

/// Returns `true` when any `TabBar` in `doc` links to the `PageControl` with `pgc_id`.
pub(crate) fn links_page_control(doc: &Document, pgc_id: &str) -> bool {
    doc.nodes.values().any(|n| {
        n.class == "TabBar" && linked_page_control_node(doc, n).is_some_and(|pgc| pgc.id == pgc_id)
    })
}

fn linked_page_control(doc: &Document, node: &Node) -> Option<(String, Vec<String>)> {
    let pgc = linked_page_control_node(doc, node)?;
    let pgc_field = identificador(pgc.name()).ok()?;
    let sheets = super::page_control::sheet_fields(doc, pgc);
    Some((pgc_field, sheets))
}
