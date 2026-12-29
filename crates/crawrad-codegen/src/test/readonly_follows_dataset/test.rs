//! Guard and coverage for issue #47: a bound control's effective `readonly`
//! must follow the dataset state (`declared_readonly || !adapter.state().can_modify()`),
//! `Grid` must honour `readonly` across all targets (both unbound and bound
//! `DataGrid`), and Slint's text controls must bind `read-only:` dynamically.
//!
//! # Principles enforced
//!
//! 1. **Dataset state drives `readonly`, never `enabled`** (carrying #74's rule
//!    and Slint's `TextInput` contract): a user browsing a record is READING it
//!    and must keep normal appearance, focus, caret, text selection, and copy.
//!    Bound controls (`Edit`, `CheckBox`, and dataset-bound `Grid`, plus any
//!    future bindable class in `Registry::builtin()`) derive their effective
//!    `readonly` from `declared_readonly || !adapter.state().get().can_modify()`.
//! 2. **A declared-readonly control stays read-only even in `Edit`/`Insert`**:
//!    dropping the `declared_readonly ||` half is caught.
//! 3. **`Grid` honours `readonly` everywhere**: unbound `StringGrid` and bound
//!    `DataGrid` in egui and Makepad both refuse edits without greying out or
//!    suppressing read-only browsing (row selection, hover tooltips, `OnGetText`,
//!    `OnDrawCell`), and Slint passes `readonly` through to its `Grid` and every
//!    `LineEdit` / `TextEdit` / `TextInput`.
//! 4. **The guard bites**: synthetic regressions for every failure mode are fed
//!    into the exact same guard helpers to prove each check fails on regressions.

use crawrad_ir::binding::{BindingDef, BindingMode};
use crawrad_ir::{Document, Rect, Value};
use crawrad_package::manifest::Manifest;
use crawrad_registry::Registry;

use crate::targets::slint::GeradorSlint;
use crate::{Gerador, GeradorMakepad, GeradorRxp};

fn catalog_with_portadb() -> Registry {
    let text = include_str!("../../../../../components/portadb-crawrad/manifest.json");
    let manifest: Manifest = serde_json::from_str(text).expect("valid portadb manifest");
    let mut reg = Registry::builtin();
    for comp in manifest.to_components().expect("portadb manifest converts") {
        reg.register_external(comp)
            .expect("registry accepts portadb component");
    }
    reg
}

#[derive(Debug, Clone)]
struct BoundControlExpectation {
    class: String,
    field: String,
    dataset: String,
    declared_readonly: bool,
    is_grid: bool,
}

