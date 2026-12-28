//! Unit tests for pure Explorer operations.

use super::{Folds, group_of_member, resolve_path, target_folder};
use std::path::{Path, PathBuf};

#[test]
fn resolve_path_returns_base_for_empty() {
    let base = Path::new("my_project");
    let resolved = resolve_path(Some(base), Path::new(""));
    assert_eq!(resolved, base);
}

#[test]
fn resolve_path_joins_relative_path() {
    let base = Path::new("my_project");
    let resolved = resolve_path(Some(base), Path::new("src/main.rs"));
    assert_eq!(resolved, base.join("src/main.rs"));
}

#[test]
fn target_folder_defaults_to_src_if_exists() {
    let tmp = std::env::temp_dir().join("crawrad_test_target_folder");
    let _ = std::fs::remove_dir_all(&tmp);
    let src = tmp.join("src");
    let _ = std::fs::create_dir_all(&src);

    let target = target_folder(Some(&tmp), None);
    assert_eq!(target, src);

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn target_folder_resolves_file_parent() {
    let tmp = std::env::temp_dir().join("crawrad_test_parent_folder");
    let _ = std::fs::remove_dir_all(&tmp);
    let sub = tmp.join("sub");
    let _ = std::fs::create_dir_all(&sub);
    let file = sub.join("foo.rs");
    let _ = std::fs::write(&file, "");

    let target = target_folder(Some(&tmp), Some(Path::new("sub/foo.rs")));
    assert_eq!(target, sub);

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn folds_sections_returns_consistent_state() {
    let mut folds = Folds::default();
    let doc = Path::new("src/form_main.crawform");
    let s = folds.sections(Some(doc), None);
    assert!(!s.legend);
    assert!(!s.open_editors);
    assert!(!s.outline);
    assert!(!s.timeline);
    assert!(!s.dependencies);
}

#[test]
fn game_lines_lists_template_files_with_generator_and_user_ownership() {
    use crate::explorer_model::{FileState, game_lines};
    use crawrad_codegen::Dono;

    let tmp = std::env::temp_dir().join(format!("crawrad_test_game_lines_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let member = crate::project_template::create_project_template(
        &tmp,
        "my_game",
        "game_app",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .expect("create game_app template");

    let extra = member.join("src/game/extra.rs");
    std::fs::write(&extra, "pub fn helper() {}\n").expect("write extra.rs");

    let lines = game_lines(&member);
    let find = |rel: &str| lines.iter().find(|l| l.path == Path::new(rel)).cloned();

    let cargo = find("Cargo.toml").expect("Cargo.toml in game_lines");
    assert_eq!(cargo.owner, Some(Dono::Usuario));
    assert_eq!(cargo.state, FileState::User);

    for generated in ["src/main.rs", "src/game/mod.rs", "src/game/flow.rs"] {
        let line = find(generated).unwrap_or_else(|| panic!("{generated} missing"));
        assert_eq!(line.owner, Some(Dono::Gerador), "{generated} owner");
        assert_eq!(line.state, FileState::OnDisk, "{generated} state");
    }

    let state = find("src/game/state.rs").expect("src/game/state.rs missing");
    assert_eq!(state.owner, Some(Dono::Usuario));
    assert_eq!(state.state, FileState::OnDisk);

    let extra_line = find("src/game/extra.rs").expect("src/game/extra.rs missing");
    assert_eq!(extra_line.owner, Some(Dono::Usuario));
    assert_eq!(extra_line.state, FileState::User);

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn explorer_rows_for_game_member_show_game_caption_flow_and_files() {
    use super::{Activation, CAPTION_FORMS, CAPTION_GAME, ProblemMap, View, model, rows};
    use std::collections::BTreeSet;

    let tmp = std::env::temp_dir().join(format!("crawrad_test_game_rows_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let member = crate::project_template::create_project_template(
        &tmp,
        "my_game",
        "game_app",
        false,
        crawrad_codegen::AlvoGerador::Makepad,
    )
    .expect("create game_app template");
    let ws_root = tmp.join("my_game");

    let mut folds = BTreeSet::new();
    folds.insert(member.clone());
    let problems = ProblemMap::new();
    let unsaved = BTreeSet::new();
    let view = View {
        root: Some(&ws_root),
        document: None,
        plan: &None,
        folds: &folds,
        problems: &problems,
        unsaved: &unsaved,
        legend_open: false,
        open_editors_open: false,
        outline_open: false,
        timeline_open: false,
        dependencies_open: false,
        timeline: None,
    };

    let out = rows(&view);
    assert!(
        out.iter()
            .any(|r| r.template() == "Caption" && r.text() == CAPTION_GAME),
        "missing Game caption"
    );
    assert!(
        !out.iter()
            .any(|r| r.template() == "Caption" && r.text() == CAPTION_FORMS),
        "Forms caption should not appear for a game member"
    );
    assert!(
        !out.iter().any(|r| r.text() == model::NO_DESIGN),
        "No form here yet should not appear for a game member"
    );

    let flow_row = out
        .iter()
        .find(|r| r.text() == "my_game.crawflow")
        .expect(".crawflow row missing");
    assert_eq!(
        flow_row.activation(),
        Activation::Run(
            "editor.open",
            crawrad_actions::Args::text("path", member.join("my_game.crawflow").to_string_lossy()),
        )
    );

    assert!(
        out.iter().any(|r| r.template() == "Summary"),
        "Summary row missing"
    );
    // A right-click on a folder line acts on that folder, not on the member's root.
    let folder = out
        .iter()
        .find(|r| r.template() == "Caption" && r.text() == "src/game/")
        .expect("src/game/ line missing");
    assert_eq!(
        folder.item_target(),
        Some((PathBuf::from("src/game"), true))
    );
    let game = out.iter().find(|r| r.text() == CAPTION_GAME).unwrap();
    assert_eq!(game.item_target(), None);
    assert!(
        out.iter()
            .any(|r| r.template() == "Caption" && r.text() == "src/game/"),
        "src/game/ folder caption missing"
    );
    for expected in ["Cargo.toml", "main.rs", "mod.rs", "flow.rs", "state.rs"] {
        assert!(
            out.iter().any(|r| r.text() == expected),
            "expected file row `{expected}` missing"
        );
    }

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn a_member_without_a_plan_still_lists_every_file_it_has() {
    use crate::explorer_model::{FileState, plain_lines};
    use crawrad_codegen::Dono;

    // #409: a library crate showed "No form here yet." over a dozen files.
    let member = std::env::temp_dir().join(format!("crawrad_test_plain_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&member);
    for f in [
        "Cargo.toml",
        "src/lib.rs",
        "src/form_main/view.rs",
        "src/form_main.designer.rs",
        "tests/round_trip.rs",
        "src/notes.txt",
    ] {
        let p = member.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "").unwrap();
    }

    let lines = plain_lines(&member);
    let paths: Vec<String> = lines
        .iter()
        .map(|l| l.path.to_string_lossy().replace('\\', "/"))
        .collect();
    assert_eq!(
        paths,
        [
            "Cargo.toml",
            "src/form_main.designer.rs",
            "src/lib.rs",
            "src/form_main/view.rs",
            "tests/round_trip.rs"
        ]
    );
    let designer = &lines[1];
    // One caption per folder: `src/` is not split by `src/form_main/`.
    assert_eq!(
        (designer.owner, designer.state),
        (Some(Dono::Gerador), FileState::OnDisk)
    );
    assert!(
        lines
            .iter()
            .filter(|l| l.path != designer.path)
            .all(|l| l.owner == Some(Dono::Usuario) && l.state == FileState::User)
    );
    let _ = std::fs::remove_dir_all(&member);
}

/// A cloned repository opens on its `main.rs`: active, with no form to plan from.
#[test]
fn a_plain_rust_project_that_is_active_lists_its_files() {
    let root = std::env::temp_dir().join(format!("crawrad_test_active_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"plain\"\n").unwrap();
    std::fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();

    let member = crate::explorer_model::MemberNode {
        folder: root.clone(),
        active: true,
        is_default: false,
    };
    let mut folds = Folds::default();
    let (problems, unsaved) = (Default::default(), Default::default());
    let view = super::View::from_sections(
        Some(&root),
        None,
        &None,
        folds.sections(None, None),
        &problems,
        &unsaved,
        None,
    );
    let mut rows = Vec::new();
    super::member_body(&mut rows, &member, &view, &[]);
    let shown = super::rows_json(&rows, &[]).to_string();
    for name in ["2 files", "Cargo.toml", "main.rs"] {
        assert!(shown.contains(name), "{name} is missing: {shown}");
    }
    std::fs::remove_dir_all(root).unwrap();
}

/// The plan covers the open form alone. The generated code of another form is
/// stale only when that form is gone, as in the sweep that deletes it.
#[test]
fn only_a_form_that_is_gone_leaves_stale_code() {
    use crate::explorer_model::FileState;
    use crawrad_codegen::Dono;
    let member = std::env::temp_dir().join(format!("crawrad_test_stale_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&member);
    std::fs::create_dir_all(member.join("src")).unwrap();
    for file in [
        "form_two.crawform",
        "form_two.designer.rs",
        "form_gone.designer.rs",
    ] {
        std::fs::write(member.join("src").join(file), "").unwrap();
    }
    let lines = crate::explorer_model::intersect(&[], &member);
    let of = |name: &str| {
        let line = lines.iter().find(|l| l.path.ends_with(name)).unwrap();
        (line.state, line.owner)
    };
    assert_eq!(
        of("form_two.designer.rs"),
        (FileState::OnDisk, Some(Dono::Gerador))
    );
    assert_eq!(of("form_gone.designer.rs"), (FileState::Stale, None));
    std::fs::remove_dir_all(member).unwrap();
}

/// A game has no form, so its workspace is found from the project's folder.
#[test]
fn the_group_of_a_member_is_the_workspace_that_lists_it() {
    let tmp = std::env::temp_dir().join(format!("crawrad_group_of_{}", std::process::id()));
    let (game, alone) = (tmp.join("race"), tmp.join("alone"));
    for dir in [&game, &alone] {
        std::fs::create_dir_all(dir).expect("folder");
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"x\"\n").expect("member");
    }
    std::fs::write(
        tmp.join("Cargo.toml"),
        "[workspace]\nmembers = [\"race\"]\n",
    )
    .expect("workspace");

    assert_eq!(group_of_member(&game), tmp);
    assert_eq!(group_of_member(&alone), alone);

    let _ = std::fs::remove_dir_all(&tmp);
}
