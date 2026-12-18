//! Makepad component implementation for `Pagination`.

use super::codegen::{AppState, MakepadComponentCodegen};
use crate::identificador;
use crate::targets::makepad::{layout, state};
use crawrad_ir::{Document, Node, Value};

pub struct PaginationCodegen;

fn linked_list(
    doc: &Document,
    node: &Node,
) -> Option<(&'static str, String, Option<&'static str>)> {
    let target_id = match node.props.get("list") {
        Some(Value::Ref(s) | Value::Str(s)) if !s.trim().is_empty() => s.trim(),
        _ => return None,
    };
    let target = doc.node(target_id)?;
    let list_field = identificador(target.name()).ok()?;
    // The list answers for itself which widget it is (`paged_list`): a
    // Pagination never names the classes it can drive.
    let (widget_fn, uses) = super::for_class(&target.class)?.paged_list()?;
    Some((widget_fn, list_field, uses))
}

impl MakepadComponentCodegen for PaginationCodegen {
    fn class(&self) -> &'static str {
        "Pagination"
    }

    fn whole_look_widget(&self) -> Option<&'static str> {
        Some("crawrad_pagination")
    }

    fn struct_definition(&self) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("Pagination").expect("Pagination desc");
        // the tab order is the form's, as for every control here
        let lines: Vec<String> = state::fields_of(desc)
            .iter()
            .map(|(n, t)| format!("    pub {n}: {t},"))
            .collect();
        let body = lines.join("\n");
        format!("#[derive(Debug, Clone, Default)]\npub struct Pagination {{\n{body}\n}}\n")
    }

    fn emit_default(&self, node: &Node) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("Pagination").expect("Pagination desc");
        let mut inits: Vec<String> = state::inits_of(node, desc)
            .into_iter()
            .map(|(n, v)| format!("{n}: {v}"))
            .collect();
        inits.push("appending: false".to_string());
        let body = inits.join(", ");
        format!("Pagination {{ {body} }}")
    }

    fn emit_sync(&self, doc: &Document, node: &Node, field: &str) -> String {
        let linked = match linked_list(doc, node) {
            Some((widget_fn, list_field, _)) => format!(
                "            pagination.set_linked(cx, true);\n\
                 \x20           self.ui.{widget_fn}(id!({list_field})).set_load_more(cx, self.form.{field}.page_index + 1 < self.form.{field}.page_count);\n"
            ),
            None => String::new(),
        };
        format!(
            "        {{\n\
             \x20           let pagination = self.ui.crawrad_pagination(id!({field}));\n\
             \x20           pagination.set_page_count(cx, self.form.{field}.page_count);\n\
             \x20           pagination.set_page_index(cx, self.form.{field}.page_index);\n\
             \x20           pagination.set_max_buttons(cx, self.form.{field}.max_buttons);\n\
             \x20           pagination.set_show_arrows(cx, self.form.{field}.show_arrows);\n\
             \x20           pagination.set_enabled(cx, self.form.{field}.enabled);\n\
             \x20           pagination.set_visible(cx, self.form.{field}.visible);\n\
             {linked}\
             \x20       }}\n"
        )
    }

    fn emit_actions(
        &self,
        doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        let mut on_change_call = String::new();
        if let Some(h) = layout::handler(node, "on_change") {
            on_change_call = format!("                self.form.{}();\n", identificador(&h)?);
        }

        let change_check = if !on_change_call.is_empty() {
            format!(
                "            if changed {{\n{}\
                 \x20           }}\n",
                on_change_call
            )
        } else {
            String::new()
        };

        let decl_changed = if !on_change_call.is_empty() {
            format!("            let changed = self.form.{field}.page_index != i as i64;\n")
        } else {
            String::new()
        };

        let mut code = String::new();
        code.push_str(&format!(
            "        if let Some(i) = self.ui.crawrad_pagination(id!({field})).changed(actions) {{\n\
             {decl_changed}\
             \x20           self.form.{field}.page_index = i as i64;\n\
             \x20           self.form.{field}.appending = false;\n\
             {change_check}\
             \x20       }}\n"
        ));

        if let Some((widget_fn, list_field, _)) = linked_list(doc, node) {
            code.push_str(&format!(
                "        if self.ui.{widget_fn}(id!({list_field})).reached_end(actions) {{\n\
                 \x20           if self.form.{field}.page_index + 1 < self.form.{field}.page_count {{\n\
                 \x20               self.form.{field}.page_index += 1;\n\
                 \x20               self.form.{field}.appending = true;\n\
                 {on_change_call}\
                 \x20               self.form.{field}.appending = false;\n\
                 \x20           }}\n\
                 \x20       }}\n"
            ));
        }

        Ok(code)
    }

    fn app_state(&self, _node: &Node, _field: &str) -> Result<Option<AppState>, crate::Erro> {
        Ok(Some(AppState {
            uses: "use crawrad_runtime_makepad::pagination::CrawradPaginationWidgetRefExt;\n"
                .to_string(),
            ..AppState::default()
        }))
    }

    fn app_state_doc(
        &self,
        doc: &Document,
        node: &Node,
        _field: &str,
    ) -> Result<Option<AppState>, crate::Erro> {
        let mut uses =
            "use crawrad_runtime_makepad::pagination::CrawradPaginationWidgetRefExt;\n".to_string();
        if let Some((_, _, Some(extra))) = linked_list(doc, node) {
            uses.push_str(extra);
        }
        Ok(Some(AppState {
            uses,
            ..AppState::default()
        }))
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
            "            {name} = <CrawradPagination> {{\n\
             \x20               {pos}\n\
             \x20               width: {w}, height: {h}\n\
             \x20           }}\n"
        ))
    }
}