/// Builds a form containing `conn1`, table-mode `dst1`, two instances of every
/// bindable built-in class (`readonly = false` and `readonly = true`), and two
/// `Grid`s bound to `dst1` (`readonly = false` and `readonly = true`, with both
/// display hooks and edit hooks wired).
fn form_with_all_bound_controls(reg: &Registry) -> (Document, Vec<BoundControlExpectation>) {
    let mut doc = Document::new("form_main", "Form");
    {
        let root = doc.node_mut("form_main").expect("root form");
        root.set_rect(Rect::new(0.0, 0.0, 900.0, 720.0));
        root.set_name("form_main");
        root.set_text("Dataset ReadOnly Guard");
    }

    let mut conn = reg
        .instantiate("Connection", "conn1", Rect::new(8.0, 8.0, 28.0, 28.0))
        .expect("Connection instantiates");
    conn.set_name("conn1");
    conn.props
        .insert("url".to_string(), Value::Str("sqlite://guard.db".into()));
    doc.add_child("form_main", conn).expect("add conn1");

    let mut dst = reg
        .instantiate("Dataset", "dst1", Rect::new(40.0, 8.0, 28.0, 28.0))
        .expect("Dataset instantiates");
    dst.set_name("dst1");
    dst.props
        .insert("connection".to_string(), Value::Ref("conn1".into()));
    dst.props
        .insert("table".to_string(), Value::Str("clients".into()));
    doc.add_child("form_main", dst).expect("add dst1");

    let mut expected = Vec::new();
    let mut y = 48.0;

    // Dynamically discover EVERY built-in class that declares a bindable property.
    for desc in reg.all() {
        let Some(bindable) = desc.props.iter().find(|p| p.bindable) else {
            continue;
        };
        for (suffix, declared_ro) in [("rw", false), ("ro", true)] {
            let field = format!("{}_{suffix}", desc.prefix);
            let mut node = reg
                .instantiate(desc.class, &field, Rect::new(16.0, y, 180.0, 24.0))
                .expect("bindable control instantiates");
            node.set_name(&field);
            node.props
                .insert("readonly".to_string(), Value::Bool(declared_ro));
            node.set_binding(
                bindable.key,
                BindingDef::new("dst1", BindingMode::TwoWay).with_field("name"),
            );
            doc.add_child("form_main", node).expect("add bound control");
            expected.push(BoundControlExpectation {
                class: desc.class.to_string(),
                field,
                dataset: "dst1".to_string(),
                declared_readonly: declared_ro,
                is_grid: false,
            });
            y += 30.0;
        }
    }

    // Add both writable-when-editing and declared-readonly Grids bound to `dst1`.
    for (suffix, declared_ro) in [("rw", false), ("ro", true)] {
        let field = format!("grd_{suffix}");
        let mut grid = reg
            .instantiate("Grid", &field, Rect::new(220.0, y, 420.0, 160.0))
            .expect("Grid instantiates");
        grid.set_name(&field);
        grid.props
            .insert("data_source".to_string(), Value::Ref("dst1".into()));
        grid.props
            .insert("readonly".to_string(), Value::Bool(declared_ro));
        doc.add_child("form_main", grid).expect("add bound grid");

        // Attach a column with read hooks (hint, on_get_text, on_draw_cell)
        // AND edit hooks (on_validate, on_button_click) to prove read hooks stay
        // live while browsing and edit hooks are gated by `!readonly`.
        let col_id = format!("{field}_col_name");
        let mut col = reg
            .instantiate("GridColumn", &col_id, Rect::new(0.0, 0.0, 28.0, 28.0))
            .expect("GridColumn instantiates");
        col.set_name(&col_id);
        col.props
            .insert("field".to_string(), Value::Str("name".into()));
        col.props
            .insert("title_hint".to_string(), Value::Str("Full name".into()));
        col.events
            .insert("on_get_text".to_string(), format!("{field}_get_text"));
        col.events
            .insert("on_draw_cell".to_string(), format!("{field}_draw_cell"));
        col.events
            .insert("on_validate".to_string(), format!("{field}_validate"));
        col.events
            .insert("on_button_click".to_string(), format!("{field}_btn_click"));
        doc.add_child(&field, col).expect("add GridColumn");

        expected.push(BoundControlExpectation {
            class: "Grid".to_string(),
            field,
            dataset: "dst1".to_string(),
            declared_readonly: declared_ro,
            is_grid: true,
        });
        y += 170.0;
    }

    doc.validate().expect("valid bound guard document");
    (doc, expected)
}

fn generate_designer(generator: &dyn Gerador, doc: &Document, reg: &Registry) -> String {
    generator
        .gerar(doc, "guard_ro_ds", reg)
        .expect("generation succeeds")
        .into_iter()
        .find(|f| f.caminho.to_string_lossy().contains("designer"))
        .expect("designer file")
        .conteudo
}

