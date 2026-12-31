//! The files of a new project, from the template chosen in **New Project…**
//! (gui, console, library, wasm, mobile, multi-window, IDE extension,
//! custom). Pure: no window — the dialog in the shell asks, this writes.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::platforms::PlatformFamily;
use crate::workspace::ProjectType;
use crawrad_note::note;

/// Built-in template categories in the New Project dialog.
#[note("project-template-templatecategory")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateCategory {
    Desktop,
    Console,
    WebAssembly,
    Mobile,
    Games,
    Library,
    Embedded,
    Examples,
    More,
}

impl TemplateCategory {
    /// All built-in categories in dialog row order (rows `1..=9`).
    #[note("project-template-templatecategory-all")]
    pub const ALL: [TemplateCategory; 9] = [
        Self::Desktop,
        Self::Console,
        Self::WebAssembly,
        Self::Mobile,
        Self::Games,
        Self::Library,
        Self::Embedded,
        Self::Examples,
        Self::More,
    ];

    /// Returns the 1-based row index in `CATEGORY_NAMES` (Favorites is row `0`).
    #[note("project-template-templatecategory-row")]
    pub fn row(self) -> usize {
        match self {
            Self::Desktop => 1,
            Self::Console => 2,
            Self::WebAssembly => 3,
            Self::Mobile => 4,
            Self::Games => 5,
            Self::Library => 6,
            Self::Embedded => 7,
            Self::Examples => 8,
            Self::More => 9,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TemplateDef {
    pub id: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub icon: &'static str,
    pub categories: &'static [TemplateCategory],
    pub base_type: ProjectType,
    pub platforms_badge: &'static str,
    pub platforms_detail: &'static str,
    pub description: &'static str,
    pub supports_framework: bool,
    pub tree_format: &'static str,
    /// A desktop window app: it starts with the crab as its icon (`icon.ico`
    /// in the `.exe` via `build.rs` + `app.rc`, `icon.png` for the window).
    pub app_icon: bool,
    /// **The platform families this template's code is written for** (#182).
    ///
    /// The badge above is a picture for the dialog; this is the list the
    /// project is built from and the one written into its `Cargo.toml`, so
    /// the IDE still knows after a restart. More than one family here is
    /// what makes Run and Build ask which one.
    pub families: &'static [PlatformFamily],
    pub options: &'static [crate::template_options::TemplateOption],
}

/// The New Project dialog's built-in categories, Favorites first, then
/// `TemplateCategory::ALL` in order.
pub const CATEGORY_NAMES: [&str; 10] = [
    "⭐  Favorites",
    "💻  Desktop",
    ">_  Console",
    "🌐  WebAssembly",
    "📱  Mobile",
    "🎮  Games",
    "📦  Library",
    "⚙  Embedded",
    "📖  Examples",
    "•••  More Templates",
];

pub const TEMPLATES: &[TemplateDef] = &[
    TemplateDef {
        id: "gui_app",
        name: "GUI Application",
        subtitle: "A desktop application with a window, built with Makepad and Rust.",
        icon: "💻",
        categories: &[TemplateCategory::Desktop],
        base_type: ProjectType::Gui,
        platforms_badge: "⊞ 🐧 🍎",
        platforms_detail: "⊞ Windows    🐧 Linux    🍎 macOS",
        description: "Creates a new Rust application with a graphical user interface using the Makepad framework. It starts with a blank form, open in the Designer, and the code generated from it.",
        supports_framework: true,
        tree_format: "{name}/\n├── app.rc\n├── build.rs\n├── Cargo.toml\n├── icon.ico\n├── icon.png\n└── src/\n    ├── form_main.designer.rs\n    ├── form_main.crawform\n    ├── form_main.rs\n    └── main.rs",
        app_icon: true,
        families: &[PlatformFamily::Desktop],
        options: &[],
    },
    TemplateDef {
        id: "console_app",
        name: "Console Application",
        subtitle: "A command-line application. No UI, fast and lightweight.",
        icon: ">_",
        categories: &[TemplateCategory::Console],
        base_type: ProjectType::Console,
        platforms_badge: "⊞ 🐧 🍎",
        platforms_detail: "⊞ Windows    🐧 Linux    🍎 macOS",
        description: "Creates a lightweight Rust command-line tool with clean argument parsing, error handling, and terminal output. No UI dependencies or GPU overhead.",
        supports_framework: false,
        tree_format: "{name}/\n├── Cargo.toml\n└── src/\n    └── main.rs",
        app_icon: false,
        families: &[PlatformFamily::Desktop],
        options: &[],
    },
    TemplateDef {
        id: "library_crate",
        name: "Library Crate",
        subtitle: "A reusable library crate to share code with other projects.",
        icon: "📦",
        categories: &[TemplateCategory::Library],
        base_type: ProjectType::Library,
        platforms_badge: "⊞ 🐧 🍎",
        platforms_detail: "⊞ Windows    🐧 Linux    🍎 macOS",
        description: "Creates a reusable Rust crate structured for sharing components, models, and business logic across projects. Includes crawrad.toml manifest and unit tests.",
        supports_framework: false,
        tree_format: "{name}/\n├── Cargo.toml\n├── crawrad.toml\n└── src/\n    └── lib.rs",
        app_icon: false,
        families: &[PlatformFamily::Desktop],
        options: &[],
    },
    TemplateDef {
        id: "wasm_app",
        name: "Web App (WASM)",
        subtitle: "A web application compiled to WebAssembly, running in the browser.",
        icon: "🌐",
        categories: &[TemplateCategory::WebAssembly],
        base_type: ProjectType::Gui,
        platforms_badge: "WA 🌐",
        platforms_detail: "🌐 WebAssembly (Browser)    ⊞ 🐧 🍎",
        description: "Compiles directly to WebAssembly and runs in any modern browser via Makepad WebGL/WebGPU backend. Zero client installation required.",
        supports_framework: true,
        tree_format: "{name}/\n├── Cargo.toml\n└── src/\n    ├── form_main.designer.rs\n    ├── form_main.crawform\n    ├── form_main.rs\n    └── main.rs",
        app_icon: false,
        families: &[PlatformFamily::Web],
        options: &[],
    },
    TemplateDef {
        id: "multi_platform_app",
        name: "Cross-platform App",
        subtitle: "One codebase; desktop or WebAssembly, chosen when you build.",
        icon: "🧩",
        categories: &[TemplateCategory::Desktop, TemplateCategory::WebAssembly],
        base_type: ProjectType::Gui,
        platforms_badge: "⊞ 🐧 🍎 🌐",
        platforms_detail: "⊞ Windows    🐧 Linux    🍎 macOS    🌐 WebAssembly",
        description: "One project and one codebase that builds either as a desktop window or as WebAssembly in the browser. Run and Build ask which one, and remember the answer.",
        supports_framework: true,
        tree_format: "{name}/\n├── app.rc\n├── build.rs\n├── Cargo.toml\n├── icon.ico\n├── icon.png\n└── src/\n    ├── form_main.designer.rs\n    ├── form_main.crawform\n    ├── form_main.rs\n    └── main.rs",
        app_icon: true,
        families: &[PlatformFamily::Desktop, PlatformFamily::Web],
        options: &[],
    },
    TemplateDef {
        id: "mobile_app",
        name: "Mobile App",
        subtitle: "A mobile application for Android and iOS using Makepad.",
        icon: "📱",
        categories: &[TemplateCategory::Mobile],
        base_type: ProjectType::Gui,
        platforms_badge: "🤖 🍎",
        platforms_detail: "🤖 Android    🍎 iOS",
        description: "Cross-platform mobile application targeting Android and iOS with native touch gestures, responsive layout, and mobile window management.",
        supports_framework: true,
        tree_format: "{name}/\n├── Cargo.toml\n└── src/\n    ├── form_main.designer.rs\n    ├── form_main.crawform\n    ├── form_main.rs\n    ├── lib.rs\n    └── main.rs",
        app_icon: false,
        families: &[PlatformFamily::Mobile, PlatformFamily::Desktop],
        options: &[],
    },
    TemplateDef {
        id: "multiwindow_app",
        name: "Multi-window Desktop",
        subtitle: "A desktop app with multiple windows and advanced window management.",
        icon: "🖥",
        categories: &[TemplateCategory::Desktop],
        base_type: ProjectType::Gui,
        platforms_badge: "⊞ 🐧 🍎",
        platforms_detail: "⊞ Windows    🐧 Linux    🍎 macOS",
        description: "Advanced desktop application with support for multiple native OS windows, dockable viewports, RAD forms, and custom window chrome.",
        supports_framework: true,
        tree_format: "{name}/\n├── app.rc\n├── build.rs\n├── Cargo.toml\n├── forms/\n│   └── main.crawform\n├── icon.ico\n├── icon.png\n└── src/\n    ├── app.rs\n    └── main.rs",
        app_icon: true,
        families: &[PlatformFamily::Desktop],
        options: &[],
    },
    TemplateDef {
        id: "package_plugin",
        name: "Package / Plugin",
        subtitle: "A package, plugin or add-on for CrawRAD or other applications.",
        icon: "🧩",
        categories: &[TemplateCategory::Library],
        base_type: ProjectType::Library,
        platforms_badge: "⊞ 🐧 🍎",
        platforms_detail: "⊞ Windows    🐧 Linux    🍎 macOS",
        description: "Extends CrawRAD IDE with custom component palettes, visual inspectors, code generator backends, and tooling integrations.",
        supports_framework: false,
        tree_format: "{name}/\n├── Cargo.toml\n├── plugin.toml\n└── src/\n    └── lib.rs",
        app_icon: false,
        families: &[PlatformFamily::Desktop],
        options: &[],
    },
    TemplateDef {
        id: "custom_template",
        name: "Custom Template",
        subtitle: "Start from a custom template or example.",
        icon: "📄",
        categories: &[TemplateCategory::More],
        base_type: ProjectType::Gui,
        platforms_badge: "⚙",
        platforms_detail: "⊞ Windows    🐧 Linux    🍎 macOS    🌐 WASM",
        description: "Start from an empty or custom template scaffold with flexible Cargo configuration and customizable project directory layout.",
        supports_framework: true,
        tree_format: "{name}/\n├── app.rc\n├── build.rs\n├── Cargo.toml\n├── icon.ico\n├── icon.png\n└── src/\n    ├── app.rs\n    └── main.rs",
        app_icon: true,
        families: &[PlatformFamily::Desktop],
        options: &[],
    },
    TemplateDef {
        id: "game_app",
        name: "Game",
        subtitle: "A 2D game of scenes and entities, drawn by Makepad.",
        icon: "🎮",
        categories: &[TemplateCategory::Games],
        base_type: ProjectType::Gui,
        platforms_badge: "⊞ 🐧 🍎 🌐",
        platforms_detail: "⊞ Windows    🐧 Linux    🍎 macOS    🌐 WebAssembly",
        description: "Starts a game as a flow of scenes: Title, Playing and Game Over. Each scene holds entities drawn by Makepad; the keys and the game rules are Rust you write in one file per scene.",
        supports_framework: false,
        tree_format: "{name}/\n├── app.rc\n├── build.rs\n├── Cargo.toml\n├── icon.ico\n├── icon.png\n├── {name}.crawflow\n└── src/\n    ├── game/\n    │   ├── flow.rs\n    │   ├── mod.rs\n    │   ├── playing.rs\n    │   └── state.rs\n    └── main.rs",
        app_icon: true,
        families: &[PlatformFamily::Desktop, PlatformFamily::Web],
        options: &[],
    },
    TemplateDef {
        id: "game_pong",
        name: "Pong",
        subtitle: "Two paddles and a ball, built from the choices you make.",
        icon: "🏓",
        categories: &[TemplateCategory::Games],
        base_type: ProjectType::Gui,
        platforms_badge: "⊞ 🐧 🍎 🌐",
        platforms_detail: "⊞ Windows    🐧 Linux    🍎 macOS    🌐 WebAssembly",
        description: "A complete Pong to read and change: Title, Playing and Game Over scenes. Each choice explains the idea behind it — keys read every frame, collisions, the state you own and the condition that ends the match.",
        supports_framework: false,
        tree_format: "{name}/\n├── app.rc\n├── build.rs\n├── Cargo.toml\n├── icon.ico\n├── icon.png\n├── {name}.crawflow\n└── src/\n    ├── game/\n    │   ├── flow.rs\n    │   ├── game_over.rs\n    │   ├── mod.rs\n    │   ├── playing.rs\n    │   └── state.rs\n    └── main.rs",
        app_icon: true,
        families: &[PlatformFamily::Desktop, PlatformFamily::Web],
        options: crate::pong_template::PONG_OPTIONS,
    },
    TemplateDef {
        id: "game_racer",
        name: "Road Racer",
        subtitle: "A road in perspective, traffic and a clock, built from your choices.",
        icon: "🏎",
        categories: &[TemplateCategory::Games],
        base_type: ProjectType::Gui,
        platforms_badge: "⊞ 🐧 🍎 🌐",
        platforms_detail: "⊞ Windows    🐧 Linux    🍎 macOS    🌐 WebAssembly",
        description: "A road racer to read and change: the road is drawn every frame from a few numbers (curve, distance, camera), the traffic is a list you update, and every checkpoint buys time and opens a new region: dusk, ice, desert and night. Each choice explains the idea behind it.",
        supports_framework: false,
        tree_format: "{name}/\n├── app.rc\n├── build.rs\n├── Cargo.toml\n├── icon.ico\n├── icon.png\n├── {name}.crawflow\n└── src/\n    ├── game/\n    │   ├── driving.rs\n    │   ├── finish.rs\n    │   ├── flow.rs\n    │   ├── mod.rs\n    │   └── state.rs\n    └── main.rs",
        app_icon: true,
        families: &[PlatformFamily::Desktop, PlatformFamily::Web],
        options: crate::racer_template::RACER_OPTIONS,
    },
    TemplateDef {
        id: "blockchain",
        name: "Blockchain",
        subtitle: "A small working chain, with a screen that shows its rules.",
        icon: "⛓",
        categories: &[TemplateCategory::Examples],
        base_type: ProjectType::Gui,
        platforms_badge: "⊞ 🐧 🍎",
        platforms_detail: "⊞ Windows    🐧 Linux    🍎 macOS",
        description: "A blockchain to learn from, small enough to read in one sitting: wallets that sign, transfers, blocks tied by their fingerprints and the work that finds them. On its screen you mine, pay, and then cheat, to see how the chain finds out. It has no network, and nothing in it is money.",
        supports_framework: false,
        tree_format: "{name}/\n├── app.rc\n├── build.rs\n├── Cargo.toml\n├── icon.ico\n├── icon.png\n└── src/\n    ├── form_main/\n    │   ├── chain/\n    │   │   ├── block.rs\n    │   │   ├── hash.rs\n    │   │   ├── ledger.rs\n    │   │   ├── mod.rs\n    │   │   └── wallet.rs\n    │   ├── lab.rs\n    │   └── view.rs\n    ├── form_main.crawform\n    ├── form_main.designer.rs\n    ├── form_main.rs\n    ├── main.rs\n    └── test/\n        ├── chain/\n        │   └── test.rs\n        └── lab/\n            └── test.rs",
        app_icon: true,
        families: &[PlatformFamily::Desktop],
        options: crate::blockchain_template::BLOCKCHAIN_OPTIONS,
    },
    TemplateDef {
        id: "cuda",
        name: "GPU with CUDA",
        subtitle: "The same picture, by the processor and by the graphics card.",
        icon: "⚡",
        categories: &[TemplateCategory::Examples],
        base_type: ProjectType::Gui,
        platforms_badge: "⊞ 🐧",
        platforms_detail: "⊞ Windows    🐧 Linux",
        description: "A program that uses an NVIDIA card: it draws the Mandelbrot figure with all the cores of the processor and with the card, compares the two point by point, and shows the time each one took. You write the part of the card in a short kernel.cu. With the CUDA Toolkit your changes are translated when the program runs; with only the driver, the translation that comes with it runs; with no card, the processor does it all.",
        supports_framework: false,
        tree_format: "{name}/\n├── app.rc\n├── build.rs\n├── Cargo.toml\n├── icon.ico\n├── icon.png\n└── src/\n    ├── form_main/\n    │   ├── compute/\n    │   │   ├── card.rs\n    │   │   ├── kernel.cu\n    │   │   ├── kernel.ptx\n    │   │   ├── mod.rs\n    │   │   └── processor.rs\n    │   ├── lab.rs\n    │   └── view.rs\n    ├── form_main.crawform\n    ├── form_main.designer.rs\n    ├── form_main.rs\n    ├── main.rs\n    └── test/\n        ├── compute/\n        │   └── test.rs\n        └── lab/\n            └── test.rs",
        app_icon: true,
        families: &[PlatformFamily::Desktop],
        options: &[],
    },
];

/// What the New Project dialog says in place of the framework list.
///
/// A template without a framework choice either has no window at all
/// (console, library) or draws its window with Makepad only (the game).
#[note("project-template-no-framework-note")]
pub fn no_framework_note(def: &TemplateDef) -> &'static str {
    match def.base_type {
        ProjectType::Gui => "Makepad only: this template draws its window with Makepad.",
        _ => "No UI framework: this template has no window.",
    }
}

/// Returns the index in [`TEMPLATES`] for `id`, if present.
#[note("project-template-template-index")]
pub fn template_index(id: &str) -> Option<usize> {
    TEMPLATES.iter().position(|t| t.id == id)
}

#[note("project-template-projecttemplateoptions")]
#[derive(Debug, Clone, Default)]
pub struct ProjectTemplateOptions {
    pub framework: crawrad_codegen::AlvoGerador,
    pub use_binding: bool,
    pub extra_dependencies: Vec<crawrad_codegen::dependencias::Dependencia>,
    pub answers: crate::template_options::Answers,
}

#[note("project-template-create-project-template")]
pub fn create_project_template(
    folder: &std::path::Path,
    name: &str,
    template_id: &str,
    git_init: bool,
    framework: crawrad_codegen::AlvoGerador,
) -> Result<PathBuf, String> {
    create_answering(folder, name, template_id, git_init, framework, None)
}

/// Creates a project from `template_id` after parsing optional JSON `options`.
///
/// # Errors
///
/// Returns an error if `options` is not a string map, if any option id or value
/// is invalid for the template, or if writing the project fails.
#[note("project-template-create-answering")]
pub fn create_answering(
    folder: &std::path::Path,
    name: &str,
    template_id: &str,
    git_init: bool,
    framework: crawrad_codegen::AlvoGerador,
    options: Option<&serde_json::Value>,
) -> Result<PathBuf, String> {
    let answers = crate::template_options::answers_from_json(options)?;
    create_project_template_with_options(
        folder,
        name,
        template_id,
        git_init,
        ProjectTemplateOptions {
            framework,
            answers,
            ..Default::default()
        },
    )
}

#[note("project-template-create-project-template-with-options")]
pub fn create_project_template_with_options(
    folder: &std::path::Path,
    name: &str,
    template_id: &str,
    git_init: bool,
    options: ProjectTemplateOptions,
) -> Result<PathBuf, String> {
    let template_options = template_index(template_id)
        .map(|idx| TEMPLATES[idx].options)
        .unwrap_or(&[]);
    let resolved_answers =
        crate::template_options::resolve_answers(template_options, &options.answers)?;
    let mut options = options;
    options.answers = resolved_answers;

    // `<folder>/<name>/` is a Cargo workspace (its `Cargo.toml` first), and
    // the project goes inside it, in `<folder>/<name>/<name>/` — one `target/` and one
    // `Cargo.lock` for every project added later.
    let workspace_root = folder.join(name);
    if let Some(refusal) = crate::workspace::workspace_root_refusal(folder, name) {
        return Err(refusal);
    }
    refuse_a_platform_the_framework_cannot_reach(template_id, &options)?;
    refuse_old_toolchain(folder, template_id, &options)?;
    std::fs::create_dir_all(&workspace_root).map_err(|e| {
        format!(
            "Could not create directory '{}': {e}",
            workspace_root.display()
        )
    })?;
    let manifest = crate::workspace::workspace_manifest(name);
    crawrad_os::safe_file::write(workspace_root.join(crate::workspace::MANIFEST), manifest)
        .map_err(|e| format!("Failed to write the workspace's Cargo.toml: {e}"))?;
    merge_gitignore(&workspace_root, "/target\n")?;
    let root = workspace_root.join(name);
    write_package(&root, name, template_id, &options)?;

    // Never a repository inside another: the folder may sit deep in one (#368).
    if git_init && !crate::workspace::inside_git_repository(&workspace_root) {
        let _ = crawrad_os::process::no_console("git")
            .arg("init")
            .current_dir(&workspace_root)
            .output();
    }

    Ok(root)
}

/// Appends only missing lines from `template_content` to an existing `.gitignore`
/// while preserving existing content and order, and ending with a newline.
pub(crate) fn merge_gitignore(folder: &Path, template_content: &str) -> Result<(), String> {
    let path = folder.join(".gitignore");
    if !path.exists() {
        return write_file(folder, ".gitignore", template_content);
    }
    let mut existing =
        std::fs::read_to_string(&path).map_err(|e| format!("Failed to read .gitignore: {e}"))?;
    for line in template_content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || existing.lines().any(|l| l.trim() == trimmed) {
            continue;
        }
        if !existing.is_empty() && !existing.ends_with('\n') {
            existing.push('\n');
        }
        existing.push_str(line);
        existing.push('\n');
    }
    if !existing.is_empty() && !existing.ends_with('\n') {
        existing.push('\n');
    }
    write_file(folder, ".gitignore", existing)
}

/// **The platform families a template produces**, by its id.
///
/// `TEMPLATES` is the one list; a template this IDE does not know produces a
/// desktop project, which is what every fallback branch of the writer does.
#[note("project-template-families-of-template")]
pub fn families_of_template(template_id: &str) -> &'static [PlatformFamily] {
    TEMPLATES
        .iter()
        .find(|t| t.id == template_id)
        .map_or(&[PlatformFamily::Desktop], |t| t.families)
}

