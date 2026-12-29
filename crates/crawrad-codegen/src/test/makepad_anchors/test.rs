//! The Makepad target's anchors call: which controls follow the window,
//! with which rect and which anchors.

use super::{Placing, anchors_call};
use crate::targets::makepad::components;
use crawrad_ir::{Document, Rect, Value};
use crawrad_registry::Registry;
use std::collections::BTreeMap;

fn form() -> Document {
    let mut d = Document::new("form_main", "Form");
    let root = d.node_mut("form_main").unwrap();
    root.set_rect(Rect::new(0.0, 0.0, 640.0, 420.0));
    root.set_name("form_main");
    d
}

fn add(d: &mut Document, parent: &str, class: &str, name: &str, props: &[(&str, Value)]) {
    let r = Registry::builtin();
    let mut n = r
        .instantiate(class, name, Rect::new(20.0, 30.0, 100.0, 24.0))
        .unwrap();
    n.set_name(name);
    for (k, v) in props {
        n.props.insert((*k).into(), v.clone());
    }
    d.add_child(parent, n).unwrap();
}

fn anchors(left: bool, top: bool, right: bool, bottom: bool) -> Value {
    let mut m = BTreeMap::new();
    for (k, v) in [
        ("left", left),
        ("top", top),
        ("right", right),
        ("bottom", bottom),
    ] {
        m.insert(k.to_string(), Value::Bool(v));
    }
    Value::Map(m)
}

/// The line of the table that has the design of `name`.
fn row(p: &Placing, name: &str) -> String {
    let mut lines = p.table.lines();
    lines.find(|l| l.trim() == format!("// {name}"));
    lines.next().unwrap_or_default().trim().to_string()
}

fn call(d: &Document) -> Placing {
    let r = Registry::builtin();
    let emitted: Vec<_> = d.walk().into_iter().filter(|n| n.id != d.root).collect();
    anchors_call(&r, d, &emitted, false).unwrap()
}

#[test]
fn an_anchored_control_is_placed_on_every_geometry_change() {
    let mut d = form();
    let all = [("anchors", anchors(true, true, true, true))];
    add(&mut d, "form_main", "Edit", "edt", &all);
    let c = call(&d);
    for part in [
        "if let Event::WindowGeomChange(e) = event",
        "crawrad_runtime_makepad::anchors::on_screen(&e.new_geom)",
        "dvec2(640.0, 420.0)",
        "self.place_controls(cx);",
    ] {
        assert!(c.handle.contains(part), "{part}:\n{}", c.handle);
    }
    assert_eq!(
        row(&c, "edt"),
        "Designed { parent: None, bounds: [20.0, 30.0, 100.0, 24.0], anchors: Anchors { left: true, top: true, right: true, bottom: true } },"
    );
    for part in [
        "[self.form.edt.left, self.form.edt.top, self.form.edt.width, self.form.edt.height],",
        "[self.form.edt.left, self.form.edt.top, self.form.edt.width, self.form.edt.height] = now;",
        "place(cx, &self.ui.widget(id!(edt)), now);",
    ] {
        assert!(c.method.contains(part), "{part}:\n{}", c.method);
    }
}

#[test]
fn a_single_control_is_chosen_with_an_if() {
    let mut d = form();
    add(&mut d, "form_main", "Edit", "one", &[]);
    let method = call(&d).method;
    let body = "            if moved == 0 {\n                [self.form.one.left";
    assert!(
        method.contains(body) && !method.contains("match"),
        "{method}"
    );
    add(&mut d, "form_main", "Edit", "other", &[]);
    let method = call(&d).method;
    assert!(method.contains("            match moved {\n                0 => {"));
}

#[test]
fn an_aligned_control_follows_by_the_anchors_its_alignment_implies() {
    let mut d = form();
    add(
        &mut d,
        "form_main",
        "Panel",
        "pnl",
        &[("align", Value::Enum("Bottom".into()))],
    );
    let c = row(&call(&d), "pnl");
    let foot = "Anchors { left: true, top: false, right: true, bottom: true }";
    assert!(c.contains(foot), "{c}");
}

#[test]
fn what_is_not_drawn_has_no_box() {
    let mut d = form();
    let all = [("anchors", anchors(true, true, true, true))];
    add(&mut d, "form_main", "Timer", "tmr", &all);
    let c = call(&d);
    assert_eq!((c.table.as_str(), c.handle.as_str()), ("", ""));
    add(&mut d, "form_main", "Edit", "edt", &[]);
    let c = call(&d);
    assert!(c.table.contains("[Designed; 1]"), "{}", c.table);
}

