//! A Makepad form in the languages its project ships (#414).
//!
//! The texts typed in the designer are English, the default. With a project
//! that has `locales/*.toml`, each form gets a `set_language` that puts every
//! translatable text of its state in the chosen language: `sync_ui` then
//! redraws them, so the switch happens while the app runs. The window title
//! follows from the form's `title`, and the choice is recorded in
//! `crawrad_runtime::language`, where a screen opened later picks it up.

use crawrad_ir::{Document, Node};
use crawrad_registry::Registry;

use crate::{Erro, identificador};

/// The `impl` block with the form's `set_language`, or nothing when the
/// project ships no translations.
pub(crate) fn set_language_impl(
    doc: &Document,
    reg: &Registry,
    root: &Node,
    form_type: &str,
    emitted: &[&Node],
    base: Option<&Document>,
) -> Result<String, Erro> {
    if !crate::has_locales() {
        return Ok(String::new());
    }
    let form_name = identificador(root.name())?;
    let mut before = String::new();
    let mut lines = String::new();
    if doc.inherits().is_some() {
        lines.push_str("        self.base.set_language(lang);\n");
    }
    if let Some(crawrad_ir::Value::Str(title)) = root.props.get("text") {
        let key = crawrad_ir::text_key(&form_name, &root.id, "text");
        lines.push_str(&format!(
            "        Form::base_mut(self).title = crate::locales::say({key:?}, {title:?}).to_string();\n"
        ));
    }
    for node in emitted {
        if base.is_some_and(|b| doc.is_inherited(&node.id, b)) {
            continue;
        }
        let Some(desc) = reg.get(&node.class) else {
            continue;
        };
        let fields = super::state::fields_of(desc);
        for &prop in crawrad_ir::TRANSLATABLE {
            let Some(crawrad_ir::Value::Str(text)) = node.props.get(prop) else {
                continue;
            };
            if text.is_empty() || desc.prop(prop).is_none() {
                continue;
            }
            let field =
                super::state::field_of(desc.class, prop, &crawrad_ir::Value::Str(String::new()));
            let field = if field.name.is_empty() {
                prop
            } else {
                field.name
            };
            if !fields
                .iter()
                .any(|(name, ty)| name == field && ty == "String")
            {
                continue;
            }
            let node_name = identificador(node.name())?;
            let key = crawrad_ir::text_key(&form_name, &node.id, prop);
            lines.push_str(&format!(
                "        self.{node_name}.{field} = crate::locales::say({key:?}, {text:?}).to_string();\n"
            ));
        }
        let (were, now) = crate::targets::shared::list_language(&form_name, node, desc, &fields)?;
        before.push_str(&were);
        lines.push_str(&now);
    }
    Ok(format!(
        "\nimpl {form_type} {{\n\
         \x20   /// Puts this form's texts in `lang`, English when a text has no\n\
         \x20   /// translation; the next `sync_ui` draws them.\n\
         \x20   pub fn set_language(&mut self, lang: &str) {{\n\
         {before}\
         \x20       crawrad_runtime::language::set_current(lang);\n\
         \x20       crate::locales::set_current(lang);\n\
         {lines}\
         \x20   }}\n\
         }}\n"
    ))
}

/// What a form runs first, before its `OnCreate`: it starts in the language
/// the app is in, else in the start language.
pub(crate) fn start_line() -> &'static str {
    if crate::has_locales() {
        "            self.form.set_language(&crawrad_runtime::language::current().unwrap_or_else(crate::locales::language));\n"
    } else {
        ""
    }
}

/// The main window's title bar follows the form's `title`, when the form
/// has a caption to translate.
pub(crate) fn caption_sync_line(is_main: bool, root: &Node) -> &'static str {
    if is_main
        && crate::has_locales()
        && matches!(root.props.get("text"), Some(crawrad_ir::Value::Str(_)))
    {
        "        self.ui.label(id!(caption_label.label)).set_text(cx, &Form::base(&self.form).title);\n"
    } else {
        ""
    }
}