#[note("project-template-template-floor")]
fn template_floor(template_id: &str, options: &ProjectTemplateOptions) -> (u32, u32) {
    match template_id {
        "console_app" | "library_crate" | "package_plugin" => {
            crawrad_codegen::minimum_rustc(options.framework, false)
        }
        "wasm_app" | "mobile_app" | "multiwindow_app" => {
            crawrad_codegen::minimum_rustc(options.framework, true)
        }
        _ => crawrad_codegen::minimum_rustc(options.framework, true),
    }
}

/// Refuses a template the chosen framework cannot build for, naming which.
///
/// Three templates used to hardcode `AlvoGerador::Makepad` and ignore
/// `options.framework` entirely, so choosing **egui + WASM** quietly produced a
/// MAKEPAD project - the dialog offered a combination it did not honour, and
/// nothing said so. Handing the person another framework's project is worse than
/// refusing: they find out when the code does not look like what they asked for.
///
/// The decision is the framework card's own `web` and `mobile`, not a name
/// written here, so a framework added later is covered without touching this.
///
/// # Errors
///
/// A phrase naming the framework and the platform it cannot reach, for the
/// dialog to show.
#[note("project-template-refuse-a-platform-the-framework-cannot-reach")]
fn refuse_a_platform_the_framework_cannot_reach(
    template_id: &str,
    options: &ProjectTemplateOptions,
) -> Result<(), String> {
    let card = crate::frameworks::of(options.framework);
    let missing = match template_id {
        "wasm_app" | "multi_platform_app" if !card.web => "the browser",
        "mobile_app" if !card.mobile => "phones",
        _ => return Ok(()),
    };
    Err(format!(
        "{} cannot build for {missing}, so this template has nothing to produce. \
         Pick another framework, or another template.",
        card.name
    ))
}

