//! **Which platform families a project is written for** (#182).
//!
//! Until now a project was one platform family by construction: the template
//! chose it at New Project and nothing in the project said so afterwards --
//! except for the Web App, which already wrote
//! `[package.metadata.crawrad] platform = "web"` into its `Cargo.toml` and is
//! the reason this module reads a manifest instead of guessing.
//!
//! The owner asked for a type that is **more than one** (06/12/2026): one
//! codebase, and at build time the choice of desktop or WebAssembly, the way
//! Flutter does it. So the marker becomes a LIST, and the question "which
//! platform?" has an answer that survives a restart, because it is written in
//! the project and not held in the session.
//!
//! ```text
//! [package.metadata.crawrad]
//! platforms = ["desktop", "web"]
//! ```

use std::path::Path;

use crawrad_note::note;

use crate::build_settings::TargetPlatform;

/// A family of platforms a project's code can be built for.
///
/// Not a target triple: `Desktop` is Windows, Linux and macOS together, which
/// is how the owner names it ("desktop using Linux, Windows and Mac") and how
/// the Run question has to read -- nobody picks `x86_64-pc-windows-msvc` from
/// a Run menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlatformFamily {
    /// Windows, Linux and macOS: a window on a desktop.
    Desktop,
    /// WebAssembly in a browser.
    Web,
    /// Android and iOS.
    Mobile,
}

impl PlatformFamily {
    #[note("platforms-platformfamily-all")]
    pub const ALL: &'static [Self] = &[Self::Desktop, Self::Web, Self::Mobile];

    /// The word written in the manifest. Stable: it is persisted data.
    #[note("platforms-platformfamily-key")]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Web => "web",
            Self::Mobile => "mobile",
        }
    }

    /// What the IDE calls it on screen.
    #[note("platforms-platformfamily-label")]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop",
            Self::Web => "WebAssembly",
            Self::Mobile => "Mobile",
        }
    }

    /// The manifest word back into a family. An unknown word is `None`, never
    /// a guess: a project written by a newer IDE must not be read as desktop.
    #[note("platforms-platformfamily-from-key")]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|f| f.key() == key)
    }

    /// The build targets this family covers.
    #[note("platforms-platformfamily-targets")]
    pub const fn targets(self) -> &'static [TargetPlatform] {
        match self {
            Self::Desktop => &[
                TargetPlatform::Win64,
                TargetPlatform::Win32,
                TargetPlatform::Linux64,
                TargetPlatform::MacIntel,
                TargetPlatform::MacSilicon,
            ],
            Self::Web => &[TargetPlatform::Wasm32],
            Self::Mobile => &[TargetPlatform::AndroidArm64, TargetPlatform::IosArm64],
        }
    }

    /// The family a build target belongs to.
    #[note("platforms-platformfamily-of-target")]
    pub fn of_target(target: TargetPlatform) -> Self {
        match target {
            TargetPlatform::AndroidArm64 | TargetPlatform::IosArm64 => Self::Mobile,
            TargetPlatform::Wasm32 => Self::Web,
            _ => Self::Desktop,
        }
    }
}

/// **The families the package at `member` declares.**
///
/// Read from its own `Cargo.toml`.
///
/// Three shapes are accepted, and the order matters:
///
/// 1. `platforms = ["desktop", "web"]` -- the list, what a multi-platform
///    project writes;
/// 2. `platform = "web"` -- the single word the Web App template has been
///    writing since before this issue. Projects created by 0.1.4 are on disk
///    with it, and they keep working;
/// 3. neither -- `[Desktop]`, which is what every other template produces.
///
/// A word this IDE does not know is dropped rather than guessed. If that
/// empties the list, the answer is `[Desktop]`: a project still has to open.
#[note("platforms-families-of-member")]
pub fn families_of_member(member: &Path) -> Vec<PlatformFamily> {
    let declared = std::fs::read_to_string(member.join("Cargo.toml"))
        .ok()
        .and_then(|text| text.parse::<toml::Table>().ok())
        .and_then(|table| {
            let crawrad = table
                .get("package")?
                .get("metadata")?
                .get("crawrad")?
                .clone();
            if let Some(list) = crawrad.get("platforms").and_then(|v| v.as_array()) {
                return Some(
                    list.iter()
                        .filter_map(|v| v.as_str())
                        .filter_map(PlatformFamily::from_key)
                        .collect::<Vec<_>>(),
                );
            }
            let one = crawrad.get("platform")?.as_str()?;
            Some(PlatformFamily::from_key(one).into_iter().collect())
        })
        .unwrap_or_default();

    let mut families = Vec::new();
    for family in declared {
        if !families.contains(&family) {
            families.push(family);
        }
    }
    if families.is_empty() {
        families.push(PlatformFamily::Desktop);
    }
    families
}

