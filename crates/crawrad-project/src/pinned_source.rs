//! **Where a project takes the CrawRAD crates from** (#355).
//!
//! A path to this machine's copy builds here and nowhere else. So the manifests
//! that go to the project's repository name the public repository, pinned to
//! one version, and a `.cargo/config.toml` that stays out of git points that
//! source at this machine's copy. Cargo prefers the local patch, so building
//! here uses the crates the IDE came with; anyone else builds the pinned ones.

use crate::workspace::is_workspace_root;
use crawrad_note::note;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use toml_edit::{DocumentMut, InlineTable, Item, Table, TableLike, Value};

/// The public repository every CrawRAD crate lives in.
pub const REPOSITORY: &str = "https://github.com/ModernRustWorks/crawrad";

const CONFIG: &str = ".cargo/config.toml";

/// One public version of the crates, and this machine's copy of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    /// The manifest key that names the version: `tag` or `rev`.
    pub key: &'static str,
    pub version: String,
    /// The folder with this machine's `crates/`, `components/` and `vendor/`.
    pub local: PathBuf,
}

static RELEASE: OnceLock<&'static str> = OnceLock::new();

/// Says which release this IDE is: the crates it installs are that tag's.
pub fn set_release(version: &'static str) {
    let _ = RELEASE.set(version);
}

/// The version this IDE pins a project to, or `None` when nothing public
/// matches its crates: the project then keeps the paths, as before.
pub fn of_this_ide() -> Option<&'static Pin> {
    static PIN: OnceLock<Option<Pin>> = OnceLock::new();
    PIN.get_or_init(|| {
        let runtime = crawrad_codegen::dependencias::caminho_local_crate("crawrad-runtime");
        let local = plain(runtime.parent()?.parent()?)?;
        if local.join(".git").exists() {
            // Built from a checkout: the newest commit others can also fetch.
            let version = git(&local, &["merge-base", "HEAD", "origin/main"])?;
            return Some(Pin {
                key: "rev",
                version,
                local,
            });
        }
        RELEASE.get().map(|v| Pin {
            key: "tag",
            version: format!("v{v}"),
            local,
        })
    })
    .as_ref()
}

fn git(folder: &Path, args: &[&str]) -> Option<String> {
    let ran = crawrad_os::process::no_console("git")
        .current_dir(folder)
        .args(args)
        .output()
        .ok()?;
    let said = String::from_utf8_lossy(&ran.stdout).trim().to_string();
    (ran.status.success() && !said.is_empty()).then_some(said)
}

/// The folder as the disk names it, without Windows' `\\?\` prefix, which
/// Cargo does not accept in a manifest.
fn plain(p: &Path) -> Option<PathBuf> {
    let real = p.canonicalize().ok()?;
    let text = real.to_string_lossy();
    Some(PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text)))
}

fn slashed(p: &Path) -> String {
    p.display().to_string().replace('\\', "/")
}

/// One dependency the project takes from CrawRAD.
struct Taken {
    /// The `[patch]` table it belongs to: the repository, or `crates-io`.
    source: &'static str,
    name: String,
    local: PathBuf,
}

/// What one manifest depends on: CrawRAD's crates, and the others by path.
#[derive(Default)]
struct Found {
    taken: Vec<Taken>,
    others: Vec<PathBuf>,
}

