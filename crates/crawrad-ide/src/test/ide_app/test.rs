//! The shell's THEME gate — and what it no longer can test.
//!
//! # What it was, and why it changed
//!
//! Until 17/09/2026 there were TWO shells, and the theme was written twice: in
//! Rust (`src/tema.rs`, egui) and in DSL (`src/ide_app/tema.rs`, Makepad),
//! because `live_design!` does not compile Rust and does not interpolate any constants.
//! Three tests here read both files as text and compared them number by
//! number — it was the only thing preventing the duplicate code from diverging.
//!
//! ADR 0032
//! removed the egui shell, at the owner's request: *"the IDE IS ONLY GOING TO BE IN MAKEPAD"*. With
//! it went the other side of the comparison, and the three tests went along — **not
//! because they were in the way, but because there was nothing left to compare against**. The
//! duplication they guarded ceased to exist, and `ide_app/tema.rs`
//! became the single source of truth for the appearance of the IDE.
//!
//! # What remains here, and remains valid
//!
//! Two tests, and neither required egui:
//!
//! - **no hardcoded colour outside the canvas mockup** — chrome references tokens,
//!   not arbitrary hex values;
//! - **every token referenced by the shell exists in the theme** — an undeclared
//!   `CRAWRAD_ACENTU` does not break the Makepad build: it disappears from the screen and writes
//!   a log line.
//!
//! # What this gate does NOT catch, and is worth noting
//!
//! It does not check whether a token was used in the right place, and does not check DSL
//! PROPERTY names (`color:` mistyped as `colorr:`), which passes `cargo
//! check`, passes `live_expand`, instantiates the widget, and only shows up as a
//! log line (`makepad-live-compiler-1.0.0/src/live_cx.rs:153-166`). For
//! that, only visual inspection or log capturing helps.

/// **Where a Makepad shell template can be declared**, in DSL.
///
/// There are two files since 17/09/2026, and not out of preference: the eleven modals moved
/// from `ide_app.rs` to their own `link` when it exceeded ten thousand lines.
/// The theme defines how the shell LOOKS; modals are entire windows, and
/// stuffing them into the theme would bloat it with non-theme code.
///
/// Both are included here because this gate asks a single question — *"does the name
/// referenced by the shell exist somewhere?"* —, and a token declared in an adjacent
/// file is not a bug: it is organization.
pub(crate) const TEMA_COMPLETO: &str = concat!(
    include_str!("../../ide_app/theme.rs"),
    include_str!("../../ide_app/theme/tokens.rs"),
    include_str!("../../ide_app/theme/widgets.rs"),
    include_str!("../../ide_app/theme/class_icons.rs"),
    include_str!("../../ide_app/theme/workspace.rs"),
    include_str!("../../ide_app/theme/inspector_widgets.rs"),
    include_str!("../../ide_app/theme/dialog_templates.rs"),
    include_str!("../../ide_app/theme/explorer_dock.rs"),
);

/// The palette components the IDE itself uses: defined by the runtime the
/// generated apps share, not by the shell's theme.
const PALETTE: &str = concat!(
    include_str!("../../../../crawrad-runtime-makepad/src/borderless.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/faces.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/list.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/card.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/breadcrumb.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/chips.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/progress_card.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/check_list.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/segment_list.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/history_panel.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/flow_view.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/welcome.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/diff_view.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/column_splitter.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/color_picker.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/scheme_preview.rs"),
);

const MAKEPAD: &str = concat!(
    include_str!("../../ide_app/theme.rs"),
    include_str!("../../ide_app/theme/tokens.rs"),
    include_str!("../../ide_app/theme/widgets.rs"),
    include_str!("../../ide_app/theme/class_icons.rs"),
    include_str!("../../ide_app/theme/workspace.rs"),
    include_str!("../../ide_app/theme/inspector_widgets.rs"),
    include_str!("../../ide_app/theme/dialog_templates.rs"),
    include_str!("../../ide_app/theme/explorer_dock.rs"),
    include_str!("../../ide_app/dialogs/dsl.rs"),
    include_str!("../../ide_app/dialogs/dsl/editor_dialogs.rs"),
    include_str!("../../ide_app/dialogs/dsl/options_dialog.rs"),
    include_str!("../../ide_app/dialogs/dsl/project_dialogs.rs"),
    include_str!("../../ide_app/dialogs/dsl/tools_dialogs.rs"),
    include_str!("../../ide_app/panels.rs"),
    include_str!("../../ide_app/panels/side_panels.rs"),
    include_str!("../../../../crawrad-runtime-makepad/src/flow_inspector.rs"),
    include_str!("../../ide_app/panels/design.rs"),
    include_str!("../../ide_app/panels/chat.rs"),
    include_str!("../../ide_app/panels/terminal.rs"),
    include_str!("../../../../makepad-code-editor/src/minimap.rs"),
    include_str!("../../ide_app/dsl_main.rs"),
);
/// The Makepad shell, which consumes the tokens.
use super::casca::CASCA;

