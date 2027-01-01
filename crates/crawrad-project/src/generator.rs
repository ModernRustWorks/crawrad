//! Code generation: the one place in the product that turns a document into
//! the user's project on disk.
//!
//! # Why this module exists
//!
//! `Generate` used to live inside `main.rs`, as a method on the `egui` shell's
//! `Ide`. Two separate rounds ran into the same wall and wrote it down: the
//! Makepad shell has the button, the catalogue has the action, and the path
//! dies at `main.rs::gerar_projeto` — a function in the *other* binary. The
//! symptom measured by the round that built the dock: `F12 > Code` on a form
//! that was never generated shows a warning instead of the code, because the
//! shell that could write it cannot reach the writer.
//!
//! So this module knows no framework: no `egui`, no `makepad`, not even a
//! window. A document goes in, files come out, and a sentence for the status
//! bar comes back.
//!
//! # The three laws that travelled with it
//!
//! Each of these already cost a round with the owner, and none of them may be
//! split in half by the move:
//!
//! 1. **The user's code is never overwritten, it only grows** — the file
//!    ownership rule of ADR 0010. It is not implemented here: it lives inside
//!    [`crawrad_codegen::escrever`], which is the only writer. This module's job
//!    is to make sure nobody reaches the disk by another door.
//! 2. **The pruning of ADR 0025** — an empty event handler leaves the user's
//!    file on generate, linked or not, exactly as a classic RAD IDE does (measured by the
//!    owner in his own a classic RAD IDE on 2026-09-08). The stub is recognised by the
//!    **derived name**, never by the shape of a marker, and that distinction
//!    is `crawrad_codegen`'s to keep.
//! 3. **The pre-pass runs FIRST.** [`plan_with_prepass`] asks
//!    [`crawrad_codegen::vinculos_vencidos`] which links expired *before* it asks
//!    the generator for a plan, and it is what stops `Generate` from writing a
//!    broken link. Written as two statements in the old method, the order was
//!    held by a comment: moving the pre-pass after the plan left the whole
//!    suite green, and the price was `E0599` in the *client's* project. Here
//!    the order is structural — the caller gets the pruned plan and has no way
//!    to ask for the other one.
//!
//! # What stayed in the shell, and why
//!
//! Three things did **not** come along, and none of them by omission:
//!
//! - **confirming what is being typed.** The `Name` and `OnClick` fields live
//!   in a shell buffer that only becomes a transaction when the widget loses
//!   focus, and `Generate` does not take focus away from anything. Whoever
//!   calls [`prepare`] confirms first; that is a widget fact, and it is the
//!   shell's;
//! - **the status field.** This module *returns* the sentence. Where it is
//!   shown is not its business;
//! - **mutating the document.** The pre-pass proposes, the shell applies. The
//!   only mutation door is the shell's own, and [`Plan::unlink`] hands it a
//!   transaction instead of writing behind its back.
//!
//! # What this module knows of the crate
//!
//! One module, `workspace`, for the manifest name and its parser — see
//! [`package_name_in`]. Reaching this file from the Makepad binary therefore
//! costs three `#[path]` declarations (`generator`, `workspace`, and the
//! `launcher` that `workspace` calls), and that is the whole bill: no other
//! sibling is touched, and no framework at all.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};

use crawrad_doc::{Command, Transaction};
use crawrad_ir::Document;

use crate::workspace;
use crawrad_note::note;

// ------------------------------------------------------------- the refusal

#[note("generator-failure-prefix")]
pub const FAILURE_PREFIX: &str = "generate:";

#[note("generator-refusal")]
pub fn refusal(reason: impl std::fmt::Display) -> String {
    format!("{FAILURE_PREFIX} {reason}")
}

#[note("generator-no-member")]
pub const NO_MEMBER: &str = "no form open — a form lives in <member>/src/";

#[note("generator-no-document")]
pub const NO_DOCUMENT: &str = "no form open";

#[note("generator-refused")]
pub fn refused(status: &str) -> bool {
    status.starts_with(FAILURE_PREFIX)
}

// -------------------------------------------------------------- the target

#[note("generator-active-target")]
static ACTIVE_TARGET: AtomicU8 = AtomicU8::new(0);

/// The status bar's target cell: the project's own kind when it has one,
/// else the generator's active target in short.
pub fn target_label(project_kind: Option<&str>) -> String {
    project_kind.map_or_else(|| active_target().alvo_curto().to_string(), str::to_string)
}

#[note("generator-active-target-2")]
pub fn active_target() -> crawrad_codegen::AlvoGerador {
    match ACTIVE_TARGET.load(Ordering::Relaxed) {
        1 => crawrad_codegen::AlvoGerador::Egui,
        2 => crawrad_codegen::AlvoGerador::Slint,
        _ => crawrad_codegen::AlvoGerador::Makepad,
    }
}

#[note("generator-target-key")]
pub fn target_key() -> &'static str {
    active_target().alvo_curto()
}