#[note("project-template-refuse-old-toolchain")]
fn refuse_old_toolchain(
    at: &std::path::Path,
    template_id: &str,
    options: &ProjectTemplateOptions,
) -> Result<(), String> {
    // `cargo` honours a `rust-toolchain.toml` up the tree, so it is asked where the
    // project will live; a folder not created yet falls back to the temp dir.
    let dir = if at.is_dir() {
        at.to_path_buf()
    } else {
        std::env::temp_dir()
    };
    if let Ok(output) = crate::creation::cargo_with_output(&["--version".to_string()], &dir)
        && let Some(found) = crate::workspace::cargo_version(&output)
        && let Some(refusal) =
            crate::workspace::refusal_old_toolchain(found, template_floor(template_id, options))
    {
        return Err(refusal.phrase);
    }
    Ok(())
}

#[note("project-template-write-package")]
fn write_package(
    folder: &std::path::Path,
    name: &str,
    template_id: &str,
    options: &ProjectTemplateOptions,
) -> Result<(), String> {
    let src = folder.join("src");
    std::fs::create_dir_all(&src)
        .map_err(|e| format!("Could not create directory '{}: {e}'", src.display()))?;
    // The icon BEFORE the starter form: generating it reads `icon.png` (egui's window).
    let app_icon = TEMPLATES.iter().any(|t| t.id == template_id && t.app_icon);
    if app_icon {
        crate::project_options::apply_icon(folder, crate::project_options::IconSource::Default)?;
    }

    // Every path dependency relative to the member's own folder (see
    // `crawrad_codegen::dependencies::manifest_path`).
    let manifest = |target, with_form, uses_binding| {
        crawrad_codegen::dependencias::cargo_toml_at(
            folder,
            name,
            target,
            with_form,
            uses_binding,
            &options.extra_dependencies,
        )
    };
    let title = window_title(name);
    match template_id {
        "console_app" => {
            let toml = manifest(options.framework, false, false);
            write_file(folder, "Cargo.toml", toml)?;
            let main_rs = format!("fn main() {{\n    println!(\"Hello from {name}!\");\n}}\n");
            write_file(folder, "src/main.rs", main_rs)?;
        }
        "library_crate" => {
            let toml = manifest(options.framework, false, false);
            write_file(folder, "Cargo.toml", toml)?;
            let crawrad_toml =
                format!("[package]\nname = \"{name}\"\nkind = \"library\"\nversion = \"0.1.0\"\n");
            write_file(folder, "crawrad.toml", crawrad_toml)?;
            let header = format!(
                "//! {name}: a CrawRAD library.\n\n#![warn(missing_docs)]\n\n/// Adds two numbers.\n"
            );
            let body = concat!(
                "pub fn add(left: u64, right: u64) -> u64 {\n    left + right\n}\n\n",
                "#[cfg(test)]\nmod tests {\n    use super::*;\n\n",
                "    #[",
                "test]\n",
                "    fn it_works() {\n        assert_eq!(add(2, 2), 4);\n    }\n}\n"
            );
            write_file(folder, "src/lib.rs", format!("{header}{body}"))?;
        }
        "package_plugin" => {
            let toml = manifest(options.framework, false, false);
            write_file(folder, "Cargo.toml", toml)?;
            let plugin_toml = format!(
                "[plugin]\nname = \"{name}\"\nversion = \"0.1.0\"\nauthor = \"CrawRAD Developer\"\n"
            );
            write_file(folder, "plugin.toml", plugin_toml)?;
            let lib_rs = format!(
                "//! {name}: a CrawRAD plugin.\n\n#![warn(missing_docs)]\n\n/// Called by the IDE when the plugin loads.\npub fn plugin_init() -> &'static str {{\n    \"{name} plugin initialized\"\n}}\n"
            );
            write_file(folder, "src/lib.rs", lib_rs)?;
        }
        "wasm_app" => {
            let mut toml = manifest(options.framework, true, options.use_binding);
            // The list, not the old single word: one shape for every project,
            // so a reader never has to care which template wrote it. What is
            // already on disk saying `platform = "web"` still reads (#182).
            toml.push_str(&crate::platforms::manifest_block(families_of_template(
                template_id,
            )));
            write_file(folder, "Cargo.toml", toml)?;
            let main_rs =
                crawrad_codegen::scaffold::scaffold_main_rs(options.framework, name, template_id);
            write_file(folder, "src/main.rs", main_rs)?;
            // A form, like the desktop app: the generated main shows it in the browser.
            write_starter_form(folder, options.framework, &title)?;
        }
        "multi_platform_app" => {
            // A desktop app in every respect -- a form, a window, the crab in
            // the .exe -- that ALSO says it builds for the browser. The code is
            // the same code: measured on 07/12/2026, a generated Makepad project
            // builds for `wasm32-unknown-unknown` unchanged, once the Windows
            // resource stops leaking into non-Windows builds (the
            // `CARGO_CFG_TARGET_OS` guard in `APP_BUILD_RS`).
            let mut toml = manifest(options.framework, true, options.use_binding);
            toml.push_str(&crate::platforms::manifest_block(families_of_template(
                template_id,
            )));
            write_file(folder, "Cargo.toml", toml)?;
            let main_rs =
                crawrad_codegen::scaffold::scaffold_main_rs(options.framework, name, template_id);
            write_file(folder, "src/main.rs", main_rs)?;
            write_starter_form(folder, options.framework, &title)?;
        }
        "mobile_app" => {
            let mut toml = manifest(options.framework, true, options.use_binding);
            toml.push_str(&crate::platforms::manifest_block(families_of_template(
                template_id,
            )));
            write_file(folder, "Cargo.toml", toml)?;
            write_starter_form_sized(folder, options.framework, Some((390.0, 844.0)), &title)?;
        }
        "multiwindow_app" => {
            let toml = manifest(options.framework, true, options.use_binding);
            write_file(folder, "Cargo.toml", toml)?;
            let forms_dir = folder.join("forms");
            let _ = std::fs::create_dir_all(&forms_dir);
            let _ = crawrad_os::safe_file::write(
                forms_dir.join("main.crawform"),
                "{\n  \"name\": \"main\",\n  \"components\": []\n}\n",
            );
            let main_rs =
                crawrad_codegen::scaffold::scaffold_main_rs(options.framework, name, template_id);
            write_file(folder, "src/main.rs", main_rs)?;
            if let Some(app_rs) =
                crawrad_codegen::scaffold::scaffold_app_rs(options.framework, name, template_id)
            {
                write_file(folder, "src/app.rs", app_rs)?;
            }
        }
        "game_app" => {
            write_game_template(folder, name, &manifest)?;
        }
        "game_pong" => {
            crate::pong_template::pong_game(&options.answers).write(folder, name, &manifest)?;
        }
        "game_racer" => {
            crate::racer_template::racer_game(&options.answers).write(folder, name, &manifest)?;
        }
        "blockchain" => {
            crate::blockchain_template::blockchain(&options.answers).write(
                folder,
                name,
                template_id,
                &title,
            )?;
        }
        "cuda" => crate::cuda_template::cuda().write(folder, name, template_id, &title)?,
        _ => {
            // gui_app, custom_template, and any fallback
            let toml = manifest(options.framework, true, options.use_binding);
            write_file(folder, "Cargo.toml", toml)?;

            let main_rs =
                crawrad_codegen::scaffold::scaffold_main_rs(options.framework, name, template_id);
            write_file(folder, "src/main.rs", main_rs)?;
            if template_id == "gui_app" {
                write_starter_form(folder, options.framework, &title)?;
            } else if let Some(app_rs) =
                crawrad_codegen::scaffold::scaffold_app_rs(options.framework, name, template_id)
            {
                write_file(folder, "src/app.rs", app_rs)?;
            }
        }
    }

    if app_icon {
        write_app_icon(folder)?;
    }
    patch_group_platform(folder)?;
    // Before the first commit can take the paths. A failure leaves them, the
    // project builds here all the same, and Generate retries and reports it.
    let _ = crate::generator::pin_crates(folder);
    Ok(())
}

