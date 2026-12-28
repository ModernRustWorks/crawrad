//! The New Project name: what an empty field means; the drawn structure.

use super::*;

#[test]
fn an_empty_or_blank_name_is_the_default() {
    assert_eq!(name_or_default(""), DEFAULT_PROJECT_NAME);
    assert_eq!(name_or_default("   "), DEFAULT_PROJECT_NAME);
}

#[test]
fn a_typed_name_is_kept_trimmed() {
    assert_eq!(name_or_default("  calc  "), "calc");
}

/// The paths a drawn tree names (`a`, `a/b.rs`), its notes after the name dropped.
fn drawn_paths(tree: &str) -> Vec<String> {
    let mut parents: Vec<String> = Vec::new();
    let mut paths = Vec::new();
    for line in tree.lines() {
        let (depth, entry) = match line.find("── ") {
            Some(at) => (
                line[..at].chars().count() / 4 + 1,
                &line[at + "── ".len()..],
            ),
            None => (0, line),
        };
        let entry = entry.split("   ").next().unwrap_or(entry);
        parents.truncate(depth);
        parents.push(entry.trim_end_matches('/').to_string());
        paths.push(parents.join("/"));
    }
    paths.sort();
    paths
}

/// What Create wrote: `root`'s name and every path under it, sorted.
fn written_paths(root: &std::path::Path) -> Vec<String> {
    fn walk(dir: &std::path::Path, prefix: &str, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let path = format!("{prefix}/{}", e.file_name().to_string_lossy());
            out.push(path.clone());
            if e.path().is_dir() {
                walk(&e.path(), &path, out);
            }
        }
    }
    let name = root.file_name().unwrap().to_string_lossy().to_string();
    let mut out = vec![name.clone()];
    walk(root, &name, &mut out);
    out.sort();
    out
}