#[note("generator-set-active-target")]
pub fn set_active_target(target: crawrad_codegen::AlvoGerador) {
    let value = match target {
        crawrad_codegen::AlvoGerador::Makepad => 0,
        crawrad_codegen::AlvoGerador::Egui => 1,
        crawrad_codegen::AlvoGerador::Slint => 2,
    };
    ACTIVE_TARGET.store(value, Ordering::Relaxed);
}

#[note("generator-target-of-manifest")]
pub fn target_of_manifest(manifest: &str) -> Option<crawrad_codegen::AlvoGerador> {
    use crawrad_codegen::AlvoGerador;
    let named = |krate: &str| {
        manifest.lines().any(|line| {
            let name = line.trim_start().split(['=', '.', ' ']).next();
            name.map(|n| n.trim_matches('"')) == Some(krate)
        })
    };
    // ONE TARGET OR NONE, over however many targets exist. This read two
    // booleans until 28/11/2026, so a Slint project answered `None`, the active
    // target stayed at its default of Makepad, and the Object Inspector listed
    // MAKEPAD properties for a project the person had created as Slint - the
    // dialog honoured the choice and reopening the project lost it.
    let only = |hits: &[(bool, AlvoGerador)]| -> Option<AlvoGerador> {
        let mut found = None;
        for &(hit, alvo) in hits {
            if hit {
                // Two at once is not an answer, which is what the old pair said
                // too: the Makepad example app carries `eframe` as well.
                if found.is_some() {
                    return None;
                }
                found = Some(alvo);
            }
        }
        found
    };
    // Our own runtime crate names the target with no room for doubt, so it is
    // asked first; the toolkit crate is the fallback for a hand-written project.
    only(&[
        (named("crawrad-runtime-egui"), AlvoGerador::Egui),
        (named("crawrad-runtime-makepad"), AlvoGerador::Makepad),
        (named("crawrad-runtime-slint"), AlvoGerador::Slint),
    ])
    .or_else(|| {
        only(&[
            (named("eframe") || named("egui"), AlvoGerador::Egui),
            (named("makepad-widgets"), AlvoGerador::Makepad),
            (named("slint"), AlvoGerador::Slint),
        ])
    })
}

#[note("generator-project-target")]
pub fn project_target(member: &std::path::Path) -> Option<crawrad_codegen::AlvoGerador> {
    let manifest = std::fs::read_to_string(member.join(crate::workspace::MANIFEST)).ok()?;
    target_of_manifest(&manifest)
}

#[note("generator-project-generator")]
pub fn project_generator() -> Box<dyn crawrad_codegen::Gerador> {
    active_target().create_generator()
}

#[note("generator-has-a-target")]
pub fn has_a_target(member: &Path) -> bool {
    member.join("src").join("main.rs").is_file() || member.join("src").join("lib.rs").is_file()
}

#[note("generator-not-generated")]
pub const NOT_GENERATED: &str = "rust-analyzer (project not generated — Ctrl+S)";

/// Regenerates a game member's code from its `.crawflow`; `None` when it has none.
///
/// # Errors
/// The flow cannot be read or parsed, does not validate, or a file cannot be written.
#[note("generator-generate-game")]
pub fn generate_game(member: &Path) -> Option<Result<String, String>> {
    let flow_path = std::fs::read_dir(member)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "crawflow"))?;
    let made = (|| {
        let text = std::fs::read_to_string(&flow_path).map_err(|e| e.to_string())?;
        let flow = crawrad_game::Flow::from_json(&text).map_err(|e| e.to_string())?;
        let files = crawrad_game::emit(&flow, &game_title(member)).map_err(|problems| {
            let all: Vec<String> = problems.iter().map(ToString::to_string).collect();
            format!("the flow has problems: {}", all.join("; "))
        })?;
        crawrad_codegen::escrever(member, &files).map_err(|e| e.to_string())?;
        let mut said = format!("game generated from {}", flow_path.display());
        said.push_str(&refreshed_note(member));
        Ok(said)
    })();
    Some(made)
}

/// Generates a project with no form open, and says how it went: a game from its flow, and
/// a refusal for any other.
pub fn with_no_form(member: &Path) -> String {
    match generate_game(member) {
        Some(Ok(said)) => said,
        Some(Err(why)) => refusal(why),
        None => refusal(NO_DOCUMENT),
    }
}

/// What the window of the game at `member` says: the title of its Project Options, and
/// the name of the project written as a title when it has none.
pub(crate) fn game_title(member: &Path) -> String {
    let title = crate::project_options::read(member).title;
    if title == package_name_in(member) {
        return crate::project_template::window_title(&title);
    }
    title
}

pub fn package_name_in(member: &Path) -> String {
    std::fs::read_to_string(member.join(workspace::MANIFEST))
        .ok()
        .and_then(|text| workspace::package_name_from_manifest(&text))
        .unwrap_or_else(|| "app".into())
}

fn mobile_crate_ident(member: &Path) -> Option<String> {
    use crate::platforms::{PlatformFamily, families_of_member};
    families_of_member(member)
        .contains(&PlatformFamily::Mobile)
        .then(|| package_name_in(member).replace('-', "_"))
}