/// **`place` reaches the widget that carries the rect**, for every class the
/// form draws: the instance named after the control is the one whose own
/// block holds `margin`, `width` and `height` (a `Label` is a `View` around
/// the label, and the `View` has the name). Moving any other widget would
/// leave the control where it was designed.
#[test]
fn every_drawn_class_carries_its_rect_on_the_widget_named_after_it() {
    let r = Registry::builtin();
    let mut checked = 0;
    for desc in r.all().filter(|d| d.emits_code) {
        let class = desc.class;
        if !desc.visual || desc.derived_geometry || class == "Form" {
            continue;
        }
        let mut d = form();
        let Some(mut n) = r.instantiate(class, "probe1", Rect::new(20.0, 30.0, 100.0, 24.0)) else {
            continue;
        };
        n.set_name("probe1");
        if d.add_child("form_main", n).is_err() {
            continue;
        }
        let node = d.node("probe1").unwrap();
        let dsl =
            crate::targets::makepad::components::emit_dsl(&d, &r, node, 20.0, 30.0, 100.0, 24.0)
                .unwrap();
        let start = dsl
            .find("probe1 = <")
            .unwrap_or_else(|| panic!("{class}: no widget named after the control:\n{dsl}"));
        // the widget's own block, up to its first nested widget
        let own = &dsl[start..];
        let own = &own[own.find('{').unwrap() + 1..];
        let own = own.split(" = <").next().unwrap();
        for key in ["margin: {left: 20", "width: 100", "height: 24"] {
            assert!(
                own.contains(key),
                "{class}: `{key}` is not on the named widget:\n{dsl}"
            );
        }
        checked += 1;
    }
    assert!(checked > 30, "only {checked} classes measured");
}

#[test]
fn a_control_follows_what_holds_it() {
    let mut d = form();
    let foot = [("anchors", anchors(false, false, true, true))];
    add(&mut d, "form_main", "Panel", "head", &[]);
    add(&mut d, "head", "Label", "status", &foot);
    add(&mut d, "form_main", "PageControl", "pages", &[]);
    add(&mut d, "pages", "TabSheet", "sheet", &[]);
    add(&mut d, "sheet", "Memo", "memo", &foot);
    add(&mut d, "form_main", "ToolBar", "bar", &[]);
    add(&mut d, "bar", "Button", "tool", &foot);
    let c = call(&d);
    // Where it is drawn: its own place in the panel, not in the form
    let status = row(&c, "status");
    assert!(
        status.contains("parent: Some(0), bounds: [20.0, 30.0,"),
        "{status}"
    );
    assert_eq!(row(&c, "sheet"), "", "a page is as large as its control");
    let memo = row(&c, "memo");
    assert!(memo.contains("parent: Some(2)"), "{memo}");
    // A bar puts its own buttons in a row
    let tool = row(&c, "tool");
    assert!(tool.contains("parent: None"), "{tool}");
    assert!(tool.contains("right: false, bottom: false"), "{tool}");
    let m = &c.method;
    assert!(m.contains("id!(head_dim)"), "{m}");
    assert!(
        m.contains("id!(pages.pages_body)), [0.0, 24.0, now[2], now[3] - 24.0]"),
        "{m}"
    );
    assert!(!m.contains("tabs_header"), "the strip is at the top:\n{m}");

    let bottom = Value::Enum("tpBottom".into());
    let pages = d.node_mut("pages").unwrap();
    pages.props.insert("tab_position".into(), bottom);
    let m = call(&d).method;
    assert!(
        m.contains("id!(pages.tabs_header)), [0.0, now[3] - 24.0"),
        "{m}"
    );
}

/// Every control the form draws has its box in its own struct, first where
/// the design put it.
#[test]
fn every_drawn_control_can_be_moved_by_code() {
    let r = Registry::builtin();
    let mut checked = 0;
    for desc in r.all().filter(|d| d.emits_code) {
        let class = desc.class;
        if !super::has_widget(&r, class) || matches!(class, "Form" | "TabSheet") {
            continue;
        }
        let at = Rect::new(20.0, 30.0, 100.0, 24.0);
        let Some(n) = r.instantiate(class, "probe1", at) else {
            continue;
        };
        let mut d = form();
        if d.add_child("form_main", n).is_err() {
            continue;
        }
        assert!(super::has_box(&r, class), "{class} has no box");
        let structs = components::component_structs(&d, &r);
        let code = structs.split(&components::opening(class)).nth(1).unwrap();
        let code = code.split("\n}\n").next().unwrap();
        assert_eq!(code.matches("pub width:").count(), 1, "{class}:\n{code}");
        let node = d.node("probe1").unwrap();
        let first = components::emit_default_com(&r, &d, node);
        let start = format!("{class} {{ left: 20.0, top: 30.0, width: 100.0, height: 24.0");
        assert!(first.starts_with(&start), "{first}");
        checked += 1;
    }
    assert!(checked > 30, "only {checked} classes measured");
}

