//! Tests for control font and effective font resolution.

use std::collections::BTreeMap;

use crawrad_ir::{Color, Document, Font, Rect, Value};
use crawrad_registry::Registry;
use crawrad_runtime::Runtime;

use crate::MakepadRuntime;
use crate::Transformacao;
use crate::canvas::{Brush, Layer, Mark, Probe, effective_font, paint_controls};
use crate::faces::Face;

const BOX: (f32, f32, f32, f32) = (10.0, 10.0, 200.0, 120.0);

fn probe_form_control(
    form_props: &[(&str, Value)],
    class: &str,
    ctl_props: &[(&str, Value)],
) -> Result<Vec<Mark>, String> {
    let mut doc = Document::new("form", "Form");
    if let Some(form) = doc.node_mut("form") {
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
        for (k, v) in form_props {
            form.props.insert((*k).to_string(), (*v).clone());
        }
    }
    let reg = Registry::builtin();
    let mut node = reg
        .instantiate(class, "probe", Rect::new(BOX.0, BOX.1, BOX.2, BOX.3))
        .ok_or_else(|| "the catalogue does not instantiate it".to_string())?;
    for (k, v) in ctl_props {
        node.props.insert((*k).to_string(), (*v).clone());
    }
    doc.add_child("form", node).map_err(|e| format!("{e:?}"))?;
    let mut rt = MakepadRuntime::new();
    rt.open(&doc).map_err(|e| format!("{e:?}"))?;
    let mut probe = Probe::default();
    let mut p = Brush::probing(&mut probe, Transformacao::new(0.0, 0.0, 1.0));
    paint_controls(
        &mut p,
        &rt.ctls,
        &rt.ordem,
        rt.modo,
        rt.form_rect,
        rt.form_font.as_ref(),
        rt.paper(),
    );
    Ok(probe.marks().to_vec())
}

#[test]
fn test_effective_font_without_font_prop() {
    let props = BTreeMap::new();
    let form_font = Font::new("Segoe UI", 12.0);
    assert_eq!(effective_font(&props, None), (None, None));
    assert_eq!(effective_font(&props, Some(&form_font)), (None, None));

    let mut other_props = BTreeMap::new();
    other_props.insert("text".into(), Value::Str("Hello".into()));
    assert_eq!(effective_font(&other_props, Some(&form_font)), (None, None));
}

#[test]
fn test_effective_font_parent_font_true() {
    let mut props = BTreeMap::new();
    props.insert("parent_font".into(), Value::Bool(true));
    props.insert(
        "font".into(),
        Value::Font(Font::new("Arial", 18.0).color(Color::rgb(0, 255, 0))),
    );

    let form_font = Font::new("Segoe UI", 14.0).color(Color::rgb(255, 0, 0));
    let (size, color) = effective_font(&props, Some(&form_font));
    assert_eq!(size, Some(14.0));
    assert_eq!(color, Some([1.0, 0.0, 0.0, 1.0]));

    // Without a form font, resolves to (None, None)
    assert_eq!(effective_font(&props, None), (None, None));
}

#[test]
fn test_effective_font_parent_font_false() {
    let mut props = BTreeMap::new();
    props.insert("parent_font".into(), Value::Bool(false));
    props.insert(
        "font".into(),
        Value::Font(Font::new("Arial", 18.0).color(Color::rgb(0, 0, 255))),
    );

    let form_font = Font::new("Segoe UI", 14.0);
    let (size, color) = effective_font(&props, Some(&form_font));
    assert_eq!(size, Some(18.0));
    assert_eq!(color, Some([0.0, 0.0, 1.0, 1.0]));
}

#[test]
fn test_effective_font_size_zero_and_transparent_color() {
    let mut props = BTreeMap::new();
    props.insert("parent_font".into(), Value::Bool(false));
    props.insert(
        "font".into(),
        Value::Font(Font::new("Arial", 0.0).color(Color::transparent())),
    );

    let (size, color) = effective_font(&props, None);
    assert_eq!(size, None);
    assert_eq!(color, None);
}

