//! The gate over the tab's dirty mark.
//!
//! The half that needs a window — `apply_over`, the poll, the write — has its
//! wire gate in `fios.rs`.

/// **The dirty mark lives where the X is**, as in a modern editor: the close button
/// has a `dirty` on its background (the dot) and on its glyph (the X hides
/// unless the mouse is on it). A circle drawn by the shader, not a font
/// glyph: nothing can turn it into an empty box.
#[test]
fn the_dirty_dot_takes_the_place_of_the_x() {
    let dsl = include_str!("../../ide_app/theme/workspace.rs");
    let close = &dsl[dsl
        .find("tab_close = <View>")
        .expect("the tab's close button")..];
    let close = &close[..close.find("icone =").unwrap()];
    assert!(
        close.contains("instance dirty: 0.0"),
        "the close button lost its dirty state"
    );
    assert!(
        close.contains("uniform color_dot: (CRAWRAD_ACENTO)"),
        "the dot is the IDE's Rust orange"
    );
    assert!(close.contains("sdf.circle("), "the dot is drawn, not typed");
    // The X is a DRAWING now (#194), so the rule moved with it: the icon's
    // shader carries `mix(1.0, hovered, dirty)` and the IDE feeds `hovered`
    // from the tab's rect, because a drawing over a button cannot see that
    // button's hover. What this still protects is the BEHAVIOUR -- the dot
    // takes the X's place, and the X comes back under the mouse.
    let shader = include_str!("../../ide_app/theme/class_icons.rs");
    assert!(
        shader.contains("mix(1.0, self.hovered, self.dirty)"),
        "the icon stopped giving its place to the dirty dot"
    );
    let drawing = include_str!("../../ide_app/draw.rs");
    assert!(
        drawing.contains("hovered: (hovered)"),
        "nothing tells the X whether the mouse is on it, so it would stay          hidden for ever on an unsaved file"
    );
}

/// Writing the open file again keeps the person's caret and undo history: only
/// `show_text_with_undo`, which puts ANOTHER file in the view, starts over.
#[test]
fn the_shell_never_starts_the_open_file_over() {
    for (name, source) in [
        ("build", include_str!("../../ide_app/build.rs")),
        ("link", include_str!("../../ide_app/link.rs")),
        ("buffer", include_str!("../../ide_app/editor/buffer.rs")),
        ("keys", include_str!("../../ide_app/editor/keys.rs")),
    ] {
        assert!(source.contains("code_view::follow_text("), "{name}");
        for setter in ["code_view().set_text(", "vista.set_text("] {
            assert!(!source.contains(setter), "{name} starts the editor over");
        }
    }
}