/// Whether the package at `member` is written for more than one family.
///
/// That is what makes Run and Build have to ask which one.
#[note("platforms-is-multi-platform-member")]
pub fn is_multi_platform_member(member: &Path) -> bool {
    families_of_member(member).len() > 1
}

/// The `[package.metadata.crawrad]` block a project of these families carries.
///
/// Always the list, even for one family: a project that says `platforms` once
/// says it the same way whatever it holds, and the reader above does not have
/// to care which template wrote it.
#[note("platforms-manifest-block")]
pub fn manifest_block(families: &[PlatformFamily]) -> String {
    let list = families
        .iter()
        .map(|f| format!("\"{}\"", f.key()))
        .collect::<Vec<_>>()
        .join(", ");
    format!("\n[package.metadata.crawrad]\nplatforms = [{list}]\n")
}

#[cfg(test)]
#[path = "test/platforms/test.rs"]
mod test;

// --- The answer, remembered -------------------------------------------------
//
// "Run and Build ask which platform, and the last answer is the default."
// The answer lives in the project, next to the other things the IDE remembers
// about it, because the person expects to reopen the project tomorrow and
// still be building for what they chose today.

/// Where a project's chosen family is kept: `<member>/.crawrad/platform.txt`.
fn choice_file(member: &Path) -> std::path::PathBuf {
    member.join(".crawrad").join("platform.txt")
}

/// **The family this project builds for right now.**
///
/// The remembered answer when there is one and it is still declared;
/// otherwise the first family the project declares. A project with one family
/// never has a question to answer, so this is simply that family.
#[note("platforms-chosen-family")]
pub fn chosen_family(member: &Path) -> PlatformFamily {
    let declared = families_of_member(member);
    let remembered = std::fs::read_to_string(choice_file(member))
        .ok()
        .and_then(|t| PlatformFamily::from_key(t.trim()));
    // Still declared? A project can stop building for the browser, and the
    // answer from before must not outlive the question.
    match remembered {
        Some(family) if declared.contains(&family) => family,
        _ => declared[0],
    }
}

/// **Does Run have to ask before it runs?**
///
/// Only when the project builds for more than one platform AND no answer
/// that still stands is written in it. The second Run goes straight through:
/// being asked the same question every time is what makes people stop
/// reading dialogs.
#[note("platforms-must-ask")]
pub fn must_ask(member: &Path) -> bool {
    let declared = families_of_member(member);
    if declared.len() < 2 || declared.contains(&PlatformFamily::Mobile) {
        return false;
    }
    let answered = std::fs::read_to_string(choice_file(member))
        .ok()
        .and_then(|t| PlatformFamily::from_key(t.trim()))
        .is_some_and(|f| declared.contains(&f));
    !answered
}

/// **Remembers the answer, given the word a caller used.**
///
/// The word comes from an argument (`project.run --platform web`), so being
/// wrong is ordinary and the refusal has to say what the words are.
///
/// # Errors
///
/// A phrase for the status bar: a word that is not a platform, or a platform
/// this project does not build for.
#[note("platforms-remember-by-key")]
pub fn remember_by_key(member: &Path, key: &str) -> Result<(), String> {
    let family = PlatformFamily::from_key(key).ok_or_else(|| {
        format!(
            "`{key}` is not a platform: {}",
            PlatformFamily::ALL
                .iter()
                .map(|f| f.key())
                .collect::<Vec<_>>()
                .join(", ")
        )
    })?;
    remember_family(member, family)
}

/// **The question the IDE asks** about a project that builds for more than
/// one platform, in the project's own name.
#[note("platforms-question-for")]
pub fn question_for(member: &Path) -> String {
    let name = member
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    format!("{name} builds for more than one platform.")
}

/// **Remembers the answer** for the next Run and the next Build.
///
/// # Errors
///
/// A phrase for the status bar: a family the project does not declare (which
/// is a caller's mistake, not the person's), or the write failing.
#[note("platforms-remember-family")]
pub fn remember_family(member: &Path, family: PlatformFamily) -> Result<(), String> {
    let declared = families_of_member(member);
    if !declared.contains(&family) {
        return Err(format!(
            "this project does not build for {}: it declares {}",
            family.label(),
            declared
                .iter()
                .map(|f| f.label())
                .collect::<Vec<_>>()
                .join(" and ")
        ));
    }
    let file = choice_file(member);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("cannot write the choice: {e}"))?;
    }
    std::fs::write(&file, family.key()).map_err(|e| format!("cannot write the choice: {e}"))
}
