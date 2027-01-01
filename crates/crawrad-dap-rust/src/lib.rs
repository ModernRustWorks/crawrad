//! The Rust [`ValuePresenter`] of CrawRAD (ADR 0048 §3.2).
//!
//! `lldb-dap` without Python shows a Rust value as its bare type name
//! (`alloc::string::String`) — but it still hands over the raw tree, `evaluate`
//! and `readMemory`. This crate rebuilds the value from those, in Rust, the way
//! `{:?}` prints it: `"Olá"`, `[10, 20, 30]`, `Some(7)`, `Circle { radius: 2.0 }`.
//!
//! **What it does not know, it does not guess**: [`ValuePresenter::present`]
//! returns `None` and the screen shows what the adapter sent. The shapes it
//! reads are the ones measured on 30/09/2026 (`-gnu`, DWARF); the `std`
//! internals it walks are listed in [`layout`] with their older spellings, so a
//! layout change in a new Rust shows raw instead of wrong.
#![forbid(unsafe_code)]

pub mod dwarf;
pub mod layout;
pub mod memory;
pub mod pdb;
mod render;
pub mod types;

use crawrad_dap::{ValuePresenter, ValueSource, Variable};
use crawrad_note::note;

#[note("max-depth")]
pub const MAX_DEPTH: usize = 3;

#[note("max-elements")]
pub const MAX_ELEMENTS: usize = 64;

#[note("max-string-bytes")]
pub const MAX_STRING_BYTES: usize = 4096;

#[note("load-layouts")]
pub fn load_layouts(program: &std::path::Path) -> Option<dwarf::TypeIndex> {
    dwarf::TypeIndex::load(program).or_else(|| pdb::load(&program.with_extension("pdb")))
}

/// How a program of the project starts under the debugger: in `cwd`, with a panic that
/// names the project's frames, and with macOS keeping its own log to itself.
///
/// # Examples
///
/// ```
/// let how = crawrad_dap_rust::launch("app.exe".into(), std::path::Path::new("work"));
/// assert_eq!(how.cwd.as_deref(), Some(std::path::Path::new("work")));
/// assert_eq!(how.extra["env"][0], "RUST_BACKTRACE=1");
/// ```
pub fn launch(program: std::path::PathBuf, cwd: &std::path::Path) -> crawrad_dap::LaunchConfig {
    let env = serde_json::json!(["RUST_BACKTRACE=1", "IDE_DISABLED_OS_ACTIVITY_DT_MODE=1"]);
    crawrad_dap::LaunchConfig {
        program,
        cwd: Some(cwd.to_path_buf()),
        extra: serde_json::Map::from_iter([("env".to_string(), env)]),
        ..Default::default()
    }
}

#[note("rustpresenter")]
#[derive(Debug, Default, Clone)]
pub struct RustPresenter {
    /// Whose types are read, by the first of its copies to need them.
    program: Option<std::path::PathBuf>,
    index: std::sync::Arc<std::sync::OnceLock<Option<dwarf::TypeIndex>>>,
}

impl RustPresenter {
    #[note("rustpresenter-new")]
    pub fn new() -> Self {
        Self::default()
    }

    #[note("rustpresenter-for-program")]
    pub fn for_program(program: &std::path::Path) -> Self {
        let made = Self {
            program: Some(program.to_path_buf()),
            ..Self::default()
        };
        // A big program takes seconds: only a value that needs the types waits.
        let ahead = made.clone();
        std::thread::spawn(move || ahead.has_layouts());
        made
    }

    pub fn has_layouts(&self) -> bool {
        self.layouts().is_some()
    }

    fn layouts(&self) -> Option<&dwarf::TypeIndex> {
        self.index
            .get_or_init(|| self.program.as_deref().and_then(load_layouts))
            .as_ref()
    }
}

impl ValuePresenter for RustPresenter {
    fn present(&self, variable: &Variable, source: &dyn ValueSource) -> Option<String> {
        let cx = render::Cx {
            src: source,
            index: self.layouts(),
        };
        render::present(variable, &cx, MAX_DEPTH)
    }
}

#[cfg(test)]
#[path = "test/memory.rs"]
mod memory_tests;
#[cfg(test)]
#[path = "test/presenter.rs"]
mod presenter_tests;
