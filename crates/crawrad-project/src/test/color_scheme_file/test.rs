//! **The gates over a colour scheme that leaves this machine** (#164).

use crate::color_scheme_file::{from_toml, to_toml};
use crate::workspace::{EditorColorScheme, EditorCustomColors, EditorDiagnosticColors};

/// A scheme with every colour different from every other, so a field that
/// lands in the wrong slot cannot pass unnoticed.
fn distinct() -> (EditorCustomColors, EditorDiagnosticColors) {
    let mut syntax = EditorCustomColors::default();
    syntax.update_from_fields(&[
        "#110000".into(),
        "#220000".into(),
        "#330000".into(),
        "#440000".into(),
        "#550000".into(),
        "#660000".into(),
        "#770000".into(),
        "#880000".into(),
        "#990000".into(),
    ]);
    let mut diagnostic = EditorDiagnosticColors::default();
    diagnostic.update_from_fields(&[
        "#001100".into(),
        "#002200".into(),
        "#003300".into(),
        "#004400".into(),
        "#005500".into(),
        "#006600".into(),
    ]);
    (syntax, diagnostic)
}

/// **Every colour survives the trip**, in its own slot.
///
/// Fifteen colours written out and read back, all different: a file that
/// swapped `comment` for `number` would still round trip if the test used
/// the defaults, because several of them share a value.
#[test]
fn a_scheme_comes_back_exactly_as_it_left() {
    let (syntax, diagnostic) = distinct();
    let text = to_toml(
        "Isaque's own",
        EditorColorScheme::Monokai,
        &syntax,
        &diagnostic,
    );
    let back = from_toml(&text).expect("what we just wrote has to read back");

    assert_eq!(back.name, "Isaque's own");
    assert_eq!(back.base, EditorColorScheme::Monokai);
    assert_eq!(back.syntax.fields(), syntax.fields());
    assert_eq!(back.diagnostic.fields(), diagnostic.fields());
}

/// **A colour that is present and malformed is refused BY NAME.**
///
/// The alternative is what makes people distrust an importer: taking the
/// file, dropping the colour it could not read, and saying nothing.
#[test]
fn a_broken_colour_is_refused_and_named() {
    let (syntax, diagnostic) = distinct();
    let text = to_toml("x", EditorColorScheme::ModernDark, &syntax, &diagnostic)
        .replace("comment = \"#550000\"", "comment = \"not a colour\"");
    let err = from_toml(&text).expect_err("a bad colour has to stop the import");
    assert!(
        err.contains("comment"),
        "the refusal must say WHICH colour: {err}"
    );
}

/// **A file from an older IDE still imports.** A colour it does not carry
/// keeps the one the base scheme has, which is the whole reason `base` is
/// written down.
#[test]
fn a_missing_colour_falls_back_to_the_base() {
    let text = "name = \"Half a scheme\"\nbase = \"monokai\"\n\n[syntax]\nkeyword = \"#123456\"\n";
    let back = from_toml(text).expect("a partial file is still a scheme");
    assert_eq!(back.syntax.keyword, "#123456");
    let base = EditorColorScheme::Monokai
        .preset()
        .expect("Monokai is a preset");
    assert_eq!(
        back.syntax.comment, base.comment,
        "a colour the file does not carry comes from the base scheme"
    );
}

/// Text that is not a scheme at all says so, instead of arriving as a
/// scheme of defaults that silently replaces the person's colours.
#[test]
fn something_that_is_not_a_scheme_is_not_imported() {
    assert!(from_toml("<html><body>nope</body></html>").is_err());
}

/// The file says what it is to whoever opens it, and a name with a quote in
/// it does not break the file it is written into.
#[test]
fn the_file_introduces_itself_and_holds_an_awkward_name() {
    let (syntax, diagnostic) = distinct();
    let text = to_toml(
        "the \"best\" one",
        EditorColorScheme::ModernLight,
        &syntax,
        &diagnostic,
    );
    assert!(text.starts_with("# CrawRAD editor colour scheme."));
    let back = from_toml(&text).expect("a quoted name must not break the file");
    assert_eq!(back.name, "the \"best\" one");
    assert_eq!(back.base, EditorColorScheme::ModernLight);
}
