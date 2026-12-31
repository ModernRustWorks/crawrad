use super::*;
use crawrad_doc::command::Command;
use crawrad_doc::{Doc, Transaction};
use crawrad_ir::Rect;
use crawrad_project::recover::{Mirror, pending};

const WIDTH: f32 = 731.0;

fn project(tag: &str) -> (PathBuf, PathBuf) {
    let root = std::env::temp_dir().join(format!("crawrad-lost-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    let form = root.join("src/form_main.crawform");
    let ir = Document::new("form_main", "Form");
    form_file::save(&ir, &form).unwrap();
    (root, form)
}

/// The form open and saved, as the IDE has it before a change.
fn opened(form: &Path) -> HostModel {
    let mut host = HostModel::default();
    let doc = Doc::new(Document::load(form).unwrap());
    let revision = doc.revision();
    host.open_form(doc, Some(form.to_path_buf()));
    host.set_saved_revision(revision);
    host
}

fn widen(host: &mut HostModel) {
    let doc = host.doc_mut().unwrap();
    let root = doc.ir().root.clone();
    let rect = Rect::new(0.0, 0.0, WIDTH, 300.0);
    let change = Transaction::user("Resize").with(Command::SetRect { node: root, rect });
    doc.apply(change).unwrap();
}

fn width(host: &HostModel) -> f32 {
    let ir = host.doc().unwrap().ir();
    ir.node(&ir.root).and_then(|n| n.rect()).unwrap().w
}

fn copy(host: &HostModel, root: &Path) {
    let mut mirror = Mirror::default();
    mirror.follow(Some(root));
    mirror.copy(&host.unsaved_texts()).unwrap();
}

#[test]
fn a_form_changed_and_not_saved_comes_back_after_a_crash() {
    let (root, form) = project("form");
    let on_disk = std::fs::read_to_string(&form).unwrap();
    let mut host = opened(&form);
    assert!(!host.has_unsaved_work());
    widen(&mut host);
    assert!(
        host.has_unsaved_work(),
        "a form counts, with no file edited"
    );
    std::thread::sleep(std::time::Duration::from_millis(30));
    copy(&host, &root);
    drop(host); // the IDE is gone, with nothing saved

    assert_eq!(pending(&root).len(), 1, "it is offered");
    let mut mirror = Mirror::default();
    mirror.follow(Some(&root));
    let mut host = HostModel::default();
    let back = host.recover(mirror.answer(Vec::new(), false));
    assert_eq!((back.forms, back.files.len()), (1, 0));
    assert_eq!(width(&host), WIDTH);
    assert!(host.any_form_dirty(), "it waits to be saved");
    assert_eq!(host.active_file(), Some(form.as_path()));
    assert_eq!(std::fs::read_to_string(&form).unwrap(), on_disk);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_form_behind_another_is_copied_too_and_a_saved_one_is_not() {
    let (root, form) = project("behind");
    let mut host = opened(&form);
    widen(&mut host);
    let other = root.join("src/form_other.crawform");
    host.open_form(Doc::new(Document::new("form_other", "Form")), Some(other));
    let revision = host.doc().unwrap().revision();
    host.set_saved_revision(revision);
    let files: Vec<_> = host.unsaved_texts().into_iter().map(|(f, _)| f).collect();
    assert_eq!(files, [form]);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn one_copy_and_several_are_said_apart() {
    assert_eq!(copies_were(1, "discarded"), "1 recovery copy discarded");
    assert_eq!(copies_were(0, "recovered"), "0 recovery copies recovered");
}

#[test]
fn the_form_already_open_is_replaced_and_not_opened_twice() {
    let (root, form) = project("twice");
    let mut changed = opened(&form);
    widen(&mut changed);
    let mut host = opened(&form);
    host.recover(changed.unsaved_texts());
    assert_eq!((host.forms().len(), width(&host)), (1, WIDTH));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_damaged_copy_is_refused_says_why_and_is_kept() {
    let (root, form) = project("damaged");
    let code = root.join("src/form_main.rs");
    let mut host = opened(&form);
    std::thread::sleep(std::time::Duration::from_millis(30));
    let mut mirror = Mirror::default();
    mirror.follow(Some(&root));
    let cut = [(form.as_path(), "{\"root\": "), (code.as_path(), "// mine")];
    mirror.sync(cut).unwrap();

    let mut mirror = Mirror::default();
    mirror.follow(Some(&root));
    let back = host.recover(mirror.answer(Vec::new(), false));
    assert_eq!((back.forms, &back.files), (0, &vec![code]));
    assert!(back.said().starts_with("1 recovery copy recovered; "));
    assert!(back.said().contains("form_main.crawform was not: "));
    assert!(!host.any_form_dirty(), "the open form is untouched");

    mirror.keep(back.left());
    mirror.sync([]).unwrap();
    let left: Vec<_> = pending(&root).into_iter().map(|p| p.file).collect();
    assert_eq!(left, [Path::new("src/form_main.crawform")]);
    let _ = std::fs::remove_dir_all(&root);
}
