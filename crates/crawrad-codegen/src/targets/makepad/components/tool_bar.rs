//! Makepad component implementation for `ToolBar`.

use super::codegen::MakepadComponentCodegen;
use crate::identificador;
use crate::targets::makepad::layout;
use crate::targets::makepad::state;
use crawrad_ir::{Document, Node};

/// What this class paints behind the children it holds (#33): the
/// floating label's patch is cut out of exactly this colour, so the
/// emitter below and `fills_background` must never drift apart.
pub const BACKGROUND: &str = "(CRAWRAD_COLOR_TOOL_BAR_BG)";

/// The AppBar's own background: the same surface as the TabBar, at the other end
/// of the screen.
const APP_BAR_BACKGROUND: &str = "#2d2e32";

pub struct ToolBarCodegen;

impl MakepadComponentCodegen for ToolBarCodegen {
    fn fills_background(&self, node: &Node) -> Option<String> {
        super::codegen::own_colour_or(node, BACKGROUND)
    }

    fn class(&self) -> &'static str {
        "ToolBar"
    }

    // Its id lands on a `View`, which has no `set_disabled` of its own, so
    // `enabled::apply` reaches makepad's empty default. It greys out through
    // the `{name}_dim` layer instead. See the note on `needs_dim_overlay`.
    fn needs_dim_overlay(&self) -> bool {
        true
    }

    fn struct_definition(&self) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("ToolBar").expect("ToolBar desc");
        let fields = state::fields_of(desc);
        let body = crate::targets::makepad::state::struct_lines(&fields);
        format!("#[derive(Debug, Clone, Default)]\npub struct ToolBar {{\n{body}\n}}\n")
    }

    fn emit_default(&self, node: &Node) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("ToolBar").expect("ToolBar desc");
        let inits = state::inits_of(node, desc);
        let body = inits
            .iter()
            .map(|(n, v)| format!("{n}: {v}, "))
            .collect::<String>();
        let title = layout::str_val(node, "makepad.title").unwrap_or("");
        format!(
            "ToolBar {{ {body}title: {}.to_string() }}",
            crate::literal(title)
        )
    }

    fn emit_sync(&self, _doc: &Document, node: &Node, field: &str) -> String {
        let is_app_bar = is_app_bar(node);
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("ToolBar").expect("ToolBar desc");
        let fields = state::fields_of(desc);
        if fields.is_empty() {
            return String::new();
        }
        let reads = fields
            .iter()
            .map(|(f, _)| format!("&self.form.{field}.{f}"))
            .collect::<Vec<_>>()
            .join(", ");
        if !is_app_bar {
            return format!("        let _ = ({reads});\n");
        }
        let show_back_prop = match node.props.get("makepad.show_back") {
            Some(crawrad_ir::Value::Enum(s) | crawrad_ir::Value::Str(s)) => s.as_str(),
            _ => "Auto",
        };
        format!(
            "        let _ = ({reads});\n\
             \x20       let show_back = crawrad_runtime::screens::should_show_back({}, CRAWRAD_IS_PUSHED_SCREEN);\n\
             \x20       self.ui.widget(id!({field}.back_cell)).set_visible(cx, show_back);\n\
             \x20       self.ui.label(id!({field}.title_lbl)).set_text(cx, &self.form.{field}.title);\n",
            crate::literal(show_back_prop),
        )
    }

    fn emit_actions(
        &self,
        doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        let is_app_bar = is_app_bar(node);
        if !is_app_bar {
            return Ok(String::new());
        }
        let back_action = match doc
            .node(&doc.root)
            .and_then(|root| layout::handler(root, "on_back"))
        {
            Some(h) => format!("            self.form.{}();\n", identificador(&h)?),
            None => "            if CRAWRAD_IS_PUSHED_SCREEN {\n                crawrad_runtime::screens::close();\n            }\n".to_string(),
        };
        let pressed = format!("self.ui.button(id!({field}.back_cell.back_btn)).clicked(actions)");
        Ok(format!(
            "        if {pressed} {{\n{back_action}        }}\n"
        ))
    }

    fn emit_dsl(
        &self,
        doc: &Document,
        reg: &crawrad_registry::Registry,
        node: &Node,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Result<String, crate::Erro> {
        let pos = layout::posicao(x, y);
        let name = identificador(node.name())?;
        let is_app_bar = is_app_bar(node);
        if !is_app_bar {
            // its controls go IN it, where the designer laid them out:
            // a container's children are skipped by the form's own loop, and
            // until this the bar emitted none — a control on a ToolBar was
            // missing from the generated app
            return Ok(format!(
                "            {name} = <View> {{\n\
                 \x20               {pos}\n\
                 \x20               width: {w}, height: {h},\n\
                 \x20               flow: Overlay,\n\
                 \x20               show_bg: true,\n\
                 \x20               draw_bg: {{ color: {BACKGROUND} }}\n\
                 {}\
                 \x20           }}\n",
                super::emit_children(doc, reg, node, "    ")?
            ));
        }
        let title = match node.props.get("makepad.title") {
            Some(crawrad_ir::Value::Str(s)) => s.as_str(),
            _ => "",
        };
        let title_esc = title.replace('\\', "\\\\").replace('"', "\\\"");
        let _ = super::emit_children(doc, reg, node, "    ")?;
        Ok(format!(
            "            {name} = <View> {{\n\
             \x20               {pos}\n\
             \x20               width: {w}, height: 50.0,\n\
             \x20               flow: Overlay,\n\
             \x20               show_bg: true,\n\
             \x20               draw_bg: {{ color: {APP_BAR_BACKGROUND} }}\n\
             \x20               app_bar_row = <View> {{\n\
             \x20               width: Fill, height: Fill,\n\
             \x20               flow: Right,\n\
             \x20               align: {{ y: 0.5 }},\n\
             \x20               padding: {{ left: 8.0, right: 8.0 }},\n\
             \x20               spacing: 8.0,\n\
             \x20               back_cell = <View> {{\n\
             \x20                   visible: false,\n\
             \x20                   width: 36.0, height: 36.0,\n\
             \x20                   flow: Overlay,\n\
             \x20                   align: {{ x: 0.5, y: 0.5 }},\n\
             \x20                   back_btn = <ButtonFlatter> {{\n\
             \x20                       width: Fill, height: Fill,\n\
             \x20                       padding: 0, margin: 0,\n\
             \x20                       text: \"\"\n\
             \x20                   }}\n\
             \x20                   back_icon = <CrawradIconBack> {{\n\
             \x20                       draw_icon: {{ color: #f0f1f3 }}\n\
             \x20                   }}\n\
             \x20               }}\n\
             \x20               title_lbl = <Label> {{\n\
             \x20                   width: Fill, height: Fit,\n\
             \x20                   draw_text: {{\n\
             \x20                       color: #f0f1f3,\n\
             \x20                       text_style: <THEME_FONT_BOLD> {{ font_size: 13.0 }}\n\
             \x20                   }}\n\
             \x20                   text: \"{title_esc}\"\n\
             \x20               }}\n\
             \x20               }}\n\
             {}\
             \x20           }}\n",
            super::emit_children(doc, reg, node, "    ")?
        ))
    }
}

/// Returns `true` when a `ToolBar` node uses the `AppBar` style on Makepad.
pub(crate) fn is_app_bar(node: &Node) -> bool {
    matches!(
        node.props.get("makepad.style"),
        Some(crawrad_ir::Value::Enum(s) | crawrad_ir::Value::Str(s)) if s == "AppBar"
    )
}
