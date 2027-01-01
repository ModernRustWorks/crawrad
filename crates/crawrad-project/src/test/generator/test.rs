//! Generating is testable without a screen, and this file is the proof.
//!
//! Everything measured here used to be reachable only by opening the IDE: the
//! whole round trip lived in a method of the `egui` shell's `Ide`, and
//! building one asks for a window and a video context. What the suite could
//! reach were the pieces — the plan, the sentences — and never the **door**:
//! flush, pre-pass, plan, unlink, write, reload, in that order.
//!
//! No `cargo` is started anywhere in here. A folder, a document and the
//! generator are enough to measure every law this module carries, and calling
//! `cargo new` would cost five seconds per test to prove exactly the same
//! thing.
//!
//! The fixture is [`crate::fixture::mock_project`], and it is
//! borrowed on purpose rather than copied: it is the same setup the shell's
//! own generation tests use — the first generation already on disk, with the
//! empty stub the generator writes — and a second copy of it would be the
//! fixture drifting in silence the day the stub changes shape.

// NOT `use super::*`, because this module is no longer a child of
// `generator.rs`: it is declared by `main.rs`, which is where the fixture it
// borrows lives. The reason is written out at the bottom of `generator.rs`. So
// the module under test is named, and so is everything the parent's own `use`
// lines used to hand over for free.
use std::path::{Path, PathBuf};

use crawrad_doc::Command;

use crate::generator::*;

/// The handler the fixture links, and the shape its stub has on disk.
const HANDLER: &str = "btn_okClick";
const STUB: &str = "pub fn btn_okClick(&mut self) {";

/// The user's file of the fixture — the one that promises *"This file is
/// yours"*.
fn user_file(root: &Path) -> PathBuf {
    root.join("src/form_main.rs")
}