/// Checks that every bound control derives its effective `readonly` from
/// `declared_readonly || !adapter.state().get().can_modify()`, never disables
/// the control via `.enabled`, and (for bound `Grid`s) pushes `.readonly` to
/// the runtime widget via `set_read_only(...)`.
fn check_bound_readonly_follows_dataset(
    designer: &str,
    target: &str,
    form_prefix: &str,
    controls: &[BoundControlExpectation],
) -> Vec<String> {
    let mut violations = Vec::new();

    for ctrl in controls {
        let f = &ctrl.field;
        let ds = &ctrl.dataset;
        let declared_field = format!("{f}_declared_readonly");

        // 1. Effective readonly assignment must combine declared_readonly with `!can_modify()`.
        let lhs = format!("{form_prefix}{f}.readonly =");
        let ro_line = designer.lines().find(|l| l.trim_start().starts_with(&lhs));
        match ro_line {
            None => violations.push(format!(
                "[{target}] {} ({f}): missing `{lhs} ...` driven by dataset state",
                ctrl.class
            )),
            Some(line) => {
                let has_declared =
                    line.contains(&format!("self.{declared_field}")) && line.contains("||");
                let has_can_modify = line.contains(&format!("self.{ds}_adapter"))
                    && [".can_modify()", ".takes_changes(", ".takes_rows("]
                        .iter()
                        .any(|asks| line.contains(asks));
                if !has_declared {
                    violations.push(format!(
                        "[{target}] {} ({f}): readonly assignment omits `self.{declared_field} ||`: `{}`",
                        ctrl.class,
                        line.trim()
                    ));
                }
                if !has_can_modify {
                    violations.push(format!(
                        "[{target}] {} ({f}): readonly assignment does not follow `{ds}_adapter` `can_modify()`: `{}`",
                        ctrl.class,
                        line.trim()
                    ));
                }
            }
        }

        // 2. Declared-readonly backing field must be initialized to the designer value.
        let init_ok = if target == "makepad" {
            let expected_attr = if ctrl.declared_readonly {
                format!("    #[rust(true)]\n    pub {declared_field}: bool,")
            } else {
                format!("    #[rust]\n    pub {declared_field}: bool,")
            };
            designer.contains(&expected_attr)
        } else {
            designer.contains(&format!("pub {declared_field}: bool,"))
                && designer.contains(&format!("{declared_field}: {},", ctrl.declared_readonly))
        };
        if !init_ok {
            violations.push(format!(
                "[{target}] {} ({f}): missing or mis-initialized `{declared_field}` (expected {})",
                ctrl.class, ctrl.declared_readonly
            ));
        }

        // 3. Carry #74's rule: dataset state must NEVER disable/grey a bound control.
        let enabled_lhs = format!("{form_prefix}{f}.enabled =");
        for (idx, line) in designer.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with(&enabled_lhs)
                && (trimmed.contains("can_modify") || trimmed.contains(&format!("{ds}_adapter")))
            {
                violations.push(format!(
                    "[{target}] {} ({f}) line {}: dataset state drives `.enabled` instead of `.readonly` (violates #74): `{trimmed}`",
                    ctrl.class,
                    idx + 1
                ));
            }
        }

        // 4. Bound Grids must push `.readonly` into the runtime DataGrid widget.
        if ctrl.is_grid {
            let expected_push = if target == "makepad" {
                format!("set_read_only(cx, {form_prefix}{f}.readonly)")
            } else {
                format!("rows.set_read_only({form_prefix}{f}.readonly)")
            };
            if !designer.contains(&expected_push) {
                violations.push(format!(
                    "[{target}] Grid ({f}): bound DataGrid never receives `{expected_push}`"
                ));
            }
        }
    }

    violations
}

/// Scans every `LineEdit { ... }`, `TextEdit { ... }`, and `TextInput { ... }`
/// block in Slint markup and verifies each one binds `read-only:` to a dynamic
/// `root.<field>_readonly` or `root.<field>_read_only` property — never omits
/// it, never bakes a design-time literal `read-only: true/false;`, and never
/// derives `read-only` from `enabled`.
fn unguarded_slint_readonly_text_elements(slint_tree: &str) -> (usize, Vec<String>) {
    let lines: Vec<&str> = slint_tree.lines().collect();
    let mut inspected = 0usize;
    let mut violations = Vec::new();

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let is_text_open = trimmed.ends_with("LineEdit {")
            || trimmed.ends_with("TextEdit {")
            || trimmed.ends_with("TextInput {");
        if !is_text_open {
            continue;
        }
        inspected += 1;

        let mut depth = brace_delta(line);
        let mut has_root_readonly = false;
        let mut bad_binding = None;

        for inner in lines.iter().skip(idx + 1) {
            let t = inner.trim();
            if depth == 1
                && let Some(rest) = t.strip_prefix("read-only:")
            {
                let expr = rest.trim().trim_end_matches(';').trim();
                if expr.starts_with("root.")
                    && (expr.ends_with("_readonly") || expr.ends_with("_read_only"))
                    && !expr.contains("enabled")
                {
                    has_root_readonly = true;
                } else {
                    bad_binding = Some(t.to_string());
                }
            }
            depth += brace_delta(inner);
            if depth <= 0 {
                break;
            }
        }

        if let Some(bad) = bad_binding {
            violations.push(format!(
                "line {}: `{trimmed}` has invalid `read-only` binding `{bad}` (must bind `root.<field>_readonly` or `root.<field>_read_only` without `enabled`)",
                idx + 1
            ));
        } else if !has_root_readonly {
            violations.push(format!(
                "line {}: `{trimmed}` omits dynamic `read-only: root.<field>_readonly;` binding",
                idx + 1
            ));
        }
    }

    (inspected, violations)
}