pub(crate) fn starter_game_flow() -> crawrad_game::Flow {
    use crawrad_game::{Entity, Flow, Key, Rect, Scene, Transition, Trigger, Visual};

    Flow {
        version: 1,
        start: "Title".into(),
        scenes: vec![
            Scene {
                name: "Title".into(),
                entities: vec![Entity {
                    name: "prompt".into(),
                    rect: Rect {
                        x: 240.0,
                        y: 280.0,
                        w: 320.0,
                        h: 40.0,
                    },
                    visual: Visual::Text {
                        text: "PRESS SPACE TO PLAY".into(),
                        size: 24.0,
                        color: "#ffffff".into(),
                    },
                    collides: false,
                }],
                ..Default::default()
            },
            Scene {
                name: "Playing".into(),
                entities: vec![
                    Entity {
                        name: "player".into(),
                        rect: Rect {
                            x: 380.0,
                            y: 280.0,
                            w: 40.0,
                            h: 40.0,
                        },
                        visual: Visual::Box {
                            color: "#4fc3f7".into(),
                        },
                        collides: false,
                    },
                    Entity {
                        name: "hint".into(),
                        rect: Rect {
                            x: 240.0,
                            y: 24.0,
                            w: 320.0,
                            h: 32.0,
                        },
                        visual: Visual::Text {
                            text: "ARROWS MOVE - ESC ENDS".into(),
                            size: 18.0,
                            color: "#a0b4d0".into(),
                        },
                        collides: false,
                    },
                ],
                on_enter: None,
                on_update: Some("playing_update".into()),
                ..Default::default()
            },
            Scene {
                name: "GameOver".into(),
                entities: vec![Entity {
                    name: "banner".into(),
                    rect: Rect {
                        x: 200.0,
                        y: 280.0,
                        w: 400.0,
                        h: 40.0,
                    },
                    visual: Visual::Text {
                        text: "GAME OVER - SPACE FOR TITLE".into(),
                        size: 24.0,
                        color: "#fc8181".into(),
                    },
                    collides: false,
                }],
                ..Default::default()
            },
        ],
        transitions: vec![
            Transition {
                from: "Title".into(),
                to: "Playing".into(),
                trigger: Trigger::Key(Key::Space),
            },
            Transition {
                from: "Playing".into(),
                to: "GameOver".into(),
                trigger: Trigger::Key(Key::Escape),
            },
            Transition {
                from: "GameOver".into(),
                to: "Title".into(),
                trigger: Trigger::Key(Key::Space),
            },
        ],
    }
}

