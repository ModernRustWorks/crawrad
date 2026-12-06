//! **No icon CrawRAD emits is a character borrowed from a font** (issue #89).
//!
//! # The defect this exists to make impossible again
//!
//! Every icon the generator used to write was a character: `U+25B2` and
//! `U+25BC` for the SpinEdit's arrows, `U+00D7` for the Drawer's close button,
//! `U+1F4C5` and `U+1F552` for the DateTimePicker. A character is an icon only
//! while some font on the user's machine happens to carry it, and when none
//! does, **nothing says so** — the control simply looks like it never had an
//! icon. That is how the calendar vanished from a capture taken with a renderer
//! that carries no colour emoji: no error, no fallback box, no log line.
//!
//! It is also why one source string looked like two different pictures: the
//! same `U+1F4C5` lands as a flat monochrome glyph under one renderer and a
//! red-and-white colour emoji under another, because each resolves it against a
//! different font. Convergence between targets is impossible while the picture
//! is chosen by whatever font answers.
//!
//! The replacement is [`crawrad_runtime_makepad::icon`]: drawn in a shader,
//! so it cannot go missing, is identical by construction, takes the control's
//! colour and follows its disabled state.
//!
//! # Why a ratchet and not a fix
//!
//! The five characters were replaced in one commit. Nothing stopped the sixth:
//! an icon is the cheapest thing in the world to type, the DSL takes any
//! string, and **no compiler, no clippy lint and no runtime check objects** —
//! the picture is simply absent on a machine nobody tested on. This file is
//! the only thing in the product that can say no.
//!
//! # What it looks at, and what it cannot see
//!
//! It generates a form holding **one of every class in the catalogue** and
//! reads the emitted text — so it covers the class written tomorrow with no
//! edit here, and it is indifferent to how the string was assembled, which
//! source scanning is not.
//!
//! It cannot see a character that arrives from the user's own form (a caption,
//! a hint), and it should not: the user may type what he likes. It judges only
//! what CrawRAD itself writes — and the document below carries ASCII names, so
//! anything pictographic in the output came from the generator.
//!
//! **A line comment is skipped**, in every target. A comment draws nothing, so
//! `380 × 280` explaining a measurement in a generated doc comment is prose and
//! not an icon; counting it would have a frozen target's number flip on a
//! wording change. Nothing hides there either, for the same reason: a comment
//! cannot put a picture on screen. A block comment (`/* */`) is not detected —
//! the generators do not emit one today, and that is the limit of the rule.
//!
//! # Where the banned set comes from
//!
//! Rust's standard library carries no Unicode category tables, so the test
//! cannot ask "is this character a symbol". The ranges in [`PICTOGRAPHIC`] are
//! the blocks an author actually reaches into for an icon — arrows, geometric
//! shapes, dingbats, emoji — plus the handful of Latin-1 signs that get drafted
//! as icons, `U+00D7` above all. Letters with accents, dashes, quotes and the
//! ellipsis are **deliberately outside**: they are text, and a caption in
//! Portuguese is not a defect.
//!
//! The limit is therefore stated and not hidden: a pictographic character from
//! a block not listed below would pass. The list is one line to extend, and
//! extending it is the fix.

use crate::Gerador;
use crawrad_ir::{Document, Rect};
use crawrad_registry::Registry;