fn brace_delta(line: &str) -> i32 {
    let mut delta = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_string {
            match ch {
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }
        } else {
            match ch {
                '"' => in_string = true,
                '{' => delta += 1,
                '}' => delta -= 1,
                _ => {}
            }
        }
    }
    delta
}

/// **Guard 1**: every bindable built-in control (`Edit`, `CheckBox`, …) AND
/// every dataset-bound `Grid` follows `declared_readonly || !can_modify()` in
/// both egui and Makepad, without ever disabling/greying the control.
#[test]
fn bound_controls_follow_can_modify_without_disabling_in_egui_and_makepad() {
    let reg = catalog_with_portadb();
    let (doc, expected) = form_with_all_bound_controls(&reg);

    // At least Edit (2) + CheckBox (2) + Grid (2) = 6 bound controls.
    assert!(
        expected.len() >= 6,
        "expected >= 6 bound controls (rw + ro for each bindable class and Grid), got {}",
        expected.len()
    );

    let egui_designer = generate_designer(&GeradorRxp, &doc, &reg);
    // #542: a choice and a date follow a field on the Makepad target only
    let (_, in_egui) = {
        let (_, all) = form_with_all_bound_controls(&reg);
        all.into_iter()
            .partition::<Vec<_>, _>(|c| matches!(c.class.as_str(), "ComboBox" | "DateTimePicker"))
    };
    let egui_violations =
        check_bound_readonly_follows_dataset(&egui_designer, "egui", "self.", &in_egui);
    assert!(
        egui_violations.is_empty(),
        "egui bound readonly guard failed:\n  {}",
        egui_violations.join("\n  ")
    );

    let makepad_designer = generate_designer(&GeradorMakepad, &doc, &reg);
    let makepad_violations =
        check_bound_readonly_follows_dataset(&makepad_designer, "makepad", "self.form.", &expected);
    assert!(
        makepad_violations.is_empty(),
        "makepad bound readonly guard failed:\n  {}",
        makepad_violations.join("\n  ")
    );

    // Makepad bound Grid must keep read-only display hooks (`header_hover`,
    // `text_requests`, `style_requests`) live while browsing (`readonly == true`),
    // and gate ONLY mutating hooks (`pending_check`, `pending_button`) on `!readonly`.
    for field in ["grd_rw", "grd_ro"] {
        assert!(
            !makepad_designer.contains(&format!(
                "if self.form.{field}.enabled && !self.form.{field}.readonly {{"
            )),
            "makepad Grid ({field}) must not wrap display hooks (hover, OnGetText, OnDrawCell) behind `!readonly`:\n{makepad_designer}"
        );
        assert!(
            makepad_designer.contains(&format!(
                "if !self.form.{field}.readonly && let Some(mut check) ="
            )),
            "makepad Grid ({field}) must guard `pending_check` with `!readonly`"
        );
        assert!(
            makepad_designer.contains(&format!(
                "if !self.form.{field}.readonly && let Some(mut req) ="
            )),
            "makepad Grid ({field}) must guard `pending_button` with `!readonly`"
        );
    }
}