fn starter_playing_rs() -> String {
    concat!(
        "use super::flow::*;\n",
        "use super::state::State;\n",
        "use crawrad_runtime_makepad::game::*;\n\n",
        "const PLAYER_SPEED: f64 = 300.0;\n\n",
        "pub fn playing_update(world: &mut World, _state: &mut State, ctx: &Ctx) {\n",
        "    let right = ctx.down(Key::Right) || ctx.down(Key::D);\n",
        "    let left = ctx.down(Key::Left) || ctx.down(Key::A);\n",
        "    let down = ctx.down(Key::Down) || ctx.down(Key::S);\n",
        "    let up = ctx.down(Key::Up) || ctx.down(Key::W);\n",
        "    let dx = (right as i32 - left as i32) as f64;\n",
        "    let dy = (down as i32 - up as i32) as f64;\n",
        "    let max_x = ctx.width - world.playing.player.w;\n",
        "    let max_y = ctx.height - world.playing.player.h;\n",
        "    world.playing.player.x =\n",
        "        (world.playing.player.x + dx * PLAYER_SPEED * ctx.dt).clamp(0.0, max_x);\n",
        "    world.playing.player.y =\n",
        "        (world.playing.player.y + dy * PLAYER_SPEED * ctx.dt).clamp(0.0, max_y);\n",
        "}\n\n",
        "// crawrad:handlers\n",
    )
    .to_string()
}