#[note("generator-preview-plan")]
pub fn preview_plan(
    member: Option<&Path>,
    ir: &Document,
    editing: &dyn Fn(&Path) -> Option<String>,
) -> Result<Vec<crawrad_codegen::Arquivo>, crawrad_codegen::Erro> {
    let package = member.map(package_name_in).unwrap_or_else(|| "app".into());
    // It is asked each time the Explorer is drawn: the forms that have their files
    // already have their lines
    let siblings = Siblings::Needed;
    plan_covering(
        member,
        ir,
        &package,
        editing,
        EmptyHandlers::Remove,
        siblings,
    )
    .1
}

/// Applies an immediate event-handler rename to the form's unit on disk and any
/// unsaved editor buffer.
pub fn rename_handler(
    member: &Path,
    unit: &Path,
    unsaved_buffer: Option<&str>,
    old: &str,
    new: &str,
    editing: &dyn Fn(&Path) -> Option<String>,
) -> Result<crawrad_codegen::HandlerRenameOutcome, String> {
    crawrad_codegen::apply_handler_rename(member, unit, unsaved_buffer, old, new, editing)
        .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- the plan

#[note("generator-catalog")]
pub(crate) fn catalog() -> &'static crawrad_registry::Registry {
    &crate::installed::ide_catalog().catalog
}

/// The names the forms of `destination` inherit from. Asked once for the whole
/// project: asked for each form, all of them would be read as many times as there
/// are forms.
fn inherited_names(destination: Option<&Path>) -> BTreeSet<String> {
    let dirs = destination.map(|d| [d.to_path_buf(), d.join("src")]);
    let entries = dirs
        .into_iter()
        .flatten()
        .filter_map(|dir| dir.read_dir().ok());
    let inherited = |path: PathBuf| {
        let is_form = path.extension().is_some_and(|ext| ext == "crawform");
        let text = is_form.then(|| std::fs::read_to_string(&path).ok())??;
        // Most inherit from none: only one that says so is read whole
        let doc = text
            .contains("\"inherits\"")
            .then(|| Document::from_json(&text));
        doc?.ok()?.inherits().map(str::to_string)
    };
    let files = entries
        .flat_map(|dir| dir.flatten())
        .map(|entry| entry.path());
    files.filter_map(inherited).collect()
}

/// Whether another form inherits from the one `ir` is.
fn is_base(inherited: &BTreeSet<String>, ir: &Document) -> bool {
    let root = ir.node(&ir.root);
    root.is_some_and(|root| inherited.contains(root.name()))
}

#[note("generator-plan-for")]
pub fn plan_for(
    ir: &Document,
    package: &str,
) -> Result<Vec<crawrad_codegen::Arquivo>, crawrad_codegen::Erro> {
    plan_for_with_bases(ir, package, &[], false, None, None)
}

#[note("generator-plan-for-with-bases")]
fn plan_for_with_bases(
    ir: &Document,
    package: &str,
    bases: &[Document],
    is_base: bool,
    project_forms: Option<&crawrad_codegen::ProjectForms>,
    main_doc: Option<&Document>,
) -> Result<Vec<crawrad_codegen::Arquivo>, crawrad_codegen::Erro> {
    use crawrad_codegen::Gerador as _;
    let generator = project_generator();
    match project_forms {
        Some(pf) => generator.generate_for_project(
            ir,
            &crawrad_codegen::ProjectGeneration {
                crate_name: package,
                registry: catalog(),
                bases,
                is_base,
                project_forms: pf,
                main_doc,
            },
        ),
        None => generator.generate_with_bases(ir, package, catalog(), bases, is_base),
    }
}

#[note("generator-load-bases")]
pub(crate) fn load_bases(destination: Option<&Path>, ir: &Document) -> Vec<Document> {
    let Some(d) = destination else {
        return Vec::new();
    };
    let mut bases: Vec<Document> = Vec::new();
    let mut next = ir.inherits().map(str::to_string);
    while let Some(name) = next {
        // a cycle is refused where the form is saved; here it only stops
        let seen = name == ir.root || bases.iter().any(|b| b.root == name);
        let p1 = d.join("src").join(format!("{name}.crawform"));
        let path = if p1.exists() {
            p1
        } else {
            d.join(format!("{name}.crawform"))
        };
        let Some(base) = (!seen).then(|| Document::load(&path).ok()).flatten() else {
            break;
        };
        next = base.inherits().map(str::to_string);
        bases.push(base);
    }
    bases
}

#[note("generator-emptyhandlers")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyHandlers {
    Remove,
    Keep,
}

/// Which of the other forms of the project a plan writes again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Siblings {
    /// All whose generated code is not what this CrawRAD writes.
    All,
    /// Those the program cannot do without: one with a file missing, and the one that
    /// starts it.
    Needed,
}

#[note("generator-plan-with-prepass")]
pub fn plan_with_prepass(
    destination: Option<&Path>,
    ir: &Document,
    package: &str,
    editing: &dyn Fn(&Path) -> Option<String>,
    empty: EmptyHandlers,
) -> Covering {
    plan_covering(destination, ir, package, editing, empty, Siblings::All)
}