/// **Guard 2**: across all three targets (egui, Makepad, Slint), every class
/// declaring `readonly` in `Registry::builtin()` honours it — including unbound
/// `Grid`, bound `Grid`, and every Slint text primitive (`LineEdit`, `TextEdit`,
/// `TextInput`).
#[test]
fn every_target_honours_readonly_for_every_readonly_class_and_slint_text_widgets() {
    let reg = Registry::builtin();
    let mut doc = Document::new("form_main", "Form");
    {
        let root = doc.node_mut("form_main").expect("root");
        root.set_rect(Rect::new(0.0, 0.0, 960.0, 960.0));
        root.set_name("form_main");
    }

    let mut placed = Vec::new();
    let mut y = 10.0;
    for desc in reg.all() {
        if desc.class == "Form" || !desc.visual || !desc.props.iter().any(|p| p.key == "readonly") {
            continue;
        }
        let id = reg.suggest_id(desc.class, |i| doc.node(i).is_some());
        let (w, h) = desc.default_size;
        let mut node = reg
            .instantiate(desc.class, id, Rect::new(10.0, y, w, h))
            .expect("readonly class instantiates");
        let field = crate::identificador(node.name()).expect("valid ident");
        // Set readonly = true on every control so any target that bakes a
        // design-time literal (`read-only: true;`) instead of a dynamic binding
        // is caught immediately.
        node.props.insert("readonly".to_string(), Value::Bool(true));
        doc.add_child("form_main", node).expect("add child");
        placed.push((desc.class.to_string(), field));
        y += h + 6.0;
    }

    assert!(
        placed.len() >= 16,
        "expected >= 16 built-in readonly classes, got {}: {placed:?}",
        placed.len()
    );

    // 1. egui: every readonly class reads `self.<field>.readonly` in `show()`.
    let egui = generate_designer(&GeradorRxp, &doc, &reg);
    let show = &egui[egui.find("pub fn show(&mut self").expect("egui show()")..];
    for (class, field) in &placed {
        assert!(
            show.contains(&format!("self.{field}.readonly")),
            "egui {class} ({field}) ignores `.readonly` in show()"
        );
    }

    // 2. Makepad: every readonly class reads `self.form.<field>.readonly` in
    //    `sync_ui` or `handle_actions`, and unbound Grid gates `set_grid` + `cell_edited`
    //    on `!readonly` without suppressing `cell_selected`.
    let makepad = generate_designer(&GeradorMakepad, &doc, &reg);
    let mp_sync_start = makepad
        .find("pub fn sync_ui(&mut self")
        .expect("makepad sync_ui");
    let mp_sync_end = mp_sync_start
        + makepad[mp_sync_start..]
            .find("pub struct FormMain")
            .expect("makepad FormMain");
    let mp_actions_start = makepad
        .find("fn handle_actions(&mut self")
        .expect("makepad handle_actions");
    let mp_live = format!(
        "{}\n{}",
        &makepad[mp_sync_start..mp_sync_end],
        &makepad[mp_actions_start..]
    );
    for (class, field) in &placed {
        assert!(
            mp_live.contains(&format!("self.form.{field}.readonly")),
            "makepad {class} ({field}) ignores `.readonly` in sync_ui/handle_actions"
        );
    }
    let grid_field = &placed
        .iter()
        .find(|(c, _)| c == "Grid")
        .expect("Grid placed")
        .1;
    assert!(
        mp_live.contains(&format!(
            "self.form.{grid_field}.editing && !self.form.{grid_field}.readonly"
        )),
        "makepad unbound Grid must gate `set_grid` editing on `!readonly`"
    );
    assert!(
        mp_live.contains(&format!(
            "if !self.form.{grid_field}.readonly && let Some((col, row, text)) = self.ui.crawrad_string_grid(id!({grid_field})).cell_edited(actions)"
        )),
        "makepad unbound Grid must gate `cell_edited` on `!readonly`"
    );

    // 3. Slint: every LineEdit / TextEdit / TextInput binds `read-only` to a
    //    dynamic root property (never omits it, never bakes `read-only: true;`,
    //    never ties it to `enabled`).
    let slint = generate_designer(&GeradorSlint, &doc, &reg);
    let slint_start = slint
        .find("export component ")
        .expect("slint window component");
    let sync_start = slint.find("fn sync_ui(").expect("slint sync_ui");
    let slint_tree = &slint[slint_start..sync_start];
    let (inspected, violations) = unguarded_slint_readonly_text_elements(slint_tree);
    assert!(
        inspected >= 5,
        "expected >= 5 Slint text elements (Edit, Memo, MaskEdit, SpinEdit, DateTimePicker), inspected {inspected}"
    );
    assert!(
        violations.is_empty(),
        "Slint text element(s) failed dynamic `read-only` guard:\n  {}",
        violations.join("\n  ")
    );
}

