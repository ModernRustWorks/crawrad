use super::*;
use crate::installed_templates;
use crate::project_template::{TEMPLATES, category_counts, template_in_category};
use std::path::PathBuf;

struct TempGuard(PathBuf);

impl TempGuard {
    fn new(prefix: &str) -> Self {
        Self(crate::fixture::folder(prefix))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write_template(dir: &Path, toml: &str, files: &[(&str, &str)]) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("cargo-generate.toml"), toml).unwrap();
    for (rel, body) in files {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, body).unwrap();
    }
}

#[test]
fn rows_select_questions_detail_and_refusal() {
    let guard = TempGuard::new("custom-tpl-model");
    let store = guard.path().join("store");

    let alpha_src = guard.path().join("alpha-cli");
    write_template(
        &alpha_src,
        "[crawrad]\ncategory = \"Console\"\ndescription = \"CLI starter\"\n",
        &[("src/main.rs", "fn main() {}\n")],
    );

    let beta_src = guard.path().join("beta-web");
    write_template(
        &beta_src,
        concat!(
            "[crawrad]\n",
            "category = \"Web\"\n",
            "description = \"Web starter\"\n",
            "[placeholders.use_tls]\n",
            "prompt = \"Enable TLS?\"\n",
            "type = \"bool\"\n",
            "default = true\n",
            "[placeholders.backend]\n",
            "prompt = \"Backend\"\n",
            "choices = [\"axum\", \"actix\"]\n",
            "default = \"axum\"\n",
            "[placeholders.author]\n",
            "prompt = \"Author\"\n",
            "default = \"Dev\"\n",
        ),
        &[
            (
                "Cargo.toml.liquid",
                "[package]\nname = \"{{project-name}}\"\n",
            ),
            ("src/{{backend}}.rs", "// {{author}} tls={{use_tls}}\n"),
        ],
    );

    installed_templates::install_folder(&store, &alpha_src, None).unwrap();
    installed_templates::install_folder(&store, &beta_src, None).unwrap();

    let mut model = CustomTemplates::open(store);
    let rows = model.rows();
    assert_eq!(rows.len(), 2);
    // Sorted by category ("Console" < "Web")
    assert_eq!(rows[0].0, "Alpha cli");
    assert_eq!(rows[0].1, "Console");
    assert_eq!(rows[0].2, "CLI starter");
    assert_eq!(rows[1].0, "Beta web");
    assert_eq!(rows[1].1, "Web");
    assert_eq!(rows[1].2, "Web starter");

    model.select(1);
    let questions = model.questions();
    assert_eq!(
        questions,
        vec![
            (
                "Enable TLS?".to_string(),
                "true".to_string(),
                "true / false".to_string()
            ),
            (
                "Backend".to_string(),
                "axum".to_string(),
                "axum / actix".to_string()
            ),
            ("Author".to_string(), "Dev".to_string(), String::new()),
        ]
    );

    model.answer(1, "actix".to_string());
    let (title, desc, tree) = model.detail("my_site");
    assert_eq!(title, "Beta web");
    assert_eq!(desc, "Web starter");
    assert!(tree.contains("my_site/"), "{tree}");
    assert!(tree.contains("Cargo.toml"), "{tree}");
    assert!(tree.contains("actix.rs"), "{tree}");

    // Bad bool answer shows refusal instead of tree
    model.answer(0, "maybe".to_string());
    let (_, _, bad_tree) = model.detail("my_site");
    assert!(bad_tree.contains("use_tls"), "{bad_tree}");
    assert!(bad_tree.contains("true"), "{bad_tree}");
}