fn write_game_template(
    folder: &Path,
    name: &str,
    manifest: &dyn Fn(crawrad_codegen::AlvoGerador, bool, bool) -> String,
) -> Result<(), String> {
    let mut toml = manifest(crawrad_codegen::AlvoGerador::Makepad, true, false);
    toml.push_str(&crate::platforms::manifest_block(families_of_template(
        "game_app",
    )));
    write_file(folder, "Cargo.toml", toml)?;

    let flow = starter_game_flow();
    let flow_json = flow
        .to_json()
        .map_err(|e| format!("Failed to serialize starter .crawflow: {e}"))?;
    write_file(folder, &format!("{name}.crawflow"), flow_json)?;

    let mut files = crawrad_game::emit(&flow, &window_title(name))
        .map_err(|problems| problems[0].to_string())?;
    let playing_path = PathBuf::from("src/game/playing.rs");
    if let Some(playing_file) = files.iter_mut().find(|f| f.caminho == playing_path) {
        playing_file.conteudo = starter_playing_rs();
    }
    crawrad_codegen::escrever(folder, &files).map_err(|e| e.to_string())?;
    Ok(())
}

/// A Makepad member makes its group (the workspace root, one folder up) build
/// against the IDE's `makepad-platform`: the window then shows the app's icon. Once.
fn patch_group_platform(member: &Path) -> Result<(), String> {
    let uses_makepad = std::fs::read_to_string(member.join(crate::workspace::MANIFEST))
        .is_ok_and(|t| t.contains("makepad-widgets"));
    let Some(group_dir) = member.parent() else {
        return Ok(());
    };
    let root = group_dir.join(crate::workspace::MANIFEST);
    let Ok(mut group) = std::fs::read_to_string(&root) else {
        return Ok(());
    };
    let patch = crawrad_codegen::dependencias::patch_makepad_platform_at(group_dir);
    if !uses_makepad
        || patch.is_empty()
        || !group.contains("[workspace]")
        || group.contains("makepad-platform")
    {
        return Ok(());
    }
    group.push_str(&patch);
    crawrad_os::safe_file::write(&root, group)
        .map_err(|e| format!("cannot write the group's Cargo.toml: {e}"))
}

/// What the generated `build.rs` does: the icon into the `.exe` on Windows.
///
/// It reads `CARGO_CFG_TARGET_OS` instead of asking `cfg!(target_os = ..)`,
/// and that is not a style choice. Inside a build script `cfg` describes the
/// machine doing the BUILDING, so on Windows the old guard was always true.
/// Measured on 07/12/2026 (#182): building a generated project for
/// `wasm32-unknown-unknown` compiled `app.rc` anyway, and the link then died
/// with `rust-lld: error: unknown file type: app.lib`. The project could not
/// leave Windows, and nothing said why.
pub(crate) const APP_BUILD_RS: &str = r#"fn main() {
    // The app's icon in the .exe (Explorer, taskbar, Alt+Tab): resource 1 (CrawRAD).
    //
    // The TARGET, not the host: inside a build script the cfg macros describe
    // the machine compiling, so on Windows they would embed a Windows resource
    // into a WebAssembly or Linux build and the linker would refuse it.
    println!("cargo:rerun-if-changed=app.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let _ = embed_resource::compile("app.rc", embed_resource::NONE);
    }
}
"#;

/// What embeds the crab (already written as `icon.ico` + `icon.png`): `app.rc`, `build.rs`
/// and its `embed-resource` build dependency (the version the IDE itself uses).
fn write_app_icon(folder: &Path) -> Result<(), String> {
    write_file(folder, "build.rs", APP_BUILD_RS)?;
    let title = crate::project_options::read(folder).title;
    let version = crate::project_options::version_in(folder);
    write_file(
        folder,
        crate::project_options::APP_RC,
        crate::project_options::app_rc(&title, &version),
    )?;
    let manifest = folder.join(crate::workspace::MANIFEST);
    let mut toml =
        std::fs::read_to_string(&manifest).map_err(|e| format!("cannot read Cargo.toml: {e}"))?;
    toml.push_str("\n[build-dependencies]\nembed-resource = \"3.0\"\n");
    crawrad_os::safe_file::write(&manifest, toml)
        .map_err(|e| format!("cannot write Cargo.toml: {e}"))
}

#[note("project-template-write-starter-form")]
fn write_starter_form(
    member: &std::path::Path,
    framework: crawrad_codegen::AlvoGerador,
    title: &str,
) -> Result<(), String> {
    write_starter_form_sized(member, framework, None, title)
}

fn write_starter_form_sized(
    member: &std::path::Path,
    framework: crawrad_codegen::AlvoGerador,
    size: Option<(f32, f32)>,
    title: &str,
) -> Result<(), String> {
    let mut doc = crate::templates::Template::default_template()
        .document(&crawrad_registry::Registry::builtin())
        .ok_or("the blank form template is not in the catalogue")?;
    if let Some(root) = doc.node_mut(&doc.root.clone()) {
        if let Some((w, h)) = size {
            root.set_rect(crawrad_ir::Rect::new(0.0, 0.0, w, h));
        }
        root.set_text(title);
        if framework == crawrad_codegen::AlvoGerador::Makepad {
            let on = crawrad_ir::Value::Bool(true);
            root.props.insert("makepad.remember_window".into(), on);
        }
    }
    doc.save(member.join("src").join("form_main.crawform"))
        .map_err(|e| format!("Failed to write src/form_main.crawform: {e}"))?;
    crate::generator::generate_for_new_project_with(member, &doc, framework)
}

#[note("project-template-create-or-add")]
pub fn create_or_add(
    add_to: Option<&std::path::Path>,
    folder: &std::path::Path,
    name: &str,
    template_id: &str,
    git_init: bool,
    framework: crawrad_codegen::AlvoGerador,
) -> Result<PathBuf, String> {
    create_or_add_with_options(
        add_to,
        folder,
        name,
        template_id,
        git_init,
        ProjectTemplateOptions {
            framework,
            ..Default::default()
        },
    )
}