/// The character ranges that hold pictures rather than text.
///
/// Each entry is inclusive. The Latin-1 signs are listed one by one because
/// their block is mostly letters: `U+00D7` (multiplication sign, which was the
/// Drawer's close button), `U+00F7`, `U+00B1`, `U+00A9`, `U+00AE`, `U+2122`.
const PICTOGRAPHIC: &[(char, char)] = &[
    ('\u{00a9}', '\u{00a9}'),   // (c)
    ('\u{00ae}', '\u{00ae}'),   // (r)
    ('\u{00b1}', '\u{00b1}'),   // plus-minus
    ('\u{00d7}', '\u{00d7}'),   // multiplication sign -- the old close button
    ('\u{00f7}', '\u{00f7}'),   // division sign
    ('\u{2122}', '\u{2122}'),   // trade mark
    ('\u{2190}', '\u{21ff}'),   // arrows
    ('\u{2200}', '\u{22ff}'),   // mathematical operators
    ('\u{2300}', '\u{23ff}'),   // miscellaneous technical (the media symbols)
    ('\u{2500}', '\u{257f}'),   // box drawing
    ('\u{2580}', '\u{259f}'),   // block elements
    ('\u{25a0}', '\u{25ff}'),   // geometric shapes -- the old arrows live here
    ('\u{2600}', '\u{27bf}'),   // miscellaneous symbols and dingbats
    ('\u{2b00}', '\u{2bff}'),   // miscellaneous symbols and arrows
    ('\u{fe0f}', '\u{fe0f}'),   // the emoji variation selector
    ('\u{1f000}', '\u{1faff}'), // emoji, including the calendar and the clock
];

/// How many pictographic characters each target is still allowed to emit.
///
/// **It only goes down.** `makepad` is the reference target and is at zero: it
/// is the one under product work by the owner's decision of 05/12/2026, and it
/// is where the icons are drawn. The other two are frozen (`frozen: not
/// makepad`) — their numbers are recorded so the defect cannot grow there
/// either while nobody is working on them, and so that whoever thaws them
/// knows exactly how much is left.
///
/// The two frozen numbers are **measured by this test**, over a form carrying
/// one of every class — not estimated. They are higher than the first count
/// posted on issue #89 (egui 6, slint 5), which counted distinct characters per
/// component by hand; this counts every place one is emitted, which is what
/// somebody would have to go and change.
const ICON_DEBT: &[(&str, usize)] = &[("egui", 12), ("makepad", 0), ("slint", 8)];

/// Every generator the crate ships.
fn targets() -> Vec<Box<dyn Gerador>> {
    vec![
        Box::new(crate::GeradorRxp) as Box<dyn Gerador>,
        Box::new(crate::GeradorMakepad),
        Box::new(crate::targets::slint::GeradorSlint),
    ]
}

/// A form with **one of every class in the catalogue**, every event wired.
///
/// Every name is ASCII on purpose: anything pictographic in the output is the
/// generator's, never the document's.
fn every_class() -> Document {
    let r = Registry::builtin();
    let mut d = Document::new("form_main", "Form");
    {
        let root = d.node_mut("form_main").expect("the brand new root");
        root.set_rect(Rect::new(0.0, 0.0, 640.0, 420.0));
        root.set_name("form_main");
        root.set_text("Form1");
    }
    let mut y = 8.0;
    let mut form_events: Vec<(String, String)> = Vec::new();
    for desc in r.all() {
        if desc.class == "Form" {
            for e in &desc.events {
                form_events.push((
                    e.name.to_string(),
                    crate::handler_padrao("form_main", e.name),
                ));
            }
            continue;
        }
        let id = r.suggest_id(desc.class, |i| d.node(i).is_some());
        let (w, h) = desc.default_size;
        let mut n = r
            .instantiate(desc.class, id.clone(), Rect::new(8.0, y, w, h))
            .expect("the catalogue instantiates what it lists");
        for e in &desc.events {
            n.events
                .insert(e.name.into(), crate::handler_padrao(&id, e.name));
        }
        d.add_child("form_main", n).expect("it goes on the form");
        y += h + 4.0;
    }
    let root = d.node_mut("form_main").expect("the root");
    for (event, handler) in form_events {
        root.events.insert(event, handler);
    }
    d.validate().expect("valid");
    d
}

/// True when `c` is a picture rather than text, by [`PICTOGRAPHIC`].
fn is_pictographic(c: char) -> bool {
    PICTOGRAPHIC.iter().any(|(lo, hi)| c >= *lo && c <= *hi)
}