#[test]
fn an_anchored_paint_box_paints_at_its_live_size() {
    use crate::Gerador;
    use crate::targets::makepad::GeradorMakepad;

    let reg = Registry::builtin();

    let mut d = form();
    add(
        &mut d,
        "form_main",
        "PaintBox",
        "pbx",
        &[("anchors", anchors(true, true, true, true))],
    );
    d.node_mut("pbx")
        .unwrap()
        .events
        .insert("on_paint".into(), "pbx_paint".into());

    let files = GeradorMakepad.gerar(&d, "meu_app", &reg).unwrap();
    let designer = &files
        .iter()
        .find(|f| f.caminho.ends_with("form_main.designer.rs"))
        .unwrap()
        .conteudo;

    assert!(
        designer
            .contains("Canvas::new(self.form.pbx.width.max(1.0), self.form.pbx.height.max(1.0)"),
        "the canvas is as large as the box:\n{designer}"
    );
    assert!(designer.contains("self.sync_ui(cx);\n            self.ui.redraw(cx);"));

    let mut d_btn = form();
    add(
        &mut d_btn,
        "form_main",
        "Button",
        "btn",
        &[("anchors", anchors(true, true, true, true))],
    );
    let files_btn = GeradorMakepad.gerar(&d_btn, "meu_app", &reg).unwrap();
    let designer_btn = &files_btn
        .iter()
        .find(|f| f.caminho.ends_with("form_main.designer.rs"))
        .unwrap()
        .conteudo;

    let mut d_plain = form();
    add(&mut d_plain, "form_main", "Button", "btn", &[]);
    let files_plain = GeradorMakepad.gerar(&d_plain, "meu_app", &reg).unwrap();
    let designer_plain = &files_plain
        .iter()
        .find(|f| f.caminho.ends_with("form_main.designer.rs"))
        .unwrap()
        .conteudo;

    assert_eq!(
        designer_btn.matches("self.sync_ui(cx);").count(),
        designer_plain.matches("self.sync_ui(cx);").count(),
        "anchored Button should not add self.sync_ui(cx); inside anchors:\n{designer_btn}"
    );
}

#[test]
fn an_anchored_speed_button_carries_its_glyph() {
    let mut d = form();
    add(
        &mut d,
        "form_main",
        "SpeedButton",
        "sbt",
        &[("anchors", anchors(true, false, false, true))],
    );
    let c = call(&d).method;
    assert!(
        c.contains("place(cx, &self.ui.widget(id!(sbt_glyph)), now);"),
        "{c}"
    );

    let mut d_btn = form();
    add(
        &mut d_btn,
        "form_main",
        "Button",
        "btn",
        &[("anchors", anchors(true, false, false, true))],
    );
    let c_btn = call(&d_btn).method;
    assert!(!c_btn.contains("_glyph"), "{c_btn}");
}

#[test]
fn every_main_window_behaves_like_a_windows_window() {
    // #404/#405: no anchors, nothing on the form -- still a real window.
    use crate::Gerador;
    use crate::targets::makepad::GeradorMakepad;
    let reg = Registry::builtin();
    let files = GeradorMakepad.gerar(&form(), "meu_app", &reg).unwrap();
    let designer = &files
        .iter()
        .find(|f| f.caminho.ends_with("form_main.designer.rs"))
        .unwrap()
        .conteudo;
    for want in [
        "max = <CrawradCaptionMax> {}",
        "close = <CrawradCaptionClose> {}",
        "crawrad_runtime_makepad::window::keep_off_taskbar();",
        "crawrad_runtime_makepad::caption::show_maximized(cx, &self.ui, e.new_geom.is_fullscreen);",
        "crawrad_runtime_makepad::caption::make_room(cx, &self.ui, dvec2(",
    ] {
        assert!(designer.contains(want), "missing `{want}`:\n{designer}");
    }
}

#[test]
fn a_stretched_label_keeps_the_size_it_has_now() {
    // #589: each update of the form put it back in the size it was designed with.
    use crate::Gerador;
    use crate::targets::makepad::GeradorMakepad;
    let mut d = form();
    let both = [("anchors", anchors(true, true, true, false))];
    add(&mut d, "form_main", "Label", "lbl", &both);
    let reg = Registry::builtin();
    let files = GeradorMakepad.gerar(&d, "meu_app", &reg).unwrap();
    let designer = files
        .iter()
        .find(|f| f.caminho.ends_with("form_main.designer.rs"));
    let code = &designer.unwrap().conteudo;
    assert!(
        code.contains("size: (f64::from(self.form.lbl.width.max(1.0)), f64::from(self.form.lbl.height.max(1.0))),"),
        "{code}"
    );
}