/// Creates a new workspace or adds a member project using `options`.
///
/// # Errors
///
/// Returns an error if validation fails, if the target folder is non-empty, or
/// if writing project files fails.
#[note("project-template-create-or-add-with-options")]
pub fn create_or_add_with_options(
    add_to: Option<&std::path::Path>,
    folder: &std::path::Path,
    name: &str,
    template_id: &str,
    git_init: bool,
    options: ProjectTemplateOptions,
) -> Result<PathBuf, String> {
    match add_to {
        Some(root) => add_project_with_options(root, name, template_id, &options),
        None => create_project_template_with_options(folder, name, template_id, git_init, options),
    }
}

#[note("project-template-add-project")]
pub fn add_project(
    root: &std::path::Path,
    name: &str,
    template_id: &str,
    framework: crawrad_codegen::AlvoGerador,
) -> Result<PathBuf, String> {
    let options = ProjectTemplateOptions {
        framework,
        ..Default::default()
    };
    add_project_with_options(root, name, template_id, &options)
}

fn add_project_with_options(
    root: &std::path::Path,
    name: &str,
    template_id: &str,
    options: &ProjectTemplateOptions,
) -> Result<PathBuf, String> {
    let folder = root.join(name);
    if std::fs::read_dir(&folder).is_ok_and(|mut d| d.next().is_some()) {
        return Err(format!(
            "The folder '{}' already exists and is not empty.",
            folder.display()
        ));
    }
    let template_options = template_index(template_id)
        .map(|idx| TEMPLATES[idx].options)
        .unwrap_or(&[]);
    let resolved_answers =
        crate::template_options::resolve_answers(template_options, &options.answers)?;
    let mut resolved_options = options.clone();
    resolved_options.answers = resolved_answers;
    refuse_old_toolchain(root, template_id, &resolved_options)?;
    write_package(&folder, name, template_id, &resolved_options)?;
    crate::workspace_edit::add_member(root, &folder)?;
    Ok(folder)
}

#[note("project-template-structure-preview")]
pub fn structure_preview(
    tpl: &TemplateDef,
    name: &str,
    add_to: Option<&std::path::Path>,
) -> String {
    let head = match add_to.and_then(|root| root.file_name()) {
        Some(ws) => format!(
            "{}/\n├── Cargo.toml   (members += \"{name}\")\n",
            ws.to_string_lossy()
        ),
        None => format!("{name}/\n├── Cargo.toml   (workspace)\n├── .gitignore\n"),
    };
    let project = tpl
        .tree_format
        .replace("{name}", name)
        .replace("{nome}", name);
    let nested: Vec<String> = project
        .lines()
        .enumerate()
        .map(|(i, line)| match i {
            0 => format!("└── {line}"),
            _ => format!("    {line}"),
        })
        .collect();
    head + &nested.join("\n")
}

/// Formats [`structure_preview`] and annotates the project's `Cargo.toml` with `fw_dep` when present.
pub fn structure_preview_with_framework(
    tpl: &TemplateDef,
    project_name: &str,
    add_to: Option<&Path>,
    fw_dep: Option<&str>,
) -> String {
    let mut tree = structure_preview(tpl, project_name, add_to);
    if let Some(dep) = fw_dep
        && let Some(at) = tree.rfind("Cargo.toml")
    {
        tree.insert_str(at + "Cargo.toml".len(), &format!("      {dep}"));
    }
    tree
}

/// Whether built-in template `def` at `idx` is listed: a search looks through
/// every category (#348), and without one the open category decides.
pub fn template_matches(
    idx: usize,
    def: &TemplateDef,
    category_filter: usize,
    favorites: &std::collections::HashSet<usize>,
    query: &str,
) -> bool {
    if !query.is_empty() {
        return [def.name, def.subtitle, def.description, def.platforms_badge]
            .iter()
            .any(|text| text.to_lowercase().contains(query));
    }
    if category_filter == 0 {
        favorites.contains(&idx)
    } else {
        template_in_category(category_filter, def)
    }
}

#[note("project-template-template-for-search")]
pub fn template_for_search(selected: usize, query: &str) -> Option<usize> {
    let query = query.trim().to_lowercase();
    let none = std::collections::HashSet::new();
    let listed = |i: usize| {
        TEMPLATES
            .get(i)
            .is_some_and(|def| template_matches(i, def, 0, &none, &query))
    };
    if query.is_empty() || listed(selected) {
        return Some(selected);
    }
    (0..TEMPLATES.len()).find(|&i| listed(i))
}

#[note("project-template-default-project-name")]
pub const DEFAULT_PROJECT_NAME: &str = "my_app";

#[note("project-template-name-or-default")]
pub fn name_or_default(typed: &str) -> String {
    match typed.trim() {
        "" => DEFAULT_PROJECT_NAME.to_string(),
        n => n.to_string(),
    }
}

/// Converts a project name into a human-readable window title for its starter form.
pub fn window_title(project_name: &str) -> String {
    let parts: Vec<String> = project_name
        .split(['-', '_', ' '])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => {
                    let mut titled = String::with_capacity(part.len());
                    titled.extend(first.to_uppercase());
                    titled.push_str(chars.as_str());
                    titled
                }
                None => String::new(),
            }
        })
        .collect();
    if parts.is_empty() {
        "Form1".to_string()
    } else {
        parts.join(" ")
    }
}

/// Returns whether built-in template `def` belongs to `category_row` (`1..=9`).
pub fn template_in_category(category_row: usize, def: &TemplateDef) -> bool {
    let Some(cat) = category_row
        .checked_sub(1)
        .and_then(|i| TemplateCategory::ALL.get(i))
    else {
        return false;
    };
    def.categories.contains(cat)
}

/// Counts built-in templates for each category row in the New Project dialog.
pub fn category_counts(favourites: usize) -> Vec<String> {
    std::iter::once(favourites.to_string())
        .chain((1..=TemplateCategory::ALL.len()).map(|cat| {
            TEMPLATES
                .iter()
                .filter(|def| template_in_category(cat, def))
                .count()
                .to_string()
        }))
        .collect()
}

#[note("project-template-write-file")]
pub(crate) fn write_file(
    folder: &Path,
    name: &str,
    content: impl AsRef<[u8]>,
) -> Result<(), String> {
    crawrad_os::safe_file::write(folder.join(name), content)
        .map_err(|e| format!("Failed to write {name}: {e}"))
}

