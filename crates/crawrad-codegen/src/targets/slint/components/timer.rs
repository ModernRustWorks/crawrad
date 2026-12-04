//! Slint component implementation for `Timer`.

use super::{codegen::SlintComponentCodegen, util};
use crate::{identificador, targets::slint::layout};
use crawrad_ir::{Document, Node, Value};

pub struct TimerCodegen;

impl SlintComponentCodegen for TimerCodegen {
    fn class(&self) -> &'static str {
        "Timer"
    }

    fn emits_slint_element(&self) -> bool {
        false
    }

    fn struct_definition(&self) -> String {
        struct_definition()
    }

    fn emit_default(&self, node: &Node) -> String {
        emit_default(node)
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        format!(
            "        if let Ok(mut app_guard) = app.lock() {{\n\
             \x20           app_guard.form.{field}.state.enabled = app_guard.form.{field}.enabled;\n\
             \x20           app_guard.form.{field}.state.interval_ms = app_guard.form.{field}.interval_ms;\n\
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
}

pub fn struct_definition() -> String {
    let desc = crawrad_registry::components::timer();
    let mut fields = vec![
        "    pub state: crawrad_runtime_slint::TimerState,".to_string(),
        util::FIELD_ENABLED.to_string(),
        "    pub interval_ms: u64,".to_string(),
    ];
    fields.extend(util::catalogue_fields(&desc, &["enabled", "interval"]));
    let body = fields.join("\n");
    format!("#[derive(Debug, Clone, Default)]\npub struct Timer {{\n{body}\n}}\n")
}

pub fn emit_default(node: &Node) -> String {
    let en = layout::is_enabled(node);
    let interval = match node.props.get("interval") {
        Some(Value::Int(i)) => (*i).max(0) as u64,
        _ => 1000,
    };
    let mut inits = vec![
        format!("state: crawrad_runtime_slint::TimerState::new({interval}, {en})"),
        format!("enabled: {en}"),
        format!("interval_ms: {interval}"),
    ];
    let desc = crawrad_registry::components::timer();
    inits.extend(util::catalogue_inits(node, &desc, &["enabled", "interval"]));
    let body = inits.join(", ");
    format!("Timer {{ {body} }}")
}

pub fn emit_actions(node: &Node, field: &str) -> Result<String, crate::Erro> {
    let mut code = String::new();
    if let Some(h) = layout::event_handler(node, "on_timer") {
        let h_name = identificador(&h)?;
        let interval = match node.props.get("interval") {
            Some(Value::Int(i)) if *i > 0 => *i as u64,
            _ => 1000,
        };
        code.push_str(&format!(
            "        {{\n\
             \x20           let form = app.clone();\n\
             \x20           let timer = slint::Timer::default();\n\
             \x20           timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis({interval}), move || {{\n\
             \x20               if let Ok(mut f) = form.lock()\n\
             \x20                   && f.form.{field}.enabled\n\
             \x20               {{\n\
             \x20                   f.form.{h_name}();\n\
             \x20               }}\n\
             \x20           }});\n\
             \x20           let _ = timer;\n\
             \x20       }}\n"
        ));
    }
    Ok(code)
}