/// **Guard 3 ("the guard bites")**: feed broken synthetic outputs covering
/// every regression class into the exact guard helpers and assert every one
/// produces a failure.
#[test]
fn the_guard_catches_every_readonly_dataset_and_target_regression() {
    let controls = vec![
        BoundControlExpectation {
            class: "Edit".to_string(),
            field: "edt_name".to_string(),
            dataset: "dst1".to_string(),
            declared_readonly: false,
            is_grid: false,
        },
        BoundControlExpectation {
            class: "Grid".to_string(),
            field: "grid1".to_string(),
            dataset: "dst1".to_string(),
            declared_readonly: true,
            is_grid: true,
        },
    ];

    // 1. Bound Edit & Grid whose readonly does not follow `can_modify()`, and Grid omits `set_read_only`.
    let disconnected = "\
        pub edt_name_declared_readonly: bool,\n\
        pub grid1_declared_readonly: bool,\n\
        edt_name_declared_readonly: false,\n\
        grid1_declared_readonly: true,\n\
        rows.show(&mut w);\n";
    let hits = check_bound_readonly_follows_dataset(disconnected, "egui", "self.", &controls);
    assert!(
        hits.len() >= 3,
        "guard must catch missing readonly sync for Edit & Grid and missing set_read_only: {hits:?}"
    );

    // 2. Bound Edit dropping `declared_readonly ||` (would wrongly unlock a declared-readonly field).
    let dropped_declared = "\
        pub edt_name_declared_readonly: bool,\n\
        pub grid1_declared_readonly: bool,\n\
        edt_name_declared_readonly: false,\n\
        grid1_declared_readonly: true,\n\
        self.edt_name.readonly = !self.dst1_adapter.as_ref().is_some_and(|adapter| adapter.state().get().can_modify());\n\
        self.grid1.readonly = self.grid1_declared_readonly || !self.dst1_adapter.as_ref().is_some_and(|adapter| adapter.state().get().can_modify());\n\
        rows.set_read_only(self.grid1.readonly);\n";
    let hits = check_bound_readonly_follows_dataset(dropped_declared, "egui", "self.", &controls);
    assert_eq!(
        hits.len(),
        1,
        "guard must catch dropped `declared_readonly ||`: {hits:?}"
    );

    // 3. Driving `.enabled` from `can_modify()` instead of `.readonly` (violating #74).
    let disables_on_browse = "\
        pub edt_name_declared_readonly: bool,\n\
        pub grid1_declared_readonly: bool,\n\
        edt_name_declared_readonly: false,\n\
        grid1_declared_readonly: true,\n\
        self.edt_name.enabled = self.dst1_adapter.as_ref().is_some_and(|adapter| adapter.state().get().can_modify());\n\
        self.edt_name.readonly = self.edt_name_declared_readonly || !self.dst1_adapter.as_ref().is_some_and(|adapter| adapter.state().get().can_modify());\n\
        self.grid1.readonly = self.grid1_declared_readonly || !self.dst1_adapter.as_ref().is_some_and(|adapter| adapter.state().get().can_modify());\n\
        rows.set_read_only(self.grid1.readonly);\n";
    let hits = check_bound_readonly_follows_dataset(disables_on_browse, "egui", "self.", &controls);
    assert_eq!(
        hits.len(),
        1,
        "guard must catch dataset driving `.enabled` on a bound control: {hits:?}"
    );

    // 4. Slint LineEdit omitting `read-only:`, TextInput baking literal `read-only: true;`,
    //    and TextEdit folding `enabled` into `read-only:`.
    let bad_slint = "\
        edt1 := LineEdit {\n\
            enabled: root.edt1_enabled;\n\
        }\n\
        dtp1_input := TextInput {\n\
            read-only: true;\n\
        }\n\
        mmo1 := TextEdit {\n\
            read-only: root.mmo1_readonly || !root.mmo1_enabled;\n\
        }\n";
    let (inspected, hits) = unguarded_slint_readonly_text_elements(bad_slint);
    assert_eq!(inspected, 3);
    assert_eq!(
        hits.len(),
        3,
        "guard must catch omitted, literal-baked, and enabled-folded Slint `read-only`: {hits:?}"
    );
}