/// Draft state for the New Project dialog.
#[derive(Debug, Clone)]
pub struct NewProjectDraft {
    /// 0: Favorites, 1: Desktop, 2: Console, 3: WebAssembly, 4: Mobile, 5: Games, 6: Library, 7: Embedded, 8: Examples, 9: More.
    pub categoria_filtro: usize,
    pub template_selecionado: usize,
    pub busca: String,
    pub framework: crawrad_codegen::AlvoGerador,
    pub nome: String,
    pub pasta: Option<PathBuf>,
    pub git_init: bool,
    pub favoritos: HashSet<usize>,
    pub opt_example: bool,
    pub opt_livereload: bool,
    pub opt_menu: bool,
    pub opt_tracing: bool,
    /// 0: Built-in Templates, 1: Custom Templates.
    pub fonte_templates: usize,
    /// Add Project: the workspace the new project joins; `None` = New Project.
    pub add_to: Option<PathBuf>,
    /// Why `pasta` cannot take a project, asked when `pasta` last changed.
    ///
    /// It lives here and not in `np_recusa` because that one is cleared by the
    /// next keystroke in the name field, and a letter of the name does not make
    /// a protected folder writable.
    pub folder_refusal: Option<String>,
    pub custom: Option<crate::custom_templates::CustomTemplates>,
    pub wizard: Option<crate::template_options::Wizard>,
    pub answers: crate::template_options::Answers,
}

/// Everything a built-in template's creation needs, taken off the dialog.
#[note("project-template-templatejob")]
#[derive(Debug, Clone)]
pub struct TemplateJob {
    pub add_to: Option<PathBuf>,
    pub folder: PathBuf,
    pub name: String,
    pub template_id: &'static str,
    pub git_init: bool,
    pub options: ProjectTemplateOptions,
}

/// Primary button decision for the New Project dialog.
#[note("project-template-primary")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Primary {
    Create,
    OpenWizard,
    Next,
}

impl NewProjectDraft {
    /// Asks again whether the chosen folder can take the project, after the
    /// name or the folder changed: an unwritable folder, or a workspace
    /// folder that already has files of its own (a fresh repository does not
    /// count), refuses before `Create` is pressed.
    pub fn refresh_folder_refusal(&mut self) {
        let name = name_or_default(&self.nome);
        let adding = self.add_to.is_some();
        self.folder_refusal =
            crate::workspace::new_project_folder_refusal(self.pasta.as_deref(), &name, adding);
    }

    /// Decides what the primary button does in the current dialog state.
    #[note("project-template-newprojectdraft-primary")]
    pub fn primary(&self) -> Primary {
        match &self.wizard {
            Some(w) if w.is_last() => Primary::Create,
            Some(_) => Primary::Next,
            None => {
                let has_options = self.fonte_templates == 0
                    && TEMPLATES
                        .get(self.template_selecionado)
                        .is_some_and(|t| !t.options.is_empty());
                if has_options {
                    Primary::OpenWizard
                } else {
                    Primary::Create
                }
            }
        }
    }

    /// Applies the primary button action to the draft and returns what it decided.
    #[note("project-template-newprojectdraft-press-primary")]
    pub fn press_primary(&mut self) -> Primary {
        let decision = self.primary();
        match decision {
            Primary::OpenWizard => {
                if let Some(def) = TEMPLATES.get(self.template_selecionado) {
                    self.wizard = Some(crate::template_options::Wizard::new(
                        def.options,
                        &self.answers,
                    ));
                }
            }
            Primary::Next => {
                if let Some(w) = self.wizard.as_mut() {
                    w.forward();
                }
            }
            Primary::Create => {}
        }
        decision
    }

    /// Moves back in the wizard, or closes it on step 0 while keeping answers.
    #[note("project-template-newprojectdraft-press-back")]
    pub fn press_back(&mut self) {
        if let Some(w) = self.wizard.as_mut()
            && !w.backward()
        {
            self.answers = w.answers().clone();
            self.wizard = None;
        }
    }

    /// Returns the primary button label override when options wizard applies.
    #[note("project-template-newprojectdraft-primary-label")]
    pub fn primary_label(&self) -> Option<String> {
        match self.primary() {
            Primary::OpenWizard | Primary::Next => Some("Next ›".to_string()),
            Primary::Create => self.wizard.as_ref().and_then(|_| {
                TEMPLATES
                    .get(self.template_selecionado)
                    .map(|def| format!("Create {} project", def.name))
            }),
        }
    }

    /// Returns the template option answers to use for project creation.
    #[note("project-template-newprojectdraft-creation-answers")]
    pub fn creation_answers(&self) -> crate::template_options::Answers {
        self.wizard
            .as_ref()
            .map_or_else(|| self.answers.clone(), |w| w.answers().clone())
    }

    /// The four GUI option flags: example, live-reload, menu, tracing.
    #[note("project-template-newprojectdraft-option-flags")]
    pub fn option_flags(&self) -> [bool; 4] {
        [
            self.opt_example,
            self.opt_livereload,
            self.opt_menu,
            self.opt_tracing,
        ]
    }

    /// The four GUI option flags, to set: example, live-reload, menu, tracing.
    #[note("project-template-newprojectdraft-option-flags-mut")]
    pub fn option_flags_mut(&mut self) -> [&mut bool; 4] {
        let Self {
            opt_example,
            opt_livereload,
            opt_menu,
            opt_tracing,
            ..
        } = self;
        [opt_example, opt_livereload, opt_menu, opt_tracing]
    }

    /// Goes to wizard step `step`; `true` when a wizard is open to take it.
    #[note("project-template-newprojectdraft-wizard-go")]
    pub fn wizard_go(&mut self, step: usize) -> bool {
        self.wizard.as_mut().map(|w| w.go(step)).is_some()
    }

    /// Picks choice `choice` of the current step; `true` when a wizard is open.
    #[note("project-template-newprojectdraft-wizard-choose")]
    pub fn wizard_choose(&mut self, choice: usize) -> bool {
        self.wizard.as_mut().map(|w| w.choose(choice)).is_some()
    }

    /// The creation of `template_id` as `name` in `folder`, with this draft's choices.
    #[note("project-template-newprojectdraft-template-job")]
    pub fn template_job(
        &self,
        template_id: &'static str,
        folder: &Path,
        name: &str,
    ) -> TemplateJob {
        TemplateJob {
            add_to: self.add_to.clone(),
            folder: folder.to_path_buf(),
            name: name.to_string(),
            template_id,
            git_init: self.git_init,
            options: self.creation_options(self.framework),
        }
    }

    /// The creation options: `framework` plus the answers given.
    #[note("project-template-newprojectdraft-creation-options")]
    pub fn creation_options(
        &self,
        framework: crawrad_codegen::AlvoGerador,
    ) -> ProjectTemplateOptions {
        let answers = self.creation_answers();
        ProjectTemplateOptions {
            framework,
            answers,
            ..Default::default()
        }
    }

    #[note("project-template-newprojectdraft-search-finds")]
    pub fn search_finds(&self) -> bool {
        self.fonte_templates == 1
            || self.wizard.is_some()
            || template_for_search(self.template_selecionado, &self.busca).is_some()
    }

    /// Selects template `index`, dropping any open wizard and saved answers.
    #[note("project-template-newprojectdraft-select-template")]
    pub fn select_template(&mut self, index: usize) {
        if self.template_selecionado != index {
            self.template_selecionado = index;
            self.wizard = None;
            self.answers.clear();
        }
    }
}

#[cfg(test)]
#[path = "test/project_template/test.rs"]
mod tests;
