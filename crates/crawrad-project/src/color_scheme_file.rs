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

/// **The text to write out for the colours in use.**
///
/// The shell picks the path and shows the phrase; what goes IN the file is
/// decided here, beside the reader that takes it back.
#[note("color-scheme-file-export-text")]
pub fn export_text(pref: &crate::workspace::Preferences) -> String {
    to_toml(
        pref.editor_color_scheme.short_name(),
        pref.editor_color_base,
        &pref.editor_custom_colors,
        &pref.editor_diagnostic_colors,
    )
}

/// **Reads a scheme from a file on disk.**
///
/// # Errors
///
/// A phrase for the status bar, whether the file could not be opened or its
/// contents are not a scheme -- the person wants one sentence either way.
#[note("color-scheme-file-read-file")]
pub fn read_file(path: &std::path::Path) -> Result<ImportedScheme, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("The file could not be read: {e}"))?;
    from_toml(&text)
}

/// **Asks for a path and writes the colours there** (#164).
///
/// The dialog lives here and not in the shell for two reasons: the shell's
/// share of this feature is a button, and `crawrad_runtime::file_dialog`
/// answers `CRAWRAD_FILE_DIALOG_ANSWER` -- so the whole trip, dialog
/// included, is provable without a window.
///
/// Returns the phrase for the status bar, or `None` when the person
/// cancelled: a cancel is not a failure and says nothing.
#[note("color-scheme-file-export-dialog")]
pub fn export_dialog(pref: &crate::workspace::Preferences) -> Option<String> {
    let path = crawrad_runtime::file_dialog::pick_save(&request("Export colour scheme"))?;
    Some(write_to(&path, pref))
}

/// **Writes the colours to a path already chosen**, and says what happened.
///
/// Split from the dialog so the half that touches the disk can be proved:
/// driving `rfd` from a test would mean an environment variable and an
/// `unsafe` block, and this house allows neither.
#[note("color-scheme-file-write-to")]
pub fn write_to(path: &std::path::Path, pref: &crate::workspace::Preferences) -> String {
    match std::fs::write(path, export_text(pref)) {
        Ok(()) => format!("Colour scheme written to {}", path.display()),
        Err(e) => format!("The colour scheme could not be written: {e}"),
    }
}

/// **Asks for a file and reads the colours in it** (#164).
///
/// `None` when the person cancelled. `Some(Err(..))` carries the phrase
/// that says why the file was refused -- and nothing has changed.
#[note("color-scheme-file-import-dialog")]
pub fn import_dialog() -> Option<Result<ImportedScheme, String>> {
    let chosen = crawrad_runtime::file_dialog::pick_open(&request("Import colour scheme"))?;
    Some(read_file(chosen.first()?))
}

/// The dialog both halves share: one filter, one extension.
fn request(title: &str) -> crawrad_runtime::file_dialog::FileDialogRequest {
    crawrad_runtime::file_dialog::FileDialogRequest {
        title: title.to_string(),
        filter: "Colour scheme (*.toml)|*.toml".to_string(),
        file_name: "crawrad-colours.toml".to_string(),
        default_ext: "toml".to_string(),
        ..Default::default()
    }
}
