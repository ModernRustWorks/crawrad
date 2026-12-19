//! The gate over the icons of the Makepad shell.
//!
//! **What this file used to protect is gone, with the thing that caused it.**
//! It read the `cmap` of `codicon.ttf` and charged for every code point,
//! because a glyph the font does not have becomes an empty box: nothing
//! panics, nothing is logged, the screen shows a rectangle. The IDE no
//! longer writes a glyph anywhere (#194), so that defect cannot happen.
//!
//! What remains are the two that still can:
//!
//! 1. **A catalogue class with no drawing.** The Toolbox and the Structure
//!    draw what the catalogue has; a new class with no icon comes out with
//!    a gap.
//! 2. **The strip and the shader disagreeing** -- one cell per icon, and no
//!    `sdf.` drawing of the shader's own, because data is the single source
//!    of truth.

use std::collections::HashSet;

use crawrad_registry::Registry;

use super::icon::ClassIcon;

/// The theme of the Makepad shell, as text -- the icon shader lives there.
const THEME: &str = super::tests::TEMA_COMPLETO;

/// The bytes of Codicons, the SAME ones the DSL loads through
/// `crate://self/assets/fontes/codicon.ttf`.
const CODICONS: &[u8] = include_bytes!("../../../assets/fontes/codicon.ttf");

fn u16_at(o: usize) -> u16 {
    u16::from_be_bytes([CODICONS[o], CODICONS[o + 1]])
}

fn table(tag: &[u8; 4]) -> usize {
    let n = u16_at(4) as usize;
    (0..n)
        .map(|i| 12 + i * 16)
        .find(|&r| &CODICONS[r..r + 4] == tag)
        .map(|r| u32::from_be_bytes(CODICONS[r + 8..r + 12].try_into().unwrap()) as usize)
        .expect("the font has no such table")
}

/// The code points Codicons covers, read from the `cmap` of the file.
fn codicons_code_points() -> std::collections::BTreeSet<u32> {
    let cmap = table(b"cmap");
    let n = u16_at(cmap + 2) as usize;
    let sub = (0..n)
        .map(|i| cmap + 4 + i * 8)
        .map(|r| cmap + u32::from_be_bytes(CODICONS[r + 4..r + 8].try_into().unwrap()) as usize)
        .find(|&s| u16_at(s) == 4)
        .expect("the font publishes only `cmap` format 4");
    let seg = u16_at(sub + 6) as usize / 2;
    let fim = sub + 14;
    let ini = fim + seg * 2 + 2;
    let delta = ini + seg * 2;
    let range = delta + seg * 2;
    let mut points = std::collections::BTreeSet::new();
    for i in 0..seg {
        let (a, b) = (u16_at(ini + i * 2), u16_at(fim + i * 2));
        if a == 0xFFFF {
            continue;
        }
        let ro = u16_at(range + i * 2);
        for c in a..=b {
            let id = match ro {
                0 => c.wrapping_add(u16_at(delta + i * 2)),
                _ => {
                    let o = range + i * 2 + ro as usize + (c - a) as usize * 2;
                    match u16_at(o) {
                        0 => 0,
                        g => g.wrapping_add(u16_at(delta + i * 2)),
                    }
                }
            };
            if id != 0 {
                points.insert(u32::from(c));
            }
        }
    }
    points
}

/// Every component the Toolbox offers has an icon.
#[test]
fn every_palette_class_has_an_icon() {
    let reg = Registry::builtin();
    let mut missing = Vec::new();
    for (_, items) in reg.palette(crawrad_runtime_makepad::ALVO) {
        for d in items {
            if ClassIcon::of_class(d.class).is_none() {
                missing.push(d.class);
            }
        }
    }
    assert!(
        missing.is_empty(),
        "a catalogue class with no drawing: the row shows a gap where the icon \
         goes:\n  {}",
        missing.join("\n  ")
    );
}

