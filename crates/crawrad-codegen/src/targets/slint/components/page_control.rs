//! Slint component implementation for `PageControl` and `TabSheet`.

use super::{codegen::SlintComponentCodegen, util};
use crate::{identificador, targets::slint::layout};
use crawrad_ir::{Document, Node, Value};

pub struct PageControlCodegen;

impl SlintComponentCodegen for PageControlCodegen {
    fn class(&self) -> &'static str {
        "PageControl"
    }

    fn struct_definition(&self) -> String {
        page_control_struct()
    }

    fn emit_default(&self, node: &Node) -> String {
        emit_page_control_default(node)
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        format!(
            "        if let Ok(app_guard) = app.lock() {{\n\
             \x20           window.set_{field}_active_page(app_guard.form.{field}.active_page as i32);\n\
             \x20       }}\n"
        )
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
        doc: &Document,
        reg: &crawrad_registry::Registry,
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
        emit_slint(doc, reg, node, x, y, w, h)
    }

    fn slint_callbacks(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        vec![format!("callback {name}_tab_changed(int);")]
    }

    fn slint_properties(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        let active_page = match node.props.get("active_page") {
            Some(Value::Int(i)) if *i >= 0 => *i,
            _ => 0,
        };
        vec![format!(
            "in-out property <int> {name}_active_page: {active_page};"
        )]
    }
}

pub struct TabSheetCodegen;

impl SlintComponentCodegen for TabSheetCodegen {
    fn class(&self) -> &'static str {
        "TabSheet"
    }

    fn struct_definition(&self) -> String {
        tab_sheet_struct()
    }

    fn emit_default(&self, node: &Node) -> String {
        emit_tab_sheet_default(node)
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        format!(
            "        if let Ok(app_guard) = app.lock() {{\n\
             \x20           window.set_{field}_active_page(app_guard.form.{field}.active_page as i32);\n\
             \x20       }}\n"
        )
    }

    fn emit_actions(
        &self,
        // target doc
        _doc: &Document,
        _node: &Node,
        // field name
        _field: &str,
        // emitted nodes
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        Ok(String::new())
    }

    fn emit_slint(
        &self,
        // target doc
        doc: &Document,
        reg: &crawrad_registry::Registry,
        node: &Node,
        _x: f32,
        _y: f32,
        _w: f32,
        _h: f32,
    ) -> Result<String, crate::Erro> {
        emit_tab_sheet_slint(doc, reg, node)
    }
}

pub fn page_control_struct() -> String {
    let desc = crawrad_registry::components::page_control();
    let mut fields = vec![
        util::FIELD_VISIBLE.to_string(),
        util::FIELD_ENABLED.to_string(),
        "    pub active_page: usize,".to_string(),
        "    pub active_tab: usize,".to_string(),
    ];
    fields.extend(util::catalogue_fields(
        &desc,
        &["visible", "enabled", "active_page"],
    ));
    let body = fields.join("\n");
    format!("#[derive(Debug, Clone, Default)]\npub struct PageControl {{\n{body}\n}}\n")
}

pub fn tab_sheet_struct() -> String {
    let desc = crawrad_registry::components::tab_sheet();
    util::standard_text_control_struct("TabSheet", &desc)
}

pub fn emit_page_control_default(node: &Node) -> String {
    let vis = layout::is_visible(node);
    let en = layout::is_enabled(node);
    let active_page = match node.props.get("active_page") {
        Some(Value::Int(i)) if *i >= 0 => *i as usize,
        _ => 0,
    };
    let mut inits = vec![
        format!("visible: {vis}"),
        format!("enabled: {en}"),
        format!("active_page: {active_page}"),
        format!("active_tab: {active_page}"),
    ];
    let desc = crawrad_registry::components::page_control();
    inits.extend(util::catalogue_inits(
        node,
        &desc,
        &["visible", "enabled", "active_page"],
    ));
    let body = inits.join(", ");
    format!("PageControl {{ {body} }}")
}

pub fn emit_tab_sheet_default(node: &Node) -> String {
    let desc = crawrad_registry::components::tab_sheet();
    util::standard_text_control_default("TabSheet", node, &desc)
}

pub fn emit_actions(node: &Node, field: &str) -> Result<String, crate::Erro> {
    let mut code = String::new();
    let mut calls = String::new();
    if let Some(h) = layout::event_handler(node, "on_change") {
        let h_name = identificador(&h)?;
        calls.push_str(&format!("                    f.form.{h_name}();\n"));
    }
    let tail = util::emit_sync_tail(16);
    code.push_str(&format!(
        "        {{\n\
         \x20           let form = app.clone();\n\
         \x20           let weak = window.as_weak();\n\
         \x20           window.on_{field}_tab_changed(move |idx| {{\n\
         \x20               if let Ok(mut f) = form.lock()\n\
         \x20                   && f.form.{field}.enabled\n\
         \x20               {{\n\
         \x20                   f.form.{field}.active_page = idx as usize;\n\
         \x20                   f.form.{field}.active_tab = idx as usize;\n\
         {calls}\
         \x20               }}\n\
         {tail}\
         \x20           }});\n\
         \x20       }}\n"
    ));
    // return page control tab change actions
    Ok(code)
}

