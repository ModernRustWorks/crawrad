//! Integration tests for scalar data binding code generation (ADR 0041).
//!
//! Verifies that declarative bindings on `Edit.text` and `CheckBox.checked`
//! targeting a `Dataset` component generate:
//! - An adapter field on the form/app struct
//! - A single synchronous table open on first sync
//! - Two-way and one-way synchronization loops without feedback oscillation
//! - Clean elimination when sources are missing or invalid

use crawrad_ir::binding::{BindingDef, BindingMode};
use crawrad_ir::{Document, Rect, Value};
use crawrad_package::manifest::Manifest;
use crawrad_registry::Registry;

use crate::{Gerador, GeradorMakepad, GeradorRxp};

/// Builds the component registry containing builtins and the `portadb-crawrad` package.
fn catalog() -> Registry {
    let text = include_str!("../../../../../components/portadb-crawrad/manifest.json");
    let manifest: Manifest = serde_json::from_str(text).expect("valid manifest");
    let mut r = Registry::builtin();
    for c in manifest.to_components().expect("the manifest converts") {
        r.register_external(c).expect("the catalog takes it");
    }
    r
}

/// A form with `Connection`, `Dataset`, `Edit` (TwoWay to `name`), and `CheckBox` (OneWay to `active`).
fn bound_form(r: &Registry) -> Document {
    let mut d = Document::new("form_main", "Form");
    {
        let root = d.node_mut("form_main").expect("root");
        root.set_rect(Rect::new(0.0, 0.0, 640.0, 480.0));
        root.set_name("form_main");
    }

    let mut engine = r
        .instantiate(
            "Connection",
            "conn1".to_string(),
            Rect::new(8.0, 8.0, 28.0, 28.0),
        )
        .expect("Connection instantiates");
    engine.set_name("conn1");
    engine
        .props
        .insert("url".to_string(), Value::Str("sqlite://shop.db".into()));
    d.add_child("form_main", engine).expect("add engine");

    let mut dataset = r
        .instantiate(
            "Dataset",
            "dst1".to_string(),
            Rect::new(40.0, 8.0, 28.0, 28.0),
        )
        .expect("Dataset instantiates");
    dataset.set_name("dst1");
    dataset
        .props
        .insert("connection".to_string(), Value::Ref("conn1".into()));
    dataset
        .props
        .insert("table".to_string(), Value::Str("clients".into()));
    d.add_child("form_main", dataset).expect("add dataset");

    let mut edit = r
        .instantiate(
            "Edit",
            "edit_name".to_string(),
            Rect::new(10.0, 50.0, 150.0, 24.0),
        )
        .expect("Edit instantiates");
    edit.set_name("edit_name");
    edit.set_binding(
        "text",
        BindingDef::new("dst1", BindingMode::TwoWay).with_field("name"),
    );
    d.add_child("form_main", edit).expect("add Edit");

    let mut chk = r
        .instantiate(
            "CheckBox",
            "chk_active".to_string(),
            Rect::new(10.0, 90.0, 100.0, 24.0),
        )
        .expect("CheckBox instantiates");
    chk.set_name("chk_active");
    chk.set_binding(
        "checked",
        BindingDef::new("dst1", BindingMode::OneWay).with_field("active"),
    );
    d.add_child("form_main", chk).expect("add CheckBox");

    d
}

fn generate_designer(g: &dyn Gerador, d: &Document, r: &Registry) -> String {
    g.gerar(d, "app", r)
        .expect("target generates")
        .into_iter()
        .find(|a| a.caminho.to_string_lossy().contains("designer"))
        .expect("designer file")
        .conteudo
}

