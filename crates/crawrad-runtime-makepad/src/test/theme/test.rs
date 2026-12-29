//! What can be measured of the PALETTE **without a window**.
//!
//! The owner rejected this canvas looking at it next to the RXP, and the
//! diagnosis was *"material contrast"*: in egui every kind of control has a
//! value and a border of its own, and here *"everything is the same dark
//! rectangle, with no border"*. What these tests demand is not aesthetics — it
//! is the **relationship between the tokens**, which is exactly what flattens
//! out when somebody touches one colour on its own.
//!
//! They mirror the RXP's (`crawrad-runtime-egui/src/tests.rs:2500-2546`), and the
//! ruler is the same: 4.5:1 for text and 3:1 for the outline that identifies a
//! control (the WCAG floor). They do not mirror the VALUE from there, and they
//! cannot — the RXP's paper is light and this one's is dark. They mirror the
//! ROLE each colour plays, which is what ADR 0013 demands.

use super::*;

/// The WCAG contrast ratio between two opaque colours.
///
/// The same computation as the RXP's (`crawrad-runtime-egui/src/tests.rs:2502`),
/// with the input in `[f32; 4]` because that is how a token lives here.
fn contrast(a: [f32; 4], b: [f32; 4]) -> f32 {
    fn lum(c: [f32; 4]) -> f32 {
        fn channel(v: f32) -> f32 {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(c[0]) + 0.7152 * channel(c[1]) + 0.0722 * channel(c[2])
    }
    let (x, y) = (lum(a), lum(b));
    let (light, dark) = if x > y { (x, y) } else { (y, x) };
    (light + 0.05) / (dark + 0.05)
}

/// A token's relative luminance — to compare who is lighter.
fn luminance(c: [f32; 4]) -> f32 {
    // Reuses the contrast computation against absolute black: monotonic, and
    // therefore enough to sort by.
    contrast(c, [0.0, 0.0, 0.0, 1.0])
}

// ---------------------------------------------------------------------------
// The value hierarchy — item 3 on the owner's list
// ---------------------------------------------------------------------------

#[test]
fn the_button_rises_and_the_field_sinks_against_the_paper() {
    // *"In egui the button is lighter than the background (it rises) and the
    // text field is darker (it sinks). In Makepad the two are the same."* It is
    // an interface convention since Windows 95 and a classic RAD IDE uses it — and it is
    // what makes a form readable WITHOUT reading the text.
    //
    // A bare `>` would pass with a one-bit step. The minimum step is what the
    // eye reads: 10% of contrast to each side.
    assert!(
        luminance(MAKEPAD_WIDGET) >= luminance(MAKEPAD_PAPER) * 1.10,
        "the button face ({:.4}) has to RISE above the paper ({:.4})",
        luminance(MAKEPAD_WIDGET),
        luminance(MAKEPAD_PAPER)
    );
    assert!(
        luminance(MAKEPAD_WIDGET_INPUT) <= luminance(MAKEPAD_PAPER) * 0.90,
        "the field ({:.4}) has to SINK below the paper ({:.4})",
        luminance(MAKEPAD_WIDGET_INPUT),
        luminance(MAKEPAD_PAPER)
    );
}

#[test]
fn the_container_is_not_the_button_face() {
    // The owner circled three containers in the print and wrote "Scroll???": he
    // could not tell a `ScrollBox` from a `Panel` from a `GroupBox`. Part of the
    // cause was this — the container surface and the button face were the SAME
    // token, so a panel and a button came out identical.
    assert_ne!(MAKEPAD_PANEL, MAKEPAD_WIDGET);
    assert_ne!(MAKEPAD_PANEL, MAKEPAD_PAPER);
    // And the container has to be visible against the paper — it is the reason
    // the RXP has a `PAINEL` of its own
    // (`crawrad-runtime-egui/src/lib.rs:172-177`).
    assert!(
        contrast(MAKEPAD_PANEL, MAKEPAD_PAPER) > 1.0,
        "the container vanished into the paper"
    );
}

// ---------------------------------------------------------------------------
// The border — item 1, which on its own solves half of it
// ---------------------------------------------------------------------------

#[test]
fn the_outline_says_where_the_control_is() {
    // The WCAG asks for 3:1 on the outline that identifies a control. This is
    // the test that rejects the old `#45475a`: it measured 1.5:1 against the
    // paper, that is, the form read as *"a set of holes"*.
    for (label, background) in [
        ("paper", MAKEPAD_PAPER),
        ("field", MAKEPAD_WIDGET_INPUT),
        ("face", MAKEPAD_WIDGET),
    ] {
        let r = contrast(MAKEPAD_BORDER, background);
        assert!(r >= 3.0, "control border over {label}: {r:.2}:1");
    }
    // The container frame is more discreet on purpose — it may not compete with
    // the outline of whatever is INSIDE it — and the floor is the same one the
    // RXP adopts for its own pair (`crawrad-runtime-egui/src/tests.rs:2545`).
    assert!(contrast(MAKEPAD_PANEL_BORDER, MAKEPAD_PANEL) >= 2.0);
    assert!(contrast(MAKEPAD_PANEL_BORDER, MAKEPAD_PAPER) >= 2.0);
}

#[test]
fn the_form_text_reads_over_any_surface() {
    for (label, background) in [
        ("paper", MAKEPAD_PAPER),
        ("field", MAKEPAD_WIDGET_INPUT),
        ("face", MAKEPAD_WIDGET),
        ("container", MAKEPAD_PANEL),
        ("selection", MAKEPAD_SELECTION),
    ] {
        let r = contrast(MAKEPAD_TEXT, background);
        assert!(r >= 4.5, "form text over {label}: {r:.2}:1");
    }
    // Disabled is weaker on purpose, but it still has to be readable.
    let r = contrast(MAKEPAD_TEXT_DIM, MAKEPAD_PAPER);
    assert!(r >= 4.5, "disabled text over paper: {r:.2}:1");
}

#[test]
fn the_grid_reads_like_a_drawing_board() {
    // *"The grid is far too weak. In egui the dots read like a drawing board; in
    // Makepad they almost disappear."* The old `#585b70` measured 2.1:1 against
    // the paper.
    let r = contrast(MAKEPAD_GRID, MAKEPAD_PAPER);
    assert!(r >= 3.0, "grid dot over the paper: {r:.2}:1");
    // And it may not compete with the outline of the controls: what pulls the
    // eye is the drawing, not its frame.
    assert!(luminance(MAKEPAD_GRID) < luminance(MAKEPAD_BORDER));
}

// ---------------------------------------------------------------------------
// The accelerator — the classic RAD `&`
// ---------------------------------------------------------------------------

#[test]
fn the_ampersand_marks_the_key_and_is_not_drawn() {
    // The owner saw **`&OK`** written on a button. The Win32 contract is: `&`
    // marks the access key and does not reach the screen; `&&` is a literal `&`.
    assert_eq!(sem_acelerador("&OK"), "OK");
    assert_eq!(sem_acelerador("S&ave"), "Save");
    assert_eq!(sem_acelerador("Ma&&Pa"), "Ma&Pa");
    assert_eq!(sem_acelerador("no mark"), "no mark");
    // A `&` at the end has nothing to mark, and disappears all the same.
    assert_eq!(sem_acelerador("end&"), "end");
}

#[test]
fn the_underline_lands_on_the_character_the_ampersand_marked() {
    // The index is in BYTES of the ALREADY CLEANED text — that is how whoever
    // draws slices the `&str` to measure the prefix.
    assert_eq!(indice_do_acelerador("&OK"), Some(0));
    assert_eq!(indice_do_acelerador("S&ave"), Some(1));
    // `&&` marks nothing, and the literal `&` it leaves behind counts one byte.
    assert_eq!(indice_do_acelerador("Ma&&Pa"), None);
    assert_eq!(indice_do_acelerador("Ma&&P&a"), Some(4));
    assert_eq!(indice_do_acelerador("no mark"), None);
    assert_eq!(indice_do_acelerador("end&"), None);
    // An accented character before the mark: the index has to walk in bytes, and
    // `ç` is two of them. An index in characters would put the underline in the
    // wrong place — and slicing a `&str` by it would panic in mid-frame.
    let t = "Endereço &Novo";
    let i = indice_do_acelerador(t).expect("there is a mark");
    let clean = sem_acelerador(t);
    assert_eq!(&clean[i..i + 1], "N");
}

#[test]
fn the_light_page_turns_the_form_roles_and_leaves_the_designer_marks() {
    // The web page is white, its text dark, and what the designer
    // draws over it (accent, handles, the ruler) keeps its colour.
    assert_eq!(light_page_ink(MAKEPAD_PAPER), rgb(0xFF, 0xFF, 0xFF));
    let paper = light_page_ink(MAKEPAD_PAPER);
    assert!(contrast(light_page_ink(MAKEPAD_TEXT), paper) >= 7.0);
    assert!(contrast(light_page_ink(MAKEPAD_TEXT), light_page_ink(MAKEPAD_WIDGET)) >= 7.0);
    assert!(luminance(light_page_ink(MAKEPAD_WIDGET)) < luminance(paper));
    for mark in [
        MAKEPAD_ACCENT,
        MAKEPAD_HANDLE,
        MAKEPAD_REGUA_FUNDO,
        MAKEPAD_BG,
    ] {
        assert_eq!(light_page_ink(mark), mark);
    }
}

/// **A disabled control still has to show what it holds.**
///
/// `THEME_COLOR_TEXT_DISABLED` was `THEME_COLOR_U_1`, and in these files
/// `U_1` is a SURFACE step -- `THEME_COLOR_OUTSET_1` picks the very same
/// one -- so disabled text was painted in a background colour and came out
/// unreadable. Dimming must say "you cannot use this", never "you cannot
/// read this". The ruler is the file's own: the disabled LABEL tokens
/// beside it already chose a step, and the text has to dim alike.
#[test]
fn disabled_text_is_dimmed_but_never_painted_in_a_surface_colour() {
    for (name, src) in [
        ("theme_dark.rs", include_str!("../../theme_dark.rs")),
        ("theme_light.rs", include_str!("../../theme_light.rs")),
    ] {
        let step = |token: &str| -> &str {
            let at = src
                .find(&format!("pub {token} = ("))
                .unwrap_or_else(|| panic!("{name} has no {token}"));
            let open = at + src[at..].find('(').expect("the opening") + 1;
            let close = open + src[open..].find(')').expect("the closing");
            src[open..close].trim()
        };
        let text = step("THEME_COLOR_TEXT_DISABLED");
        assert_ne!(
            text,
            step("THEME_COLOR_OUTSET_1"),
            "{name}: disabled text takes a surface colour, so it cannot be read"
        );
        assert_eq!(
            text,
            step("THEME_COLOR_LABEL_INNER_DISABLED"),
            "{name}: disabled text and the disabled label must dim alike"
        );
    }
}

/// The component colours moved from the emitters to the theme (#313) so that
/// the browser could have light ones. The dark ones are one neutral family
/// (#420): the purple the emitters wrote sat beside Makepad's grey.
#[test]
fn the_dark_component_colours_are_the_neutral_ones() {
    let dark = include_str!("../../theme_dark.rs");
    for (name, colour) in [
        ("FORM_BG", "#242424"),
        ("PANEL_BG", "#2a2c2e"),
        ("SURFACE_ALT", "#1f2123"),
        ("INPUT_BG", "#17181a"),
        ("BORDER", "#7c8187"),
        ("TAB_ACTIVE_FG", "#89b4fa"),
        ("TOOL_BAR_BG", "#2a2c2e"),
        ("TOAST_BG", "#3a3c41"),
    ] {
        let line = format!("pub CRAWRAD_COLOR_{name} = {colour}\n");
        assert!(
            dark.replace("\r\n", "\n").contains(&line),
            "missing: {line}"
        );
    }
}

/// A colour named in one theme only is a live_design error, and those are silent.
#[test]
fn both_themes_name_the_same_component_colours() {
    let names = |source: &str| -> Vec<String> {
        source
            .lines()
            .filter_map(|line| line.trim().strip_prefix("pub CRAWRAD_COLOR_"))
            .filter_map(|rest| rest.split_whitespace().next().map(str::to_string))
            .collect()
    };
    let dark = names(include_str!("../../theme_dark.rs"));
    let light = names(include_str!("../../theme_light.rs"));
    assert!(!dark.is_empty());
    assert_eq!(dark, light);
}

/// What the designer paints a control nobody coloured with is what the
/// application's theme gives it (#420).
#[test]
fn the_designer_paints_with_the_colours_of_the_apps_theme() {
    let pages = [
        (false, include_str!("../../theme_dark.rs")),
        (true, include_str!("../../theme_light.rs")),
    ];
    for (token, role) in [
        (MAKEPAD_PAPER, "CRAWRAD_COLOR_FORM_BG"),
        (MAKEPAD_WIDGET, "THEME_COLOR_OUTSET"),
        (MAKEPAD_WIDGET, "CRAWRAD_COLOR_BTN_BG"),
        (MAKEPAD_WIDGET_INPUT, "THEME_COLOR_INSET"),
        (MAKEPAD_WIDGET_INPUT, "CRAWRAD_COLOR_INPUT_BG"),
        (MAKEPAD_WIDGET_INPUT, "CRAWRAD_COLOR_PROGRESS_TRACK"),
        (MAKEPAD_WIDGET_INPUT, "CRAWRAD_COLOR_SCROLLBAR_BG"),
        (MAKEPAD_BORDER, "THEME_COLOR_BEVEL_OUTSET_1"),
        (MAKEPAD_BORDER, "THEME_COLOR_BEVEL_INSET_1"),
        (MAKEPAD_BORDER, "CRAWRAD_COLOR_BORDER"),
        (MAKEPAD_PANEL, "CRAWRAD_COLOR_PANEL_BG"),
        (MAKEPAD_PANEL, "CRAWRAD_COLOR_CHROME_BG"),
        (MAKEPAD_PANEL, "CRAWRAD_COLOR_TOOL_BAR_BG"),
        (MAKEPAD_PANEL, "CRAWRAD_COLOR_STATUS_BAR_BG"),
        (MAKEPAD_SCROLL_SURFACE, "CRAWRAD_COLOR_SURFACE_ALT"),
        (MAKEPAD_PANEL_BORDER, "CRAWRAD_COLOR_CHROME_BORDER"),
        (MAKEPAD_TEXT, "THEME_COLOR_LABEL_INNER"),
        (MAKEPAD_TEXT, "THEME_COLOR_LABEL_OUTER"),
        (MAKEPAD_TEXT, "THEME_COLOR_TEXT"),
        (MAKEPAD_TEXT, "CRAWRAD_COLOR_TEXT_MAIN"),
        (MAKEPAD_TEXT_DIM, "CRAWRAD_COLOR_MUTED_TEXT"),
    ] {
        for (light, theme) in pages {
            assert_theme_says(theme, role, page_ink(light, token));
        }
    }
    for (pair, role) in [
        (LINK, "CRAWRAD_COLOR_LINK"),
        (LINK_HOVER, "CRAWRAD_COLOR_LINK_HOVER"),
        (GRID_ROW, "CRAWRAD_COLOR_GRID_ROW"),
        (PICKED_LINE, "CRAWRAD_COLOR_ROW_DOWN"),
    ] {
        for (light, theme) in pages {
            assert_theme_says(theme, role, page_pick(light, pair));
        }
    }
}

fn assert_theme_says(theme: &str, role: &str, colour: [f32; 4]) {
    let [r, g, b, _] = colour.map(|v| (v * 255.0).round() as u8);
    let line = format!("pub {role} = #{r:02x}{g:02x}{b:02x}\n");
    assert!(
        theme.replace("\r\n", "\n").contains(&line),
        "the theme has no `{}`",
        line.trim()
    );
}

/// **A widget of the palette takes its colours from the page** (#430): one
/// painted with a number of its own stays black, or unreadable, on the light
/// page. What is left is a colour that carries its own background with it.
#[test]
fn the_palette_widgets_paint_no_colour_the_page_does_not_choose() {
    let own_background = [
        "#2f4a7a",
        "#e6eeff",
        "#385896",
        "#2e436b", // a group's chip in the grid
        "#5a1d1d",
        "#ffd7d7",
        "#e06c75", // the error balloon
        "#3d5a8a",
        "#2e477a",
        "#3a598c",
        "#ffffff", // a picked row, cell or page
        "#45464b",
        "#e0612b",
        "#dfe1e4", // the chevron's blocks
        "#1e1f2200",
        "#00000000",
    ];
    for (name, source) in [
        ("breadcrumb", include_str!("../../breadcrumb.rs")),
        ("chips", include_str!("../../chips.rs")),
        ("data_grid", include_str!("../../data_grid.rs")),
        ("list", include_str!("../../list.rs")),
        ("list_view", include_str!("../../list_view.rs")),
        ("pagination", include_str!("../../pagination.rs")),
        ("string_grid", include_str!("../../string_grid.rs")),
        ("tab_bar", include_str!("../../tab_bar.rs")),
    ] {
        let code = source.lines().filter(|l| !l.trim_start().starts_with("//"));
        for line in code {
            // transparent, or the chevron's block when no colour was given
            let known = line.contains("vec4(0.0, 0.0, 0.0, 0.0)")
                || line.contains("unwrap_or_else(|| vec4(");
            assert!(!line.contains("vec4(0.") || known, "{name}: {line}");
            for (at, _) in line.match_indices('#') {
                let digits = line[at + 1..]
                    .chars()
                    .take_while(char::is_ascii_hexdigit)
                    .count();
                let colour = &line[at..at + 1 + digits];
                if digits >= 6 {
                    assert!(own_background.contains(&colour), "{name}: {line}");
                }
            }
        }
    }
}

/// The canvas rounds a field as the app does. The app's radius is the theme's,
/// and `Sdf2d::box` rounds by twice what it is given.
#[test]
fn a_field_has_the_themes_corner() {
    for theme in [
        include_str!("../../theme_dark.rs"),
        include_str!("../../theme_light.rs"),
    ] {
        let line = theme
            .lines()
            .find(|l| l.contains("pub THEME_CORNER_RADIUS ="))
            .expect("the theme's corner");
        let corner: f64 = line
            .rsplit('=')
            .next()
            .and_then(|v| v.trim().parse().ok())
            .expect("a number");
        assert_eq!(crate::shared_geometry::FIELD_RADIUS, corner * 2.0);
    }
}

/// The outline of a field has one colour all around in every state: with a gradient,
/// the top of a field lost its line in the form as soon as it had the keyboard.
#[test]
fn the_outline_of_a_field_is_whole_in_every_state() {
    for (name, theme) in [
        ("dark", include_str!("../../theme_dark.rs")),
        ("light", include_str!("../../theme_light.rs")),
    ] {
        let states: Vec<(&str, &str)> = theme
            .lines()
            .filter_map(|line| {
                let token = line.trim().strip_prefix("pub THEME_COLOR_BEVEL_INSET_2")?;
                token.split_once(" = ")
            })
            .collect();
        assert_eq!(states.len(), 8, "{name}");
        for (state, value) in states {
            let first = format!("(THEME_COLOR_BEVEL_INSET_1{state})");
            assert_eq!(value, first, "{name}{state}");
        }
    }
}

/// Makepad reads a theme from the top: a token used above its own line has no
/// value, and what it paints vanishes. Every field of a light form lost its outline
/// that way. Its widgets also name tokens, and both themes have to hold them all.
#[test]
fn every_token_of_a_theme_exists_before_it_is_used() {
    let tokens = |theme: &'static str| {
        let mut known: Vec<&str> = Vec::new();
        for line in theme.lines().map(|line| line.split("//").next().unwrap()) {
            let (name, value) = match line.trim().strip_prefix("pub ") {
                Some(rest) => rest.split_once(['=', ':']).unwrap(),
                None => ("", line),
            };
            for used in value.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
                let token = used.starts_with("THEME_") || used.starts_with("CRAWRAD_");
                assert!(!token || known.contains(&used), "{used} in `{line}`");
            }
            known.push(name.trim());
        }
        known.sort_unstable();
        known.dedup();
        known
    };
    let dark = tokens(include_str!("../../theme_dark.rs"));
    let light = tokens(include_str!("../../theme_light.rs"));
    assert_eq!(dark, light);
}