#[note("pinned-source-pin")]
pub fn pin(member: &Path, to: &Pin) -> Result<bool, String> {
    let Some(member) = plain(member) else {
        return Ok(false);
    };
    if member.starts_with(&to.local) {
        return Ok(false);
    }
    // Where Cargo reads the project's patches: the workspace's root.
    let root = member.ancestors().find(|up| is_workspace_root(up));
    let root = root.unwrap_or(&member).to_path_buf();
    let tracked = git(&root, &["ls-files", "--", CONFIG]).is_some();
    if tracked {
        return Ok(false);
    }
    let mut folders = vec![member.clone()];
    if root != member {
        folders.push(root.clone());
    }
    let mut taken = Vec::new();
    let mut wrote = false;
    let mut at = 0;
    // The crates the project takes by path are followed: they build with it, so
    // they have to get the same CrawRAD. One outside the project is only read.
    while let Some(folder) = folders.get(at).cloned() {
        at += 1;
        let manifest = folder.join("Cargo.toml");
        let Ok(text) = std::fs::read_to_string(&manifest) else {
            continue;
        };
        let mut found = Found::default();
        let pinned = pin_manifest(&folder, &text, to, &mut found)
            .map_err(|e| format!("{}: {e}", manifest.display()))?;
        taken.extend(found.taken);
        for next in found.others {
            if !folders.contains(&next) {
                folders.push(next);
            }
        }
        if pinned != text && folder.starts_with(&root) {
            // The local patch goes first: a manifest pinned without it would
            // build other crates than the ones this IDE writes code for.
            write_local(&root, &taken)?;
            crawrad_os::safe_file::write(&manifest, pinned)
                .map_err(|e| format!("{}: {e}", manifest.display()))?;
            wrote = true;
        }
    }
    if !taken.is_empty() {
        wrote |= write_local(&root, &taken)?;
    }
    Ok(wrote)
}

/// The manifest with its CrawRAD paths pinned; everything else as it was.
fn pin_manifest(folder: &Path, text: &str, to: &Pin, found: &mut Found) -> Result<String, String> {
    let mut doc: DocumentMut = text.parse().map_err(|e| format!("{e}"))?;
    let mut tables: Vec<(&'static str, &mut Item)> = Vec::new();
    for (key, item) in doc.as_table_mut().iter_mut() {
        match key.get() {
            "dependencies" | "dev-dependencies" | "build-dependencies" => {
                tables.push((REPOSITORY, item));
            }
            "patch" => {
                if let Some(io) = item.get_mut("crates-io") {
                    tables.push(("crates-io", io));
                }
            }
            _ => {}
        }
    }
    let mut changed = false;
    for (source, table) in tables {
        let Some(table) = table.as_table_like_mut() else {
            continue;
        };
        for (name, dep) in table.iter_mut() {
            let Some(dep) = dep.as_table_like_mut() else {
                continue;
            };
            let by_path = dep.get("path").and_then(Item::as_str);
            if let Some(other) = by_path.and_then(|p| plain(&folder.join(p)))
                && !other.starts_with(&to.local)
            {
                found.others.push(other);
                continue;
            }
            if let Some(local) = pin_one(folder, name.get(), dep, to, &mut changed) {
                found.taken.push(Taken {
                    source,
                    name: name.get().to_string(),
                    local,
                });
            }
        }
    }
    // Untouched text comes back byte for byte.
    Ok(if changed {
        doc.to_string()
    } else {
        text.into()
    })
}

/// Pins one dependency, when it is one of CrawRAD's; answers its local folder.
fn pin_one(
    folder: &Path,
    name: &str,
    dep: &mut dyn TableLike,
    to: &Pin,
    changed: &mut bool,
) -> Option<PathBuf> {
    if let Some(path) = dep.get("path").and_then(Item::as_str) {
        let local = plain(&folder.join(path)).filter(|p| p.starts_with(&to.local))?;
        // Written over `path`, so the line keeps its order: git, then version.
        dep.remove("path");
        dep.remove("version");
        dep.insert("git", value(REPOSITORY));
        dep.insert(to.key, value(&to.version));
        *changed = true;
        return Some(local);
    }
    if dep.get("git").and_then(Item::as_str) != Some(REPOSITORY) {
        return None;
    }
    let local = find_local(&to.local, name)?;
    if dep.get(to.key).and_then(Item::as_str) != Some(&to.version) {
        for old in ["rev", "tag", "branch"] {
            dep.remove(old);
        }
        dep.insert(to.key, value(&to.version));
        *changed = true;
    }
    Some(local)
}

fn value(text: &str) -> Item {
    Item::Value(Value::from(text))
}

fn find_local(root: &Path, name: &str) -> Option<PathBuf> {
    ["crates", "components", "vendor"]
        .iter()
        .map(|kind| root.join(kind).join(name))
        .find(|p| p.join("Cargo.toml").is_file())
}

/// Writes the local patch into the workspace's `.cargo/config.toml`, keeping
/// what else is there, and keeps the file out of git.
fn write_local(root: &Path, taken: &[Taken]) -> Result<bool, String> {
    let file = root.join(CONFIG);
    let before = std::fs::read_to_string(&file).unwrap_or_default();
    let mut doc: DocumentMut = before
        .parse()
        .map_err(|e| format!("{}: {e}", file.display()))?;
    if before.is_empty() {
        doc.decor_mut().set_prefix(
            "# Written by CrawRAD, for this machine only: the pinned CrawRAD crates in\n\
             # Cargo.toml are built from the copy the IDE came with. Not in git: without\n\
             # this file the project builds from the pinned version.\n",
        );
    }
    let patch = doc.entry("patch").or_insert_with(|| {
        let mut t = Table::new();
        t.set_implicit(true);
        Item::Table(t)
    });
    let patch = patch
        .as_table_like_mut()
        .ok_or_else(|| format!("{}: `patch` is not a table", file.display()))?;
    for one in taken {
        if patch.get(one.source).is_none() {
            patch.insert(one.source, Item::Table(Table::new()));
        }
        let Some(source) = patch.get_mut(one.source).and_then(Item::as_table_like_mut) else {
            continue;
        };
        let mut to = InlineTable::new();
        to.insert("path", Value::from(slashed(&one.local)));
        source.insert(&one.name, Item::Value(Value::InlineTable(to)));
    }
    let after = doc.to_string();
    if after == before {
        return Ok(false);
    }
    let fail = |e: std::io::Error| format!("{}: {e}", file.display());
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder).map_err(fail)?;
    }
    crate::project_template::merge_gitignore(root, "/.cargo/config.toml\n")?;
    crawrad_os::safe_file::write(&file, after).map_err(fail)?;
    Ok(true)
}