#[test]
fn the_structure_preview_is_what_create_writes() {
    let base = std::env::temp_dir().join(format!("crawrad-preview-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let makepad = crawrad_codegen::AlvoGerador::Makepad;
    for tpl in TEMPLATES {
        let folder = base.join(tpl.id);
        let name = format!("p_{}", tpl.id);
        create_or_add(None, &folder, &name, tpl.id, false, makepad).unwrap();
        let workspace = folder.join(&name);
        let drawn = drawn_paths(&structure_preview(tpl, &name, None));
        assert_eq!(drawn, written_paths(&workspace), "New Project, {}", tpl.id);

        // Add Project: the template drawn inside that workspace, its manifest edited
        let added = format!("q_{}", tpl.id);
        create_or_add(Some(&workspace), &folder, &added, tpl.id, false, makepad).unwrap();
        let drawn = drawn_paths(&structure_preview(tpl, &added, Some(&workspace)));
        let mut want: Vec<String> = written_paths(&workspace.join(&added))
            .into_iter()
            .map(|p| format!("{name}/{p}"))
            .chain([name.clone(), format!("{name}/Cargo.toml")])
            .collect();
        want.sort();
        assert_eq!(drawn, want, "Add Project, {}", tpl.id);

        // A template that offers a framework writes it: the dialog draws the
        // crate beside `Cargo.toml` and names its button after it (#368). One
        // that offers none may still be bound to one (the game is Makepad).
        let manifest = std::fs::read_to_string(workspace.join(&added).join("Cargo.toml"));
        let writes = manifest.unwrap().contains("makepad-widgets");
        assert!(
            !tpl.supports_framework || writes,
            "offers a framework it does not write: {}",
            tpl.id
        );
    }
    let _ = std::fs::remove_dir_all(&base);
}

/// A `gui_app` is born with its form on disk and the
/// code generated from it: `main.rs` shows the form, not the template's demo.
#[test]
fn a_gui_app_is_born_with_its_form_and_its_code() {
    let base = std::env::temp_dir().join(format!("crawrad-gui-form-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let member = create_or_add(
        None,
        &base,
        "calc",
        "gui_app",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .unwrap();
    let form = member.join("src").join("form_main.crawform");
    let doc = crawrad_ir::Document::load(&form).expect("the form is on disk and opens");
    assert_eq!(doc.root, "form_main");
    assert!(
        member.join("src").join("form_main.designer.rs").is_file(),
        "the code was generated with the form"
    );
    let main_rs = std::fs::read_to_string(member.join("src").join("main.rs")).unwrap();
    assert!(
        main_rs.contains("form_main"),
        "main.rs still runs the template demo:\n{main_rs}"
    );
    assert!(
        !member.join("src").join("lib.rs").exists(),
        "desktop gui_app must not emit src/lib.rs"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn template_floor_follows_what_the_template_writes() {
    use crawrad_codegen::AlvoGerador;

    let egui_options = ProjectTemplateOptions {
        framework: AlvoGerador::Egui,
        ..Default::default()
    };
    assert_eq!(template_floor("console_app", &egui_options), (1, 85));
    // THIS ASSERTION USED TO READ `(1, 88)`, which is MAKEPAD's floor, because
    // `wasm_app` hardcoded `AlvoGerador::Makepad` and threw away the framework the
    // person chose. The test froze the defect instead of catching it: choosing
    // egui + WASM produced a Makepad project, and the floor agreed with the
    // project nobody asked for. egui needs 1.95 for a graphical project, which is
    // the same number `gui_app` asserts two lines down.
    assert_eq!(template_floor("wasm_app", &egui_options), (1, 95));
    assert_eq!(template_floor("gui_app", &egui_options), (1, 95));
    assert_eq!(
        template_floor("gui_app", &ProjectTemplateOptions::default()),
        crawrad_codegen::minimum_rustc(AlvoGerador::default(), true)
    );
}

#[test]
fn library_crate_born_with_missing_docs_lint_and_documented() {
    let base = std::env::temp_dir().join(format!("crawrad-lib-template-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let member = create_or_add(
        None,
        &base,
        "mylib",
        "library_crate",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .unwrap();
    let lib_rs = std::fs::read_to_string(member.join("src").join("lib.rs")).unwrap();
    assert!(lib_rs.contains("//! mylib: a CrawRAD library."));
    assert!(lib_rs.contains("#![warn(missing_docs)]"));
    assert!(lib_rs.contains("/// Adds two numbers."));
    assert!(lib_rs.contains("pub fn add("));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn package_plugin_born_with_missing_docs_lint_and_documented() {
    let base = std::env::temp_dir().join(format!("crawrad-plugin-template-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let member = create_or_add(
        None,
        &base,
        "myplugin",
        "package_plugin",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .unwrap();
    let lib_rs = std::fs::read_to_string(member.join("src").join("lib.rs")).unwrap();
    assert!(lib_rs.contains("//! myplugin: a CrawRAD plugin."));
    assert!(lib_rs.contains("#![warn(missing_docs)]"));
    assert!(lib_rs.contains("/// Called by the IDE when the plugin loads."));
    assert!(lib_rs.contains("pub fn plugin_init("));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn desktop_templates_born_with_icon_build_script_and_resource() {
    let base = std::env::temp_dir().join(format!("crawrad-desktop-icon-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let member = create_or_add(
        None,
        &base,
        "desk_app",
        "gui_app",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .unwrap();

    assert!(member.join("icon.ico").is_file());
    assert!(member.join("icon.png").is_file());
    assert!(member.join("build.rs").is_file());
    assert!(member.join("app.rc").is_file());

    let build_rs = std::fs::read_to_string(member.join("build.rs")).unwrap();
    assert!(build_rs.contains("embed_resource::compile(\"app.rc\", embed_resource::NONE);"));

    let app_rc = std::fs::read_to_string(member.join("app.rc")).unwrap();
    assert_eq!(app_rc, crate::project_options::app_rc("desk_app", "0.1.0"));

    let toml = std::fs::read_to_string(member.join("Cargo.toml")).unwrap();
    assert!(toml.contains("[build-dependencies]"));
    assert!(toml.contains("embed-resource = \"3.0\""));

    let non_desktop = create_or_add(
        None,
        &base,
        "web_app",
        "wasm_app",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .unwrap();
    assert!(!non_desktop.join("icon.ico").exists());
    assert!(!non_desktop.join("build.rs").exists());
    assert!(!non_desktop.join("app.rc").exists());

    let _ = std::fs::remove_dir_all(&base);
}

/// THE DIALOG MUST NOT OFFER WHAT IT WILL NOT HONOUR.
///
/// Before this, `wasm_app`, `mobile_app` and `multiwindow_app` hardcoded Makepad
/// and ignored `options.framework`, so **egui + WASM produced a Makepad project**
/// and nothing said so. Handing somebody another framework's project is worse
/// than refusing: they find out when the code does not look like what they asked
/// for.
#[test]
fn a_framework_that_cannot_reach_the_platform_is_refused_by_name() {
    use crawrad_codegen::AlvoGerador;

    let egui = ProjectTemplateOptions {
        framework: AlvoGerador::Egui,
        ..Default::default()
    };
    let refusal = refuse_a_platform_the_framework_cannot_reach("mobile_app", &egui)
        .expect_err("egui's card does not claim phones, so this cannot be built");
    assert!(
        refusal.contains("egui") || refusal.contains("Egui"),
        "the refusal must name the framework, not just say no: {refusal}"
    );
    assert!(
        refusal.contains("phones"),
        "and name the platform it cannot reach: {refusal}"
    );
}

#[test]
fn a_framework_that_does_reach_the_platform_is_let_through() {
    use crawrad_codegen::AlvoGerador;

    let egui = ProjectTemplateOptions {
        framework: AlvoGerador::Egui,
        ..Default::default()
    };
    // egui's card DOES claim the browser, so WASM is not refused.
    assert!(refuse_a_platform_the_framework_cannot_reach("wasm_app", &egui).is_ok());
    // And a template with no platform of its own never asks the question.
    assert!(refuse_a_platform_the_framework_cannot_reach("console_app", &egui).is_ok());
    let makepad = ProjectTemplateOptions::default();
    assert!(refuse_a_platform_the_framework_cannot_reach("mobile_app", &makepad).is_ok());
}

/// The refusal reads the CARD, not a list of names written in the refusal itself.
///
/// That is what makes a framework added later covered without touching this: the
/// card says what it can reach, and the decision follows the card.
#[test]
fn the_refusal_follows_the_card_and_not_a_hardcoded_name() {
    use crawrad_codegen::AlvoGerador;

    // TODOS, not a list written here: a target registered later is covered by
    // this test the moment it joins the generator, which is how the Slint card
    // got caught missing on 28/11/2026.
    for &alvo in AlvoGerador::TODOS {
        let card = crate::frameworks::of(alvo);
        let options = ProjectTemplateOptions {
            framework: alvo,
            ..Default::default()
        };
        assert_eq!(
            refuse_a_platform_the_framework_cannot_reach("wasm_app", &options).is_ok(),
            card.web,
            "{}: the browser answer must be the card's `web`",
            card.name
        );
        assert_eq!(
            refuse_a_platform_the_framework_cannot_reach("mobile_app", &options).is_ok(),
            card.mobile,
            "{}: the phone answer must be the card's `mobile`",
            card.name
        );
    }
}

/// A card that claims a platform must get THAT framework's scaffold for it.
///
/// The two booleans were an OPINION until this test. `web` and `mobile` said
/// what a framework can build for, and nothing checked that the scaffold agrees
/// -- so the card was free to claim a platform the scaffold served with another
/// framework's code. Both gaps found so far are that same mistake: egui + WASM,
/// and Slint on 28/11/2026, where `scaffold_app_rs` answers with
/// `makepad_widgets` for everything that is not egui.
///
/// This is what makes the Slint card's two `false` a measured fact instead of a
/// claim: flip either to `true` and this test fails, naming the foreign crate.
#[test]
fn a_card_that_claims_a_platform_gets_that_frameworks_scaffold() {
    use crawrad_codegen::AlvoGerador;
    // `makepad-widgets` is written `makepad_widgets` in code.
    let crate_of = |a: AlvoGerador| crate::frameworks::of(a).crate_dep.replace('-', "_");

    for &alvo in AlvoGerador::TODOS {
        let card = crate::frameworks::of(alvo);
        let mine = crate_of(alvo);
        let foreign: Vec<String> = AlvoGerador::TODOS
            .iter()
            .filter(|&&other| other != alvo)
            .map(|&other| crate_of(other))
            .collect();

        for (claims, template) in [(card.web, "wasm_app"), (card.mobile, "mobile_app")] {
            if !claims {
                continue;
            }
            let mut code = crawrad_codegen::scaffold::scaffold_main_rs(alvo, "demo", template);
            if let Some(app) = crawrad_codegen::scaffold::scaffold_app_rs(alvo, "demo", template) {
                code.push_str(&app);
            }
            for other in &foreign {
                assert!(
                    !code.contains(other.as_str()),
                    "{}: the {template} scaffold names `{other}`,                      which belongs to another framework",
                    card.name
                );
            }
            assert!(
                code.contains(mine.as_str()),
                "{}: the {template} scaffold names nothing of `{mine}`",
                card.name
            );
        }
    }
}

/// THE STARTER FORM MUST BE THE CHOSEN FRAMEWORK'S, not Makepad's by default.
///
/// Found by mutation on 28/11/2026: putting `AlvoGerador::Makepad` back into
/// `write_starter_form`'s call left the whole suite green, so a `wasm_app`
/// created with egui could be born with a Makepad form and nothing would notice.
/// The generated code is what the person opens first, so this is the most
/// visible place the wrong framework could hide.
#[test]
fn a_wasm_project_is_born_with_the_chosen_frameworks_form() {
    use crawrad_codegen::AlvoGerador;

    let base = std::env::temp_dir().join(format!("crawrad-wasm-framework-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let member = create_or_add(None, &base, "wapp", "wasm_app", false, AlvoGerador::Egui)
        .expect("egui reaches the browser, so this template must be produced");

    let generated = member
        .join("src")
        .join(format!("form_main{}", crawrad_codegen::SUFIXO_GERADO));
    let code = std::fs::read_to_string(&generated).unwrap_or_else(|e| {
        panic!(
            "the generated form must be readable at {}: {e}",
            generated.display()
        )
    });

    // Makepad's generated form is built around its `live_design!` macro, which
    // egui's has no equivalent of — so the macro's presence is the framework's
    // own fingerprint in the file the person opens first.
    assert!(
        !code.contains("live_design!"),
        "the form was generated for Makepad although egui was chosen:
{}",
        &code[..code.len().min(400)]
    );
    assert!(
        code.contains("egui") || code.contains("eframe"),
        "the form names neither egui nor eframe, so it was not generated for egui"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn template_matches_and_framework_preview_work() {
    let mut favs = std::collections::HashSet::new();
    favs.insert(0);
    assert!(template_matches(0, &TEMPLATES[0], 0, &favs, ""));
    assert!(!template_matches(1, &TEMPLATES[1], 0, &favs, ""));
    assert!(template_matches(0, &TEMPLATES[0], 1, &favs, "desktop"));
    assert!(!template_matches(0, &TEMPLATES[0], 1, &favs, "zzz-missing"));

    let tree = structure_preview_with_framework(&TEMPLATES[0], "demo", None, Some("slint"));
    assert!(tree.contains("Cargo.toml      slint"), "{tree}");
}

#[test]
fn a_search_looks_through_every_category_and_moves_the_choice() {
    // #348: `pong` typed with the Desktop category open found nothing.
    let none = std::collections::HashSet::new();
    let pong = TEMPLATES
        .iter()
        .position(|t| t.name.to_lowercase().contains("pong"))
        .expect("the catalogue has Pong");
    for category in 0..6 {
        assert!(template_matches(
            pong,
            &TEMPLATES[pong],
            category,
            &none,
            "pong"
        ));
    }
    assert_eq!(template_for_search(0, " Pong "), Some(pong));
    assert_eq!(template_for_search(pong, "pong"), Some(pong));
    assert_eq!(template_for_search(3, ""), Some(3));
    assert_eq!(template_for_search(0, "zzz-missing"), None);
}

#[test]
fn mobile_app_writes_lib_rs_platforms_and_no_fake_icon() {
    let base = std::env::temp_dir().join(format!("crawrad-mobile-tpl-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let member = create_or_add(
        None,
        &base,
        "my-mobile",
        "mobile_app",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .unwrap();
    let form = member.join("src").join("form_main.crawform");
    let doc = crawrad_ir::Document::load(&form).expect("the starter form is on disk and opens");
    assert_eq!(
        doc.node(&doc.root).unwrap().rect(),
        Some(crawrad_ir::Rect::new(0.0, 0.0, 390.0, 844.0))
    );
    assert!(member.join("src").join("form_main.designer.rs").is_file());
    assert!(member.join("src").join("form_main.rs").is_file());
    assert!(!member.join("src").join("app.rs").exists());

    let lib_rs = std::fs::read_to_string(member.join("src").join("lib.rs")).unwrap();
    assert!(lib_rs.contains("mod form_main;"), "{lib_rs}");
    assert!(lib_rs.contains("pub mod form_main_designer;"), "{lib_rs}");
    assert!(!lib_rs.contains("pub use"), "{lib_rs}");

    let main_rs = std::fs::read_to_string(member.join("src").join("main.rs")).unwrap();
    assert!(
        main_rs.contains("my_mobile::form_main_designer::app_main()"),
        "{main_rs}"
    );
    assert!(!member.join("res").join("icon.png").exists());
    let toml = std::fs::read_to_string(member.join("Cargo.toml")).unwrap();
    assert!(
        toml.contains("platforms = [\"mobile\", \"desktop\"]"),
        "{toml}"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn categories_match_each_template_and_counts_are_exact() {
    let desktop = TemplateCategory::Desktop.row();
    let wasm = TemplateCategory::WebAssembly.row();
    let games = TemplateCategory::Games.row();
    let more = TemplateCategory::More.row();

    let multi = &TEMPLATES[template_index("multi_platform_app").unwrap()];
    assert!(template_in_category(desktop, multi));
    assert!(template_in_category(wasm, multi));

    let custom = &TEMPLATES[template_index("custom_template").unwrap()];
    assert!(template_in_category(more, custom));
    assert!(!template_in_category(desktop, custom));

    let game = &TEMPLATES[template_index("game_app").unwrap()];
    assert!(template_in_category(games, game));
    assert!(!template_in_category(desktop, game));

    assert_eq!(
        category_counts(3),
        vec!["3", "3", "1", "2", "1", "3", "2", "0", "0", "1"]
    );
}

#[test]
fn template_index_round_trips_every_template() {
    for (idx, tpl) in TEMPLATES.iter().enumerate() {
        assert_eq!(template_index(tpl.id), Some(idx), "{}", tpl.id);
    }
    assert_eq!(template_index("no_such_template"), None);
}

#[test]
fn game_app_template_creates_valid_crawflow_and_playing_handler() {
    let base = std::env::temp_dir().join(format!("crawrad-game-tpl-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let member = create_project_template_with_options(
        &base,
        "my_game",
        "game_app",
        false,
        ProjectTemplateOptions::default(),
    )
    .unwrap();

    for rel in [
        "Cargo.toml",
        "app.rc",
        "build.rs",
        "icon.ico",
        "icon.png",
        "my_game.crawflow",
        "src/main.rs",
        "src/game/mod.rs",
        "src/game/flow.rs",
        "src/game/state.rs",
        "src/game/playing.rs",
    ] {
        assert!(member.join(rel).is_file(), "missing {rel}");
    }

    let flow_json = std::fs::read_to_string(member.join("my_game.crawflow")).unwrap();
    let flow = crawrad_game::Flow::from_json(&flow_json).expect("starter .crawflow must parse");
    assert_eq!(flow.start, "Title");
    assert_eq!(flow.scenes.len(), 3);

    let playing = std::fs::read_to_string(member.join("src/game/playing.rs")).unwrap();
    assert!(playing.contains("ctx.down(Key::Left)"), "{playing}");
    assert!(playing.contains("// crawrad:handlers"), "{playing}");

    let _ = std::fs::remove_dir_all(&base);
}

fn draft_for(template_id: &str) -> NewProjectDraft {
    NewProjectDraft {
        categoria_filtro: TemplateCategory::Games.row(),
        template_selecionado: template_index(template_id).unwrap(),
        busca: String::new(),
        framework: crawrad_codegen::AlvoGerador::Makepad,
        nome: "pong_demo".to_string(),
        pasta: None,
        git_init: true,
        favoritos: HashSet::new(),
        opt_example: false,
        opt_livereload: false,
        opt_menu: false,
        opt_tracing: false,
        fonte_templates: 0,
        add_to: None,
        folder_refusal: None,
        custom: None,
        wizard: None,
        answers: Default::default(),
    }
}

#[test]
fn draft_primary_wizard_flow_back_keeps_answers_and_template_switch_drops_them() {
    let gui = draft_for("gui_app");
    assert_eq!(gui.primary(), Primary::Create);
    assert_eq!(gui.primary_label(), None);

    let mut pong = draft_for("game_pong");
    assert_eq!(pong.primary(), Primary::OpenWizard);
    assert_eq!(pong.primary_label().as_deref(), Some("Next ›"));

    // Custom mode never opens the built-in wizard.
    pong.fonte_templates = 1;
    assert_eq!(pong.primary(), Primary::Create);
    assert_eq!(pong.primary_label(), None);
    pong.fonte_templates = 0;

    // Open wizard -> step 0
    assert_eq!(pong.press_primary(), Primary::OpenWizard);
    assert_eq!(pong.primary(), Primary::Next);
    assert_eq!(pong.primary_label().as_deref(), Some("Next ›"));
    pong.wizard.as_mut().unwrap().choose(1);

    // Step 0 -> step 1 -> step 2 (last)
    assert_eq!(pong.press_primary(), Primary::Next);
    assert_eq!(pong.press_primary(), Primary::Next);
    assert_eq!(pong.primary(), Primary::Create);
    assert_eq!(pong.primary_label().as_deref(), Some("Create Pong project"));
    assert_eq!(pong.creation_answers()["players"], "computer");

    // Back from step 2 -> 1 -> 0 -> closes wizard, keeps answers
    pong.press_back();
    assert_eq!(pong.wizard.as_ref().unwrap().step(), 1);
    pong.press_back();
    assert_eq!(pong.wizard.as_ref().unwrap().step(), 0);
    pong.press_back();
    assert!(pong.wizard.is_none());
    assert_eq!(pong.answers["players"], "computer");
    assert_eq!(pong.creation_answers()["players"], "computer");

    // Reopening restores kept answers
    assert_eq!(pong.press_primary(), Primary::OpenWizard);
    assert_eq!(
        pong.wizard.as_ref().unwrap().answers()["players"],
        "computer"
    );

    // Selecting another template drops wizard and answers
    pong.select_template(template_index("gui_app").unwrap());
    assert!(pong.wizard.is_none());
    assert!(pong.answers.is_empty());
}

#[test]
fn creating_project_in_existing_repo_keeps_readme_license_and_merges_gitignore() {
    let base = std::env::temp_dir().join(format!("crawrad-existing-repo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let ws_root = base.join("my_repo");
    std::fs::create_dir_all(ws_root.join(".git")).unwrap();
    std::fs::write(ws_root.join("README.md"), b"hello").unwrap();
    std::fs::write(ws_root.join("LICENSE"), b"MIT").unwrap();
    std::fs::write(ws_root.join(".gitignore"), "/build\n").unwrap();

    let member = create_or_add(
        None,
        &base,
        "my_repo",
        "console_app",
        true,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .expect("creating a project inside a fresh repository should succeed");

    assert_eq!(std::fs::read(ws_root.join("README.md")).unwrap(), b"hello");
    assert_eq!(std::fs::read(ws_root.join("LICENSE")).unwrap(), b"MIT");
    assert_eq!(
        std::fs::read_to_string(ws_root.join(".gitignore")).unwrap(),
        "/build\n/target\n"
    );
    assert!(ws_root.join("Cargo.toml").is_file());
    assert_eq!(member, ws_root.join("my_repo"));
    assert!(member.join("Cargo.toml").is_file());

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn window_title_formats_project_names_and_falls_back_to_form1() {
    assert_eq!(window_title("aefos-video-studio"), "Aefos Video Studio");
    assert_eq!(window_title("my_app"), "My App");
    assert_eq!(window_title("dusk_drive"), "Dusk Drive");
    assert_eq!(window_title("Calc2"), "Calc2");
    assert_eq!(window_title("a--b"), "A B");
    assert_eq!(window_title(""), "Form1");
}

#[test]
fn new_gui_app_sets_starter_form_caption_from_project_name() {
    let base = std::env::temp_dir().join(format!("crawrad-form-caption-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let member = create_or_add(
        None,
        &base,
        "aefos-video-studio",
        "gui_app",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .unwrap();
    let form = member.join("src").join("form_main.crawform");
    let doc = crawrad_ir::Document::load(&form).expect("the starter form is on disk and opens");
    let root = doc.node(&doc.root).expect("form has a root node");
    assert_eq!(root.text(), Some("Aefos Video Studio"));
    // and it opens as it was left (#532)
    let remembers = root.props.get("makepad.remember_window");
    assert_eq!(remembers, Some(&crawrad_ir::Value::Bool(true)));
    let _ = std::fs::remove_dir_all(&base);
}