/// What [`plan_with_prepass`] answers: the links that expired, the files or why there are none,
/// and the forms that keep the code they had.
pub type Covering = (
    Vec<crawrad_codegen::Desligamento>,
    Result<Vec<crawrad_codegen::Arquivo>, crawrad_codegen::Erro>,
    Vec<String>,
);

fn plan_covering(
    destination: Option<&Path>,
    ir: &Document,
    package: &str,
    editing: &dyn Fn(&Path) -> Option<String>,
    empty: EmptyHandlers,
    siblings: Siblings,
) -> Covering {
    let inherited = inherited_names(destination);
    let is_base = is_base(&inherited, ir);
    let bases = load_bases(destination, ir);
    let current_form = ir
        .node(&ir.root)
        .and_then(|r| crawrad_codegen::identificador(r.name()).ok());
    let project_forms = destination
        .zip(current_form.as_deref())
        .map(|(d, name)| crawrad_codegen::ProjectForms::resolve_in(d, name));
    let main_doc = match destination.zip(project_forms.as_ref()) {
        Some((d, pf)) if Some(pf.main.as_str()) != current_form.as_deref() => {
            let main_path = d.join("src").join(format!("{}.crawform", pf.main));
            match Document::load(&main_path) {
                Ok(doc) => Some(doc),
                Err(e) => {
                    return (
                        Vec::new(),
                        Err(crawrad_codegen::Erro::Message(format!(
                            "form '{}': {e:?}",
                            pf.main
                        ))),
                        Vec::new(),
                    );
                }
            }
        }
        _ => None,
    };
    let expired = match empty {
        EmptyHandlers::Remove => destination
            .map(|d| crawrad_codegen::stale_bindings_editing(d, ir, editing))
            .unwrap_or_default(),
        EmptyHandlers::Keep => Vec::new(),
    };
    let has_locales = destination.is_some_and(|d| !crate::locales::read_all(d).is_empty());
    let _scope = crawrad_codegen::LocalesScope::new(has_locales);
    let _mobile = crawrad_codegen::MobileScope::new(destination.and_then(mobile_crate_ident));
    let _schema = crawrad_codegen::SchemaCheckScope::new(
        destination.is_some_and(|d| d.join(crawrad_codegen::SCHEMA_SNAPSHOT_FILE).is_file()),
    );
    let (expired, files) = if expired.is_empty() {
        (
            expired,
            plan_for_with_bases(
                ir,
                package,
                &bases,
                is_base,
                project_forms.as_ref(),
                main_doc.as_ref(),
            ),
        )
    } else {
        // A COPY, and not the open document: what writes into the document is
        // `crawrad-doc`, through a transaction, and that is where undo comes from
        // (ADR 0006). This copy exists only to answer "what would the generator
        // say with the link already out", and it dies at the end of the function.
        let mut pruned = ir.clone();
        for x in &expired {
            for (node, event) in &x.vinculos {
                if let Some(n) = pruned.node_mut(node) {
                    n.events.remove(event);
                }
            }
        }
        (
            expired,
            plan_for_with_bases(
                &pruned,
                package,
                &bases,
                is_base,
                project_forms.as_ref(),
                main_doc.as_ref(),
            ),
        )
    };
    let mut left = Vec::new();
    let files = match (
        files,
        destination,
        project_forms.as_ref(),
        current_form.as_deref(),
    ) {
        (Ok(mut f), Some(d), Some(pf), Some(cur)) if pf.forms.len() > 1 => {
            match complete_sibling_forms(
                (d, package),
                (pf, cur, main_doc.as_ref()),
                (&inherited, siblings),
                &mut f,
            ) {
                Ok(kept) => {
                    left = kept;
                    Ok(with_project_locales(destination, f))
                }
                Err(e) => Err(e),
            }
        }
        (other, _, _, _) => other.map(|f| with_project_locales(destination, f)),
    };
    (expired, files, left)
}

