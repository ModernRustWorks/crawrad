//! An heir generates its base's code, and one field more: itself.

use super::*;
use crate::AlvoGerador;
use crawrad_ir::Rect;

/// Every native class a person can place.
fn bases() -> Vec<&'static str> {
    let placeable = |d: &&ComponentDesc| !d.palette.is_empty();
    let reg = Registry::builtin();
    let mut all: Vec<_> = reg.all().filter(placeable).map(|d| d.class).collect();
    all.sort_unstable();
    all
}

/// The catalogue with a component `Mine` that inherits from `base`.
fn with_heir_of(base: &str) -> Registry {
    let mut reg = Registry::builtin();
    let mut heir = crawrad_registry::sample_price_edit();
    heir.class = "Mine".into();
    heir.inherits = Some(base.into());
    heir.crate_module = "mine".into();
    reg.register_external(heir).expect("Mine registers");
    reg
}

/// A form with one `class` on it, called `it`, placed as its base is.
fn form(reg: &Registry, class: &str, base: &str) -> Document {
    let mut doc = Document::new("form1", "Form");
    let mut node = reg
        .instantiate(base, "it", Rect::new(8.0, 8.0, 120.0, 90.0))
        .expect("placed");
    node.set_name("it");
    node.class = class.into();
    doc.add_child("form1", node).unwrap();
    doc
}

/// The generated files as text, without the line that stamps the document.
fn code(target: AlvoGerador, doc: &Document, reg: &Registry) -> Result<String, String> {
    use crate::Gerador as _;
    let files = target
        .create_generator()
        .gerar(doc, "app", reg)
        .map_err(|e| e.to_string())?;
    let lines = files.iter().flat_map(|f| f.conteudo.lines());
    Ok(lines
        .filter(|l| !l.contains("form: ") && !l.contains("it_ext"))
        .collect::<Vec<_>>()
        .join("\n"))
}

#[test]
fn an_heir_of_any_base_generates_what_its_base_does() {
    for target in [AlvoGerador::Makepad, AlvoGerador::Egui, AlvoGerador::Slint] {
        for base in bases() {
            // A SpinEdit's code calls the heir's hooks, so it is its own.
            if base == "SpinEdit" {
                continue;
            }
            let reg = with_heir_of(base);
            let plain = code(target, &form(&reg, base, base), &reg);
            let heir = code(target, &form(&reg, "Mine", base), &reg);
            assert_eq!(heir, plain, "{target:?}: an heir of {base}");
        }
    }
}

#[test]
fn the_app_keeps_the_heirs_own_value_beside_its_base() {
    use crate::Gerador as _;
    let reg = with_heir_of("Panel");
    let doc = form(&reg, "Mine", "Panel");
    for target in [AlvoGerador::Makepad, AlvoGerador::Egui] {
        let files = target.create_generator().gerar(&doc, "app", &reg).unwrap();
        let all: String = files.iter().map(|f| f.conteudo.as_str()).collect();
        assert!(all.contains("pub it: Panel,"), "{target:?}");
        assert!(all.contains("pub it_ext: mine::Mine,"), "{target:?}");
    }
}

#[test]
fn heirs_are_known_only_while_their_form_is_generated() {
    let reg = with_heir_of("Panel");
    let doc = form(&reg, "Mine", "Panel");
    let alone = as_bases(&doc, &reg).into_owned();
    let panel = alone.node("it").unwrap();
    assert_eq!(panel.class, "Panel");
    assert!(own_desc(&reg, panel).is_none());
    {
        let _during = Translated::new(&doc, &[], &reg);
        assert_eq!(own_desc(&reg, panel).map(|d| d.class), Some("Mine"));
        let other = Document::new("form1", "Form");
        drop(Translated::new(&other, &[], &reg));
        assert!(own_desc(&reg, panel).is_some(), "the outer form is back");
    }
    assert!(own_desc(&reg, panel).is_none());
}

#[test]
fn a_form_without_heirs_is_not_copied() {
    let reg = Registry::builtin();
    let doc = form(&reg, "Panel", "Panel");
    assert!(matches!(as_bases(&doc, &reg), Cow::Borrowed(_)));
}