/// The class-to-icon pair round-trips.
#[test]
fn the_class_and_the_icon_are_one_source() {
    for i in ClassIcon::ALL {
        assert_eq!(
            ClassIcon::of_class(i.class()),
            Some(*i),
            "`{}` does not come back through `of_class`",
            i.class()
        );
    }
    let classes: HashSet<&str> = ClassIcon::ALL.iter().map(|i| i.class()).collect();
    assert_eq!(
        classes.len(),
        ClassIcon::ALL.len(),
        "two icon variants claim to draw the same class"
    );
}

/// The `kind` is unique and is an index into `ALL`.
///
/// It is the value the shader compares against; two equal ones would make two
/// components come out with the same drawing, and one out of range would paint
/// nothing.
#[test]
fn the_shader_kind_is_unique_and_in_range() {
    let mut seen = Vec::new();
    for i in ClassIcon::ALL {
        let k = i.kind();
        assert!(
            k >= 0.0 && k < ClassIcon::ALL.len() as f64,
            "`{}` has kind {k}, out of range",
            i.class()
        );
        assert!(
            !seen.contains(&(k as i64)),
            "`{}` repeats the kind {k} of another icon",
            i.class()
        );
        seen.push(k as i64);
    }
}

#[test]
fn the_grid_and_the_stroke_are_one_for_all() {
    // **28 and not 16 since 08/12/2026**: the owner opened the IDE and said
    // the icons were far too small -- three times, with his reference beside
    // them at the same zoom. They were: 12 px of ink inside a 36 px rail
    // button, a third of it, where the reference fills about half of a
    // WIDER rail. The rail button went to 44 with it, because the right
    // ratio at the wrong size is still the wrong size. At 28 the ink is
    // 21 px.
    //
    // This is the size an icon is DRAWN at. The space the drawings are
    // authored in is still `crawrad_ir::icon::GRID` (16), and the pixels a
    // cell is rasterised at is `CELL` (24), which is what keeps a 20 px icon
    // sharp.
    assert!(
        THEME.contains("pub CRAWRAD_ICONE_GRADE = 20.0"),
        "the ordinary drawn icon size is no longer 20"
    );
    // **Two sizes, and the rail's is the bigger one.** One size for both
    // was the mistake: it bloated the top of the IDE and still left the
    // side flat. The reference draws 16 px in a title bar and 24 px in a
    // 48 px activity bar, and our ink is 75% of its box.
    assert!(
        THEME.contains("pub CRAWRAD_ICONE_TRILHO = 32.0"),
        "the rail's drawn icon size is no longer 32"
    );
    // And the cell is READ from the theme, not written here twice: a cell
    // smaller than the size an icon is drawn at stretches every icon.
    let drawn: f32 = THEME
        .split("pub CRAWRAD_ICONE_TRILHO = ")
        .nth(1)
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|n| n.parse().ok())
        .expect("the theme states the rail's drawn icon size");
    assert!(
        crawrad_ir::icon::CELL >= drawn,
        "the strip's cell ({}) is smaller than the {drawn} an icon is drawn \
         at: every icon would be stretched out of a cell too small for it",
        crawrad_ir::icon::CELL
    );
    assert!(
        THEME.contains("pub CRAWRAD_ICONE_TRACO = 1.25"),
        "the stroke weight is no longer 1.25"
    );
}

/// The body of the `CrawradClassIcon` `fn pixel`, as text.
///
/// The boundaries are names the DSL itself declares; if one of them disappears
/// the test fails saying so, instead of passing while reading the wrong part of
/// the file.
fn shader_block() -> &'static str {
    let start = THEME
        .find("pub CrawradClassIcon = ")
        .expect("`CrawradClassIcon` left the theme; revisit the boundary of this test");
    let rest = &THEME[start..];
    let end = rest
        .find("pub CrawradIconRow = ")
        .expect("`CrawradIconRow` left the theme; revisit the boundary of this test");
    &rest[..end]
}

#[test]
fn the_strip_has_one_cell_per_icon() {
    let needle = format!("pub CRAWRAD_ICONE_QUANTIDADE = {}.0", ClassIcon::ALL.len());
    assert!(
        THEME.contains(&needle),
        "theme does not define `CRAWRAD_ICONE_QUANTIDADE = {}.0`",
        ClassIcon::ALL.len()
    );
}

