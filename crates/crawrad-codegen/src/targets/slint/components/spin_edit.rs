//! Slint component implementation for `SpinEdit`.

use super::{codegen::SlintComponentCodegen, util};
use crate::{identificador, targets::slint::layout};
use crawrad_ir::{Document, Node, Value};

pub struct SpinEditCodegen;

impl SlintComponentCodegen for SpinEditCodegen {
    fn class(&self) -> &'static str {
        "SpinEdit"
    }

    fn struct_definition(&self) -> String {
        struct_definition()
    }

    fn emit_default(&self, node: &Node) -> String {
        emit_default(node)
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        emit_sync(field)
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
        vec![
            format!("callback {name}_edited(string);"),
            format!("callback {name}_up();"),
            format!("callback {name}_down();"),
        ]
    }

    fn slint_properties(&self, node: &Node) -> Vec<String> {
        let name = identificador(node.name()).unwrap_or_else(|_| node.name().to_string());
        let val = match node.props.get("value") {
            Some(Value::Int(i)) => *i,
            _ => 0,
        };
        let en = layout::is_enabled(node);
        let readonly = matches!(node.props.get("readonly"), Some(Value::Bool(true)));
        let editor_enabled = !matches!(node.props.get("editor_enabled"), Some(Value::Bool(false)));
        let read_only = readonly || !editor_enabled;
        vec![
            format!("in-out property <string> {name}_text: \"{val}\";"),
            format!("in-out property <bool> {name}_enabled: {en};"),
            format!("in-out property <bool> {name}_read_only: {read_only};"),
        ]
    }

    fn std_widgets(&self) -> &'static [&'static str] {
        &[]
    }
}

pub fn struct_definition() -> String {
    let desc = crawrad_registry::components::spin_edit();
    let mut fields = util::common_control_fields();
    fields.extend(util::catalogue_fields(&desc, &["visible", "enabled"]));
    let body = fields.join("\n");
    format!("#[derive(Debug, Clone, Default)]\npub struct SpinEdit {{\n{body}\n}}\n")
}

pub fn emit_default(node: &Node) -> String {
    let mut inits = util::common_control_inits(node);
    let desc = crawrad_registry::components::spin_edit();
    inits.extend(util::catalogue_inits(node, &desc, &["visible", "enabled"]));
    let body = inits.join(", ");
    format!("SpinEdit {{ {body} }}")
}

pub fn emit_sync(field: &str) -> String {
    format!(
        "        {{\n\
         \x20           if let Ok(app_guard) = app.lock() {{\n\
         \x20               let shown = app_guard.form.{field}.value.to_string();\n\
         \x20               if window.get_{field}_text().as_str() != shown {{\n\
         \x20                   window.set_{field}_text(shown.into());\n\
         \x20               }}\n\
         \x20               window.set_{field}_enabled(app_guard.form.{field}.enabled);\n\
         \x20               window.set_{field}_read_only(app_guard.form.{field}.readonly || !app_guard.form.{field}.editor_enabled);\n\
         \x20           }}\n\
         \x20       }}\n"
    )
}

pub fn emit_actions(node: &Node, field: &str) -> Result<String, crate::Erro> {
    let on_change_call = util::format_handler_call(node, "on_change")?;
    // One `let` chain per guard. The generated crate is `edition = "2024"`,
    // `rust-version = "1.88"` (`dependencies.rs:292`), so `let` chains are
    // available. Nothing runs after `val.trim().parse::<i64>()` inside the
    // lock block (`on_change` is gated inside `value != before`), and nothing
    // runs after `weak.upgrade()` inside `if parsed`, so folding both keeps
    // exact runtime and handler-firing behaviour while avoiding
    // `clippy::collapsible_if`.
    let mut out = format!(
        "        {{\n\
         \x20           let form = app.clone();\n\
         \x20           let weak = window.as_weak();\n\
         \x20           window.on_{field}_edited(move |val| {{\n\
         \x20               let mut parsed = false;\n\
         \x20               if let Ok(mut f) = form.lock()\n\
         \x20                   && f.form.{field}.enabled\n\
         \x20                   && f.form.{field}.editor_enabled\n\
         \x20                   && !f.form.{field}.readonly\n\
         \x20                   && let Ok(v) = val.trim().parse::<i64>()\n\
         \x20               {{\n\
         \x20                   let before = f.form.{field}.value;\n\
         \x20                   let bounded = f.form.{field}.min_value != 0 || f.form.{field}.max_value != 0;\n\
         \x20                   f.form.{field}.value = if bounded {{ v.clamp(f.form.{field}.min_value, f.form.{field}.max_value.max(f.form.{field}.min_value)) }} else {{ v }};\n\
         \x20                   parsed = true;\n\
         \x20                   if f.form.{field}.value != before {{\n\
         {on_change_call}\
         \x20                   }}\n\
         \x20               }}\n\
         \x20               if parsed\n\
         \x20                   && let Some(window) = weak.upgrade()\n\
         \x20               {{\n\
         \x20                   sync_ui(&window, &form);\n\
         \x20               }}\n\
         \x20           }});\n\
         \x20       }}\n"
    );
    out.push_str(&emit_step_action(
        field,
        "up",
        "saturating_add",
        &on_change_call,
    ));
    out.push_str(&emit_step_action(
        field,
        "down",
        "saturating_sub",
        &on_change_call,
    ));
    Ok(out)
}

