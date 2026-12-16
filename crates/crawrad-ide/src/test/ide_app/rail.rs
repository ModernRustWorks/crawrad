//! The gate of the ACTIVITY RAIL: what it offers, and what a click on it runs.
//!
//! # What changed under it, and why this file was rewritten
//!
//! The rail used to switch a nailed-down region: one destination at a time
//! filled `left_dock`, and `mostrar_doca` flipped the visibility of three
//! views. [ADR 0014, Emenda 9] took the owner away from the region — every
//! panel is a dockable tab now — so the assertions about `dock_components`,
//! `dock_inspector` and `visible: false` stopped describing anything. They
//! were not relaxed: they were **replaced** by the ones in
//! `test/ide_app/layout.rs`, which charge the dock itself.
//!
//! # The two levels it charges
//!
//! 1. **The list of panels** is a pure function over an enum of the
//!    catalogue, and it is measured item by item — order, label, icon, and
//!    which one has no screen yet.
//! 2. **The wiring**, by the technique of `fios.rs`: the shell is read as
//!    TEXT, so that deleting the call costs a red. A perfect [`RAIL`] nobody
//!    draws passes every unit test.
//!
//! What it does **not** prove: that the column comes out right on screen.
//! That is screen, and screen is checked by looking.

use crawrad_actions::Panel;
use crawrad_registry::Registry;

use super::rail::RAIL;

/// The Makepad shell — the whole file, as text.
use super::casca::CASCA;

/// The theme of the shell, also as text: the dock measurements come from there.
const TEMA: &str = super::tests::TEMA_COMPLETO;