/// Generates missing `<form>.designer.rs` / `<form>.rs` files for sibling forms
/// declared in `main.rs`/`lib.rs`, and brings the `.designer.rs` of the others up
/// to date: this CrawRAD may write it differently from the one that did.
///
/// A sibling the program cannot do without stops the generation when it cannot be
/// generated: one with a file missing, or the one that starts the program. Another
/// keeps the file it has, for the form being edited is not to blame: the answer
/// says which ones, and why.
fn complete_sibling_forms(
    (dir, package): (&Path, &str),
    (project_forms, current_form, main_doc): (
        &crawrad_codegen::ProjectForms,
        &str,
        Option<&Document>,
    ),
    (inherited, siblings): (&BTreeSet<String>, Siblings),
    files: &mut Vec<crawrad_codegen::Arquivo>,
) -> Result<Vec<String>, crawrad_codegen::Erro> {
    use crawrad_codegen::Gerador as _;
    let mut left = Vec::new();
    let generator = project_generator();
    let is_makepad = active_target() == crawrad_codegen::AlvoGerador::Makepad;

    for other in &project_forms.forms {
        if other == current_form {
            continue;
        }
        let designer_rel =
            PathBuf::from("src").join(format!("{other}{}", crawrad_codegen::SUFIXO_GERADO));
        let user_rel = PathBuf::from("src").join(format!("{other}.rs"));
        let designer_path = dir.join(&designer_rel);
        let user_path = dir.join(&user_rel);

        let missing_designer = !designer_path.is_file();
        let missing_user = !user_path.is_file();
        let makepad_refresh = if is_makepad && !missing_designer {
            let disk = std::fs::read_to_string(&designer_path).map_err(|e| {
                crawrad_codegen::Erro::Message(format!(
                    "form '{other}': cannot read {}: {e}",
                    designer_path.display()
                ))
            })?;
            let has_app_main = disk.contains("app_main!(App);");
            let should_have = other == &project_forms.main;
            // The main form's designer also hosts the other forms, so it follows
            // the list: adding or deleting a form changes it.
            should_have || has_app_main
        } else {
            false
        };

        let needed = missing_designer || missing_user || makepad_refresh;
        if !needed && siblings == Siblings::Needed {
            continue;
        }
        let form_path = dir.join("src").join(format!("{other}.crawform"));
        let other_doc = match Document::load(&form_path) {
            Ok(doc) => doc,
            Err(e) if !needed => {
                left.push(format!("form '{other}': {e:?}"));
                continue;
            }
            Err(e) => {
                return Err(crawrad_codegen::Erro::Message(format!(
                    "form '{other}': {e:?}"
                )));
            }
        };
        let other_is_base = is_base(inherited, &other_doc);
        let other_bases = load_bases(Some(dir), &other_doc);
        let other_files = match generator.generate_for_project(
            &other_doc,
            &crawrad_codegen::ProjectGeneration {
                crate_name: package,
                registry: catalog(),
                bases: &other_bases,
                is_base: other_is_base,
                project_forms,
                main_doc,
            },
        ) {
            Ok(files) => files,
            Err(e) if !needed => {
                left.push(format!("form '{other}': {e}"));
                continue;
            }
            Err(e) => {
                return Err(crawrad_codegen::Erro::Message(format!(
                    "form '{other}': {e}"
                )));
            }
        };

        for file in other_files {
            let old = || std::fs::read_to_string(&designer_path).unwrap_or_default();
            let wanted = (file.caminho == designer_rel
                && old().replace("\r\n", "\n") != file.conteudo.replace("\r\n", "\n"))
                || (file.caminho == user_rel && missing_user);
            if wanted {
                files.push(file);
            }
        }
    }
    Ok(left)
}

// ------------------------------------------------------- the editor's side

#[note("generator-pendingedits")]
pub trait PendingEdits {
    #[note("generator-pendingedits-flush")]
    fn flush(&mut self) -> Result<Option<PathBuf>, String>;

    #[note("generator-pendingedits-reload")]
    fn reload(&mut self) -> Vec<PathBuf>;
}

/// A shell with no editor open — and the one the Makepad side starts from.
///
/// It is not a stub for tests: a shell without a code tab has nothing to
/// flush and nothing to reload, and saying so in the type is cheaper than a
/// pile of `Option` at the call site.
impl PendingEdits for () {
    fn flush(&mut self) -> Result<Option<PathBuf>, String> {
        Ok(None)
    }

    fn reload(&mut self) -> Vec<PathBuf> {
        Vec::new()
    }
}

#[note("generator-plan")]
pub struct Plan {
    /// The editor file that went to disk **before** the pre-pass, when there
    /// was one to write. It is what the bar names: saving without being asked
    /// is acceptable, saving without saying so is not.
    pub saved: Option<PathBuf>,
    /// The links the pre-pass found expired. The shell turns them into a
    /// document change through [`Plan::unlink`] — never this module.
    pub expired: Vec<crawrad_codegen::Desligamento>,
    /// The files [`write`](fn@write) would write, or why there are none.
    pub files: Result<Vec<crawrad_codegen::Arquivo>, crawrad_codegen::Erro>,
    /// The other forms that could not be generated and keep the code they had,
    /// each with the reason: the program may not compile because of them.
    pub left: Vec<String>,
}

impl Plan {
    #[note("generator-plan-unlink")]
    pub fn unlink(&self) -> Option<Transaction> {
        if self.expired.is_empty() {
            return None;
        }
        let mut tx = Transaction::user(crawrad_codegen::ROTULO_DO_DESLIGAMENTO);
        for d in &self.expired {
            for (node, event) in &d.vinculos {
                tx = tx.with(Command::SetEvent {
                    node: node.clone(),
                    event: event.clone(),
                    handler: None,
                });
            }
        }
        Some(tx)
    }
}