#[test]
fn install_remove_and_create() {
    let guard = TempGuard::new("custom-tpl-ops");
    let store = guard.path().join("store");

    let tpl_src = guard.path().join("gamma-lib");
    write_template(
        &tpl_src,
        "[crawrad]\ncategory = \"Library\"\ndescription = \"Lib\"\n",
        &[("src/lib.rs.liquid", "// {{project-name}}\n")],
    );

    let mut model = CustomTemplates::open(store);
    assert!(model.rows().is_empty());

    model.install_text = tpl_src.to_string_lossy().into_owned();
    model.install().unwrap();
    assert_eq!(model.install_text, "");
    assert_eq!(model.rows().len(), 1);
    assert_eq!(model.selected(), Some(0));

    let dest_parent = guard.path().join("projects");
    std::fs::create_dir_all(&dest_parent).unwrap();
    let created = model.create(&dest_parent, "hello_lib").unwrap();
    assert_eq!(created, dest_parent.join("hello_lib"));
    let lib_rs = std::fs::read_to_string(created.join("src/lib.rs")).unwrap();
    assert_eq!(lib_rs, "// hello_lib\n");

    // Refuses a folder that already exists and is not empty
    let err = model.create(&dest_parent, "hello_lib").unwrap_err();
    assert!(err.contains("not empty"), "{err}");

    model.remove(0).unwrap();
    assert!(model.rows().is_empty());
    assert_eq!(model.selected(), None);
}

#[test]
fn category_counts_matches_templates() {
    let counts = category_counts(3);
    assert_eq!(counts.len(), 9);
    assert_eq!(counts[0], "3");
    for (cat, count_str) in counts.iter().enumerate().skip(1) {
        let expected = TEMPLATES
            .iter()
            .enumerate()
            .filter(|(idx, def)| template_in_category(cat, *idx, def))
            .count();
        assert_eq!(count_str, &expected.to_string(), "category {cat}");
    }
}

