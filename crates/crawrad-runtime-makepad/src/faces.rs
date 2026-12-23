//! **The faces a text can have**: the theme's font in regular, bold, italic and
//! bold italic, and a monospaced one, chosen at run time.
//!
//! Makepad 1.0.0 has no "bold" switch: a face is another `font_family`
//! resource, written in the DSL. This module declares them and hands the chosen
//! one to a widget that is already on screen, either through `apply_over`
//! ([`apply`], any widget) or straight into a `DrawText` the caller owns
//! ([`family`]).
//!
//! Makepad expands only the documents the application's main one reaches, and
//! loads only the font files that one names. An application whose main
//! document leaves `<CrawradFaces> {}` out keeps the face each control has:
//! [`over`] answers nothing, and no control is touched.

use std::collections::HashMap;

use crawrad_note::note;
use makepad_widgets::makepad_draw::shader::draw_text::FontFamily;
use makepad_widgets::*;

live_design! {
    link widgets;
    use link::theme::*;

    // The application's main document names this one (`<CrawradFaces> {}`):
    // Makepad loads only the font files that document reaches, and a face can
    // be chosen after the form is on screen. The CJK glyphs stay regular in
    // all of them, or every application would carry another 18 MB of font.
    pub CrawradFaces = {
        regular = <THEME_FONT_REGULAR> {}
        bold = <THEME_FONT_REGULAR> { font_family: {
            latin = font("crate://makepad_widgets/resources/IBMPlexSans-SemiBold.ttf", -0.1, 0.0)
        } }
        italic = <THEME_FONT_REGULAR> { font_family: {
            latin = font("crate://makepad_widgets/resources/IBMPlexSans-Italic.ttf", -0.1, 0.0)
        } }
        bold_italic = <THEME_FONT_REGULAR> { font_family: {
            latin = font("crate://makepad_widgets/resources/IBMPlexSans-BoldItalic.ttf", -0.1, 0.0)
        } }
        mono = <THEME_FONT_REGULAR> { font_family: {
            latin = font("crate://self/resources/LiberationMono-Regular.ttf", 0.0, 0.0)
        } }
    }
}

#[note("faces-face")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Face {
    #[default]
    Regular,
    Bold,
    Italic,
    BoldItalic,
    /// Every character as wide as the others: clocks, counters and code.
    Mono,
}

/// Whether `name` is a font whose characters are all as wide.
fn monospaced(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    [
        "mono",
        "courier",
        "consolas",
        "menlo",
        "cascadia code",
        "fira code",
    ]
    .iter()
    .any(|known| name.contains(known))
}

impl Face {
    /// The face a `Font` asks for. The family it names decides one thing, whether
    /// the text is monospaced; the monospaced face has no bold and no italic.
    pub fn of_font(name: &str, bold: bool, italic: bool) -> Self {
        if monospaced(name) {
            Self::Mono
        } else {
            Self::of(bold, italic)
        }
    }

    #[note("faces-face-of")]
    pub fn of(bold: bool, italic: bool) -> Self {
        match (bold, italic) {
            (false, false) => Self::Regular,
            (true, false) => Self::Bold,
            (false, true) => Self::Italic,
            (true, true) => Self::BoldItalic,
        }
    }
}

/// `{ draw_text: { text_style: { <family> } } }`, as `live!` would write it.
fn over_nodes(family: &[LiveNode]) -> Vec<LiveNode> {
    let open = |id: LiveId| LiveNode::from_id_value(id, LiveValue::Object);
    let close = || LiveNode::from_value(LiveValue::Close);
    let mut nodes = vec![
        open(LiveId(0)),
        open(live_id!(draw_text)),
        open(live_id!(text_style)),
    ];
    nodes.extend_from_slice(family);
    nodes.extend([close(), close(), close()]);
    nodes
}

/// One face: the nodes that put it on a widget, and the family itself.
#[derive(Default)]
struct FaceStyle {
    over: Vec<LiveNode>,
    family: Option<FontFamily>,
}

struct Faces {
    /// In the order of [`Face`].
    styles: [FaceStyle; 5],
    /// The widgets that left the theme's face, and the one each has now.
    changed: HashMap<WidgetUid, Face>,
}

impl Faces {
    fn style(&self, face: Face) -> &FaceStyle {
        &self.styles[face as usize]
    }
}

/// The `font_family` of one face, or nothing while its files are not loaded.
fn family_nodes(cx: &Cx, face: LiveId) -> Vec<LiveNode> {
    let registry = cx.live_registry.borrow();
    let path = [
        live_id!(CrawradFaces).as_instance(),
        face.as_instance(),
        live_id!(font_family).as_field(),
    ];
    let nodes = registry
        .live_files
        .iter()
        .map(|file| &file.expanded.nodes)
        .filter(|nodes| !nodes.is_empty())
        .find_map(|nodes| {
            let at = nodes.child_by_path(0, &path)?;
            Some(nodes[at..nodes.skip_node(at)].to_vec())
        })
        .unwrap_or_default();
    let loaded = nodes.iter().all(|node| match &node.value {
        LiveValue::Font(font) => font.paths.iter().all(|p| cx.get_dependency(p).is_ok()),
        _ => true,
    });
    if loaded { nodes } else { Vec::new() }
}

fn style_of(cx: &mut Cx, face: LiveId) -> FaceStyle {
    let nodes = family_nodes(cx, face);
    if nodes.is_empty() {
        return FaceStyle::default();
    }
    let mut family = FontFamily::new(cx);
    family.apply_over(cx, &nodes);
    FaceStyle {
        over: over_nodes(&nodes),
        family: Some(family),
    }
}

fn faces(cx: &mut Cx) -> &mut Faces {
    if !cx.has_global::<Faces>() {
        let styles = [
            live_id!(regular),
            live_id!(bold),
            live_id!(italic),
            live_id!(bold_italic),
            live_id!(mono),
        ]
        .map(|face| style_of(cx, face));
        cx.set_global(Faces {
            styles,
            changed: HashMap::new(),
        });
    }
    cx.get_global::<Faces>()
}

#[note("faces-apply")]
pub fn apply(cx: &mut Cx, widget: &WidgetRef, face: Face) {
    if widget.is_empty() {
        return;
    }
    let uid = widget.widget_uid();
    let faces = faces(cx);
    // a control nobody styled keeps the face its own theme gave it, which for
    // a title is not the regular one
    if faces.changed.get(&uid).copied().unwrap_or_default() == face {
        return;
    }
    faces.changed.insert(uid, face);
    let over = over(cx, face);
    if !over.is_empty() {
        widget.apply_over(cx, &over);
    }
}

#[note("faces-over")]
pub fn over(cx: &mut Cx, face: Face) -> Vec<LiveNode> {
    faces(cx).style(face).over.clone()
}

#[note("faces-family")]
pub fn family(cx: &mut Cx, face: Face) -> Option<FontFamily> {
    faces(cx).style(face).family.clone()
}

/// Puts `face` on the texts a widget draws itself.
pub(crate) fn dress<const N: usize>(cx: &mut Cx, face: Face, texts: [&mut DrawText; N]) {
    if let Some(family) = family(cx, face) {
        for text in texts {
            text.text_style.font_family = family.clone();
        }
    }
}

#[cfg(test)]
#[path = "test/faces/test.rs"]
mod tests;