#[note("generator-prepare")]
pub fn prepare(
    destination: &Path,
    pending: &mut dyn PendingEdits,
    ir: &Document,
    package: &str,
    empty: EmptyHandlers,
) -> Result<Plan, String> {
    // THIS LINE COMES FIRST. Moving it after `plan_with_prepass` gives the bug
    // back whole.
    let saved = pending.flush().map_err(refusal)?;
    let (expired, files, left) =
        plan_with_prepass(Some(destination), ir, package, &|_| None, empty);
    Ok(Plan {
        saved,
        expired,
        files,
        left,
    })
}

#[note("generator-write")]
pub fn write(destination: &Path, plan: Plan, pending: &mut dyn PendingEdits) -> String {
    // ATTENTION: the generation target is NOT the selector on the bar. That one
    // switches the **design surface** — who draws the form inside the IDE. The
    // target belongs to the PROJECT (ADR 0004), and it is what the bar names
    // here: suggesting a choice that `Run` does not honour is the worst way of
    // being wrong.
    use crawrad_codegen::Gerador as _;
    let target = project_generator().alvo();
    let files = match plan.files {
        Ok(f) => with_project_icon(destination, f),
        Err(e) => return refusal(e),
    };
    let files = with_project_locales(Some(destination), files);
    match crawrad_codegen::escrever(destination, &files) {
        Ok(report) => {
            let stale = pending.reload();
            let mut sentence = generate_sentence(
                plan.saved.as_deref(),
                report_sentence(target, destination, &report),
            );
            for form in &plan.left {
                sentence.push_str(&format!(". Kept the code it had: {form}"));
            }
            sentence.push_str(&refreshed_note(destination));
            if let Some(note) = stale_note(&stale) {
                sentence.push_str(&note);
            }
            sentence
        }
        Err(e) => refusal(e),
    }
}

/// Refreshes what the project takes from CrawRAD, a form's or a game's alike, and says
/// what could not be: nothing when all went well.
fn refreshed_note(member: &Path) -> String {
    let failed = refresh_owned_dependencies(member);
    if failed.is_empty() {
        return String::new();
    }
    format!(
        " Could not refresh the runtime paths in: {}.",
        failed.join(", ")
    )
}

/// The runtime path dependencies are written once, at project creation, so a
/// project would keep linking the checkout of the IDE that created it. On every
/// generation the IDE refreshes the ones it owns, in the member manifest
/// (`crawrad-runtime`, `crawrad-runtime-makepad`) and in the workspace root one
/// folder above (`[patch.crates-io]`, the crates of Makepad in `VENDORED`). Every other byte stays.
///
/// Returns the manifests that exist but could not be read or written; a missing
/// manifest is not a failure.
///
/// A project that lives inside the CrawRAD source it uses, as the examples do, is
/// left as it is: it moves with that source, and not with the IDE that opens it.
pub fn refresh_owned_dependencies(member_dir: &Path) -> Vec<String> {
    let mut failed = Vec::new();
    if lives_in_its_source(member_dir) {
        return failed;
    }
    let mut targets = vec![member_dir.to_path_buf()];
    if let Some(root) = member_dir.parent() {
        targets.push(root.to_path_buf());
    }
    for dir in targets {
        let manifest = dir.join("Cargo.toml");
        let text = match std::fs::read_to_string(&manifest) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => {
                failed.push(manifest.display().to_string());
                continue;
            }
        };
        let refreshed = refresh_manifest_text(&dir, &text);
        if refreshed != text && crawrad_os::safe_file::write(&manifest, refreshed).is_err() {
            failed.push(manifest.display().to_string());
        }
    }
    failed.extend(pin_crates(member_dir));
    failed
}

/// Whether the runtime the project uses is in a source tree the project is part of.
fn lives_in_its_source(member_dir: &Path) -> bool {
    let manifest = std::fs::read_to_string(member_dir.join("Cargo.toml")).unwrap_or_default();
    let runtime = manifest.lines().find_map(|line| {
        let (name, _) = line.split_once('=')?;
        let (start, end) = path_value(line)?;
        (name.trim() == "crawrad-runtime").then(|| member_dir.join(&line[start..end]))
    });
    let source = runtime
        .filter(|runtime| runtime.join("Cargo.toml").is_file())
        .and_then(|runtime| runtime.canonicalize().ok());
    // `<source>/crates/crawrad-runtime`
    let source = source
        .as_deref()
        .and_then(|runtime| runtime.ancestors().nth(2));
    match (source, member_dir.canonicalize()) {
        (Some(source), Ok(member)) => member.starts_with(source),
        _ => false,
    }
}

/// Moves the CrawRAD paths of a project to the public, pinned crates (#355).
/// Answers what went wrong; the project then keeps the paths and still builds.
///
/// The tests of this crate ask [`crate::pinned_source`] directly: what version
/// is public depends on the checkout they run in.
pub(crate) fn pin_crates(member_dir: &Path) -> Option<String> {
    if cfg!(test) {
        return None;
    }
    crate::pinned_source::pin(member_dir, crate::pinned_source::of_this_ide()?).err()
}