/// The store's own record of where a template came from never reaches the
/// project: the preview does not list it and the project does not get it.
#[test]
fn the_store_s_source_file_never_reaches_the_project() {
    let root = std::env::temp_dir().join(format!("crawrad_source_file_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (store, src) = (root.join("store"), root.join("src_tpl"));
    std::fs::create_dir_all(src.join("src")).unwrap();
    std::fs::write(
        src.join("Cargo.toml"),
        "[package]\nname = \"{{project-name}}\"\n",
    )
    .unwrap();
    std::fs::write(src.join("src/main.rs"), "fn main() {}\n").unwrap();
    crate::installed_templates::install_folder(&store, &src, Some("plain")).unwrap();
    let custom = CustomTemplates::open(store.clone());
    let (_, _, tree) = custom.detail("demo");
    assert!(!tree.contains("crawrad-template-source"), "{tree}");
    let out = custom.create(&root.join("out"), "demo").unwrap();
    assert!(!out.join("crawrad-template-source.toml").exists());
    assert!(out.join("src/main.rs").exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn category_filter_and_selection_mapping() {
    let guard = TempGuard::new("custom-tpl-filter");
    let store = guard.path().join("store");

    let cli_src = guard.path().join("alpha-cli");
    write_template(
        &cli_src,
        "[crawrad]\ncategory = \"Console\"\ndescription = \"CLI\"\n",
        &[("src/main.rs", "fn main() {}\n")],
    );
    let web_src = guard.path().join("beta-web");
    write_template(
        &web_src,
        "[crawrad]\ncategory = \"Web\"\ndescription = \"Web\"\n",
        &[("src/main.rs", "fn main() {}\n")],
    );

    installed_templates::install_folder(&store, &cli_src, None).unwrap();
    installed_templates::install_folder(&store, &web_src, None).unwrap();

    let mut model = CustomTemplates::open(store);
    assert_eq!(
        model.categories(),
        vec![
            ("All".to_string(), 2),
            ("Console".to_string(), 1),
            ("Web".to_string(), 1),
        ]
    );
    assert_eq!(model.category_filter(), 0);
    assert_eq!(model.rows().len(), 2);

    // Filter to "Web" (index 2): rows() has 1 item, selected maps to Beta web.
    model.filter(2);
    assert_eq!(model.category_filter(), 2);
    assert_eq!(model.rows().len(), 1);
    assert_eq!(model.rows()[0].0, "Beta web");
    assert_eq!(model.selected(), Some(0));
    assert_eq!(model.category(), "Web");
    let (title, _, _) = model.detail("site");
    assert_eq!(title, "Beta web");

    // Removing the only template in "Web" falls back to "All".
    model.remove(0).unwrap();
    assert_eq!(model.category_filter(), 0);
    assert_eq!(model.rows().len(), 1);
    assert_eq!(model.rows()[0].0, "Alpha cli");
}

#[test]
fn is_git_source_matches_git_schemes_only() {
    assert!(installed_templates::is_git_source("https://github.com/a/b"));
    assert!(installed_templates::is_git_source(
        "http://example.com/a.git"
    ));
    assert!(installed_templates::is_git_source("git@github.com:a/b.git"));
    assert!(installed_templates::is_git_source("ssh://git@host/repo"));
    assert!(installed_templates::is_git_source("file:///tmp/repo"));
    assert!(!installed_templates::is_git_source("C:\\templates\\foo"));
    assert!(!installed_templates::is_git_source("/home/user/templates"));
}

/// Built-in mode lists the built-in categories with the counts of
/// `TEMPLATES`; a click moves the built-in filter, and the same click
/// again changes nothing.
#[test]
fn the_category_column_in_built_in_mode() {
    let (names, counts, at) = category_column(None, 3, 2);
    assert_eq!(names.len(), crate::project_template::CATEGORY_NAMES.len());
    assert_eq!(counts, crate::project_template::category_counts(3));
    assert_eq!(at, 2);
    let mut filter = 2;
    assert!(pick_category(None, &mut filter, 4));
    assert_eq!(filter, 4);
    assert!(!pick_category(None, &mut filter, 4));
}

#[test]
fn gallery_refresh_and_install_selects_template() {
    use std::process::Command;
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("skipping gallery_refresh_and_install_selects_template: git not on PATH");
        return;
    }

    let guard = TempGuard::new("custom-tpl-gallery");
    let store = guard.path().join("store");
    let cache = guard.path().join("cache");
    let repo = guard.path().join("repo");

    write_template(
        &repo.join("templates/console-hello"),
        "[crawrad]\ncategory = \"Console\"\ndescription = \"Hello\"\n",
        &[("src/main.rs", "fn main() {}\n")],
    );
    std::fs::write(
        repo.join("index.toml"),
        "version = 1\n\n[[template]]\nid = \"console-hello\"\nname = \"Console hello\"\ncategory = \"Console\"\ndescription = \"Hello\"\npath = \"templates/console-hello\"\n",
    )
    .unwrap();

    assert!(
        Command::new("git")
            .arg("init")
            .current_dir(&repo)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(
        Command::new("git")
            .args(["add", "."])
            .current_dir(&repo)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(
        Command::new("git")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-m",
                "init",
            ])
            .current_dir(&repo)
            .output()
            .unwrap()
            .status
            .success()
    );

    let url_s = repo.to_string_lossy().replace('\\', "/");
    let url = if url_s.starts_with('/') {
        format!("file://{url_s}")
    } else {
        format!("file:///{url_s}")
    };

    let mut model = CustomTemplates::open_with(store.clone(), Some(cache.clone()), url.clone());
    assert!(model.gallery_rows().is_empty());

    model.refresh_gallery().unwrap();
    assert_eq!(model.refusal(), None);
    assert_eq!(
        model.gallery_rows(),
        vec![(
            "Console hello".to_string(),
            "Console".to_string(),
            "Hello".to_string(),
            false
        )]
    );

    // Re-opening reads from cache without network.
    let mut reopened = CustomTemplates::open_with(store, Some(cache), url);
    assert_eq!(reopened.gallery_rows().len(), 1);
    assert!(!reopened.gallery_rows()[0].3);

    reopened.install_from_gallery(0).unwrap();
    assert_eq!(reopened.rows().len(), 1);
    assert_eq!(reopened.selected(), Some(0));
    let (_, _, _, gallery_rows, refusal, detail) = reopened.parts("demo");
    assert_eq!(refusal, None);
    assert!(gallery_rows[0].3);
    assert_eq!(detail.0, "Console hello");
    assert_eq!(detail.1, "Console");
    assert_eq!(detail.2, "Hello");
    assert!(detail.3.contains("demo/"), "{}", detail.3);
}