#[test]
fn test_effective_font_parent_font_absent() {
    let mut props = BTreeMap::new();
    props.insert(
        "font".into(),
        Value::Font(Font::new("Arial", 16.0).color(Color::rgb(128, 0, 0))),
    );

    let form_font = Font::new("Segoe UI", 10.0);
    let (size, color) = effective_font(&props, Some(&form_font));
    assert_eq!(size, Some(16.0));
    assert_eq!(color, Some([128.0 / 255.0, 0.0, 0.0, 1.0]));
}

#[test]
fn test_probe_label_font_size_18_and_parent_font_false() {
    let marks = probe_form_control(
        &[],
        "Label",
        &[
            ("font", Value::Font(Font::new("Segoe UI", 18.0))),
            ("parent_font", Value::Bool(false)),
        ],
    )
    .expect("probe label");

    let text_mark = marks
        .iter()
        .find(|m| m.layer == Layer::Text)
        .expect("text mark");
    assert_eq!(text_mark.font_size, Some(18.0));

    let theme_marks = probe_form_control(&[], "Label", &[]).expect("probe theme label");
    let theme_text_mark = theme_marks
        .iter()
        .find(|m| m.layer == Layer::Text)
        .expect("theme text mark");
    assert!(
        text_mark.rect.size.x > theme_text_mark.rect.size.x,
        "size 18 mark width ({}) must be wider than theme width ({})",
        text_mark.rect.size.x,
        theme_text_mark.rect.size.x
    );
}

#[test]
fn test_probe_label_parent_font_true_with_form_font_14() {
    let marks = probe_form_control(
        &[("font", Value::Font(Font::new("Segoe UI", 14.0)))],
        "Label",
        &[("parent_font", Value::Bool(true))],
    )
    .expect("probe label");

    let text_mark = marks
        .iter()
        .find(|m| m.layer == Layer::Text)
        .expect("text mark");
    assert_eq!(text_mark.font_size, Some(14.0));
}

#[test]
fn test_probe_label_size_zero_yields_none() {
    let marks = probe_form_control(
        &[],
        "Label",
        &[
            ("font", Value::Font(Font::new("Segoe UI", 0.0))),
            ("parent_font", Value::Bool(false)),
        ],
    )
    .expect("probe label");

    let text_mark = marks
        .iter()
        .find(|m| m.layer == Layer::Text)
        .expect("text mark");
    assert_eq!(text_mark.font_size, None);
}

#[test]
fn test_probe_label_font_colour_alpha_gt_zero() {
    let red = Color::rgb(255, 0, 0);
    let marks = probe_form_control(
        &[],
        "Label",
        &[
            ("font", Value::Font(Font::new("Segoe UI", 12.0).color(red))),
            ("parent_font", Value::Bool(false)),
        ],
    )
    .expect("probe label");

    let text_mark = marks
        .iter()
        .find(|m| m.layer == Layer::Text)
        .expect("text mark");
    assert_eq!(text_mark.color, [1.0, 0.0, 0.0, 1.0]);
}

#[test]
fn test_probe_disabled_control_dim_colour_kept() {
    let red = Color::rgb(255, 0, 0);
    let marks = probe_form_control(
        &[],
        "Label",
        &[
            ("enabled", Value::Bool(false)),
            ("font", Value::Font(Font::new("Segoe UI", 12.0).color(red))),
            ("parent_font", Value::Bool(false)),
        ],
    )
    .expect("probe label");

    let text_mark = marks
        .iter()
        .find(|m| m.layer == Layer::Text)
        .expect("text mark");
    assert_ne!(text_mark.color, [1.0, 0.0, 0.0, 1.0]);
    assert_eq!(text_mark.color, crate::components::comum::MAKEPAD_TEXT_DIM);
}