#[test]
fn the_stroke_constant_is_the_token() {
    let needle = format!(
        "pub CRAWRAD_ICONE_TRACO = {}",
        crawrad_project::icon_strip::ICON_STROKE
    );
    assert!(
        THEME.contains(&needle),
        "the theme stroke token does not match ICON_STROKE"
    );
}

#[test]
fn every_icon_paints_something_in_its_own_cell() {
    let side = 16u32;
    // The strip is three blocks: the catalogue's classes, the IDE's 49 chrome
    // roles (#181), then a package's extras. The count comes from `IconCells`
    // so this cannot drift from the layout again -- it did, the day the chrome
    // block arrived.
    let count = crawrad_project::icon_strip::IconCells::default().count() as usize;
    let cell = (side * crawrad_project::icon_strip::OVERSAMPLE) as usize;
    let (width, height, buf) = crawrad_project::icon_strip::strip_pixels(side, &[]);
    let cols = crawrad_project::icon_strip::STRIP_COLUMNS;
    assert_eq!(width, cols * cell, "strip width mismatch");
    assert_eq!(height, count.div_ceil(cols) * cell, "strip height mismatch");
    assert_eq!(buf.len(), width * height, "strip buffer size mismatch");

    for k in 0..count {
        let (x0, y0) = ((k % cols) * cell, (k / cols) * cell);
        let painted = (0..cell).any(|y| (0..cell).any(|x| buf[(y0 + y) * width + x0 + x] != 0));
        let what = match ClassIcon::ALL.get(k) {
            Some(icon) => icon.class().to_string(),
            None => format!(
                "{:?}",
                crawrad_project::icons::Chrome::ALL[k - ClassIcon::ALL.len()]
            ),
        };
        assert!(
            painted,
            "icon `{what}` (index {k}) painted nothing in its cell"
        );
    }
}

#[test]
fn the_shader_has_no_drawing_of_its_own() {
    let block = shader_block();
    assert!(
        !block.contains("sdf."),
        "the `CrawradClassIcon` block still contains `sdf.` drawing calls"
    );
}

/// **Every mark of the completion list and of the breadcrumb is in
/// Codicons** -- they draw in a family where the code font falls back to
/// Codicons, and a point neither font has is an empty box (the `?` the owner
/// saw for three of them).
///
/// **This is why `codicon.ttf` is still in the repository** after #194 took
/// the chrome off it: these marks live in `crawrad-insight`, they are code
/// points of that font, and they are the last thing in the IDE that needs
/// it. The font goes when they become drawings too.
#[test]
fn every_completion_kind_mark_exists_in_codicons() {
    use crawrad_insight::item::ItemKind;
    // The `cmap` reader this used to share was deleted with the tests that
    // existed only for the font; what is left reads it here, for the one
    // family that still falls back to Codicons.
    let points = codicons_code_points();
    let kinds = [
        ItemKind::Field,
        ItemKind::Method,
        ItemKind::Type,
        ItemKind::Keyword,
        ItemKind::Snippet,
        ItemKind::Pending,
    ];
    for kind in kinds {
        let mark = kind.badge();
        assert!(!mark.is_empty(), "{kind:?} has no mark");
        for c in mark.chars() {
            assert!(
                points.contains(&(c as u32)),
                "{kind:?}: U+{:04X} is not in codicon.ttf",
                c as u32
            );
        }
    }
    for mark in [
        crawrad_host::breadcrumb::METHOD,
        crawrad_host::breadcrumb::TYPE,
    ] {
        let point = mark.chars().next().unwrap() as u32;
        assert!(
            points.contains(&point),
            "the breadcrumb's U+{point:04X} is not in codicon.ttf"
        );
    }
}

/// **The native icons obey the rule a third party is held to.**
///
/// `crawrad_ir::icon::validate` is what a manifest's icon must pass. A native
/// drawing that would be refused from outside would be the house keeping a
/// privilege the format denies (ADR 0035).
#[test]
fn every_native_icon_passes_the_third_party_rule() {
    for icon in ClassIcon::ALL {
        if let Err(e) = crawrad_ir::icon::validate(icon.steps()) {
            panic!(
                "the native `{}` icon would be refused in a manifest: {e}",
                icon.class()
            );
        }
    }
}