/// The `#RRGGBB` of a Makepad DSL token, as `u32`.
fn makepad_color(token: &str) -> u32 {
    let agulha = format!("\n    pub {token} = #");
    let pos = agulha_unica(MAKEPAD, &agulha, token) + agulha.len();
    u32::from_str_radix(&MAKEPAD[pos..pos + 6], 16)
        .unwrap_or_else(|_| panic!("`{token}` does not have six hexadecimal digits"))
}

fn agulha_unica(fonte: &str, agulha: &str, token: &str) -> usize {
    let pos = fonte
        .find(agulha)
        .unwrap_or_else(|| panic!("token `{token}` was not declared in the Makepad theme"));
    assert!(
        fonte[pos + agulha.len()..].find(agulha).is_none(),
        "token `{token}` was declared twice"
    );
    pos
}

use makepad_widgets::{Cx, LiveNew};

/// Constructs a headless [`IdeApp`] for testing with isolated configuration.
///
/// Automatically creates a unique thread-isolated temporary directory for
/// configuration so tests never read or mutate the developer's real
/// `%APPDATA%\CrawRAD` IDE state (such as `makepad-dock-layout.ron`).
pub(crate) fn create_test_ide_app() -> (Cx, super::IdeApp) {
    let test_dir = std::env::temp_dir().join(format!(
        "crawrad_test_config_{}_{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::create_dir_all(&test_dir);
    crawrad_project::desktop::set_config_folder_override(Some(test_dir));

    let mut cx = Cx::new(Box::new(|_, _| {}));
    super::IdeApp::register_main_module(&mut cx);
    crate::ide_app::live_design(&mut cx);
    let mut erros = Vec::new();
    {
        let registro = cx.live_registry.clone();
        let mut registro = registro.borrow_mut();
        registro.expand_all_documents(&mut erros);
        for erro in erros.drain(..) {
            println!(
                "<<<CRAWRAD-CASCA-GATE-EXPANSAO>>> {}",
                registro.live_error_to_live_file_error(erro)
            );
        }
    }
    cx.live_scan_dependencies();
    cx.native_load_dependencies();

    let app = super::IdeApp::new_main(&mut cx).expect("instantiate headless IdeApp");
    (cx, app)
}

/// The designer draws a form's bold and italic text with fonts no part of the
/// shell names, so the shell's main document has to load them.
#[test]
fn the_ide_loads_the_four_faces_a_form_can_ask_for() {
    use crawrad_runtime_makepad::faces::{Face, family, over};

    let (mut cx, _app) = create_test_ide_app();
    for face in [Face::Regular, Face::Bold, Face::Italic, Face::BoldItalic] {
        assert!(!over(&mut cx, face).is_empty(), "{face:?} is not loaded");
        assert!(family(&mut cx, face).is_some());
    }
    assert_ne!(family(&mut cx, Face::Bold), family(&mut cx, Face::Regular));
}

/// The panels move while a form is in front: the editor behind it is made again,
/// empty, and that is not what was typed in the file it had. Save All wrote it.
#[test]
fn moving_the_panels_over_a_form_leaves_the_file_behind_it_alone() {
    use crate::ide_app::source::Center;

    let (mut cx, mut app) = create_test_ide_app();
    app.host.set_center(Center::Design);
    app.editavel = Some(std::path::PathBuf::from("main.rs"));
    app.load_state(&mut cx, super::IdeApp::arranjo_padrao());
    // The view is only there once drawn, so what is held here is whose text it is
    assert_eq!(
        app.editavel, None,
        "an empty editor is still read as this file"
    );
}

#[test]
fn test_harness_isolates_config_from_real_ide_state() {
    let (_cx, _app) = create_test_ide_app();

    let layout_path = crawrad_project::desktop::dock_layout_file_path()
        .expect("dock layout file path must resolve");
    let real_config_dir = crawrad_project::workspace::config_folder()
        .expect("real workspace config folder must resolve");

    assert_ne!(
        layout_path.parent(),
        Some(real_config_dir.as_path()),
        "harness failed to isolate: layout path resolved to the real user config directory ({:?})",
        real_config_dir
    );
}

/// Each color role of the Makepad shell and the `Paleta::ESCURA` field that
/// defines it. The token name is the field name in uppercase, on purpose:
/// reading one side reveals the other without a lookup table.
const CORES: &[&str] = &[
    "GROUND",
    "PAINEL",
    "ELEVADO",
    "FLUTUANTE",
    "CONTROLE",
    "LISTRA",
    "DIVISOR",
    "BORDA_CONTROLE",
    "BORDA_FOCO",
    "TEXTO_DESABILITADO",
    "TEXTO_TERCIARIO",
    "TEXTO_SECUNDARIO",
    "TEXTO_PRIMARIO",
    "TEXTO_ENFASE",
    "SELECAO",
    "SELECAO_FORTE",
    "ACENTO_BORDA",
    "ACENTO",
    "ACENTO_TEXTO",
    "ACENTO_FOCO",
    "ERRO",
    "AVISO",
];

/// **Every color role exists in the theme, and only once.**
///
/// # What it replaced, and why
///
/// Until ADR 0032 this list served as a key to compare Makepad's DSL
/// with the Rust `Paleta::ESCURA` of the egui shell. The shell was removed; the list remained,
/// because it is the thing that was **not** specific to egui: it is the set of ROLES that the
/// IDE has — ground, panel, elevated, stripe, accent, error, warning — and this
/// set belongs to the product.
///
/// What it catches now are the two defects that survived the removal:
///
/// - **a role deleted from the theme.** The DSL does not complain about missing tokens:
///   `live_expand` continues, the widget is instantiated and disappears from the screen, with a
///   log line (`makepad-live-compiler-1.0.0/src/live_cx.rs:153-166`);
/// - **a role declared TWICE**, which is what `agulha_unica` catches — with two
///   values, reading order wins, and the screen depends on
///   where the line was pasted.
#[test]
fn every_color_role_exists_in_theme_once() {
    for papel in CORES {
        // `cor_do_makepad` panics with the appropriate message when the token
        // does not exist or repeats — reading the value IS the test.
        let cor = makepad_color(&format!("CRAWRAD_{papel}"));
        assert!(
            cor <= 0xFFFFFF,
            "`CRAWRAD_{papel}` is not a #RRGGBB: {cor:#x}"
        );
    }
}

/// **No color role draws the same shade as another.**
///
/// Two roles with the same value are two names for one decision, and the second
/// can no longer change independently — which is exactly what tokens exist to
/// allow. The declared exception is the accent/border pair, which the theme chose
/// to keep close intentionally.
#[test]
fn no_color_role_duplicates_another() {
    let mut vistos: Vec<(&str, u32)> = Vec::new();
    for papel in CORES {
        let cor = makepad_color(&format!("CRAWRAD_{papel}"));
        if let Some((outro, _)) = vistos.iter().find(|(_, c)| *c == cor) {
            panic!(
                "`CRAWRAD_{papel}` and `CRAWRAD_{outro}` are the same color ({cor:#08x}).                  Two names for one decision: the second can no longer change                  alone, which is what a token is for"
            );
        }
        vistos.push((papel, cor));
    }
}

/// When the mockup is removed, the count drops to zero on its own and the test stays green —
/// it does not require a canvas to exist, it requires that chrome does not go back to hardcoded
/// colors.
#[test]
fn no_hardcoded_color_remains_outside_canvas_mockup() {
    let ini = CASCA
        .find("designer_canvas = ")
        .expect("`designer_canvas` disappeared from ide_app.rs; review boundary of this test");
    let fim = CASCA
        .find("code_container = ")
        .expect("`code_container` disappeared from ide_app.rs; review boundary of this test");
    assert!(ini < fim, "mockup stopped coming before code editor");

    let mut fora = Vec::new();
    let mut busca = 0;
    while let Some(rel) = CASCA[busca..].find(": #") {
        let pos = busca + rel;
        busca = pos + 3;
        let digitos = CASCA[pos + 3..]
            .chars()
            .take_while(|c| c.is_ascii_hexdigit())
            .count();
        if digitos < 3 {
            continue;
        }
        if pos < ini || pos > fim {
            let linha = CASCA[..pos].lines().count();
            fora.push(format!("line {linha}: {}", &CASCA[pos..pos + 3 + digitos]));
        }
    }

    assert!(
        fora.is_empty(),
        "shell chrome has hand-written color again, outside canvas \
         mockup. All chrome color comes from src/ide_app/tema.rs:\n  {}",
        fora.join("\n  ")
    );
}

/// Every token and template name referenced by the shell must exist in the theme.
///
/// This is the only test here that tackles Makepad's core trap: a
/// misspelled name in the DSL **does not break the build**. `(CRAWRAD_PAINELL)` compiles, expands,
/// and instantiates; the property disappears from the screen and leaves a log line. Here it
/// becomes a test failure in 0 s.
#[test]
fn every_token_referenced_by_shell_exists_in_theme() {
    let mut vistos: Vec<String> = Vec::new();
    let bytes: Vec<char> = CASCA.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        // An identifier starts where the preceding character is not an
        // identifier character — otherwise `MEU_CRAWRAD_X` would match `CRAWRAD_X`.
        let inicio_de_palavra = i == 0 || !(bytes[i - 1].is_alphanumeric() || bytes[i - 1] == '_');
        if inicio_de_palavra {
            let resto: String = bytes[i..].iter().take(64).collect();
            if resto.starts_with("CRAWRAD_") || resto.starts_with("Crawrad") {
                let nome: String = resto
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !vistos.contains(&nome) {
                    vistos.push(nome);
                }
            }
        }
        i += 1;
    }

    assert!(
        !vistos.is_empty(),
        "shell does not cite a single theme token — either it has loose \
         colors again, or this test stopped seeing the file"
    );

    for nome in &vistos {
        assert!(
            MAKEPAD.contains(&format!("pub {nome} = "))
                || PALETTE.contains(&format!("pub {nome} = "))
                // an environment variable, not a theme token
                || nome == "CRAWRAD_INSTANCE"
                // a Rust accessor trait `derive(Widget)` generates, not a DSL name
                || (nome.ends_with("WidgetRefExt") && PALETTE.contains("derive(Live, LiveHook, Widget)")),
            "shell cites `{nome}`, which does not exist in `ide_app/tema.rs` \
             or `ide_app/dialogos/dsl.rs`. In Makepad DSL this does NOT \
             break the build: value is ignored and leaves a log line."
        );
    }
}

/// On screen a check box IS its border colour (the fill does not paint
/// over it at that size), so a focus border in the accent read as "checked"
/// on an unchecked box. Focus takes the hover colour; only `active` is accent.
#[test]
fn a_focused_check_box_does_not_look_checked() {
    let src = include_str!("../../ide_app/theme/inspector_widgets.rs");
    let start = src.find("pub CrawradPropCheck").expect("CrawradPropCheck");
    let block = &src[start..start + src[start..].find("text: \"\"").expect("end")];
    for side in ["border_color_1_focus", "border_color_2_focus"] {
        let line = block.lines().find(|l| l.contains(side)).expect(side);
        assert!(
            !line.contains("ACENTO"),
            "{side} must not be the accent: {line}"
        );
    }
}

/// The headless app of `create_test_ide_app`, with a form already open in the
/// Design centre -- what a build dialog test needs to have something to draw
/// over. The configuration isolation comes with the base helper; do not
/// reinstate a second `Cx` here.
fn create_test_ide_app_with_form() -> (makepad_widgets::Cx, super::IdeApp) {
    use super::{Center, Doc};
    use crawrad_ir::{Document, Rect};
    use crawrad_registry::Registry;

    let (cx, mut app) = create_test_ide_app();

    let registry = Registry::builtin();
    let mut d = Document::new("form_main", "Form");
    let root = registry
        .instantiate("Form", d.root.clone(), Rect::new(0.0, 0.0, 640.0, 420.0))
        .expect("instantiate Form");
    d.nodes.insert(d.root.clone(), root);
    let doc = Doc::new(d);
    app.host.set_doc(Some(doc));
    app.set_center(Center::Design);
    app.acp_config.diff_review_mode = crawrad_agent::diff_review::DiffReviewMode::ApplyDirectly;

    (cx, app)
}

/// A build state representing any build mode in progress displays the centered
/// build dialog inside the body overlay, and no `build_card` widget exists.
#[test]
fn centered_build_dialog_is_visible_for_run_and_build_and_no_build_card_exists() {
    use crawrad_project::build_progress::BuildProgress;
    use crawrad_project::build_settings::BuildMode;
    use makepad_widgets::{LiveId, id};

    let (mut cx, mut app) = create_test_ide_app_with_form();
    for (mode, verb) in [(BuildMode::Run, "Running"), (BuildMode::Build, "Building")] {
        let now = std::time::Instant::now();
        app.build.mode = mode;
        app.build
            .start_run(mode, BuildProgress::new(verb, "pg2", "cargo build -p pg2"));
        app.build.running = Some((mode, crawrad_os::tasks::TaskId(1), now));

        app.draw_build(&mut cx);
        app.draw_build_run(&mut cx);
        app.sincronizar(&mut cx);

        let body = app.ui.widget(id!(body));
        let in_body = body.widget(id!(build_run_dialog));
        assert!(
            !in_body.is_empty() && in_body.visible(),
            "build_run_dialog must be mounted inside body and visible for {mode:?}"
        );
    }
    assert!(
        app.ui.widget(id!(build_card)).is_empty(),
        "build_card widget must not exist in the UI"
    );
}

#[test]
fn after_failed_run_dialog_closes_and_problems_panel_holds_failure() {
    use crawrad_project::build_progress::BuildProgress;
    use crawrad_project::build_settings::BuildMode;
    use makepad_widgets::{LiveId, id};

    let (mut cx, mut app) = create_test_ide_app();
    let now = std::time::Instant::now();
    app.build.mode = BuildMode::Run;
    app.build.start_run(
        BuildMode::Run,
        BuildProgress::new("Running", "pg2", "cargo build -p pg2"),
    );

    let raw_err = "error: failed to remove file `E:\\prova-grid1c\\pg2\\target\\debug\\pg2.exe`\nCaused by:\n  Access is denied. (os error 5)\n";
    let outcome = crawrad_os::process::Outcome {
        success: false,
        cancelled: false,
        stdout: String::new(),
        stderr: raw_err.to_string(),
        code: Some(0),
    };

    let id = app.build_tasks.spawn("build", move |reporter| {
        reporter.done(outcome);
    });
    app.build.running = Some((BuildMode::Run, id, now));

    for _ in 0..100 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        app.bombear_build(&mut cx);
        if app.build.running.is_none() {
            break;
        }
    }
    app.draw_build(&mut cx);
    app.draw_build_run(&mut cx);
    app.sincronizar(&mut cx);

    assert!(
        app.ui.widget(id!(build_card)).is_empty(),
        "build_card widget must not exist in the UI"
    );
    assert!(
        !app.ui
            .widget(id!(body))
            .widget(id!(build_run_dialog))
            .visible(),
        "build_run_dialog must be hidden after a failed Run"
    );
    assert_eq!(
        app.problems.error_count(),
        1,
        "problems panel must hold the failure error"
    );
    assert!(
        app.painel_a_vista(&app.arranjo(), crawrad_actions::Panel::Problems),
        "Problems panel must be open after a failed Run"
    );
}