fn emit_step_action(field: &str, suffix: &str, op: &str, on_change_call: &str) -> String {
    let tail = util::emit_sync_tail(16);
    // Nothing runs after the `enabled && !readonly` guard inside the lock
    // block (`on_change` is inside `value != before`; `sync_ui` is outside the
    // lock), so folding into one `let` chain preserves behaviour.
    format!(
        "        {{\n\
         \x20           let form = app.clone();\n\
         \x20           let weak = window.as_weak();\n\
         \x20           window.on_{field}_{suffix}(move || {{\n\
         \x20               if let Ok(mut f) = form.lock()\n\
         \x20                   && f.form.{field}.enabled\n\
         \x20                   && !f.form.{field}.readonly\n\
         \x20               {{\n\
         \x20                   let before = f.form.{field}.value;\n\
         \x20                   let step = f.form.{field}.increment.max(1);\n\
         \x20                   let next = f.form.{field}.value.{op}(step);\n\
         \x20                   let bounded = f.form.{field}.min_value != 0 || f.form.{field}.max_value != 0;\n\
         \x20                   f.form.{field}.value = if bounded {{ next.clamp(f.form.{field}.min_value, f.form.{field}.max_value.max(f.form.{field}.min_value)) }} else {{ next }};\n\
         \x20                   if f.form.{field}.value != before {{\n\
         {on_change_call}\
         \x20                   }}\n\
         \x20               }}\n\
         {tail}\
         \x20           }});\n\
         \x20       }}\n"
    )
}

pub fn emit_slint(node: &Node, x: f32, y: f32, w: f32, h: f32) -> Result<String, crate::Erro> {
    let name = identificador(node.name())?;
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
    out.push_str(
        "            HorizontalLayout {\n\
         \x20               padding-left: 6px;\n\
         \x20               padding-right: 2px;\n\
         \x20               spacing: 0px;\n",
    );
    out.push_str(&format!(
        "                {name}_input := TextInput {{\n\
         \x20                   horizontal-stretch: 1;\n\
         \x20                   text <=> root.{name}_text;\n\
         \x20                   color: Palette.foreground;\n\
         \x20                   font-size: 13px;\n\
         \x20                   horizontal-alignment: left;\n\
         \x20                   vertical-alignment: center;\n\
         \x20                   single-line: true;\n\
         \x20                   enabled: root.{name}_enabled;\n\
         \x20                   read-only: root.{name}_read_only;\n\
         \x20                   edited => {{ root.{name}_edited(self.text); }}\n\
         \x20               }}\n"
    ));
    out.push_str(&emit_step_button(&name, "up", "▲"));
    out.push_str(&emit_step_button(&name, "down", "▼"));
    out.push_str("            }\n");
    out.push_str("        }\n");
    Ok(out)
}

fn emit_step_button(name: &str, suffix: &str, glyph: &str) -> String {
    format!(
        "                {name}_{suffix} := TouchArea {{\n\
         \x20                   width: 16px;\n\
         \x20                   enabled: root.{name}_enabled;\n\
         \x20                   mouse-cursor: pointer;\n\
         \x20                   clicked => {{ root.{name}_{suffix}(); }}\n\
         \x20                   Text {{\n\
         \x20                       width: 100%;\n\
         \x20                       height: 100%;\n\
         \x20                       text: \"{glyph}\";\n\
         \x20                       font-size: 9px;\n\
         \x20                       color: Palette.foreground;\n\
         \x20                       horizontal-alignment: center;\n\
         \x20                       vertical-alignment: center;\n\
         \x20                   }}\n\
         \x20               }}\n"
    )
}
