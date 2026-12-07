//! **A colour scheme that can leave this machine** (#164).
//!
//! The IDE could already edit the editor's colours; what it could not do is
//! hand them to somebody else. This is the file that travels: TOML, because
//! a person opens it, reads it and fixes a hex by hand -- a scheme is not a
//! binary and should not pretend to be one.
//!
//! What it carries is exactly what the IDE can honour: the nine syntax
//! colours, the six diagnostic ones, and the scheme the custom set was
//! derived from. Nothing else, so an import can never promise more than the
//! editor draws.

use crawrad_note::note;

use crate::workspace::{EditorColorScheme, EditorCustomColors, EditorDiagnosticColors};

/// What an imported file turned out to hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedScheme {
    /// What the author called it. Shown when it is picked; never a file name.
    pub name: String,
    /// The ready-made scheme the colours were derived from.
    pub base: EditorColorScheme,
    pub syntax: EditorCustomColors,
    pub diagnostic: EditorDiagnosticColors,
}

/// The nine syntax keys, in the order the Options dialog shows them.
const SYNTAX_KEYS: [&str; 9] = [
    "keyword",
    "typename",
    "function",
    "identifier",
    "comment",
    "number",
    "string",
    "delimiter",
    "background",
];

/// The six diagnostic keys, in the same order.
const DIAGNOSTIC_KEYS: [&str; 6] = [
    "error",
    "warning",
    "info",
    "error_band",
    "warning_band",
    "info_band",
];

/// **Writes a scheme out**, ready to be saved and sent to somebody.
///
/// The comment at the top is part of the format on purpose: a file that
/// lands in a chat window should say what it is without anybody explaining.
#[note("color-scheme-file-to-toml")]
pub fn to_toml(
    name: &str,
    base: EditorColorScheme,
    syntax: &EditorCustomColors,
    diagnostic: &EditorDiagnosticColors,
) -> String {
    let s = syntax.fields();
    let d = diagnostic.fields();
    let mut out = String::from(
        "# CrawRAD editor colour scheme.\n# Edit a hex by hand if you like; the IDE reads this file back.\n\n",
    );
    out.push_str(&format!("name = \"{}\"\n", escape(name)));
    out.push_str(&format!("base = \"{}\"\n\n[syntax]\n", base.key()));
    for (k, v) in SYNTAX_KEYS.iter().zip(s.iter()) {
        out.push_str(&format!("{k} = \"{v}\"\n"));
    }
    out.push_str("\n[diagnostic]\n");
    for (k, v) in DIAGNOSTIC_KEYS.iter().zip(d.iter()) {
        out.push_str(&format!("{k} = \"{v}\"\n"));
    }
    out
}

/// **Reads a scheme back.**
///
/// A missing colour keeps the one the base scheme has -- a file written by
/// an older IDE still imports. A colour that is PRESENT and malformed is
/// refused by name instead: silently dropping a colour somebody typed is
/// the failure this would be blamed for.
///
/// # Errors
///
/// A phrase for the dialog: the file is not TOML, or a colour in it is not
/// a hex colour.
#[note("color-scheme-file-from-toml")]
pub fn from_toml(text: &str) -> Result<ImportedScheme, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|e| format!("this is not a colour scheme file: {e}"))?;
    let name = table
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("Imported")
        .to_string();
    let base = table
        .get("base")
        .and_then(|v| v.as_str())
        .map_or(EditorColorScheme::ModernDark, EditorColorScheme::from_key);

    let mut syntax: [String; 9] = base
        .preset()
        .unwrap_or_default()
        .fields()
        .map(str::to_string);
    read_into(&table, "syntax", &SYNTAX_KEYS, &mut syntax)?;
    let mut diagnostic: [String; 6] = EditorDiagnosticColors::default()
        .fields()
        .map(str::to_string);
    read_into(&table, "diagnostic", &DIAGNOSTIC_KEYS, &mut diagnostic)?;

    let mut out_syntax = EditorCustomColors::default();
    out_syntax.update_from_fields(&syntax);
    let mut out_diagnostic = EditorDiagnosticColors::default();
    out_diagnostic.update_from_fields(&diagnostic);
    Ok(ImportedScheme {
        name,
        base,
        syntax: out_syntax,
        diagnostic: out_diagnostic,
    })
}

/// Reads one table's colours over the defaults, refusing a bad one by name.
fn read_into<const N: usize>(
    table: &toml::Table,
    section: &str,
    keys: &[&str; N],
    into: &mut [String; N],
) -> Result<(), String> {
    let Some(sub) = table.get(section).and_then(|v| v.as_table()) else {
        return Ok(());
    };
    for (i, key) in keys.iter().enumerate() {
        let Some(value) = sub.get(*key) else { continue };
        let Some(text) = value.as_str() else {
            return Err(format!("`{section}.{key}` is not a colour"));
        };
        if crate::workspace::hex_to_rgba(text).is_none() {
            return Err(format!("`{section}.{key}` is not a hex colour: {text}"));
        }
        into[i] = text.to_string();
    }
    Ok(())
}

/// A name goes inside a TOML string, so the two characters that would end it
/// early have to be held.
fn escape(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
#[path = "test/color_scheme_file/test.rs"]
mod test;