/// The manifest text with the IDE-owned `path` values pointing at this IDE's
/// copy, as seen from `manifest_dir`. Only the quoted value moves.
fn refresh_manifest_text(manifest_dir: &Path, text: &str) -> String {
    use crawrad_codegen::dependencies::{
        VENDORED, caminho_local_crate, manifest_path, patch_makepad_platform_at,
    };
    let slash = |p: &Path| p.display().to_string().replace('\\', "/");
    let patches = patch_makepad_platform_at(manifest_dir);
    let vendored = |name: &str| {
        let line = patches
            .lines()
            .find(|l| l.split(' ').next() == Some(name))?;
        path_value(line).map(|(s, e)| line[s..e].to_string())
    };
    // A project made before CrawRAD carried one of these crates has no line for it.
    let missing: String = VENDORED
        .into_iter()
        .filter(|crate_| !patched(text, crate_))
        .filter_map(|crate_| {
            Some(format!(
                "{crate_} = {{ path = \"{}\" }}\n",
                vendored(crate_)?
            ))
        })
        .collect();
    let mut in_patch = false;
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let head = line.trim_start();
        if head.starts_with('[') {
            in_patch = head
                .trim_end()
                .split('#')
                .next()
                .is_some_and(|h| h.trim() == "[patch.crates-io]");
        }
        let name = head.split('=').next().map(str::trim).unwrap_or("");
        let wanted = match name {
            "crawrad-runtime" | "crawrad-runtime-makepad" if !in_patch && head.contains('=') => {
                Some(slash(&manifest_path(
                    manifest_dir,
                    &caminho_local_crate(name),
                )))
            }
            _ if in_patch && VENDORED.contains(&name) => vendored(name),
            _ => None,
        };
        match (wanted, path_value(line)) {
            (Some(new), Some((s, e))) => {
                out.push_str(&line[..s]);
                out.push_str(&new);
                out.push_str(&line[e..]);
            }
            _ => out.push_str(line),
        }
        if in_patch && name == "makepad-platform" && !missing.is_empty() {
            if !line.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(&missing);
        }
    }
    out
}

/// Whether the manifest already says, under `[patch.crates-io]`, where `name` comes from.
fn patched(text: &str, name: &str) -> bool {
    text.lines()
        .skip_while(|line| line.trim() != "[patch.crates-io]")
        .skip(1)
        .take_while(|line| !line.trim_start().starts_with('['))
        .any(|line| line.split('=').next().map(str::trim) == Some(name))
}

/// Byte range of the quoted value of `path = "..."` inside a dependency line.
fn path_value(line: &str) -> Option<(usize, usize)> {
    let mut from = 0;
    while let Some(i) = line[from..].find("path") {
        let at = from + i;
        from = at + 4;
        let before_ok = line[..at]
            .chars()
            .next_back()
            .is_none_or(|c| c.is_whitespace() || c == '{' || c == ',');
        let rest = line[at + 4..].trim_start();
        if before_ok
            && let Some(rest) = rest.strip_prefix('=')
            && let Some(rest) = rest.trim_start().strip_prefix('"')
        {
            let start = line.len() - rest.len();
            let len = rest.find('"')?;
            return Some((start, start + len));
        }
    }
    None
}

/// A project with its own `icon.png` (Project Options › Application) shows it in
/// the running egui window; Makepad takes it from the exe's resource 1.
fn with_project_icon(
    dir: &Path,
    mut files: Vec<crawrad_codegen::Arquivo>,
) -> Vec<crawrad_codegen::Arquivo> {
    if dir.join(crate::project_options::ICON_PNG).is_file() {
        for f in files
            .iter_mut()
            .filter(|f| f.caminho == Path::new("src/main.rs"))
        {
            f.conteudo = crawrad_codegen::targets::egui::with_window_icon(&f.conteudo);
        }
    }
    files
}

/// Adds `src/locales.rs` and ensures `mod locales;` in `main.rs` when the project ships locales.
fn with_project_locales(
    dir: Option<&Path>,
    mut files: Vec<crawrad_codegen::Arquivo>,
) -> Vec<crawrad_codegen::Arquivo> {
    let Some(d) = dir else {
        return files;
    };
    let entries = crate::locales::read_all(d);
    if entries.is_empty() {
        return files;
    }
    if !files
        .iter()
        .any(|f| f.caminho == Path::new("src/locales.rs"))
    {
        let locales_rs = crawrad_codegen::locales::locales_module(&entries);
        files.push(crawrad_codegen::Arquivo {
            caminho: PathBuf::from("src/locales.rs"),
            conteudo: locales_rs,
            dono: crawrad_codegen::Dono::Gerador,
            adicoes: Vec::new(),
        });
    }
    for f in files
        .iter_mut()
        .filter(|f| f.caminho == Path::new("src/main.rs"))
    {
        if !f.conteudo.contains("mod locales;") {
            let skip = crawrad_codegen::project_forms::GENERATED_MODULE;
            // before `fn main()`, never before the first `pub mod`: a Makepad
            // main writes `#[path = "…designer.rs"]` over its designer module,
            // and a line slipped in between takes the attribute (#414)
            if let Some(pos) = f.conteudo.find("fn main()") {
                f.conteudo
                    .insert_str(pos, &format!("{skip}mod locales;\n\n"));
            } else {
                f.conteudo.insert_str(0, &format!("{skip}mod locales;\n"));
            }
        }
    }
    files
}