pub fn emit_slint(
    // page control hierarchy document
    doc: &Document,
    reg: &crawrad_registry::Registry,
    node: &Node,
    // page control layout bounds
    x: f32,
    y: f32,
    w: f32,
    // component height
    h: f32,
) -> Result<String, crate::Erro> {
    let name = identificador(node.name())?;
    let pos = layout::position(x, y);
    let children = super::emit_children(doc, reg, node, "    ")?;
    let tabs: Vec<&Node> = node
        .children
        .iter()
        .filter_map(|cid| doc.node(cid))
        .filter(|c| c.class == "TabSheet")
        .collect();

    // PageControl tab container
    let mut out = String::new();
    out.push_str(&format!("        {name} := Rectangle {{\n"));
    out.push_str(&format!("            {pos}\n"));
    out.push_str(&format!("            width: {w:.1}px;\n"));
    out.push_str(&format!("            height: {h:.1}px;\n"));
    // ParentColor: with the switch on the control paints the theme
    // surface and the form behind it reads through; with it off and a
    // real colour, it paints what the designer chose.
    let surface_value = util::surface(node, "Palette.alternate-background");
    out.push_str(&format!("            background: {surface_value};\n"));
    out.push_str("            border-width: 1px;\n");
    out.push_str("            border-color: Palette.border;\n");
    out.push_str("            clip: true;\n");
    if tabs.is_empty() {
        out.push_str(&format!(
            "            property <int> active-page: root.{name}_active_page;\n"
        ));
    } else {
        out.push_str("            Rectangle {\n");
        out.push_str("                x: 0px;\n");
        out.push_str("                y: 0px;\n");
        out.push_str("                width: parent.width;\n");
        out.push_str("                height: 24px;\n");
        out.push_str("                background: Palette.control-background;\n");
        out.push_str("                HorizontalLayout {\n");
        out.push_str("                    alignment: start;\n");
        out.push_str("                    spacing: 2px;\n");
        for (idx, tab) in tabs.iter().enumerate() {
            let tab_caption = util::escape_slint_string(&layout::text(tab));
            out.push_str("                    Rectangle {\n");
            out.push_str("                        min-width: 64px;\n");
            out.push_str(&format!(
                "                        background: root.{name}_active_page == {idx} ? Palette.alternate-background : Palette.control-background;\n"
            ));
            out.push_str("                        border-width: 1px;\n");
            out.push_str("                        border-color: Palette.border;\n");
            out.push_str("                        Text {\n");
            out.push_str(&format!("                            text: \"{tab_caption}\";\n"));
            out.push_str("                            color: Palette.foreground;\n");
            out.push_str("                            font-size: 11px;\n");
            out.push_str("                            horizontal-alignment: center;\n");
            out.push_str("                            vertical-alignment: center;\n");
            out.push_str("                        }\n");
            out.push_str(&util::emit_enabled_touch_area(
                24,
                &name,
                &format!(
                    "                            clicked => {{ root.{name}_tab_changed({idx}); }}\n"
                ),
            ));
            out.push_str("                    }\n");
        }
        out.push_str("                }\n");
        out.push_str("            }\n");
    }
    if !children.is_empty() {
        out.push_str(&children);
    }
    out.push_str("        }\n");
    Ok(out)
}

pub fn emit_tab_sheet_slint(
    doc: &Document,
    reg: &crawrad_registry::Registry,
    node: &Node,
) -> Result<String, crate::Erro> {
    let name = identificador(node.name())?;
    let children = super::emit_children(doc, reg, node, "    ")?;
    let active_cond = doc.parent_of(&node.id).and_then(|pid| {
        let parent = doc.node(pid)?;
        if parent.class != "PageControl" {
            return None;
        }
        let parent_name = identificador(parent.name()).ok()?;
        let idx = parent
            .children
            .iter()
            .filter_map(|cid| doc.node(cid))
            .filter(|c| c.class == "TabSheet")
            .position(|c| c.id == node.id)?;
        Some(format!("root.{parent_name}_active_page == {idx}"))
    });

    let mut out = String::new();
    out.push_str(&format!("        {name} := Rectangle {{\n"));
    out.push_str("            x: 0px;\n");
    if let Some(cond) = active_cond {
        out.push_str("            y: 24px;\n");
        out.push_str("            width: parent.width;\n");
        out.push_str("            height: parent.height - 24px;\n");
        out.push_str(&format!("            visible: {cond};\n"));
    } else {
        out.push_str("            y: 0px;\n");
        out.push_str("            width: parent.width;\n");
        out.push_str("            height: parent.height;\n");
    }
    if !children.is_empty() {
        out.push_str(&children);
    }
    out.push_str("        }\n");
    Ok(out)
}