/// Every file the target writes, the user's included.
fn generate_user(g: &dyn Gerador, d: &Document, r: &Registry) -> String {
    g.gerar(d, "app", r)
        .expect("target generates")
        .into_iter()
        .map(|a| a.conteudo)
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn makepad_generates_adapter_and_sync_and_writeback() {
    let r = catalog();
    let d = bound_form(&r);
    let code = generate_designer(&GeradorMakepad, &d, &r);

    // 1. Adapter and tracking fields in App
    assert!(
        code.contains("pub dst1_adapter: Option<DatasetAdapter>,"),
        "missing adapter in Makepad App:\n{code}"
    );
    assert!(
        code.contains("pub dst1_reading: Option<DatasetReading>,"),
        "missing what was read in Makepad App:\n{code}"
    );
    assert!(
        code.contains("pub dst1_error: Option<String>,"),
        "missing error field in Makepad App:\n{code}"
    );
    assert!(
        code.contains("pub edit_name_text_bound: String,"),
        "missing edit bound tracker in Makepad App:\n{code}"
    );
    assert!(
        code.contains("pub chk_active_checked_bound: String,"),
        "missing checkbox bound tracker in Makepad App:\n{code}"
    );

    // 2. Single open on first sync with exact expression
    assert!(
        code.contains(
            "crawrad_binding::PortaDbBridge::reopen(self.dst1_adapter.as_ref(), &crawrad_runtime::db_url::resolve_sqlite_url(&self.form.conn1.url, env!(\"CARGO_MANIFEST_DIR\")), &self.form.dst1.table, &self.form.dst1.sql, &self.form.dst1.filter, &self.form.dst1.order_by, &self.form.dst1.params)"
        ),
        "missing exact opening expression in Makepad sync:\n{code}"
    );

    // 3. Per-binding sync lines (model -> widget)
    assert!(
        code.contains("self.ui.text_input(id!(edit_name)).set_text(cx, &val);"),
        "missing text_input set_text in Makepad sync:\n{code}"
    );
    assert!(
        code.contains("inner.animator_play(cx, state);"),
        "missing checkbox animator_play in Makepad sync:\n{code}"
    );

    // 4. TwoWay write-back on Edit and NO write-back on OneWay CheckBox
    assert!(
        code.contains("let current = self.form.edit_name.text.clone();")
            && code.contains("adapter.field_or_create(\"name\").set(current.clone());"),
        "missing TwoWay edit writeback in Makepad actions:\n{code}"
    );
    assert!(
        !code.contains("self.form.chk_active.checked.to_string()"),
        "OneWay CheckBox must not generate writeback:\n{code}"
    );
}

#[test]
fn egui_generates_adapter_and_sync_and_writeback() {
    let r = catalog();
    let d = bound_form(&r);
    let code = generate_designer(&GeradorRxp, &d, &r);

    // 1. Adapter and tracking fields in Form struct
    assert!(
        code.contains("pub dst1_adapter: Option<crawrad_binding::DatasetAdapter>,"),
        "missing adapter field in egui struct:\n{code}"
    );
    assert!(
        code.contains("pub dst1_opened: bool,"),
        "missing opened flag in egui struct:\n{code}"
    );
    assert!(
        code.contains("pub dst1_error: Option<String>,"),
        "missing error field in egui struct:\n{code}"
    );
    assert!(
        code.contains("pub edit_name_text_bound: String,"),
        "missing edit tracker in egui struct:\n{code}"
    );
    assert!(
        code.contains("pub chk_active_checked_bound: String,"),
        "missing checkbox tracker in egui struct:\n{code}"
    );

    // 2. Single open on first sync with exact expression
    assert!(
        code.contains("crawrad_binding::PortaDbBridge::open_table(&crawrad_runtime::db_url::resolve_sqlite_url(&self.conn1.url, env!(\"CARGO_MANIFEST_DIR\")), &self.dst1.table)"),
        "missing exact open_table expression in egui show:\n{code}"
    );

    // 3. Per-binding sync lines (model -> widget)
    assert!(
        code.contains("self.edit_name.text = val.clone();"),
        "missing edit model->widget sync in egui:\n{code}"
    );
    assert!(
        code.contains("self.chk_active.checked = is_checked;"),
        "missing checkbox model->widget sync in egui:\n{code}"
    );

    // 4. TwoWay write-back on Edit and NO write-back on OneWay CheckBox
    assert!(
        code.contains("let current = self.edit_name.text.clone();")
            && code.contains("adapter.field_or_create(\"name\").set(current.clone());"),
        "missing TwoWay edit writeback in egui:\n{code}"
    );
    assert!(
        !code.contains("self.chk_active.checked.to_string()"),
        "OneWay CheckBox must not generate writeback:\n{code}"
    );
}

#[test]
fn dangling_or_invalid_binding_source_emits_nothing() {
    let r = catalog();
    let mut d = Document::new("form_main", "Form");
    {
        let root = d.node_mut("form_main").expect("root");
        root.set_rect(Rect::new(0.0, 0.0, 640.0, 480.0));
        root.set_name("form_main");
    }

    let mut engine = r
        .instantiate(
            "Connection",
            "conn1".to_string(),
            Rect::new(8.0, 8.0, 28.0, 28.0),
        )
        .expect("Connection instantiates");
    engine.set_name("conn1");
    d.add_child("form_main", engine).expect("add engine");

    // Edit bound to a dangling dataset id that does not exist in the document
    let mut edit = r
        .instantiate(
            "Edit",
            "edit_dangling".to_string(),
            Rect::new(10.0, 10.0, 150.0, 24.0),
        )
        .expect("Edit instantiates");
    edit.set_name("edit_dangling");
    edit.set_binding(
        "text",
        BindingDef::new("non_existent_dataset", BindingMode::TwoWay).with_field("col"),
    );
    d.add_child("form_main", edit).expect("add edit");

    // CheckBox bound to a Connection instead of a Dataset (invalid source class)
    let mut chk = r
        .instantiate(
            "CheckBox",
            "chk_bad_class".to_string(),
            Rect::new(10.0, 40.0, 100.0, 24.0),
        )
        .expect("CheckBox instantiates");
    chk.set_name("chk_bad_class");
    chk.set_binding(
        "checked",
        BindingDef::new("conn1", BindingMode::TwoWay).with_field("col"),
    );
    d.add_child("form_main", chk).expect("add chk");

    let makepad_code = generate_designer(&GeradorMakepad, &d, &r);
    assert!(
        !makepad_code.contains("_adapter"),
        "Makepad must not emit adapter for invalid bindings:\n{makepad_code}"
    );
    assert!(
        !makepad_code.contains("open_table"),
        "Makepad must not emit open_table for invalid bindings:\n{makepad_code}"
    );
    assert!(
        !makepad_code.contains("_bound"),
        "Makepad must not emit bound tracker for invalid bindings:\n{makepad_code}"
    );

    let egui_code = generate_designer(&GeradorRxp, &d, &r);
    assert!(
        !egui_code.contains("_adapter"),
        "egui must not emit adapter for invalid bindings:\n{egui_code}"
    );
    assert!(
        !egui_code.contains("open_table"),
        "egui must not emit open_table for invalid bindings:\n{egui_code}"
    );
    assert!(
        !egui_code.contains("_bound"),
        "egui must not emit bound tracker for invalid bindings:\n{egui_code}"
    );
}

#[test]
fn two_bindings_on_same_dataset_open_it_once() {
    let r = catalog();
    let d = bound_form(&r);

    let makepad_code = generate_designer(&GeradorMakepad, &d, &r);
    assert_eq!(
        makepad_code.matches("PortaDbBridge::reopen").count(),
        1,
        "Makepad must open dataset table exactly once:\n{makepad_code}"
    );
    assert_eq!(
        makepad_code.matches("dst1_adapter: Option<").count(),
        1,
        "Makepad must declare dst1_adapter exactly once:\n{makepad_code}"
    );

    let egui_code = generate_designer(&GeradorRxp, &d, &r);
    assert_eq!(
        egui_code.matches("open_table").count(),
        1,
        "egui must open dataset table exactly once:\n{egui_code}"
    );
    assert_eq!(
        egui_code.matches("dst1_adapter: Option<").count(),
        1,
        "egui must declare dst1_adapter exactly once:\n{egui_code}"
    );
}

/// A check box compares in ONE spelling: a "1" from the database is shown as
/// checked and NOT written back as "true" the moment it is shown.
#[test]
fn a_check_box_normalizes_the_cell_before_comparing() {
    let r = catalog();
    let d = bound_form(&r);
    for code in [
        generate_designer(&GeradorMakepad, &d, &r),
        generate_designer(&GeradorRxp, &d, &r),
    ] {
        let at = code
            .find("adapter.field_or_create(\"active\").get();")
            .expect("the check box reads its cell");
        let after = &code[at..];
        let normalize = after
            .lines()
            .position(|l| {
                l.trim_start()
                    == "let val = (val.eq_ignore_ascii_case(\"true\") || val == \"1\").to_string();"
            })
            .expect("the cell is normalized, on a line of its own");
        let compare = after
            .lines()
            .position(|l| {
                l.starts_with("            if ")
                    && l.ends_with("val != self.chk_active_checked_bound {")
            })
            .expect("then compared");
        assert!(
            normalize < compare,
            "normalized BEFORE the comparison:\n{after}"
        );
    }
}

/// OneTime reads only on the open; the other modes read on every sync.
#[test]
fn one_time_reads_only_on_the_open() {
    let r = catalog();
    let mut d = bound_form(&r);
    d.node_mut("chk_active")
        .expect("the check box")
        .set_binding(
            "checked",
            BindingDef::new("dst1", BindingMode::OneTime).with_field("active"),
        );
    for code in [
        generate_designer(&GeradorMakepad, &d, &r),
        generate_designer(&GeradorRxp, &d, &r),
    ] {
        assert_eq!(
            code.matches("self.dst1_adapter.as_ref().filter(|_| dst1_just_opened)")
                .count(),
            1,
            "only the OneTime binding waits for the open:\n{code}"
        );
        assert!(code.contains("if let Some(adapter) = self.dst1_adapter.as_ref() {"));
    }
}

/// The column is a Rust string literal in the app, escaped like every other.
#[test]
fn the_column_is_an_escaped_literal() {
    let r = catalog();
    let mut d = bound_form(&r);
    d.node_mut("edit_name").expect("the edit").set_binding(
        "text",
        BindingDef::new("dst1", BindingMode::TwoWay).with_field("na\"me"),
    );
    let code = generate_designer(&GeradorRxp, &d, &r);
    assert_eq!(
        code.matches(r#"adapter.field_or_create("na\"me")"#).count(),
        2,
        "escaped where it is read AND where it is written back:
{code}"
    );
}

/// A form with bound controls asks for `crawrad-binding` with its SQLite driver.
#[test]
fn bound_controls_bring_the_binding_crate_with_its_driver() {
    let r = catalog();
    let d = bound_form(&r);
    for target in [crate::AlvoGerador::Makepad, crate::AlvoGerador::Egui] {
        let deps = crate::component_dependencies(&d, target);
        let binding = deps
            .iter()
            .find(|dep| dep.nome() == "crawrad-binding")
            .expect("crawrad-binding is listed");
        let args = binding.args_cargo_add();
        assert_eq!(args[args.len() - 2..], ["--features", "rusqlite"]);
    }
    let unbound = Document::new("form_main", "Form");
    assert!(
        crate::component_dependencies(&unbound, crate::AlvoGerador::Makepad)
            .iter()
            .all(|dep| dep.nome() != "crawrad-binding")
    );
}

/// A source is a `Dataset` by its CLASS, and its connection is a `Connection`
/// by its class -- a node that merely carries a `connection` property is not.
///
/// The catalog refuses an undeclared property before generating, so this asks
/// the resolver itself: a third-party class may well declare a `connection`.
#[test]
fn only_a_dataset_over_a_data_engine_is_a_source() {
    use crate::targets::shared::bound_dataset_connection;
    let r = catalog();
    let mut d = bound_form(&r);
    let resolved = bound_dataset_connection(&d, "dst1").expect("resolves");
    assert_eq!(
        resolved.map(|c| (c.dataset_name, c.engine_name)),
        Some(("dst1".to_string(), "conn1".to_string()))
    );

    for (id, class) in [("lbl1", "Label"), ("lbl2", "Label")] {
        let mut label = r
            .instantiate(class, id.to_string(), Rect::new(0.0, 0.0, 10.0, 10.0))
            .expect("Label instantiates");
        label.set_name(id);
        d.add_child("form_main", label).expect("add label");
    }
    // a Label carrying the dataset's connection is still a Label
    d.node_mut("lbl1")
        .expect("lbl1")
        .props
        .insert("connection".to_string(), Value::Ref("conn1".into()));
    assert_eq!(
        bound_dataset_connection(&d, "lbl1").expect("resolves"),
        None
    );

    // a dataset whose connection is not a Connection opens nothing
    d.node_mut("dst1")
        .expect("dst1")
        .props
        .insert("connection".to_string(), Value::Ref("lbl2".into()));
    assert_eq!(
        bound_dataset_connection(&d, "dst1").expect("resolves"),
        None
    );
}

#[test]
fn bound_controls_derive_readonly_from_declared_and_the_dataset_in_both_targets() {
    let r = catalog();
    let mut d = bound_form(&r);
    // Declare the checkbox read-only at design time to verify both false and true cases.
    d.node_mut("chk_active")
        .expect("chk_active")
        .props
        .insert("readonly".to_string(), Value::Bool(true));

    let makepad = generate_designer(&GeradorMakepad, &d, &r);
    assert!(
        makepad.contains("    #[rust]\n    pub edit_name_declared_readonly: bool,"),
        "Makepad must default declared_readonly=false via #[rust]:\n{makepad}"
    );
    assert!(
        makepad.contains("    #[rust(true)]\n    pub chk_active_declared_readonly: bool,"),
        "Makepad must initialize declared_readonly=true via #[rust(true)]:\n{makepad}"
    );
    assert!(
        makepad.contains("self.form.edit_name.readonly = self.edit_name_declared_readonly || !self.dst1_adapter.as_ref().is_some_and(|adapter| adapter.takes_changes(self.form.dst1.auto_edit));"),
        "Makepad Edit readonly must follow declared_readonly || !takes_changes():\n{makepad}"
    );
    assert!(
        makepad.contains("self.form.chk_active.readonly = self.chk_active_declared_readonly || !self.dst1_adapter.as_ref().is_some_and(|adapter| adapter.takes_changes(self.form.dst1.auto_edit));"),
        "Makepad CheckBox readonly must follow declared_readonly || !takes_changes():\n{makepad}"
    );
    assert!(
        !makepad.contains("self.form.edit_name.enabled =")
            && !makepad.contains("self.form.chk_active.enabled ="),
        "Makepad dataset binding must never disable bound controls:\n{makepad}"
    );

    let egui = generate_designer(&GeradorRxp, &d, &r);
    assert!(
        egui.contains("pub edit_name_declared_readonly: bool,")
            && egui.contains("edit_name_declared_readonly: false,"),
        "egui must store edit_name_declared_readonly = false:\n{egui}"
    );
    assert!(
        egui.contains("pub chk_active_declared_readonly: bool,")
            && egui.contains("chk_active_declared_readonly: true,"),
        "egui must store chk_active_declared_readonly = true:\n{egui}"
    );
    assert!(
        egui.contains("self.edit_name.readonly = self.edit_name_declared_readonly || !self.dst1_adapter.as_ref().is_some_and(|adapter| adapter.takes_changes(self.dst1.auto_edit));"),
        "egui Edit readonly must follow declared_readonly || !takes_changes():\n{egui}"
    );
    assert!(
        egui.contains("self.chk_active.readonly = self.chk_active_declared_readonly || !self.dst1_adapter.as_ref().is_some_and(|adapter| adapter.takes_changes(self.dst1.auto_edit));"),
        "egui CheckBox readonly must follow declared_readonly || !takes_changes():\n{egui}"
    );
    assert!(
        !egui.contains("self.edit_name.enabled =") && !egui.contains("self.chk_active.enabled ="),
        "egui dataset binding must never disable bound controls:\n{egui}"
    );
}

/// **A dataset with persistent fields is a type with typed members** (#126
/// stage 2): `dst1.code` reads in its own type, the dataset opens even with
/// no control bound to it, and its fields follow the adapter once open.
#[test]
fn makepad_types_a_dataset_s_persistent_fields() {
    let r = catalog();
    let mut d = bound_form(&r);
    for node in ["edit_name", "chk_active"] {
        if let Some(n) = d.node_mut(node) {
            n.bindings.clear();
        }
    }
    let field = |id: &str, name: &str, column: &str, kind: &str| {
        let mut n = r
            .instantiate("Field", id.to_string(), Rect::new(0.0, 0.0, 28.0, 28.0))
            .expect("Field instantiates");
        n.set_name(name);
        n.props.insert("field".into(), Value::Str(column.into()));
        n.props.insert("data_type".into(), Value::Enum(kind.into()));
        n
    };
    d.add_child("dst1", field("field1", "code", "Code", "integer"))
        .unwrap();
    d.add_child("dst1", field("field2", "title", "title", "text"))
        .unwrap();

    let out = generate_designer(&GeradorMakepad, &d, &r);
    assert!(out.contains("pub struct Dst1Fields {"), "{out}");
    assert!(out.contains("pub dst1: Dst1Fields,"), "{out}");
    assert!(
        out.contains("pub code: crawrad_binding::TypedField,"),
        "the member is the Field's name, never the column translated"
    );
    assert!(out.contains(
        "code: crawrad_binding::TypedField::new(\"Code\", crawrad_binding::FieldType::Integer, true),"
    ), "the column stays the column: {out}");
    assert!(
        out.contains("Dst1Fields::new(portadb_crawrad::Dataset {"),
        "{out}"
    );
    assert!(out.contains("self.form.dst1.attach(&adapter);"), "{out}");
    assert!(
        out.contains("pub dst1_adapter: Option<DatasetAdapter>,"),
        "opened with no binding"
    );
    assert!(
        out.contains("impl std::ops::Deref for Dst1Fields {"),
        "dst1.sql keeps working"
    );
}

/// A field named like something the dataset type answers to is refused,
/// saying where to rename it, instead of generating code that hides it.
#[test]
fn a_field_named_like_the_dataset_s_own_members_is_refused() {
    let r = catalog();
    let mut d = bound_form(&r);
    let mut n = r
        .instantiate(
            "Field",
            "field1".to_string(),
            Rect::new(0.0, 0.0, 28.0, 28.0),
        )
        .expect("Field instantiates");
    n.set_name("sql");
    n.props.insert("field".into(), Value::Str("sql".into()));
    d.add_child("dst1", n).unwrap();
    let why = GeradorMakepad
        .gerar(&d, "app", &r)
        .expect_err("refused")
        .to_string();
    assert!(why.contains("Inspector"), "{why}");
}

/// **A binding goes through the typed field** when the dataset keeps
/// persistent fields (#126 stage 3): the read is the member, the write is
/// checked by the field's type, and a binding to a field the dataset does
/// not declare stops the generation, saying where to add it.
#[test]
fn makepad_binds_through_the_typed_field() {
    let r = catalog();
    let mut d = bound_form(&r);
    let field = |id: &str, name: &str, column: &str, kind: &str| {
        let mut n = r
            .instantiate("Field", id.to_string(), Rect::new(0.0, 0.0, 28.0, 28.0))
            .expect("Field instantiates");
        n.set_name(name);
        n.props.insert("field".into(), Value::Str(column.into()));
        n.props.insert("data_type".into(), Value::Enum(kind.into()));
        n
    };
    d.add_child("dst1", field("field1", "name", "name", "text"))
        .unwrap();
    d.add_child("dst1", field("field2", "active_field", "active", "boolean"))
        .unwrap();

    let out = generate_designer(&GeradorMakepad, &d, &r);
    assert!(
        out.contains("let val = self.form.dst1.name.text();"),
        "{out}"
    );
    assert!(
        out.contains("let val = self.form.dst1.active_field.text();"),
        "{out}"
    );
    assert!(
        out.contains("self.form.dst1.name.set_text(&self.form.edit_name.text.clone())"),
        "{out}"
    );
    // `1.` is the number `1`: the box remembers what the FIELD shows, or the
    // field's text would come back under the fingers.
    assert!(
        out.contains("self.edit_name_text_bound = self.form.dst1.name.text();"),
        "{out}"
    );
    assert!(
        out.contains("if dst1_settled || val != self.edit_name_text_bound {"),
        "{out}"
    );
    assert!(
        !out.contains("field_or_create(\"name\")"),
        "no string lookup left for a typed field"
    );

    // The egui target keeps the string path: its dataset has no typed member.
    let egui = generate_designer(&GeradorRxp, &d, &r);
    assert!(egui.contains("field_or_create(\"name\")"), "{egui}");

    // A binding to a field the dataset does not declare is refused.
    let mut wrong = bound_form(&r);
    wrong
        .add_child("dst1", field("field1", "name", "name", "text"))
        .unwrap();
    let why = GeradorMakepad
        .gerar(&wrong, "app", &r)
        .expect_err("`active` is not declared")
        .to_string();
    assert!(
        why.contains("not a field of `dst1`") && why.contains("dst1.Fields"),
        "{why}"
    );
}

/// **A field's events run on the binding's way** (#126): `OnGetText` shapes
/// the text the control shows, `OnSetText` the text it typed, and
/// `OnValidate` may refuse the value before it is kept. The user's file
/// gets each handler with the Field's own signature.
#[test]
fn makepad_runs_a_field_s_events_on_the_binding() {
    let r = catalog();
    let mut d = bound_form(&r);
    let mut name = r
        .instantiate(
            "Field",
            "field1".to_string(),
            Rect::new(0.0, 0.0, 28.0, 28.0),
        )
        .expect("Field instantiates");
    name.set_name("name");
    name.props.insert("field".into(), Value::Str("name".into()));
    name.events
        .insert("on_field_get_text".into(), "name_get_text".into());
    name.events
        .insert("on_field_set_text".into(), "name_set_text".into());
    name.events
        .insert("on_field_validate".into(), "name_validate".into());
    d.add_child("dst1", name).unwrap();
    let mut active = r
        .instantiate(
            "Field",
            "field2".to_string(),
            Rect::new(0.0, 0.0, 28.0, 28.0),
        )
        .expect("Field instantiates");
    active.set_name("active_field");
    active
        .props
        .insert("field".into(), Value::Str("active".into()));
    d.add_child("dst1", active).unwrap();

    let mut grid = r
        .instantiate(
            "Grid",
            "grid1".to_string(),
            Rect::new(0.0, 0.0, 200.0, 90.0),
        )
        .expect("Grid instantiates");
    grid.set_name("grid1");
    grid.props
        .insert("data_source".into(), Value::Ref("dst1".into()));
    d.add_child("form_main", grid).unwrap();

    let out = generate_designer(&GeradorMakepad, &d, &r);
    // the Grid shows the same text the other controls do (#574)
    assert!(
        out.contains(".filter(|c| [\"name\"].contains(&c.name.as_str()))")
            && out.contains("self.form.name_get_text(&value, &mut req.text);"),
        "{out}"
    );
    assert!(
        out.contains("self.form.name_get_text(&value, &mut text);"),
        "{out}"
    );
    assert!(out.contains("self.form.name_set_text(&mut text);"), "{out}");
    assert!(
        out.contains("self.form.name_validate(&value, &mut error);"),
        "{out}"
    );
    // a field with no event keeps the short path
    assert!(
        out.contains("let val = self.form.dst1.active_field.text();"),
        "{out}"
    );

    let user = generate_user(&GeradorMakepad, &d, &r);
    assert!(
        user.contains(
            "pub fn name_validate(&mut self, _value: &crawrad_binding::FieldValue, _error: &mut String)"
        ),
        "{user}"
    );
    assert!(
        user.contains("pub fn name_set_text(&mut self, _text: &mut String)"),
        "{user}"
    );
}

/// **A field shows itself as the form keeps it** (#126 stage 4): the
/// dataset's type builds the field with its DisplayLabel, DisplayFormat and
/// ReadOnly, and a control bound to a read-only field is read-only too. A
/// field left at the defaults builds exactly as before.
#[test]
fn makepad_builds_each_field_as_it_shows_itself() {
    let r = catalog();
    let mut d = bound_form(&r);
    let mut name = r
        .instantiate(
            "Field",
            "field1".to_string(),
            Rect::new(0.0, 0.0, 28.0, 28.0),
        )
        .expect("Field instantiates");
    name.set_name("name");
    name.props.insert("field".into(), Value::Str("name".into()));
    name.props
        .insert("display_label".into(), Value::Str("Full name".into()));
    name.props.insert("readonly".into(), Value::Bool(true));
    d.add_child("dst1", name).unwrap();
    let mut active = r
        .instantiate(
            "Field",
            "field2".to_string(),
            Rect::new(0.0, 0.0, 28.0, 28.0),
        )
        .expect("Field instantiates");
    active.set_name("active_field");
    active
        .props
        .insert("field".into(), Value::Str("active".into()));
    d.add_child("dst1", active).unwrap();

    let out = generate_designer(&GeradorMakepad, &d, &r);
    assert!(
        out.contains("label: \"Full name\".into()") && out.contains("read_only: true"),
        "{out}"
    );
    assert!(
        out.contains(
            "active_field: crawrad_binding::TypedField::new(\"active\", crawrad_binding::FieldType::Text, true),"
        ),
        "a field at the defaults builds as before: {out}"
    );
    assert!(
        out.contains("#[rust(true)]\n    pub edit_name_declared_readonly: bool,"),
        "the Edit bound to a read-only field is read-only: {out}"
    );
}

#[test]
fn makepad_emits_schema_checks_only_under_scope() {
    let r = catalog();
    let d = bound_form(&r);

    {
        let _on = crate::SchemaCheckScope::new(true);
        let with_checks = generate_designer(&GeradorMakepad, &d, &r);
        assert!(
            with_checks.contains("portadb_derive::query!("),
            "expected portadb_derive::query! when SchemaCheckScope is active:\n{with_checks}"
        );
    }

    {
        let _off = crate::SchemaCheckScope::new(false);
        let without_checks = generate_designer(&GeradorMakepad, &d, &r);
        assert!(
            !without_checks.contains("portadb_derive::query!("),
            "unexpected portadb_derive::query! when SchemaCheckScope is inactive:\n{without_checks}"
        );
    }
}

/// **A dataset answers to the program** (#541): the rows follow what the code
/// changes, and each event the Object Inspector offers is called.
#[test]
fn makepad_calls_the_events_of_a_dataset() {
    let r = catalog();
    let mut d = bound_form(&r);
    let plain = generate_designer(&GeradorMakepad, &d, &r);
    assert!(
        plain.contains("self.form.dst1.follow(&self.form.conn1.url, &mut self.dst1_reading)"),
        "{plain}"
    );
    assert!(
        plain.contains("crawrad_runtime::dialogs::show_error(why);"),
        "a refusal nobody handles is said: {plain}"
    );
    assert!(!plain.contains("for _ in 0..4"), "nobody to tell: {plain}");

    let events = &mut d.node_mut("dst1").expect("the dataset").events;
    events.insert("on_data_change".into(), "dst1_data_change".into());
    events.insert("on_error".into(), "dst1_error".into());
    let told = generate_designer(&GeradorMakepad, &d, &r);
    assert!(told.contains("self.form.dst1_data_change();"), "{told}");
    assert!(told.contains("self.form.dst1_error(&why);"), "{told}");
    assert!(!told.contains("dialogs::show_error(why)"), "{told}");
}

/// A record begun in `OnCreate` keeps the day its program gave it: the date the picker
/// was drawn with is nobody's choice, and is not written into it.
#[test]
fn the_date_a_picker_was_drawn_with_is_not_written_into_a_new_record() {
    let r = catalog();
    let mut d = bound_form(&r);
    let mut picker = r
        .instantiate(
            "DateTimePicker",
            "dtp_day",
            Rect::new(8.0, 200.0, 120.0, 24.0),
        )
        .expect("it instantiates");
    picker.set_name("dtp_day");
    picker
        .props
        .insert("date_time".into(), Value::Str("2000-01-01".into()));
    let to = BindingDef::new("dst1", BindingMode::TwoWay).with_field("day");
    picker.set_binding("date_time", to);
    d.add_child("form_main", picker).expect("it goes in");

    let code = generate_designer(&GeradorMakepad, &d, &r);
    let known = "#[rust(\"2000-01-01\".to_string())]\n    pub dtp_day_date_time_bound";
    assert!(code.contains(known), "{code}");
}