/// The generated half — rewritten whole on every generation.
fn designer_file(root: &Path) -> PathBuf {
    root.join("src/form_main.designer.rs")
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

/// What an editor did, said out loud so a test can charge it.
///
/// A spy and not the real code tab, for the same reason [`PendingEdits`]
/// exists: the trait is what both shells will implement, and a test that used
/// one of them would measure the wiring of one shell instead of the door.
enum Editing {
    /// Nothing was pending — the common case.
    Nothing,
    /// There was something, and this text went into the user's file. It writes
    /// on the **disk**, because that is the only way to tell whether the
    /// pre-pass ran before or after it.
    Typed(PathBuf, String),
    /// The write was refused: the file changed underneath, and generating on
    /// top would judge a disk the user does not control.
    Refused(String),
}

struct Spy {
    editing: Editing,
    /// What [`PendingEdits::reload`] will answer — the tabs left showing the
    /// old text.
    stale: Vec<PathBuf>,
    flushed: usize,
    reloaded: usize,
}

impl Spy {
    fn quiet() -> Self {
        Self {
            editing: Editing::Nothing,
            stale: Vec::new(),
            flushed: 0,
            reloaded: 0,
        }
    }

    fn typing(file: &Path, text: &str) -> Self {
        Self {
            editing: Editing::Typed(file.to_path_buf(), text.to_owned()),
            ..Self::quiet()
        }
    }

    fn refusing(reason: &str) -> Self {
        Self {
            editing: Editing::Refused(reason.to_owned()),
            ..Self::quiet()
        }
    }
}

impl PendingEdits for Spy {
    fn flush(&mut self) -> Result<Option<PathBuf>, String> {
        self.flushed += 1;
        match &self.editing {
            Editing::Nothing => Ok(None),
            Editing::Typed(path, text) => {
                std::fs::write(path, text).expect("the spy writing the editor's text");
                Ok(Some(path.clone()))
            }
            Editing::Refused(reason) => Err(reason.clone()),
        }
    }

    fn reload(&mut self) -> Vec<PathBuf> {
        self.reloaded += 1;
        std::mem::take(&mut self.stale)
    }
}

// ------------------------------------------------------------- the ordering

/// **THE ORDER GATE.** The pre-pass judges the disk the flush has just
/// written.
///
/// This is measured through the new door. The spy types a line into
/// the handler on disk; if [`prepare`] asked `vinculos_vencidos` first and
/// flushed afterwards, the pre-pass would still see the empty stub and condemn
/// the handler the user has just written.
#[test]
fn the_pre_pass_judges_the_disk_the_flush_has_just_written() {
    let (root, doc) = crate::fixture::mock_project("door-order");
    let typed = read(&user_file(&root)).replace(STUB, &format!("{STUB}\n        self.n += 1;"));
    let mut spy = Spy::typing(&user_file(&root), &typed);

    let plan =
        prepare(&root, &mut spy, &doc, "meu_app", EmptyHandlers::Remove).expect("the generation");

    assert_eq!(spy.flushed, 1, "the editor was not asked to write itself");
    assert!(
        plan.expired.is_empty(),
        "the pre-pass condemned the handler the user has just written — the \
         flush ran after it: {:?}",
        plan.expired.iter().map(|x| &x.handler).collect::<Vec<_>>()
    );
    assert_eq!(
        plan.saved.as_deref(),
        Some(user_file(&root).as_path()),
        "the bar has no way to say what was written without being asked"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// **THE NEGATIVE CONTROL**, and without it the test above proves nothing.
///
/// Same fixture, nobody typing: the stub must still be condemned. A fix that
/// simply switched the pruning off would leave the test above green and undo
/// the whole of ADR 0025.
#[test]
fn the_stub_nobody_touched_is_still_pruned() {
    let (root, doc) = crate::fixture::mock_project("door-control");
    let mut spy = Spy::quiet();

    let plan =
        prepare(&root, &mut spy, &doc, "meu_app", EmptyHandlers::Remove).expect("the generation");

    assert_eq!(
        plan.expired
            .iter()
            .map(|x| x.handler.as_str())
            .collect::<Vec<_>>(),
        vec![HANDLER],
        "the pruning of the empty handler stopped happening — this is ADR 0025 \
         undone"
    );
    assert!(
        plan.saved.is_none(),
        "a clean buffer was written anyway: rewriting an identical `.rs` moves \
         the `mtime` and cargo rebuilds the world on the next Run"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// ------------------------------------------------------------ the unlinking

/// The pre-pass proposes **one** transaction, and the shell applies it.
///
/// Two links and one transaction: undo is a single gesture, like the save that
/// triggered it. One per link would make the user press `Ctrl+Z` twice to undo
/// one `Ctrl+S`, and between the two steps a shared handler would sit with a
/// live link calling a method that had already left the file.
#[test]
fn every_expired_link_travels_in_one_transaction() {
    let (root, mut doc) = crate::fixture::mock_project("door-one-tx");
    // A second button, linked to the same empty handler file: two links, and
    // the fixture's first generation already wrote the stubs for both.
    let mut second = crawrad_ir::Node::new("btn2", "Button");
    second.set_name("btn_cancel");
    second.set_text("&Cancel");
    second.set_rect(crawrad_ir::Rect::new(140.0, 96.0, 96.0, 32.0));
    second
        .events
        .insert("on_click".into(), "btn_cancelClick".into());
    doc.add_child("form_main", second).expect("the button");
    // The stubs of both live on disk only after a generation that knows about
    // the two of them.
    let files = plan_for(&doc, "meu_app").expect("the plan with two buttons");
    crawrad_codegen::escrever(&root, &files).expect("writing the two stubs");

    let mut spy = Spy::quiet();
    let plan =
        prepare(&root, &mut spy, &doc, "meu_app", EmptyHandlers::Remove).expect("the generation");
    assert_eq!(
        plan.expired.len(),
        2,
        "both stubs are empty and both expired"
    );

    let tx = plan.unlink().expect("the unlinking of two empty handlers");
    assert_eq!(
        tx.commands.len(),
        2,
        "two links came back as {} transaction(s) worth of commands — undo \
         stopped being one gesture",
        tx.commands.len()
    );
    assert!(
        tx.commands
            .iter()
            .all(|c| matches!(c, Command::SetEvent { handler: None, .. })),
        "the unlinking wrote something other than clearing the event: {:?}",
        tx.commands
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// Nothing expired, **no transaction at all**.
///
/// An empty transaction would still be a step on the undo stack: the user
/// would press `Ctrl+Z` after a `Generate` and watch nothing happen.
#[test]
fn nothing_expired_means_no_transaction() {
    let (root, doc) = crate::fixture::mock_project("door-no-tx");
    let typed = read(&user_file(&root)).replace(STUB, &format!("{STUB}\n        self.n += 1;"));
    let mut spy = Spy::typing(&user_file(&root), &typed);
    let plan =
        prepare(&root, &mut spy, &doc, "meu_app", EmptyHandlers::Remove).expect("the generation");
    assert!(plan.unlink().is_none());
    let _ = std::fs::remove_dir_all(&root);
}

// ----------------------------------------------------------- the whole door

/// The round trip: prune, write, and **say so**.
///
/// The three halves that used to be measurable only with the IDE open: the
/// `fn` leaves the user's file, the designer stops calling it, and the bar
/// counts the pruning. Silence here is what looks like the IDE eating code.
#[test]
fn the_whole_door_prunes_writes_and_reports() {
    let (root, doc) = crate::fixture::mock_project("door-round-trip");
    let mut spy = Spy::quiet();
    let plan =
        prepare(&root, &mut spy, &doc, "meu_app", EmptyHandlers::Remove).expect("the generation");

    let sentence = write(&root, plan, &mut spy);

    assert!(
        !refused(&sentence),
        "the generation refused, and Run will not launch: {sentence}"
    );
    assert!(
        sentence.contains("1 empty handler removed"),
        "the bar did not count the pruning that just happened: {sentence}"
    );
    let unit = read(&user_file(&root));
    let designer = read(&designer_file(&root));
    assert!(
        !unit.contains(HANDLER) && !designer.contains(HANDLER),
        "the pruned handler's name survived on disk:\nunit:\n{unit}\ndesigner:\n{designer}"
    );
    assert_eq!(
        spy.reloaded, 1,
        "the editor was not reloaded after the generation rewrote the files \
         underneath it"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// **ADR 0010: the user's code is never overwritten, it only grows.**
///
/// The most expensive thing this door could get wrong, and the one that no
/// test reached before: the round trip, twice, with a hand-written line in
/// between.
#[test]
fn the_user_file_is_never_overwritten_only_grown() {
    let (root, doc) = crate::fixture::mock_project("door-ownership");
    // The user types inside the handler — that is what keeps the link alive,
    // and it is what must survive the next generation.
    let mine = read(&user_file(&root)).replace(
        STUB,
        &format!("{STUB}\n        // mine, and it stays\n        self.n += 1;"),
    );
    std::fs::write(user_file(&root), &mine).expect("the user typing in his own file");

    let mut spy = Spy::quiet();
    let plan =
        prepare(&root, &mut spy, &doc, "meu_app", EmptyHandlers::Remove).expect("the generation");
    let sentence = write(&root, plan, &mut spy);

    let after = read(&user_file(&root));
    assert!(
        after.contains("// mine, and it stays") && after.contains("self.n += 1;"),
        "the generation overwrote the user's file — this is ADR 0010 \
         undone:\n{after}"
    );
    assert!(
        sentence.contains("1 kept"),
        "the bar stopped showing the proof that the user's file was not \
         touched: {sentence}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// A shell **with no editor** generates — and this is the Makepad path.
///
/// The unit implementation is not a test convenience: a shell without a code
/// tab has nothing to flush and nothing to reload, and this is what the next
/// round wires up.
#[test]
fn a_shell_with_no_editor_can_generate() {
    let (root, doc) = crate::fixture::mock_project("door-no-editor");
    let mut no_editor = ();
    let plan = prepare(
        &root,
        &mut no_editor,
        &doc,
        "meu_app",
        EmptyHandlers::Remove,
    )
    .expect("the generation");
    assert!(plan.saved.is_none(), "there was no editor to write");
    let sentence = write(&root, plan, &mut no_editor);
    assert!(!refused(&sentence), "{sentence}");
    assert!(
        designer_file(&root).exists(),
        "the generation wrote nothing for a shell with no code tab"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// --------------------------------------------------------------- the refusals

/// A refused write **aborts the generation**, and `Run` can see it.
///
/// The file changed underneath — someone's editor open on the same file, which
/// ADR 0015 treats as a normal flow. Generating anyway would make the pre-pass
/// judge a disk the user does not control, and the pruning would take the
/// handler he has just written.
#[test]
fn a_refused_flush_aborts_before_anything_is_judged() {
    let (root, doc) = crate::fixture::mock_project("door-refused-flush");
    let mut spy = Spy::refusing("form_main.rs changed on disk");

    let Err(sentence) = prepare(&root, &mut spy, &doc, "meu_app", EmptyHandlers::Remove) else {
        panic!("generated on top of a file that changed underneath");
    };

    assert!(
        refused(&sentence),
        "Run will not abort with this sentence, and it launches cargo on top of \
         a generation that never happened: {sentence}"
    );
    assert!(
        sentence.contains("changed on disk"),
        "the refusal lost the reason on the way: {sentence}"
    );
    assert_eq!(spy.reloaded, 0, "nothing was written, nothing to reload");
    let _ = std::fs::remove_dir_all(&root);
}

/// A plan that failed **writes nothing**, and does not touch the editor.
///
/// Reloading here would be the worst kind of wrong: the files on screen are
/// still the right ones, and reloading would throw away what is being typed
/// for a generation that did not happen.
#[test]
fn a_failed_plan_writes_nothing_and_reloads_nothing() {
    let (root, _doc) = crate::fixture::mock_project("door-failed-plan");
    let before = read(&designer_file(&root));
    let mut spy = Spy::quiet();
    let plan = Plan {
        saved: Some(user_file(&root)),
        expired: Vec::new(),
        files: Err(crawrad_codegen::Erro::SemRaiz),
        left: Vec::new(),
    };

    let sentence = write(&root, plan, &mut spy);

    assert!(refused(&sentence), "{sentence}");
    assert_eq!(spy.reloaded, 0, "the editor was reloaded for nothing");
    assert_eq!(
        read(&designer_file(&root)),
        before,
        "a failed plan reached the disk anyway"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// The bar names the tab that stayed showing the old text.
///
/// What could come back came back; what was dirty stayed, and is **named**.
/// Reloading over what is being typed would trade a silent loss for another
/// one, and staying silent about it would leave the user editing a file the
/// generation has already rewritten.
#[test]
fn the_bar_names_the_tab_left_showing_old_text() {
    let (root, doc) = crate::fixture::mock_project("door-stale-tab");
    let mut spy = Spy::quiet();
    spy.stale = vec![designer_file(&root)];
    let plan =
        prepare(&root, &mut spy, &doc, "meu_app", EmptyHandlers::Remove).expect("the generation");

    let sentence = write(&root, plan, &mut spy);

    assert!(
        sentence.contains("the Code tab still shows the old form_main.designer.rs"),
        "the tab kept showing text the generation had already replaced, and \
         nothing said so: {sentence}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// Nothing stale, nothing said. A bar that says it in every generation teaches
/// people not to read the bar.
#[test]
fn a_clean_reload_says_nothing() {
    assert!(stale_note(&[]).is_none());
}

// --------------------------------------------------------- the first project

/// The project born a second ago comes with its code — and with the user's
/// file.
///
/// a classic RAD IDE hands you `Unit1.pas` already written. Measured in the IDE: create a
/// project, double click a `Button`, and get the invitation screen instead of
/// the handler.
#[test]
fn a_new_project_is_born_with_its_code() {
    let root = crate::fixture::folder("door-new-project");
    let mut doc = crawrad_ir::Document::new("form_main", "Form");
    doc.node_mut("form_main")
        .expect("the root")
        .set_rect(crawrad_ir::Rect::new(0.0, 0.0, 480.0, 320.0));
    doc.validate().expect("the document");

    generate_for_new_project(&root, &doc).expect("the first generation");

    assert!(
        user_file(&root).exists() && designer_file(&root).exists(),
        "the project was created without code in src/"
    );

    // And the second time it does NOT overwrite the user's half: the ownership
    // rule belongs to `escrever`, and it applies with or without a pre-pass.
    std::fs::write(user_file(&root), "// written by hand\n").expect("the user's file");
    generate_for_new_project(&root, &doc).expect("the second generation");
    // It only GROWS: what the person wrote stays first and untouched, and the
    // form's data struct it lacked is added after it (#372).
    let grown = read(&user_file(&root));
    assert!(
        grown.starts_with("// written by hand\n"),
        "creating over an existing folder overwrote the user's file: {grown}"
    );
    assert!(
        grown.contains("pub struct FormMainData {}"),
        "the user's file did not gain the form's data struct: {grown}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// ------------------------------------------------------------- the manifest

/// The package name comes from the manifest, and `app` when there is none.
///
/// Refusing to generate because of an unreadable `Cargo.toml` would trade a
/// crooked name for no code at all — and the name is what the generated `use`
/// is written with.
#[test]
fn the_package_name_comes_from_the_manifest_or_falls_back() {
    let root = crate::fixture::folder("door-manifest");
    assert_eq!(
        package_name_in(&root),
        "app",
        "a member with no manifest must still generate"
    );
    std::fs::write(
        root.join(crate::workspace::MANIFEST),
        "[package]\nname = \"meu_app\"\nedition = \"2021\"\n",
    )
    .expect("the manifest");
    assert_eq!(package_name_in(&root), "meu_app");
    let _ = std::fs::remove_dir_all(&root);
}

/// The refusal is spelled in **one** place, and `Run` reads exactly that.
///
/// The prefix written twice is the family of the shortcut that disagreed with
/// its own tooltip (ADR 0011); here the price is `Run` launching cargo over a
/// generation that did not happen.
#[test]
fn every_refusal_carries_the_prefix_run_looks_for() {
    assert!(refused(&refusal("no form open")));
    assert!(refused(&refusal(NO_MEMBER)));
    assert!(refused(&refusal(NO_DOCUMENT)));
    assert!(
        !refused("saved form_main.rs — generated for egui in C:/work/app"),
        "a generation that worked was read as a refusal, and Run stopped \
         launching"
    );
}

/// **A form three levels down sees its whole chain**: the bases
/// come nearest first, and a cycle stops the walk instead of looping.
#[test]
fn the_bases_load_as_a_chain_and_a_cycle_stops() {
    let dir = std::env::temp_dir().join(format!("crawrad-bases-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let form = |name: &str, inherits: Option<&str>| {
        let mut doc = crawrad_ir::Document::new(name, "Form");
        doc.set_inherits(inherits);
        doc.save(dir.join("src").join(format!("{name}.crawform")))
            .unwrap();
        doc
    };
    form("form_a", None);
    form("form_b", Some("form_a"));
    let c = form("form_c", Some("form_b"));
    let roots =
        |bases: Vec<crawrad_ir::Document>| bases.into_iter().map(|b| b.root).collect::<Vec<_>>();
    assert_eq!(
        roots(super::load_bases(Some(&dir), &c)),
        ["form_b", "form_a"]
    );
    assert!(
        super::load_bases(None, &c).is_empty(),
        "no folder, no bases"
    );

    form("form_a", Some("form_c"));
    assert_eq!(
        roots(super::load_bases(Some(&dir), &c)),
        ["form_b", "form_a"],
        "the walk stops where the chain comes back to the form"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// **A form's project has a target only once it was generated**: until
/// then rust-analyzer cannot analyse it (the owner's Ctrl+Space that
/// opened and closed, 01/10/2026).
#[test]
fn a_member_has_a_target_only_with_main_or_lib() {
    let dir = std::env::temp_dir().join(format!("crawrad-target-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src").join("form_main.rs"), "").unwrap();
    assert!(!super::has_a_target(&dir), "a form alone is not a target");
    std::fs::write(dir.join("src").join("main.rs"), "fn main() {}").unwrap();
    assert!(super::has_a_target(&dir));
    std::fs::remove_file(dir.join("src").join("main.rs")).unwrap();
    std::fs::write(dir.join("src").join("lib.rs"), "").unwrap();
    assert!(super::has_a_target(&dir));
    let _ = std::fs::remove_dir_all(&dir);
}

/// **The framework is the project's**: `eframe` (or the egui runtime)
/// is egui, `makepad-widgets` (or the Makepad runtime) is Makepad, in any of
/// Cargo's spellings; a manifest naming neither has no framework.
#[test]
fn the_framework_comes_from_the_dependencies() {
    use crawrad_codegen::AlvoGerador::{Egui, Makepad};
    let deps = |body: &str| format!("[package]\nname = \"app\"\n\n[dependencies]\n{body}\n");
    assert_eq!(target_of_manifest(&deps("eframe = \"0.36\"")), Some(Egui));
    assert_eq!(
        target_of_manifest(&deps("makepad-widgets = \"1.0\"")),
        Some(Makepad)
    );
    assert_eq!(
        target_of_manifest(&deps("crawrad-runtime-makepad = { path = \"../r\" }")),
        Some(Makepad)
    );
    assert_eq!(
        target_of_manifest(&deps("eframe.workspace = true")),
        Some(Egui)
    );
    assert_eq!(target_of_manifest(&deps("serde = \"1\"")), None);
    // both frameworks: the runtime decides (the example app carries eframe too)
    let both = "makepad-widgets = \"1.0.0\"
eframe = \"0.36\"";
    assert_eq!(target_of_manifest(&deps(both)), None);
    let runtime = format!(
        "{both}
crawrad-runtime-makepad = {{ path = \"../r\" }}"
    );
    assert_eq!(target_of_manifest(&deps(&runtime)), Some(Makepad));
    // a name that only starts like a framework is not one
    assert_eq!(target_of_manifest(&deps("eframe-extras = \"1\"")), None);
}

/// Reopening a SLINT project must answer Slint, not the default.
///
/// This read two booleans until 28/11/2026, so a Slint manifest answered `None`,
/// `active_target()` stayed on its default of Makepad, and the Object Inspector
/// listed Makepad's properties for a project created as Slint. The New Project
/// dialog set the target correctly and reopening the project threw it away.
#[test]
fn a_slint_project_is_recognised_when_it_is_reopened() {
    use crawrad_codegen::AlvoGerador::{Makepad, Slint};
    let deps = |body: &str| {
        format!(
            "[package]
name = \"app\"

[dependencies]
{body}
"
        )
    };

    // What `dependencies.rs` actually writes into a generated Slint project.
    let generated = "slint = \"1.9\"
crawrad-runtime = { path = \"../crawrad-runtime\" }
crawrad-runtime-slint = { path = \"../crawrad-runtime-slint\" }";
    assert_eq!(target_of_manifest(&deps(generated)), Some(Slint));

    // The toolkit alone, for a project written by hand.
    assert_eq!(target_of_manifest(&deps("slint = \"1.9\"")), Some(Slint));
    assert_eq!(
        target_of_manifest(&deps("slint.workspace = true")),
        Some(Slint)
    );

    // The ambiguity rule did not get looser by growing a third target.
    let two = "slint = \"1.9\"
makepad-widgets = \"1.0.0\"";
    assert_eq!(target_of_manifest(&deps(two)), None);
    // ...and our own runtime crate still settles it.
    let settled = format!(
        "{two}
crawrad-runtime-makepad = {{ path = \"../r\" }}"
    );
    assert_eq!(target_of_manifest(&deps(&settled)), Some(Makepad));

    // A name that merely starts with the toolkit's is not the toolkit.
    assert_eq!(target_of_manifest(&deps("slint-interpreter = \"1\"")), None);
}

/// [`project_target`] reads the member's manifest; no manifest, no framework.
#[test]
fn the_project_target_reads_the_member_manifest() {
    let dir = std::env::temp_dir().join(format!("crawrad-framework-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(project_target(&dir), None);
    std::fs::write(
        dir.join("Cargo.toml"),
        "[dependencies]\neframe = \"0.36\"\n",
    )
    .unwrap();
    assert_eq!(
        project_target(&dir),
        Some(crawrad_codegen::AlvoGerador::Egui)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn project_kind_now_distinguishes_console_and_library() {
    assert_eq!(
        project_kind_now(true, false, true, false),
        (Some("console"), true)
    );
    assert_eq!(
        project_kind_now(true, false, false, false),
        (Some("library"), true)
    );
    assert_eq!(project_kind_now(true, true, true, false), (None, false));
    assert_eq!(project_kind_now(true, false, true, true), (None, true));
}

#[test]
fn plan_with_locales_directory_adds_locales_module_to_plan() {
    let (root, doc) = crate::fixture::mock_project("locales-plan");
    let mut spy = Spy::quiet();

    // 1. Without locales/: plan does not contain src/locales.rs
    let plan_without = prepare(&root, &mut spy, &doc, "my_app", EmptyHandlers::Remove)
        .expect("plan without locales");
    let files_without = plan_without.files.expect("files without locales");
    assert!(
        !files_without
            .iter()
            .any(|f| f.caminho == Path::new("src/locales.rs"))
    );

    // 2. With locales/de.toml: plan holds src/locales.rs with de entry
    let locales_dir = root.join("locales");
    std::fs::create_dir_all(&locales_dir).unwrap();
    std::fs::write(
        locales_dir.join("de.toml"),
        "\"form_main.btn_ok.text\" = { text = \"OK\", from = \"OK\" }\n",
    )
    .unwrap();

    let plan_with =
        prepare(&root, &mut spy, &doc, "my_app", EmptyHandlers::Remove).expect("plan with locales");
    let files_with = plan_with.files.expect("files with locales");
    let locales_file = files_with
        .iter()
        .find(|f| f.caminho == Path::new("src/locales.rs"))
        .expect("plan must hold src/locales.rs");
    assert_eq!(locales_file.dono, crawrad_codegen::Dono::Gerador);
    assert!(locales_file.conteudo.contains("\"de\""));
    assert!(locales_file.conteudo.contains("\"form_main.btn_ok.text\""));
    assert!(locales_file.conteudo.contains("\"OK\""));

    // 3. `cargo fmt --check` has nothing to say about what was written
    std::fs::write(root.join("src/a_form.crawform"), "{}").unwrap();
    let makepad = crawrad_codegen::AlvoGerador::Makepad;
    generate_for_new_project_with(&root, &doc, makepad).expect("written");
    // the user's files are the user's to format
    for form in ["form_main.rs", "a_form.rs", "a_form.designer.rs"] {
        std::fs::write(root.join("src").join(form), "// mine\n").unwrap();
    }
    let out = std::process::Command::new("rustfmt")
        .args(["--check", "--edition", "2024"])
        .arg(root.join("src/main.rs"))
        .output()
        .expect("rustfmt runs");
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{said}");

    let _ = std::fs::remove_dir_all(&root);
}

/// A `<project>/<package>` pair in a temporary folder, outside the repository.
fn scratch_project(tag: &str) -> (PathBuf, PathBuf) {
    let root = std::env::temp_dir().join(format!("crawrad-refresh-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let member = root.join("pg2");
    std::fs::create_dir_all(&member).unwrap();
    (root, member)
}

fn current_runtime_path(manifest_dir: &Path, name: &str) -> String {
    crawrad_codegen::dependencies::manifest_path(
        manifest_dir,
        &crawrad_codegen::dependencies::caminho_local_crate(name),
    )
    .display()
    .to_string()
    .replace('\\', "/")
}

const STALE_MEMBER: &str = "# my project\n\
[dependencies]\n\
makepad-widgets = \"1.0\"\n\
\n\
crawrad-runtime = { path = \"../../../crawrad-visible/crates/crawrad-runtime\" }\n\
crawrad-runtime-makepad = { path = \"../../../crawrad-visible/crates/crawrad-runtime-makepad\" }\n\
# mine, keep\n\
my-own = { path = \"../../../crawrad-visible/crates/my-own\" }\n\
serde = \"1\"\n";

#[test]
fn refresh_moves_a_stale_member_runtime_path_to_the_current_one() {
    let (root, member) = scratch_project("member");
    std::fs::write(member.join("Cargo.toml"), STALE_MEMBER).unwrap();

    assert!(refresh_owned_dependencies(&member).is_empty());

    let after = read(&member.join("Cargo.toml"));
    let line = format!(
        "crawrad-runtime-makepad = {{ path = \"{}\" }}\n",
        current_runtime_path(&member, "crawrad-runtime-makepad")
    );
    assert!(after.contains(&line), "{after}");
    assert!(!after.contains("crawrad-visible/crates/crawrad-runtime"));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn refresh_moves_a_stale_workspace_patch_to_the_current_one() {
    let (root, member) = scratch_project("workspace");
    std::fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"pg2\"]\n\n[patch.crates-io]\nmakepad-platform = { path = \"../../crawrad-visible/vendor/makepad-platform\" }\n",
    )
    .unwrap();

    assert!(refresh_owned_dependencies(&member).is_empty());

    let expected = crawrad_codegen::dependencies::patch_makepad_platform_at(&root);
    assert!(!expected.is_empty(), "this checkout must vendor makepad");
    let after = read(&root.join("Cargo.toml"));
    // The crate the project had no line for comes too, once.
    assert!(expected.contains("makepad-draw"), "{expected}");
    assert!(after.contains(expected.trim_start()), "{after}");
    assert!(!after.contains("crawrad-visible"));
    refresh_owned_dependencies(&member);
    assert_eq!(read(&root.join("Cargo.toml")), after);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn refresh_keeps_developer_dependencies_comments_and_blank_lines() {
    let (root, member) = scratch_project("keep");
    std::fs::write(member.join("Cargo.toml"), STALE_MEMBER).unwrap();

    refresh_owned_dependencies(&member);

    let after = read(&member.join("Cargo.toml"));
    for kept in [
        "# my project\n[dependencies]\nmakepad-widgets = \"1.0\"\n\ncrawrad-runtime = ",
        "# mine, keep\nmy-own = { path = \"../../../crawrad-visible/crates/my-own\" }\nserde = \"1\"\n",
    ] {
        assert!(after.contains(kept), "{after}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn refresh_does_not_rewrite_a_manifest_that_is_already_current() {
    let (root, member) = scratch_project("twice");
    let manifest = member.join("Cargo.toml");
    std::fs::write(&manifest, STALE_MEMBER).unwrap();

    refresh_owned_dependencies(&member);
    let first = std::fs::read(&manifest).unwrap();
    let stamp = std::fs::metadata(&manifest).unwrap().modified().unwrap();
    refresh_owned_dependencies(&member);

    assert_eq!(std::fs::read(&manifest).unwrap(), first);
    assert_eq!(
        std::fs::metadata(&manifest).unwrap().modified().unwrap(),
        stamp
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn refresh_leaves_missing_manifests_alone() {
    let (root, member) = scratch_project("missing");

    assert!(refresh_owned_dependencies(&member).is_empty());

    assert!(!member.join("Cargo.toml").exists());
    assert!(!root.join("Cargo.toml").exists());
    let _ = std::fs::remove_dir_all(&root);
}

/// **Through the door the IDE actually uses.** The five tests above call
/// `refresh_owned_dependencies` directly, so every one of them stays green
/// with the call removed from `write` -- measured, 1281 passing with the fix
/// dead. That is the very defect this branch is about: code that exists and
/// never runs. This one generates a project the way the IDE does, and reads
/// the manifest afterwards.
#[test]
fn generating_a_project_refreshes_its_runtime_paths() {
    let (root, doc) = crate::fixture::mock_project("refresh-through-write");
    std::fs::write(root.join("Cargo.toml"), STALE_MEMBER).unwrap();

    let plan =
        prepare(&root, &mut (), &doc, "meu_app", EmptyHandlers::Remove).expect("the generation");
    let _ = write(&root, plan, &mut ());

    let after = read(&root.join("Cargo.toml"));
    assert!(
        !after.contains("crawrad-visible/crates/crawrad-runtime"),
        "generation left the stale runtime path behind:
{after}"
    );
    assert!(
        after.contains("my-own = { path = \"../../../crawrad-visible/crates/my-own\" }"),
        "and it must not have touched the developer's own:
{after}"
    );
}

#[test]
fn missing_sibling_form_files_are_generated_without_touching_existing_user_file() {
    let (root, doc) = crate::fixture::mock_project("missing-sibling");
    let mut sibling = crawrad_ir::Document::new("form_order", "Form");
    let sibling_root = sibling.node_mut("form_order").expect("root exists");
    sibling_root.set_rect(crawrad_ir::Rect::new(0.0, 0.0, 400.0, 300.0));
    sibling_root.set_name("form_order");
    sibling_root.set_text("Order");
    sibling
        .save(root.join("src/form_order.crawform"))
        .expect("save sibling crawform");

    let plan = prepare(&root, &mut (), &doc, "meu_app", EmptyHandlers::Remove).expect("prepare");
    let sentence = write(&root, plan, &mut ());
    assert!(!refused(&sentence), "unexpected refusal: {sentence}");
    assert!(root.join("src/form_order.designer.rs").is_file());
    assert!(root.join("src/form_order.rs").is_file());

    // An existing sibling user file must not be overwritten if its designer is removed.
    let custom_user = "// keep my sibling code\n";
    std::fs::write(root.join("src/form_order.rs"), custom_user).expect("write custom sibling");
    std::fs::remove_file(root.join("src/form_order.designer.rs")).expect("remove designer");

    let plan2 =
        prepare(&root, &mut (), &doc, "meu_app", EmptyHandlers::Remove).expect("prepare again");
    let sentence2 = write(&root, plan2, &mut ());
    assert!(!refused(&sentence2), "unexpected refusal: {sentence2}");
    assert!(root.join("src/form_order.designer.rs").is_file());
    assert_eq!(read(&root.join("src/form_order.rs")), custom_user);

    // The code an older CrawRAD wrote for it gives way to today's.
    let designer = root.join("src/form_order.designer.rs");
    let today = read(&designer);
    std::fs::write(&designer, "// written by an older version\n").expect("write the old one");
    let plan = prepare(&root, &mut (), &doc, "meu_app", EmptyHandlers::Remove).expect("prepare");
    write(&root, plan, &mut ());
    assert_eq!(read(&designer), today);
    assert_eq!(read(&root.join("src/form_order.rs")), custom_user);

    // One that can no longer be generated keeps its code, and the sentence says it.
    let order = root.join("src/form_order.crawform");
    std::fs::write(&order, "{ not a form").expect("break it");
    let plan = prepare(&root, &mut (), &doc, "meu_app", EmptyHandlers::Remove).expect("prepare");
    let sentence = write(&root, plan, &mut ());
    assert!(!refused(&sentence), "{sentence}");
    assert!(
        sentence.contains("Kept the code it had: form 'form_order'"),
        "{sentence}"
    );
    assert_eq!(read(&designer), today);

    let _ = std::fs::remove_dir_all(&root);
}

/// The Explorer asks for its plan each time it is drawn: with forty forms, writing the
/// code of all of them took two seconds of every frame.
#[test]
fn the_explorer_does_not_generate_the_forms_that_have_their_files() {
    let (root, doc) = crate::fixture::mock_project("explorer-siblings");
    let order = root.join("src/form_order.crawform");
    let sibling = crawrad_ir::Document::new("form_order", "Form");
    sibling.save(&order).expect("save sibling crawform");
    let designer = Path::new("src/form_order.designer.rs");
    let preview = || preview_plan(Some(&root), &doc, &|_| None);
    let has = |files: &[crawrad_codegen::Arquivo]| files.iter().any(|f| f.caminho == designer);

    // One without its files is in it: the Explorer shows what is to be written.
    assert!(has(&preview().expect("a plan")));

    let all = || prepare(&root, &mut (), &doc, "meu_app", EmptyHandlers::Remove).expect("prepare");
    write(&root, all(), &mut ());
    std::fs::write(root.join(designer), "// written by an older version\n").expect("the old one");
    let (whole, light) = (all().files.expect("a plan"), preview().expect("a plan"));
    assert!(has(&whole), "Generate brings it up to date");
    assert!(!has(&light), "the Explorer does not ask for it");
    let lines = |files| crate::explorer_model::intersect(files, &root);
    assert_eq!(lines(&light), lines(&whole), "and shows the same");

    // Broken, it is not the open form's to answer for while its files are there.
    std::fs::write(&order, "{ not a form").expect("break it");
    assert!(preview().is_ok());
    std::fs::remove_file(root.join(designer)).expect("remove designer");
    let why = preview().expect_err("the program needs it").to_string();
    assert!(why.contains("form_order"), "{why}");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn corrupt_sibling_form_returns_refusal_naming_the_form() {
    let (root, doc) = crate::fixture::mock_project("corrupt-sibling");
    std::fs::write(root.join("src/form_broken.crawform"), "{ not valid json").expect("write bad");

    let plan = prepare(&root, &mut (), &doc, "meu_app", EmptyHandlers::Remove).expect("prepare");
    let sentence = write(&root, plan, &mut ());
    assert!(refused(&sentence), "expected refusal, got: {sentence}");
    assert!(
        sentence.contains("form_broken"),
        "refusal should name the failing form: {sentence}"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn keep_empty_handlers_preserves_existing_empty_stub_when_wiring_another() {
    let (root, mut doc) = crate::fixture::mock_project("keep-empty-handlers");
    let mut second = crawrad_ir::Node::new("btn2", "Button");
    second.set_name("btn_cancel");
    second.set_text("&Cancel");
    second.set_rect(crawrad_ir::Rect::new(140.0, 96.0, 96.0, 32.0));
    second
        .events
        .insert("on_click".into(), "btn_cancelClick".into());
    doc.add_child("form_main", second).expect("the button");

    let plan_keep = prepare(&root, &mut (), &doc, "meu_app", EmptyHandlers::Keep)
        .expect("prepare keeping handlers");
    assert!(
        plan_keep.expired.is_empty(),
        "EmptyHandlers::Keep must not expire any binding: {:?}",
        plan_keep.expired
    );
    let files_keep = plan_keep.files.as_ref().expect("planned files");
    let planned_user = files_keep
        .iter()
        .find(|f| f.caminho == Path::new("src/form_main.rs"))
        .expect("planned user file");
    assert!(
        planned_user.adicoes.iter().any(|a| a.nome_da_fn == HANDLER),
        "planned user file must still contain {HANDLER}"
    );

    let sentence = write(&root, plan_keep, &mut ());
    assert!(!refused(&sentence), "unexpected refusal: {sentence}");
    let disk_user = read(&user_file(&root));
    assert!(
        disk_user.contains(HANDLER) && disk_user.contains("btn_cancelClick"),
        "writing with Keep must preserve {HANDLER} and add btn_cancelClick:\n{disk_user}"
    );

    let plan_remove = prepare(&root, &mut (), &doc, "meu_app", EmptyHandlers::Remove)
        .expect("prepare removing handlers");
    let expired_names: Vec<&str> = plan_remove
        .expired
        .iter()
        .map(|d| d.handler.as_str())
        .collect();
    assert!(
        expired_names.contains(&HANDLER),
        "EmptyHandlers::Remove must name {HANDLER} in expired: {expired_names:?}"
    );

    let _ = std::fs::remove_dir_all(&root);
}

/// A game kept the CrawRAD it was created with, whatever was fixed since.
#[test]
fn generate_game_moves_the_game_to_the_current_runtime() {
    let (root, member) = scratch_project("game");
    let manifest = format!("[package]\nname = \"pg2\"\nversion = \"0.1.0\"\n\n{STALE_MEMBER}");
    std::fs::write(member.join("Cargo.toml"), manifest).unwrap();
    let flow = crate::project_template::starter_game_flow();
    std::fs::write(member.join("pg2.crawflow"), flow.to_json().unwrap()).unwrap();

    let said = generate_game(&member).expect("a game").expect("generated");

    assert!(!said.contains("Could not"), "{said}");
    let after = read(&member.join("Cargo.toml"));
    assert!(
        !after.contains("crawrad-visible/crates/crawrad-runtime"),
        "{after}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn generate_game_follows_the_edited_flow_and_keeps_user_code() {
    let member = std::env::temp_dir().join(format!("crawrad-gengame-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&member);
    std::fs::create_dir_all(member.join("src/game")).unwrap();
    std::fs::write(
        member.join("Cargo.toml"),
        "[package]\nname = \"edgame\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    let mut flow = crate::project_template::starter_game_flow();
    crawrad_game::add_scene(&mut flow, Some("Bonus")).unwrap();
    crawrad_game::add_transition(
        &mut flow,
        "Playing",
        "Bonus",
        crawrad_game::Trigger::Timer(3.0),
    )
    .unwrap();
    std::fs::write(member.join("edgame.crawflow"), flow.to_json().unwrap()).unwrap();
    std::fs::write(
        member.join("src/game/playing.rs"),
        "// my own code\npub fn playing_update() {}\n",
    )
    .unwrap();

    let said = generate_game(&member)
        .expect("a game member")
        .expect("generated");
    assert!(said.contains("edgame.crawflow"), "{said}");
    let flow_rs = read(&member.join("src/game/flow.rs"));
    assert!(
        flow_rs.contains("Bonus"),
        "the new scene is in the generated flow:\n{flow_rs}"
    );
    let playing = read(&member.join("src/game/playing.rs"));
    assert!(
        playing.contains("// my own code"),
        "the user's file was rewritten:\n{playing}"
    );

    let says = |title: &str| {
        let flow_rs = read(&member.join("src/game/flow.rs"));
        flow_rs.contains(&format!("vec2(800.0, 600.0), title: \"{title}\""))
    };
    assert!(
        says("Edgame"),
        "the name of the project, written as a title"
    );
    crate::project_options::save(&member, "Dusk Drive", None).unwrap();
    generate_game(&member).expect("a game").expect("generated");
    assert!(says("Dusk Drive"), "the title of Project Options");
    assert!(crate::workspace::has_flow(&member));
    assert!(!refused(&with_no_form(&member)));

    std::fs::write(member.join("edgame.crawflow"), "{ not json").unwrap();
    assert!(generate_game(&member).expect("still a game").is_err());
    assert!(refused(&with_no_form(&member)));
    let _ = std::fs::remove_dir_all(&member);
}

/// The examples live in the source they use: Run must not leave them changed.
#[test]
fn a_project_inside_the_source_it_uses_keeps_its_paths() {
    let (root, _) = scratch_project("in_source");
    let member = root.join("checkout/examples/games/g/g");
    let runtime = root.join("checkout/crates/crawrad-runtime");
    std::fs::create_dir_all(&member).unwrap();
    std::fs::create_dir_all(&runtime).unwrap();
    let own =
        "[dependencies]\ncrawrad-runtime = { path = \"../../../../crates/crawrad-runtime\" }\n";
    std::fs::write(member.join("Cargo.toml"), own).unwrap();

    // No runtime there: the path is an old one, and it moves.
    refresh_owned_dependencies(&member);
    assert_ne!(read(&member.join("Cargo.toml")), own);

    std::fs::write(member.join("Cargo.toml"), own).unwrap();
    std::fs::write(runtime.join("Cargo.toml"), "[package]\n").unwrap();
    assert!(refresh_owned_dependencies(&member).is_empty());
    assert_eq!(read(&member.join("Cargo.toml")), own);
    let _ = std::fs::remove_dir_all(&root);
}
