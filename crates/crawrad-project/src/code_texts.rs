//! The texts an application says in its own code.
//!
//! The generated `locales` module gives the code `say(key, english)`. The call
//! is the record of the text: its key and its English are read from the user's
//! files, so Translations lists a new text as soon as the file is saved.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use crate::kept_read::KeptRead;

/// The function of the generated `locales` module that says a text.
const SAY: &str = "say";

/// The texts that have a name: `const TEXT: &str = "...";`, `let text = "...";`.
/// `None` is a name given to two different texts, which says neither.
type Names = BTreeMap<String, Option<String>>;

thread_local! {
    /// The texts of the project asked last, kept while its sources do not change.
    static KEPT: RefCell<KeptRead<Vec<(String, String)>>> = const { RefCell::new(KeptRead::new()) };
}

/// The `(key, English)` of every text said in the project's own `.rs`, sorted by
/// key. A key said twice keeps the first English found.
pub fn read(project_dir: &Path) -> Vec<(String, String)> {
    let files = user_sources(&project_dir.join("src"));
    KEPT.with_borrow_mut(|kept| kept.of(files, texts_of))
}

fn texts_of(files: &[PathBuf]) -> Vec<(String, String)> {
    let sources: Vec<TokenStream> = files
        .iter()
        .filter_map(|file| std::fs::read_to_string(file).ok()?.parse().ok())
        .collect();
    // A constant may live in another file than the call
    let mut constants = Names::new();
    for source in &sources {
        named(source, &["const", "static"], &mut constants);
    }
    let mut texts = Vec::new();
    for source in sources {
        collect(source, &constants, &mut texts);
    }
    texts.sort_by(|a, b| a.0.cmp(&b.0));
    texts.dedup_by(|later, first| later.0 == first.0);
    texts
}

/// The `(key, English)` of every `say("key", "English")` in `source`, in order.
/// Either text may be a name the same source gives it. A file being written, which does not read as Rust, has none.
pub fn in_source(source: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Ok(tokens) = source.parse::<TokenStream>() {
        collect(tokens, &Names::new(), &mut out);
    }
    out
}

/// Adds to `names` the texts named by one of `words` right in `tokens`, without
/// going into its blocks.
fn named(tokens: &TokenStream, words: &[&str], names: &mut Names) {
    let mut tokens = tokens.clone().into_iter().peekable();
    while let Some(tree) = tokens.next() {
        if !matches!(&tree, TokenTree::Ident(word) if words.iter().any(|w| word == w)) {
            continue;
        }
        let Some(TokenTree::Ident(name)) = tokens.next() else {
            continue;
        };
        let equals =
            |t: &TokenTree| matches!(t, TokenTree::Punct(p) if matches!(p.as_char(), '=' | ';'));
        while tokens.next_if(|t| !equals(t)).is_some() {}
        tokens.next();
        let value = tokens.next().and_then(literal);
        let ends = matches!(tokens.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ';');
        let value = value.filter(|_| ends);
        names
            .entry(name.to_string())
            .and_modify(|text| *text = text.take().filter(|t| Some(t) == value.as_ref()))
            .or_insert(value);
    }
}

fn collect(tokens: TokenStream, outer: &Names, out: &mut Vec<(String, String)>) {
    // What this block names hides the same name outside
    let mut here = Names::new();
    named(&tokens, &["const", "static", "let"], &mut here);
    let mut names = outer.clone();
    names.extend(here);
    let mut called = false;
    for tree in tokens {
        if let TokenTree::Group(group) = &tree {
            if called && group.delimiter() == Delimiter::Parenthesis {
                out.extend(said(group.stream(), &names));
            }
            collect(group.stream(), &names, out);
        }
        called = matches!(&tree, TokenTree::Ident(name) if name == SAY);
    }
}

/// The two texts of a call, when both are written in place or have a name.
fn said(arguments: TokenStream, names: &Names) -> Option<(String, String)> {
    let mut arguments = arguments.into_iter();
    let mut next = || {
        let one: Vec<TokenTree> = arguments
            .by_ref()
            .take_while(|t| !matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
            .collect();
        text(one, names)
    };
    let (key, english) = (next()?, next()?);
    (!key.is_empty()).then_some((key, english))
}

/// A literal, or the text a name such as `TEXT` or `texts::TEXT` stands for.
fn text(mut argument: Vec<TokenTree>, names: &Names) -> Option<String> {
    let last = argument.pop()?;
    let path = |t: &TokenTree| match t {
        TokenTree::Ident(_) => true,
        TokenTree::Punct(p) => p.as_char() == ':',
        _ => false,
    };
    match &last {
        TokenTree::Ident(name) if argument.iter().all(path) => {
            names.get(&name.to_string()).cloned().flatten()
        }
        _ if argument.is_empty() => literal(last),
        _ => None,
    }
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