#[note("generator-generate-for-new-project")]
pub fn generate_for_new_project(member: &Path, doc: &Document) -> Result<(), String> {
    generate_for_new_project_with(member, doc, active_target())
}

#[note("generator-generate-for-new-project-with")]
pub fn generate_for_new_project_with(
    member: &Path,
    doc: &Document,
    target: crawrad_codegen::AlvoGerador,
) -> Result<(), String> {
    use crawrad_codegen::Gerador as _;
    let has_locales = !crate::locales::read_all(member).is_empty();
    let _scope = crawrad_codegen::LocalesScope::new(has_locales);
    let _mobile = crawrad_codegen::MobileScope::new(mobile_crate_ident(member));
    let _schema = crawrad_codegen::SchemaCheckScope::new(
        member.join(crawrad_codegen::SCHEMA_SNAPSHOT_FILE).is_file(),
    );
    let current_form = doc
        .node(&doc.root)
        .and_then(|r| crawrad_codegen::identificador(r.name()).ok());
    let files = match current_form {
        Some(name) => {
            let project_forms = crawrad_codegen::ProjectForms::resolve_in(member, &name);
            let pkg = package_name_in(member);
            target.create_generator().generate_for_project(
                doc,
                &crawrad_codegen::ProjectGeneration {
                    crate_name: &pkg,
                    registry: catalog(),
                    bases: &[],
                    is_base: false,
                    project_forms: &project_forms,
                    main_doc: None,
                },
            )
        }
        None => target
            .create_generator()
            .gerar(doc, &package_name_in(member), catalog()),
    }
    .map_err(|e| format!("project created, but the code was not generated: {e}"))?;
    let files = with_project_icon(member, files);
    let files = with_project_locales(Some(member), files);
    crawrad_codegen::escrever(member, &files)
        .map_err(|e| format!("project created, but the code was not generated: {e}"))?;
    Ok(())
}

// ----------------------------------------------------------- the sentences

#[note("generator-generate-sentence")]
pub fn generate_sentence(saved: Option<&Path>, generation: String) -> String {
    match saved {
        Some(c) if !refused(&generation) => {
            format!("{} — {generation}", saved_sentence(c))
        }
        _ => generation,
    }
}

#[note("generator-saved-sentence")]
pub fn saved_sentence(path: &Path) -> String {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    format!("saved {name}")
}

#[note("generator-report-sentence")]
pub fn report_sentence(target: &str, destination: &Path, r: &crawrad_codegen::Relatorio) -> String {
    let mut sentence = format!(
        "generated for {} in {} — {} new, {} rewritten, {} kept, {} grown{}",
        target,
        destination.display(),
        r.criados.len(),
        r.reescritos.len(),
        r.preservados.len(),
        r.cresceram.len(),
        // Deleting a file is the only thing here that cannot be undone by
        // looking: when it happens, it shows.
        if r.removidos.is_empty() && r.renomeados.is_empty() {
            String::new()
        } else {
            format!(
                ", {} renamed, {} stale removed",
                r.renomeados.len(),
                r.removidos.len()
            )
        },
    );
    if let Some(pruning) = r.frase_da_poda() {
        sentence.push_str(&format!(" — {pruning}"));
    }
    sentence
}

#[note("generator-stale-note")]
pub fn stale_note(stale: &[PathBuf]) -> Option<String> {
    if stale.is_empty() {
        return None;
    }
    let names: Vec<String> = stale
        .iter()
        .map(|c| {
            c.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| c.display().to_string())
        })
        .collect();
    Some(format!(
        " — the Code tab still shows the old {} (unsaved edits kept)",
        names.join(", ")
    ))
}

#[note("generator-should-generate-on-save")]
pub fn should_generate_on_save(write_failed: bool, has_document: bool) -> bool {
    !write_failed && has_document
}

/// The project kind for the status bar (console or library when there is no form
/// and no UI target) and whether the project has no form.
pub fn project_kind_now(
    open: bool,
    has_forms: bool,
    has_binary: bool,
    ui_target_is_some: bool,
) -> (Option<&'static str>, bool) {
    let without_form = open && !has_forms;
    let kind = if has_binary { "console" } else { "library" };
    let kind = (without_form && !ui_target_is_some).then_some(kind);
    (kind, without_form)
}

// THE TESTS OF THIS MODULE ARE DECLARED HERE AGAIN, and the debt written in
// this spot is the reason they can be.
//
// It used to say: *"a shared module whose tests only compile from one of its
// two consumers is a module with its fixture in the wrong place. Closing it
// means moving `fixture` and `projeto_de_mentira` into a file of their own
// that both roots declare"*.
//
// ADR 0032 took the egui shell away, the debt came due, and the fixture is now
// `src/test/fixture/test.rs` — declared by the one root that is left.
#[cfg(test)]
#[path = "test/generator/test.rs"]
mod tests;
