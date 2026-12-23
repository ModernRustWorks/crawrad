//! The texts an application says in its own code.
//!
//! The generated `locales` module gives the code `say(key, english)`. The call
//! is the record of the text: its key and its English are read from the user's
//! files, so Translations lists a new text as soon as the file is saved.

use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};

/// The function of the generated `locales` module that says a text.
const SAY: &str = "say";

/// The `(key, English)` of every text said in the project's own `.rs`, sorted by
/// key. A key said twice keeps the first English found.
pub fn read(project_dir: &Path) -> Vec<(String, String)> {
    let mut texts = Vec::new();
    for file in user_sources(&project_dir.join("src")) {
        if let Ok(source) = std::fs::read_to_string(&file) {
            texts.extend(in_source(&source));
        }
    }
    texts.sort_by(|a, b| a.0.cmp(&b.0));
    texts.dedup_by(|later, first| later.0 == first.0);
    texts
}

/// The `(key, English)` of every `say("key", "English")` in `source`, in order.
/// A file being written, which does not read as Rust, has none.
pub fn in_source(source: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Ok(tokens) = source.parse::<TokenStream>() {
        collect(tokens, &mut out);
    }
    out
}

fn collect(tokens: TokenStream, out: &mut Vec<(String, String)>) {
    let mut called = false;
    for tree in tokens {
        if let TokenTree::Group(group) = &tree {
            if called && group.delimiter() == Delimiter::Parenthesis {
                out.extend(said(group.stream()));
            }
            collect(group.stream(), out);
        }
        called = matches!(&tree, TokenTree::Ident(name) if name == SAY);
    }
}

/// The two texts of a call, when both are written in place.
fn said(arguments: TokenStream) -> Option<(String, String)> {
    let mut arguments = arguments.into_iter();
    let key = literal(arguments.next()?)?;
    let comma = matches!(arguments.next()?, TokenTree::Punct(p) if p.as_char() == ',');
    let english = literal(arguments.next()?)?;
    (comma && !key.is_empty()).then_some((key, english))
}

fn literal(tree: TokenTree) -> Option<String> {
    let TokenTree::Literal(literal) = tree else {
        return None;
    };
    match syn::Lit::new(literal) {
        syn::Lit::Str(text) => Some(text.value()),
        _ => None,
    }
}

/// The `.rs` files under `dir` that the user writes, sorted.
fn user_sources(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if is_user_source(&path) {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn is_user_source(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.ends_with(".rs") && !n.ends_with(".designer.rs") && n != "locales.rs")
}

#[cfg(test)]
#[path = "test/code_texts/test.rs"]
mod tests;