#[test]
fn test_probe_grid_column_title_font_and_cell_font() {
    let mut doc = Document::new("form", "Form");
    if let Some(form) = doc.node_mut("form") {
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
    }
    let reg = Registry::builtin();
    let mut grid_node = reg
        .instantiate("Grid", "grid1", Rect::new(10.0, 10.0, 400.0, 300.0))
        .expect("Grid instantiates");
    grid_node.set_name("grid1");

    let mut col_node = reg
        .instantiate("GridColumn", "col1", Rect::new(0.0, 0.0, 28.0, 28.0))
        .expect("GridColumn instantiates");
    col_node.set_name("col1");
    col_node
        .props
        .insert("field".into(), Value::Str("name".into()));
    col_node.props.insert(
        "title_font".into(),
        Value::Font(Font::new("Segoe UI", 16.0)),
    );
    col_node
        .props
        .insert("font".into(), Value::Font(Font::new("Segoe UI", 12.0)));
    grid_node.children.push(col_node.id.clone());
    doc.nodes.insert(col_node.id.clone(), col_node);
    doc.add_child("form", grid_node).expect("grid goes in form");

    let mut rt = MakepadRuntime::new();
    rt.open(&doc).expect("open document");

    let mut rows = BTreeMap::new();
    rows.insert(
        "grid1".to_string(),
        crawrad_ir::design_rows::GridRows::Ready {
            sample: crawrad_ir::design_rows::Sample {
                columns: vec!["name".into()],
                kinds: vec!["TEXT".into()],
                rows: vec![vec![Some("Alice".into())]],
                total: 1,
            },
            table: "users".into(),
            file: None,
        },
    );
    rt.set_design_rows(rows);

    let mut probe = Probe::default();
    let mut p = Brush::probing(&mut probe, Transformacao::new(0.0, 0.0, 1.0));
    paint_controls(
        &mut p,
        &rt.ctls,
        &rt.ordem,
        rt.modo,
        rt.form_rect,
        rt.form_font.as_ref(),
        rt.paper(),
    );

    let header_mark = probe
        .marks()
        .iter()
        .find(|m| m.layer == Layer::Text && m.text.as_deref() == Some("Name"))
        .expect("header text mark");
    assert_eq!(header_mark.font_size, Some(16.0));

    let cell_mark = probe
        .marks()
        .iter()
        .find(|m| m.layer == Layer::Text && m.text.as_deref() == Some("Alice"))
        .expect("cell text mark");
    assert_eq!(cell_mark.font_size, Some(12.0));
}

/// A canvas probe test showing that a wrapped cell produces two text marks on two lines.
#[test]
fn canvas_probe_wrapped_cell_produces_two_text_marks_on_two_lines() {
    let mut doc = Document::new("form", "Form");
    if let Some(form) = doc.node_mut("form") {
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
    }
    let reg = Registry::builtin();
    let mut grid_node = reg
        .instantiate("Grid", "grid1", Rect::new(10.0, 10.0, 400.0, 300.0))
        .expect("Grid instantiates");
    grid_node.set_name("grid1");
    grid_node
        .props
        .insert("default_row_height".into(), Value::Int(48));

    let mut col_node = reg
        .instantiate("GridColumn", "col1", Rect::new(0.0, 0.0, 28.0, 28.0))
        .expect("GridColumn instantiates");
    col_node.set_name("col1");
    col_node
        .props
        .insert("field".into(), Value::Str("title".into()));
    col_node.props.insert("width".into(), Value::Int(60));
    col_node.props.insert("word_wrap".into(), Value::Bool(true));
    grid_node.children.push(col_node.id.clone());
    doc.nodes.insert(col_node.id.clone(), col_node);
    doc.add_child("form", grid_node).expect("grid goes in form");

    let mut rt = MakepadRuntime::new();
    rt.open(&doc).expect("open document");

    let mut rows = BTreeMap::new();
    rows.insert(
        "grid1".to_string(),
        crawrad_ir::design_rows::GridRows::Ready {
            sample: crawrad_ir::design_rows::Sample {
                columns: vec!["title".into()],
                kinds: vec!["TEXT".into()],
                rows: vec![vec![Some("Hello World".into())]],
                total: 1,
            },
            table: "books".into(),
            file: None,
        },
    );
    rt.set_design_rows(rows);

    let mut probe = Probe::default();
    let mut p = Brush::probing(&mut probe, Transformacao::new(0.0, 0.0, 1.0));
    paint_controls(
        &mut p,
        &rt.ctls,
        &rt.ordem,
        rt.modo,
        rt.form_rect,
        rt.form_font.as_ref(),
        rt.paper(),
    );

    let cell_marks: Vec<_> = probe
        .marks()
        .iter()
        .filter(|m| {
            m.layer == Layer::Text
                && (m.text.as_deref() == Some("Hello") || m.text.as_deref() == Some("World"))
        })
        .collect();

    assert_eq!(
        cell_marks.len(),
        2,
        "wrapped cell must produce two text marks: {cell_marks:?}"
    );
    assert_eq!(cell_marks[0].text.as_deref(), Some("Hello"));
    assert_eq!(cell_marks[1].text.as_deref(), Some("World"));
    assert!(
        cell_marks[1].rect.pos.y > cell_marks[0].rect.pos.y,
        "second line must be below first line: y0={}, y1={}",
        cell_marks[0].rect.pos.y,
        cell_marks[1].rect.pos.y
    );
}