/// **Points the project's local patch at the CrawRAD this IDE came with**, when the copy
/// it names is gone: the IDE was moved, or a new version went to another folder. Cargo
/// reads nothing of such a project (#562). A copy that is still there is left alone, and
/// so is every line that is not one of CrawRAD's crates.
pub fn mend(root: &Path) -> bool {
    of_this_ide().is_some_and(|to| mend_to(root, &to.local))
}

fn mend_to(root: &Path, local: &Path) -> bool {
    let file = root.join(CONFIG);
    let Ok(text) = std::fs::read_to_string(&file) else {
        return false;
    };
    let Ok(mut doc) = text.parse::<DocumentMut>() else {
        return false;
    };
    let mut moved = false;
    for source in [REPOSITORY, "crates-io"] {
        let patch = doc.get_mut("patch").and_then(|p| p.get_mut(source));
        let Some(table) = patch.and_then(Item::as_table_like_mut) else {
            continue;
        };
        for (name, dep) in table.iter_mut() {
            let name = name.get().to_string();
            let Some(dep) = dep.as_table_like_mut() else {
                continue;
            };
            let gone = dep
                .get("path")
                .and_then(Item::as_str)
                .is_some_and(|p| !root.join(p).join("Cargo.toml").is_file());
            if gone && let Some(here) = find_local(local, &name) {
                dep.insert("path", value(&slashed(&here)));
                moved = true;
            }
        }
    }
    moved && crawrad_os::safe_file::write(&file, doc.to_string()).is_ok()
}

/// What New Project's detail says a framework puts in `Cargo.toml`.
pub fn detail(crate_dep: &str) -> String {
    format!("Cargo.toml: {crate_dep}\n{}", said(of_this_ide()))
}

#[note("pinned-source-said")]
pub fn said(pin: Option<&Pin>) -> String {
    match pin {
        Some(pin) if pin.key == "tag" => {
            format!("CrawRAD crates: pinned to {} on GitHub", pin.version)
        }
        Some(pin) => {
            let short = pin.version.get(..8).unwrap_or(&pin.version);
            format!("CrawRAD crates: pinned to commit {short} on GitHub")
        }
        None => "CrawRAD crates: this machine's copy, by path".into(),
    }
}

#[cfg(test)]
#[path = "test/pinned_source/test.rs"]
mod tests;