/// `CASCA` with no whitespace at all — immune to whatever `rustfmt` picks.
fn compacto() -> String {
    CASCA.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The value of a numeric token of the theme.
fn theme_number(token: &str) -> f64 {
    let agulha = format!("pub {token} = ");
    let i = TEMA
        .find(&agulha)
        .unwrap_or_else(|| panic!("token `{token}` disappeared from src/ide_app/tema.rs"));
    let resto = &TEMA[i + agulha.len()..];
    let fim = resto
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(resto.len());
    resto[..fim]
        .parse()
        .unwrap_or_else(|_| panic!("`{token}` is not a number"))
}

#[test]
fn rail_opens_in_owner_numbered_order() {
    assert_eq!(
        RAIL,
        &[
            Panel::Explorer,
            Panel::Components,
            Panel::Inspector,
            Panel::Packages,
            // The approved mockup puts the flask right before Run and Debug.
            Panel::Tests,
            Panel::Debug,
            Panel::Extensions,
            Panel::SourceControl,
            Panel::Data
        ],
        "rail order changed. It was specified by the owner looking at the screen in \
         08/09/2026 — Explorer, Components, Inspector (`main.rs:313`) —, and the \
         package store comes after the panels, which is where its button is \
         on the egui rail (`main.rs:5734`). Run and Debug (issue #276) enters \
         last, without touching the four numbered ones. The extensions' views          (#398) come after it, leaving every earlier place where it was.          Source control (#153) enters last for the same reason: where it sits is          his to say, looking at the screen."
    );
}

#[test]
fn rail_is_catalog_subset_not_second_list() {
    // `RAIL` is a SUBSET of `Panel::ALL`, and whatever is not in it must
    // state so via its own `role`. Divergence would mean the panel list exists in
    // two places — the exact defect Amendment 9 exists to prevent repeating.
    for p in Panel::ALL {
        assert_eq!(
            RAIL.contains(p),
            crawrad_project::icons::rail_role(*p).is_some(),
            "`{}` is on the rail and has no icon role, or vice versa",
            p.id()
        );
    }
    assert!(
        !RAIL.contains(&Panel::Design) && !RAIL.contains(&Panel::Chat),
        "`Design` or `Chat` got a button on the rail. `Design` is what the \
         rail exists to UNCOVER, and `Chat` starts on the right (Amendment 1) \
         and goes wherever the user drops it (Amendment 9)."
    );
}

#[test]
fn each_rail_panel_has_own_label_and_icon() {
    let rotulos: std::collections::BTreeSet<&str> = RAIL.iter().map(|p| p.label()).collect();
    assert_eq!(
        rotulos.len(),
        RAIL.len(),
        "two rail panels have the same label"
    );
    // The ROLE, not the glyph it used to be written with (#194).
    let icones: std::collections::BTreeSet<_> = RAIL
        .iter()
        .map(|p| crawrad_project::icons::rail_role(*p))
        .collect();
    assert_eq!(
        icones.len(),
        RAIL.len(),
        "two rail panels have the same icon. They need to be \
         distinguishable at 24 px — and a rail with two identical drawings is a \
         rail that cannot be read."
    );
    // Every rail panel HAS a role (#194): one without it draws nothing,
    // and an empty button in the rail is a destination nobody can find.
    for p in RAIL {
        assert!(
            crawrad_project::icons::rail_role(*p).is_some(),
            "the rail panel `{}` has no icon role, so its button comes out blank",
            p.label()
        );
    }
}

/// **Every rail destination opens a real panel.**
///
/// This test used to do the opposite: it required that EXACTLY TWO destinations —
/// `Explorer` and `Package Manager` — had no screen, and that both
/// explained why in a shared placeholder panel. Both gained
/// screens in this round, and with that went `pending_reason`,
/// `PanelPending`, and the dimmed rail template.
///
/// What replaced it is the rule that mechanism served, and it is
/// stronger than the count previously here: **no rail button leads to a
/// blank panel**. `template_name` and reading the DSL text are what
/// enforce this — a new destination without its own template does not compile, and a
/// template not declared by the DSL fails here.
///
/// The regression it catches: pointing `Panel::Explorer` back to a placeholder
/// template, or declaring a template with an incorrect name in the DSL.
#[test]
fn every_rail_destination_opens_real_panel() {
    let c = compacto();
    let mut moldes = std::collections::BTreeSet::new();
    for p in RAIL {
        let nome = p.template_name();
        assert!(
            c.contains(&format!("{nome}=<")),
            "rail destination `{}` points to template `{nome}`, which the DSL \
             does not declare. `item_or_create` would return `None` and the tab would start \
             EMPTY without anything crashing (`dock.rs:1076-1085`) — a button leading to a \
             blank panel looks broken.",
            p.label()
        );
        assert!(
            moldes.insert(nome.clone()),
            "two rail destinations share template `{nome}`. One \
             would draw the other, and whoever clicked the first would see the second."
        );
    }
    // And the placeholder mechanism MUST NOT have been left behind: a pending
    // panel template requested by no tab is dead DSL, and dead DSL reads like a promise.
    assert!(
        !c.contains("PanelPending=<"),
        "`PanelPending` remains in the DSL and no panel requests it. When \
         a new destination is added without a screen, rewrite the twenty \
         lines — do not keep an empty template waiting."
    );
}

/// The list of destinations exists in EXACTLY ONE place — the catalog enum.
///
/// The regression this test catches is returning to the previous setup: five buttons
/// hardcoded in the DSL (`rail_files`, `rail_toolbox`, `rail_search`,
/// `rail_debug`), which were the destination list in a second place
/// **and were never read by a single line of Rust**.
#[test]
fn destination_list_is_not_hardcoded_in_dsl() {
    let c = compacto();
    for morto in ["rail_files", "rail_toolbox", "rail_search", "rail_debug"] {
        // The needle includes `=<`, and not out of fussiness: the four names are CITED in
        // the comment explaining why they were removed, and comments do not declare
        // any widget.
        assert!(
            !c.contains(&format!("{morto}=<")),
            "`{morto}` returned to the DSL. The panel list lives in \
             `crawrad_actions::Panel`, and a row of buttons in the DSL is the same \
             list in two places — with the second born outdated."
        );
    }
    assert!(
        c.contains("rail_list=<PortalList>"),
        "the rail is no longer a code-fed list"
    );
    // The destination is a button with its DRAWING over it (#194), so the
    // template is the overlay and the button is inside it.
    assert!(
        c.contains("Destino=<CrawradDrawnOver>") && c.contains("button=<CrawradRailButton>"),
        "rail button template disappeared from the DSL"
    );
    // **And the frame declares the button BEFORE the drawing.** An `Overlay`
    // paints its children in the order they are declared, and a field a
    // derived shape replaces keeps the place it was declared in. With the
    // drawing first, every button sits on top of its own icon: the whole
    // rail and the whole toolbar went blank that way, in plain sight, until
    // the owner asked why the IDE had no icons.
    let frame = TEMA
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>();
    // Up to the NEXT template, not up to the first `}`: the layer
    // underneath is an empty `<View> {}` and its brace would cut the window
    // before the drawing -- which is how this gate first read `icon: None`
    // about a frame that has one.
    let frame = frame
        .split("pubCrawradDrawnOver=<View>{")
        .nth(1)
        .map(|rest| match rest.find("pubCrawrad") {
            Some(end) => rest[..end].to_string(),
            None => rest.to_string(),
        })
        .expect("the drawn frame is in the theme");
    let under = frame.find("button=");
    let drawing = frame.find("icone=");
    assert!(
        matches!((under, drawing), (Some(b), Some(i)) if b < i),
        "`CrawradDrawnOver` must declare its button BEFORE its drawing: an \
         Overlay paints in order, and the other way round every derived \
         button covers its own icon. button at {under:?}, icon at {drawing:?}"
    );
    // And the DIMMED template did not return on its own: it only makes sense while
    // there are destinations without a screen, and today there are none — see the top of
    // `ide_app/rail.rs`.
    assert!(
        !c.contains("DestinoSemFio=<"),
        "dimmed rail template returned to the DSL with no destination to use it"
    );
}

/// **Wire** — the rail is drawn from the enum, and clicking runs the ACTION.
#[test]
fn rail_is_drawn_and_listened() {
    let c = compacto();
    assert!(
        c.contains("draw_rows!{cx,proximo,trilho,visible_rail,live_id!(Destino),"),
        "the rail stopped being drawn from `rail::RAIL`: buttons \
         would disappear from the screen and the IDE would have no gateway to palette, tree, and \
         properties"
    );
    // The icon is DRAWN from the catalogue now (#194), and a panel with no
    // role of its own hides the drawing instead of writing an empty string.
    assert!(
        c.contains("crawrad_project::icons::rail_role(painel)")
            && c.contains("chrome_or_hide(cx,&face,role,&rail_brush)"),
        "panel icon stopped going to the button"
    );
    assert!(
        c.contains("visible_rail.get(i).copied()"),
        "rail clicks stopped resolving to panels: buttons became silent \
         decorations"
    );
}

/// **Wire, and the most important one here** — clicking the rail runs an ACTION.
///
/// The owner's rule, 2026-09-15: *"everything in the IDE must have actions, so that the list
/// can later be used as tools for MCP"*. A rail directly manipulating
/// the dock would mean the mouse pathway works while the agent pathway does not exist
/// — and the two would diverge on the first bug fix.
#[test]
fn click_on_rail_executes_catalog_action() {
    let c = compacto();
    assert!(
        c.contains(r#""layout.toggle_panel","#),
        "the rail stopped executing `layout.toggle_panel`. Without this, opening \
         Inspector can only be done with the mouse — and the action list \
         ceases to be the MCP surface (ADR 0005)."
    );
    assert!(
        c.contains(r#"Args::text("panel",painel.id())"#),
        "panel id stopped being passed as action argument: command would run \
         without knowing which panel"
    );
    assert!(
        crawrad_actions::by_id("layout.toggle_panel").is_some(),
        "action `layout.toggle_panel` disappeared from catalog, and rail calls \
         it by id — a nonexistent id makes a mute button"
    );
}

/// **Wire** — the gear is not a panel, and it OPENS options.
///
/// It was once a button that only printed (*"Settings is not wired…"*) and that message
/// was removed along with the reason for it. What this test preserves are
/// the two halves: `Settings` remains not a rail panel — a rail item
/// is a panel over the FORM, whereas Settings is a window over the IDE —, and the
/// gear remains wired.
#[test]
fn gear_is_not_panel_and_opens_options() {
    let c = compacto();
    // The gear DRAWS its icon now (#181): the role is written into the
    // strip-backed view instead of into the button's text. What this still
    // protects is the same thing -- a button that starts blank in the DSL
    // and is never given its icon.
    assert!(
        c.contains("write_chrome_icon(cx,id!(rail_settings.icone.glyph),icon::Chrome::Settings)"),
        "the gear lost its icon: it starts blank in the DSL and nothing draws it"
    );
    assert!(
        c.contains("self.open_options(cx);"),
        "the gear became a mute button again: it stopped opening \
         `Options`, and a button accepting gesture without doing anything is the \
         defect family this shell removed from the screen"
    );
    assert!(
        !RAIL.iter().any(|p| p.label().contains("Settings")),
        "`Settings` became a rail panel. It was there before and removed: \
         ruler item is a panel over the open form, whereas Settings is a window."
    );
}

/// The dock has enough width for the widest label the catalog can request.
///
/// **The calculation, and what it is NOT:** text cannot be measured without a loaded font, and
/// opening a `Cx` in a unit test is not an option. What it uses is an UPPER BOUND
/// per character — 8 px for a 13 px body —, which is generous for IBM
/// Plex Sans. If the catalog acquires a label that does not fit, this test fails
/// before the screen truncates the word.
#[test]
fn dock_fits_widest_catalog_label() {
    /// Upper bound of character width, in logical pixels.
    const TETO_POR_CARACTERE: f64 = 8.0;

    let r = Registry::builtin();
    let mais_largo = r
        .all()
        .flat_map(|d| {
            d.props
                .iter()
                .map(|p| p.display)
                .chain(d.events.iter().map(|e| e.display))
        })
        .max_by_key(|s| s.chars().count())
        .expect("catalog has no properties and no events");

    // Since the splitter the name column is its own width, and the one
    // it is born with is the one that has to hold the label; the DSL token
    // and the Rust rest of the splitter are one number, checked here too.
    let sobra = theme_number("CRAWRAD_NAME_COLUMN");
    assert_eq!(
        sobra,
        crawrad_actions::inspector_model::NAME_WIDTH_DEFAULT,
        "(CRAWRAD_NAME_COLUMN) and NAME_WIDTH_DEFAULT drifted apart — the first \
         frame would draw one width and the splitter rest at another"
    );
    let pedido = mais_largo.chars().count() as f64 * TETO_POR_CARACTERE;

    assert!(
        pedido <= sobra,
        "the widest label in the catalog (`{mais_largo}`, {} characters) requires \
         up to {pedido} px and the name column has {sobra} px. Either shorten \
         the label or increase (CRAWRAD_DOCA_LARGURA) — the screen must not \
         truncate the property name in half.",
        mais_largo.chars().count()
    );
}

/// The rail's click reaches the BUTTON inside a destination, not the item.
///
/// A destination is a drawing laid over a button (#194), because a Button
/// cannot hold a child. Asking the list item to BE the button answered "not
/// clicked" for every destination, and the whole rail stopped switching
/// panels -- found with the mouse on 09/12/2026, not by any gate.
///
/// The handler is read as source because the thing that broke is the SHAPE
/// the code asks for, and a shape has no value to assert at run time.
#[test]
fn the_rail_asks_the_button_inside_the_destination() {
    let handler = include_str!("../../ide_app/actions/panels.rs");
    assert!(
        handler.contains("item.button(id!(button)).clicked(actions)"),
        "the rail must click the button INSIDE the item"
    );
    assert!(
        !handler.contains("item.as_button().clicked"),
        "`as_button` on a destination is always empty: the item is a View"
    );

    // And the DSL must keep putting it there under that name.
    let dsl = include_str!("../../ide_app/dsl_main.rs");
    let destino = dsl
        .split("Destino = <")
        .nth(1)
        .expect("the rail declares its destination template");
    let destino: String = destino.chars().take(400).collect();
    assert!(
        destino.contains("button = <"),
        "a destination must carry its button as `button`: {destino}"
    );
}