/// Every `\u{...}` escape a line spells out, decoded.
///
/// Writing the escape instead of the character is the obvious way around a
/// sweep of the text, so the sweep reads it too. An escape that does not parse
/// is ignored: this is a net for icons, not a Rust lexer.
fn escaped_chars(line: &str) -> Vec<char> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i + 3 < bytes.len() {
        if bytes[i] == b'\\' && bytes[i + 1] == b'u' && bytes[i + 2] == b'{' {
            let rest = &line[i + 3..];
            if let Some(end) = rest.find('}') {
                if let Ok(n) = u32::from_str_radix(&rest[..end], 16)
                    && let Some(c) = char::from_u32(n)
                {
                    out.push(c);
                }
                i += 3 + end;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// **The gate.** Not one picture CrawRAD writes is borrowed from a font.
#[test]
fn no_emitted_icon_is_a_font_character() {
    let doc = every_class();
    let reg = Registry::builtin();
    let mut complaints: Vec<String> = Vec::new();
    let mut swept = 0usize;

    for g in targets() {
        let target = g.alvo();
        let allowed = ICON_DEBT
            .iter()
            .find(|(t, _)| *t == target)
            .map(|(_, n)| *n)
            .unwrap_or_else(|| panic!("target `{target}` ships and ICON_DEBT does not name it"));
        let mut found: Vec<String> = Vec::new();
        for file in g.gerar(&doc, "app", &reg).expect("generating") {
            swept += 1;
            for (i, line) in file.conteudo.lines().enumerate() {
                if line.trim_start().starts_with("//") {
                    // prose, in Rust and in slint markup alike: it draws nothing
                    continue;
                }
                let mut seen: Vec<char> = Vec::new();
                for c in line.chars().chain(escaped_chars(line)) {
                    if is_pictographic(c) && !seen.contains(&c) {
                        seen.push(c);
                        found.push(format!(
                            "{target} · {}:{} · U+{:04X} · {}",
                            file.caminho.display(),
                            i + 1,
                            c as u32,
                            line.trim()
                        ));
                    }
                }
            }
        }
        if found.len() > allowed {
            complaints.push(format!(
                "{target}: {} pictographic character(s) emitted, {allowed} allowed:\n  {}",
                found.len(),
                found.join("\n  ")
            ));
        } else if found.len() < allowed {
            complaints.push(format!(
                "{target}: {} emitted and {allowed} allowed -- the ratchet only goes \
                 DOWN. Lower this target's number in ICON_DEBT to {} in the same \
                 commit, or the next icon slips in under the slack.",
                found.len(),
                found.len()
            ));
        }
    }

    assert!(
        swept >= 9,
        "three targets should have emitted at least nine files; swept {swept}. \
         A sweep over nothing passes silently, which is the failure mode this \
         count exists to catch."
    );
    assert!(
        complaints.is_empty(),
        "an icon must be DRAWN, never asked of a font (#89).\n\n{}\n\n\
         Draw it: `crawrad-runtime-makepad/src/icon.rs` holds the presets, and \
         `tests/dsl_gate.rs` checks each one instantiates.",
        complaints.join("\n\n")
    );
}

/// The ranges themselves, so a typo in the table is caught here and not by a
/// mysteriously permissive gate.
#[test]
fn the_banned_ranges_separate_pictures_from_text() {
    // pictures
    for c in ['\u{25b2}', '\u{25bc}', '\u{00d7}', '\u{1f4c5}', '\u{1f552}'] {
        assert!(
            is_pictographic(c),
            "U+{:04X} is one of the five this issue is about",
            c as u32
        );
    }
    // text, and it must stay allowed: a Portuguese caption is not a defect
    for c in ['a', 'A', '1', 'á', 'ç', 'Á', '—', '…', '›', '"', '\''] {
        assert!(
            !is_pictographic(c),
            "U+{:04X} is text and the gate must not object to it",
            c as u32
        );
    }
    // and the escape reader
    assert_eq!(escaped_chars(r"text: \u{25b2} end"), vec!['\u{25b2}']);
    assert_eq!(escaped_chars(r"nothing here"), Vec::<char>::new());
    assert_eq!(escaped_chars(r"\u{zzz}"), Vec::<char>::new());
}