/// A grid whose address comes while the program runs still shows its columns.
#[test]
fn a_grid_with_no_rows_read_shows_the_columns_of_the_form() {
    let mut doc = Document::new("form", "Form");
    let form = doc.node_mut("form").expect("the root");
    form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
    let reg = Registry::builtin();
    let mut grid = reg
        .instantiate("Grid", "grid1", Rect::new(10.0, 10.0, 400.0, 300.0))
        .expect("Grid instantiates");
    let column = |id: &str, field: &str, width: i64| {
        let mut one = reg
            .instantiate("GridColumn", id, Rect::new(0.0, 0.0, 28.0, 28.0))
            .expect("GridColumn instantiates");
        one.props.insert("field".into(), Value::Str(field.into()));
        one.props.insert("width".into(), Value::Int(width));
        one
    };
    for one in [column("col1", "day", 60), column("col2", "note", 0)] {
        grid.children.push(one.id.clone());
        doc.nodes.insert(one.id.clone(), one);
    }
    doc.add_child("form", grid).expect("grid goes in form");
    let mut rt = MakepadRuntime::new();
    rt.open(&doc).expect("open document");

    let mut probe = Probe::default();
    let mut p = Brush::probing(&mut probe, Transformacao::new(0.0, 0.0, 1.0));
    paint_controls(
        &mut p,
        &rt.ctls,
        &rt.ordem,
        rt.modo,
        rt.form_rect,
        rt.form_font.as_ref(),
        rt.paper(),
    );
    let marks = probe.marks();
    assert_eq!(written(marks, "Day").rect.pos.x, 16.0);
    assert_eq!(written(marks, "Note").rect.pos.x, 76.0);
    // Nothing was read, so nothing is said about it.
    let said = |m: &&Mark| m.text.as_deref().is_some_and(|t| t.contains("design"));
    assert_eq!(marks.iter().find(said), None);
}

fn written(marks: &[Mark], text: &str) -> Mark {
    let found = marks.iter().find(|m| m.text.as_deref() == Some(text));
    found.cloned().expect("the text is on the canvas")
}

#[test]
fn a_label_is_written_in_its_own_face_or_in_the_forms() {
    let mut bold = Font::new("Segoe UI", 12.0);
    bold.bold = true;
    let own = [
        ("text", Value::Str("Title".into())),
        ("parent_font", Value::Bool(false)),
        ("font", Value::Font(bold.clone())),
    ];
    let marks = probe_form_control(&[], "Label", &own).expect("own font");
    assert_eq!(written(&marks, "Title").face, Face::Bold);

    let inherited = [
        ("text", Value::Str("Title".into())),
        ("parent_font", Value::Bool(true)),
    ];
    let marks = probe_form_control(&[("font", Value::Font(bold))], "Label", &inherited);
    let marks = marks.expect("the form's font");
    assert_eq!(written(&marks, "Title").face, Face::Bold);
    let marks = probe_form_control(&[], "Label", &inherited).expect("no font at all");
    assert_eq!(written(&marks, "Title").face, Face::Regular);
}

#[test]
fn a_label_sits_where_its_alignment_and_layout_say() {
    let at = |alignment: &str, layout: &str| {
        let props = [
            ("text", Value::Str("Title".into())),
            ("alignment", Value::Enum(alignment.into())),
            ("layout", Value::Enum(layout.into())),
        ];
        written(
            &probe_form_control(&[], "Label", &props).expect("a label"),
            "Title",
        )
        .rect
    };
    let first = at("taLeftJustify", "tlTop");
    assert_eq!((first.pos.x, first.pos.y), (10.0, 10.0));
    let last = at("taRightJustify", "tlBottom");
    assert_eq!(last.pos.x + last.size.x, 210.0);
    assert_eq!(last.pos.y + last.size.y, 130.0);
    let middle = at("taCenter", "tlCenter");
    assert_eq!(middle.pos.x + middle.size.x / 2.0, 110.0);
    assert_eq!(middle.pos.y + middle.size.y / 2.0, 70.0);
}

