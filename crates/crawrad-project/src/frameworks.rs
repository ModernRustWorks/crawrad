//! The UI frameworks a GUI project can be made with — **one list**.
//!
//! The New Project dialog draws one row per entry and the detail of the
//! selected one; adding a framework is an entry here, not a layout change.
//! Two side-by-side cards had room for two; Slint and others would each have
//! meant redrawing the dialog.

use crawrad_codegen::AlvoGerador;
use crawrad_note::note;

#[note("frameworks-availability")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    /// The generator writes it.
    Ready,
    /// Listed so the user sees where the product is going; not selectable.
    Planned,
}

#[note("frameworks-framework")]
#[derive(Debug, Clone, Copy)]
pub struct Framework {
    pub name: &'static str,
    /// The generator that writes it; `None` while it is only planned.
    pub target: Option<AlvoGerador>,
    pub summary: &'static str,
    pub platforms: &'static str,
    /// The crate the project's manifest gets.
    pub crate_dep: &'static str,
    pub availability: Availability,
    /// Whether a project of this framework can be built for the browser.
    ///
    /// The `platforms` line above is for a person to read; these two are for the
    /// code to decide with. They were added on 27/11/2026 because three templates
    /// hardcoded Makepad and silently ignored the framework the person chose.
    pub web: bool,
    /// Whether a project of this framework can be built for phones.
    pub mobile: bool,
}

#[note("frameworks-rows")]
pub const ROWS: usize = 6;

#[note("frameworks-catalogue")]
pub const CATALOGUE: &[Framework] = &[
    Framework {
        name: "Makepad",
        target: Some(AlvoGerador::Makepad),
        summary: "GPU-drawn, live-reload of the design, shaders and effects.",
        platforms: "⊞ Windows   🐧 Linux   🍎 macOS   🌐 Web   📱 Mobile",
        crate_dep: "makepad-widgets",
        availability: Availability::Ready,
        web: true,
        mobile: true,
    },
    Framework {
        name: "egui",
        target: Some(AlvoGerador::Egui),
        summary: "Immediate mode, small and quick to build.",
        platforms: "⊞ Windows   🐧 Linux   🍎 macOS   🌐 Web",
        crate_dep: "eframe",
        availability: Availability::Ready,
        web: true,
        // The card above never claimed phones, and the templates must not either.
        mobile: false,
    },
    Framework {
        name: "Slint",
        target: Some(AlvoGerador::Slint),
        summary: "Declarative markup, one description of the form, native look.",
        platforms: "⊞ Windows   🐧 Linux   🍎 macOS",
        crate_dep: "slint",
        availability: Availability::Ready,
        // Slint itself reaches the browser and phones. CrawRAD's SCAFFOLD does not
        // reach them for Slint: `scaffold_main_rs` falls through to `mod app;` and
        // `scaffold_app_rs` answers with makepad_widgets `live_design!` for
        // everything that is not egui. Claiming the browser here would hand someone
        // who picked Slint a MAKEPAD project - the exact defect closed on 28/11/2026
        // for egui + WASM. These two stay false until the scaffold speaks Slint, so
        // the dialog refuses those two templates by name instead of lying.
        web: false,
        mobile: false,
    },
];

#[note("frameworks-of")]
pub fn of(target: AlvoGerador) -> &'static Framework {
    CATALOGUE
        .iter()
        .find(|f| f.target == Some(target))
        .expect("every generator target is in the catalogue")
}

#[note("frameworks-badge")]
pub fn badge(f: &Framework) -> &'static str {
    match f.availability {
        Availability::Ready => "",
        Availability::Planned => "planned",
    }
}

#[note("frameworks-resolve-framework")]
pub fn resolve_framework(name: Option<&str>) -> Result<AlvoGerador, String> {
    let Some(name) = name.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(AlvoGerador::Makepad);
    };
    for f in CATALOGUE {
        if f.name.eq_ignore_ascii_case(name) {
            return f.target.ok_or_else(|| {
                format!("Framework '{name}' is planned and not yet available for generation")
            });
        }
    }
    let valid: Vec<_> = CATALOGUE
        .iter()
        .filter_map(|f| f.target.map(|_| f.name.to_ascii_lowercase()))
        .collect();
    Err(format!(
        "Unknown framework '{name}'. Valid frameworks: {}",
        valid.join(", ")
    ))
}

/// Display labels for the framework list in the New Project dialog.
pub fn list_names() -> Vec<String> {
    CATALOGUE
        .iter()
        .map(|f| match badge(f) {
            "" => f.name.to_string(),
            b => format!("{}  · {b}", f.name),
        })
        .collect()
}

/// Index of `target` in [`CATALOGUE`].
pub fn index_of(target: AlvoGerador) -> Option<usize> {
    CATALOGUE.iter().position(|f| f.target == Some(target))
}

#[cfg(test)]
#[path = "test/frameworks/test.rs"]
mod tests;