#[test]
fn a_third_party_icon_gets_its_own_cell() {
    use crawrad_ir::icon::IconStep;
    let extra = vec![(
        "ThatClass".to_string(),
        vec![
            IconStep::Circle {
                x: 8.0,
                y: 8.0,
                r: 4.0,
            },
            IconStep::Fill,
        ],
    )];
    let side = 16u32;
    let cell = (side * crawrad_project::icon_strip::OVERSAMPLE) as usize;
    let (width, height, buf) = crawrad_project::icon_strip::strip_pixels(side, &extra);
    let base = crawrad_project::icon_strip::IconCells::default().count() as usize;
    let expected_count = base + 1;
    let cols = crawrad_project::icon_strip::STRIP_COLUMNS;
    assert_eq!(width, cols * cell, "strip width mismatch with extra icon");
    assert_eq!(
        height,
        expected_count.div_ceil(cols) * cell,
        "strip height mismatch"
    );
    assert_eq!(buf.len(), width * height, "strip buffer size mismatch");

    // The extra sits AFTER the chrome block, which is why its index is not
    // `ClassIcon::ALL.len()` any more.
    let k = base;
    let (x0, y0) = ((k % cols) * cell, (k / cols) * cell);
    let painted = (0..cell).any(|y| (0..cell).any(|x| buf[(y0 + y) * width + x0 + x] != 0));
    assert!(painted, "the extra cell painted nothing");

    let strip = crawrad_project::icon_strip::IconCells::new(extra);
    assert_eq!(strip.kind_of("ThatClass"), Some(k as f64));
    assert_eq!(strip.count(), (k + 1) as f64);
}

#[test]
fn a_native_class_keeps_its_native_icon() {
    use crawrad_ir::icon::IconStep;
    let mut reg = Registry::builtin();
    let comp = crawrad_registry::external::ExternalComponent {
        inherits: None,
        class: "Button".to_string(),
        crate_module: "custom_button".to_string(),
        desenho: Vec::new(),
        icon: vec![
            IconStep::Circle {
                x: 8.0,
                y: 8.0,
                r: 3.0,
            },
            IconStep::Fill,
        ],
        display: "Button".to_string(),
        base_name: "button".to_string(),
        palette: "Standard".to_string(),
        prefix: "btn".to_string(),
        default_size: (75.0, 25.0),
        props: Vec::new(),
        events: Vec::new(),
        targets: vec!["makepad".to_string()],
        children: crawrad_registry::external::ExternalChildren::None,
        derived_geometry: false,
        visual: true,
        emits_code: true,
        private_state: false,
        provides: Vec::new(),
        text_line: None,
        requires: Vec::new(),
        platform_reasons: Vec::new(),
        platforms: Vec::new(),
    };
    reg.register(comp.into_catalogue());
    let extras = crawrad_project::icon_strip::extra_icons(&reg);
    assert!(
        extras.iter().all(|(name, _)| name != "Button"),
        "extra_icons must not include native class Button"
    );
}

/// **The icon texture fits a Direct3D 11 texture at any interface scale up
/// to 8** (16,384 px a side). One row of every icon passed it at 110% and the
/// IDE stopped while opening (19/12/2026).
#[test]
fn the_icon_texture_fits_the_gpu_limit_up_to_an_8x_interface() {
    const D3D11_MAX_SIDE: usize = 16_384;
    let side = (crawrad_ir::icon::CELL as f64 * 8.0).round() as u32;
    let (width, height, _) = crawrad_project::icon_strip::strip_pixels(side, &[]);
    assert!(
        width <= D3D11_MAX_SIDE && height <= D3D11_MAX_SIDE,
        "{width}x{height}"
    );
}

/// The shader's column count is the strip's.
#[test]
fn the_shader_reads_the_grid_the_strip_writes() {
    let cols = crawrad_project::icon_strip::STRIP_COLUMNS;
    assert!(shader_block().contains(&format!("uniform cols: {cols}.0")));
}