#[test]
fn a_label_that_wraps_takes_as_many_lines_as_it_needs() {
    let text = "one two three four five six seven eight nine ten";
    let props = [
        ("text", Value::Str(text.into())),
        ("word_wrap", Value::Bool(true)),
    ];
    let marks = probe_form_control(&[], "Label", &props).expect("a label");
    let lines: Vec<&str> = marks.iter().filter_map(|m| m.text.as_deref()).collect();
    assert!(lines.len() > 1, "{lines:?}");
    assert_eq!(lines.join(" "), text);
}

#[test]
fn a_container_paints_its_own_colours_and_outline() {
    let red = Color::rgb(255, 0, 0);
    let blue = Color::rgb(0, 0, 255);
    for class in ["Panel", "Card"] {
        let props = [
            ("text", Value::Str(String::new())),
            ("elevation", Value::Int(0)),
            ("show_header", Value::Bool(false)),
            ("parent_color", Value::Bool(false)),
            ("color", Value::Color(red)),
            ("border_color", Value::Color(blue)),
            ("border_width", Value::Int(3)),
        ];
        let boxes: Vec<Mark> = probe_form_control(&[], class, &props)
            .expect("a container")
            .into_iter()
            .filter(|m| m.layer == Layer::Box)
            .collect();
        assert_eq!(boxes.len(), 2, "{class}");
        assert_eq!(boxes[0].color, [0.0, 0.0, 1.0, 1.0], "{class}");
        assert_eq!(boxes[1].color, [1.0, 0.0, 0.0, 1.0], "{class}");
        assert_eq!(boxes[1].rect.size.x, 194.0, "{class}");
    }
}

/// The marks of a grid of 400 x 300 whose design-time rows are `rows`.
fn grid_marks(rows: crawrad_ir::design_rows::GridRows) -> Probe {
    let mut doc = Document::new("form", "Form");
    if let Some(form) = doc.node_mut("form") {
        form.set_rect(Rect::new(0.0, 0.0, 800.0, 600.0));
    }
    let grid = Registry::builtin()
        .instantiate("Grid", "grid1", Rect::new(10.0, 10.0, 400.0, 300.0))
        .expect("Grid instantiates");
    doc.add_child("form", grid).expect("grid goes in form");
    let mut rt = MakepadRuntime::new();
    rt.open(&doc).expect("open document");
    rt.set_design_rows(BTreeMap::from([("grid1".to_string(), rows)]));
    let mut probe = Probe::default();
    let mut p = Brush::probing(&mut probe, Transformacao::new(0.0, 0.0, 1.0));
    paint_controls(
        &mut p,
        &rt.ctls,
        &rt.ordem,
        rt.modo,
        rt.form_rect,
        rt.form_font.as_ref(),
        rt.paper(),
    );
    probe
}

/// The lines of the empty rows went across the words that say why there are none.
#[test]
fn no_line_crosses_what_a_grid_says_when_it_could_not_read() {
    use crawrad_ir::design_rows::{GridRows, Sample};
    let lines_in = |probe: &Probe, top: f64, bottom: f64| {
        let within = |y: f64| y > top && y < bottom;
        let marks = probe.marks().iter();
        marks
            .filter(|m| m.layer == Layer::Stroke && within(m.rect.pos.y))
            .count()
    };
    let offline = grid_marks(GridRows::Offline {
        columns: vec!["name".into()],
        reason: "database file not found".into(),
        table: "users".into(),
    });
    let words = offline.marks().iter().find(|m| {
        let text = m.text.as_deref().unwrap_or_default();
        text.starts_with("No rows at design time")
    });
    let words = words.expect("the reason is said").rect;
    let (top, bottom) = (words.pos.y - 8.0, words.pos.y + words.size.y + 8.0);
    assert_eq!(lines_in(&offline, top, bottom), 0);

    // A table with no rows still shows where they go
    let empty = grid_marks(GridRows::Ready {
        sample: Sample {
            columns: vec!["name".into()],
            kinds: vec!["TEXT".into()],
            rows: Vec::new(),
            total: 0,
        },
        table: "users".into(),
        file: None,
    });
    assert!(lines_in(&empty, top, bottom) > 0);
}