/// Held by the stub below, which is a `fn` and so cannot capture.
static LET_THE_WEB_INSTALL_FINISH: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[test]
fn a_browser_run_draws_the_step_it_is_on() {
    use crawrad_project::build_settings::BuildMode;
    use std::sync::atomic::Ordering::SeqCst;

    // The window used to show `Running demo…` from the click to the page,
    // because the card only ever knew cargo's lines (#159). This drives the
    // real pump and reads the card the window would draw.
    let (mut cx, mut app) = create_test_ide_app();
    LET_THE_WEB_INSTALL_FINISH.store(false, SeqCst);
    app.build.mode = BuildMode::Run;
    app.web_run.target.missing = |_| true;
    app.web_run.target.install = |_, _| {
        while !LET_THE_WEB_INSTALL_FINISH.load(SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Ok(())
    };
    // A folder that is not a Cargo project: the build after the install
    // fails at once, and the step before it is what this test is about.
    let dir = std::env::temp_dir().join(format!("crawrad-web-card-{}", std::process::id()));
    app.web_run.start(&dir, "demo");

    let headline = |app: &crate::ide_app::IdeApp| {
        app.build
            .run(BuildMode::Run)
            .map(|c| c.headline())
            .unwrap_or_default()
    };
    let mut said = String::new();
    for _ in 0..600 {
        app.bombear_build(&mut cx);
        said = headline(&app);
        if said.ends_with("Installing the wasm32-unknown-unknown target") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(
        said, "Running demo \u{2014} Installing the wasm32-unknown-unknown target",
        "the window never showed the step the Run was on"
    );

    LET_THE_WEB_INSTALL_FINISH.store(true, SeqCst);
    for _ in 0..600 {
        app.bombear_build(&mut cx);
        if app
            .build
            .run(BuildMode::Run)
            .is_some_and(|c| !c.is_running())
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    // And the card closes, so the window stops drawing a bar that goes
    // nowhere.
    assert_eq!(headline(&app), "Running demo failed");
}

#[test]
fn lint_profile_names_match_project_profiles() {
    let expected = crawrad_project::lint_profiles::PROFILES.map(|p| p.name);
    assert_eq!(makepad_code_editor::lints_view::PROFILE_NAMES, expected);
}
