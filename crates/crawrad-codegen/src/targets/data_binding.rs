//! Declarative data binding code emission for generated forms (ADR 0041, ADR 0036).

use crate::{Erro, literal};
use crawrad_ir::binding::BindingMode;
use crawrad_ir::{Document, Node};
use crawrad_note::note;

#[note("targets-data-binding-boundcontrol")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundControl {
    /// Node id in the document.
    pub node_id: String,
    /// Identifier in generated code (e.g. `edit_name`).
    pub node_name: String,
    /// Component class name (`"Edit"` or `"CheckBox"`).
    pub class: String,
    /// Bound property name (`"text"` or `"checked"`).
    pub prop: String,
    /// Target column name in the dataset schema.
    pub column: String,
    /// Binding synchronization mode.
    pub mode: BindingMode,
    /// Identifier of the bound `Dataset` component.
    pub dataset_name: String,
    /// Identifier of the `Connection` supplying the connection.
    pub engine_name: String,
    /// Design-time `readonly` declared on the control (`true` keeps it
    /// read-only even while the dataset is in `Edit`/`Insert`).
    pub declared_readonly: bool,
    /// The dataset's typed member for `column`, when the dataset keeps
    /// persistent fields (#126 stage 3): the Makepad target then reads and
    /// writes through it, so a wrong name does not compile.
    pub member: Option<TypedMember>,
}

/// The typed field a binding goes through, and the handlers its `Field`
/// wires (#126): each `None` when the event is not wired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedMember {
    /// The member of the dataset's type (`name` in `dst1.name`).
    pub name: String,
    /// `OnGetText`: the text the controls show for the value.
    pub get_text: Option<String>,
    /// `OnSetText`: the typed text, before it is read as a value.
    pub set_text: Option<String>,
    /// `OnValidate`: the value, before it is kept.
    pub validate: Option<String>,
}

#[note("targets-data-binding-datasetaction")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetAction {
    /// Action node id in the document.
    pub node_id: String,
    /// Identifier in generated code (e.g. `act_next`).
    pub action_name: String,
    /// Operation name (e.g. `"First"`, `"Next"`, `"Post"`, etc.).
    pub operation: String,
    /// Identifier of the bound `Dataset` component.
    pub dataset_name: String,
    /// Identifier of the `Connection` supplying the connection.
    pub engine_name: String,
    /// Whether the action has an `on_execute` handler.
    pub has_on_execute: bool,
    /// Whether the action has an `on_update` handler.
    pub has_on_update: bool,
}

#[note("targets-data-binding-dataset-action-of")]
pub fn dataset_action_of(doc: &Document, act_node: &Node) -> Result<Option<DatasetAction>, Erro> {
    if act_node.class != "Action" {
        return Ok(None);
    }
    let op = match act_node.props.get("dataset_operation") {
        Some(crawrad_ir::Value::Enum(s)) | Some(crawrad_ir::Value::Str(s))
            if s != "None" && !s.is_empty() =>
        {
            s.as_str()
        }
        _ => return Ok(None),
    };
    let dataset_ref = match act_node.props.get("dataset") {
        Some(crawrad_ir::Value::Ref(id)) | Some(crawrad_ir::Value::Str(id))
            if !id.trim().is_empty() =>
        {
            id.as_str()
        }
        _ => return Ok(None),
    };
    let Some(conn) = crate::targets::shared::bound_dataset_connection(doc, dataset_ref)? else {
        return Ok(None);
    };
    let action_name = crate::identificador(act_node.name())?;
    let has_on_execute = act_node
        .events
        .get("on_execute")
        .is_some_and(|h| !h.trim().is_empty());
    let has_on_update = act_node
        .events
        .get("on_update")
        .is_some_and(|h| !h.trim().is_empty());
    Ok(Some(DatasetAction {
        node_id: act_node.id.clone(),
        action_name,
        operation: op.to_string(),
        dataset_name: conn.dataset_name,
        engine_name: conn.engine_name,
        has_on_execute,
        has_on_update,
    }))
}

#[note("targets-data-binding-collect-dataset-actions")]
pub fn collect_dataset_actions(
    doc: &Document,
    emitted: &[&Node],
) -> Result<Vec<DatasetAction>, Erro> {
    let mut actions = Vec::new();
    for node in emitted {
        if let Some(da) = dataset_action_of(doc, node)? {
            actions.push(da);
        }
    }
    Ok(actions)
}

#[note("targets-data-binding-dataset-action-enabled-expr")]
pub fn dataset_action_enabled_expr(operation: &str, adapter: &str) -> String {
    match operation {
        "First" | "Prior" => format!(
            "{adapter}.state().get().is_open() && {adapter}.collection().cursor().is_some() && {adapter}.collection().cursor() != Some(0)"
        ),
        "Next" | "Last" => format!(
            "{adapter}.state().get().is_open() && {adapter}.collection().cursor().is_some_and(|c| c + 1 < {adapter}.collection().len())"
        ),
        "Insert" => format!(
            "matches!({adapter}.state().get(), crawrad_binding::DatasetState::Browse | crawrad_binding::DatasetState::Inactive)"
        ),
        "Edit" | "Delete" => format!(
            "{adapter}.state().get() == crawrad_binding::DatasetState::Browse && {adapter}.collection().cursor().is_some()"
        ),
        "Post" | "Cancel" => format!("{adapter}.state().get().can_modify()"),
        "Refresh" => format!("{adapter}.state().get().is_open()"),
        _ => "false".to_string(),
    }
}

#[note("targets-data-binding-dataset-operation-call")]
pub fn dataset_operation_call(operation: &str, adapter_expr: &str, indent: &str) -> String {
    let call = match operation {
        "First" => "adapter.collection().first()",
        "Prior" => "adapter.collection().previous()",
        "Next" => "adapter.collection().next()",
        "Last" => "adapter.collection().last()",
        "Insert" => "adapter.insert()",
        "Edit" => "adapter.edit()",
        "Delete" => "adapter.delete()",
        "Post" => "adapter.post()",
        "Cancel" => "adapter.cancel()",
        "Refresh" => "adapter.refresh()",
        _ => return String::new(),
    };
    // one statement, so the caller's `if` around it never nests a second one
    format!("{indent}let _ = {adapter_expr}.as_ref().map(|adapter| {call});\n")
}

#[note("targets-data-binding-collect-bound-controls")]
pub fn collect_bound_controls(
    doc: &Document,
    emitted: &[&Node],
) -> Result<Vec<BoundControl>, Erro> {
    let mut controls = Vec::new();
    for node in emitted {
        let (prop, expected_class) = match node.class.as_str() {
            "Edit" => ("text", "Edit"),
            "CheckBox" => ("checked", "CheckBox"),
            _ => continue,
        };
        let Some(binding) = node.bindings.get(prop) else {
            continue;
        };
        let Some(ref col) = binding.field else {
            continue;
        };
        if col.trim().is_empty() {
            continue;
        }
        let Some(conn) = crate::targets::shared::bound_dataset_connection(doc, &binding.source)?
        else {
            continue;
        };
        let node_name = crate::identificador(node.name())?;
        let member = typed_member(doc, &binding.source, col, node.name())?;
        // A read-only field makes its controls read-only too (#126 stage 4).
        let field_read_only = doc.node(&binding.source).is_some_and(|ds| {
            crawrad_ir::field::FieldDisplay::of_column(doc, ds, col)
                .is_some_and(|(_, shown)| shown.read_only)
        });
        let declared_readonly = field_read_only
            || matches!(
                node.props.get("readonly"),
                Some(crawrad_ir::Value::Bool(true))
            );
        controls.push(BoundControl {
            node_id: node.id.clone(),
            node_name,
            class: expected_class.to_string(),
            prop: prop.to_string(),
            column: col.clone(),
            mode: binding.mode,
            dataset_name: conn.dataset_name,
            engine_name: conn.engine_name,
            declared_readonly,
            member,
        });
    }
    Ok(controls)
}

/// The typed member a binding to `column` of `dataset` goes through, when
/// the dataset keeps persistent fields (#126 stage 3); `None` when it keeps
/// none and the column is read by name, as before.
///
/// # Errors
///
/// The dataset keeps fields and `column` is none of them: the binding would
/// read a field the dataset does not declare, so the generation stops and
/// says where to add it.
fn typed_member(
    doc: &Document,
    dataset: &str,
    column: &str,
    control: &str,
) -> Result<Option<TypedMember>, Erro> {
    let Some(node) = doc.node(dataset) else {
        return Ok(None);
    };
    let fields = crate::targets::makepad::dataset_fields::fields_of(doc, node)?;
    if fields.is_empty() {
        return Ok(None);
    }
    match fields.into_iter().find(|(_, f)| f.name == column) {
        Some((member, _)) => {
            let field = node
                .children
                .iter()
                .filter_map(|id| doc.node(id))
                .find(|n| crate::identificador(n.name()).is_ok_and(|m| m == member));
            let handler = |event: &str| -> Result<Option<String>, Erro> {
                match field.and_then(|n| n.events.get(event)) {
                    Some(h) if !h.trim().is_empty() => Ok(Some(crate::identificador(h)?)),
                    _ => Ok(None),
                }
            };
            Ok(Some(TypedMember {
                get_text: handler("on_field_get_text")?,
                set_text: handler("on_field_set_text")?,
                validate: handler("on_field_validate")?,
                name: member,
            }))
        }
        None => Err(Erro::Message(format!(
            "`{control}` is bound to `{column}`, which is not a field of `{}`: add it in {}.Fields, or bind another field",
            node.name(),
            node.name()
        ))),
    }
}

/// `active`, and every dataset in `typed` it does not already name.
pub fn with_typed(
    mut active: Vec<(String, String)>,
    typed: &[(String, String)],
) -> Vec<(String, String)> {
    active.extend(typed.iter().cloned());
    active.sort();
    active.dedup();
    active
}

/// The datasets of `emitted` that keep persistent fields (#126) and reach a
/// connection: `(dataset, connection)`, as [`active_datasets`] gives them.
///
/// # Errors
///
/// A name that is not an identifier.
pub fn typed_datasets(doc: &Document, emitted: &[&Node]) -> Result<Vec<(String, String)>, Erro> {
    let mut out = Vec::new();
    for node in emitted {
        if crawrad_ir::field::FieldDescriptor::of_dataset(doc, node).is_empty() {
            continue;
        }
        if let Some(b) = crate::targets::shared::bound_dataset_connection(doc, &node.id)? {
            out.push((b.dataset_name, b.engine_name));
        }
    }
    Ok(out)
}

#[note("targets-data-binding-active-datasets")]
pub fn active_datasets(
    controls: &[BoundControl],
    actions: &[DatasetAction],
) -> Vec<(String, String)> {
    let mut list: Vec<(String, String)> = controls
        .iter()
        .map(|c| (c.dataset_name.clone(), c.engine_name.clone()))
        .chain(
            actions
                .iter()
                .map(|a| (a.dataset_name.clone(), a.engine_name.clone())),
        )
        .collect();
    list.sort();
    list.dedup();
    list
}

#[note("targets-data-binding-distinct-datasets")]
pub fn distinct_datasets(controls: &[BoundControl]) -> Vec<(String, String)> {
    active_datasets(controls, &[])
}

#[note("targets-data-binding-egui-fields-all")]
pub fn egui_fields_all(controls: &[BoundControl], actions: &[DatasetAction]) -> (String, String) {
    let datasets = active_datasets(controls, actions);
    if datasets.is_empty() && controls.is_empty() {
        return (String::new(), String::new());
    }
    let mut fields = String::new();
    let mut defaults = String::new();

    for (dataset, _) in datasets {
        fields.push_str(&format!(
            "    pub {dataset}_adapter: Option<crawrad_binding::DatasetAdapter>,\n\
             \x20   pub {dataset}_opened: bool,\n\
             \x20   pub {dataset}_error: Option<String>,\n"
        ));
        defaults.push_str(&format!(
            "            {dataset}_adapter: None,\n\
             \x20           {dataset}_opened: false,\n\
             \x20           {dataset}_error: None,\n"
        ));
    }

    for c in controls {
        let name = &c.node_name;
        let prop = &c.prop;
        let declared_readonly = c.declared_readonly;
        fields.push_str(&format!(
            "    pub {name}_{prop}_bound: String,\n\
             \x20   pub {name}_declared_readonly: bool,\n"
        ));
        defaults.push_str(&format!(
            "            {name}_{prop}_bound: String::new(),\n\
             \x20           {name}_declared_readonly: {declared_readonly},\n"
        ));
    }

    (fields, defaults)
}

#[note("targets-data-binding-egui-fields")]
pub fn egui_fields(controls: &[BoundControl]) -> (String, String) {
    egui_fields_all(controls, &[])
}

#[note("targets-data-binding-open-datasets-code")]
pub fn open_datasets_code(datasets: &[(String, String)], form: &str) -> String {
    open_datasets_attaching(datasets, form, &[])
}

/// [`open_datasets_code`], and the datasets named in `typed` -- those with
/// persistent fields (#126) -- have their fields follow the adapter the
/// moment it opens.
pub fn open_datasets_attaching(
    datasets: &[(String, String)],
    form: &str,
    typed: &[String],
) -> String {
    let mut code = String::new();
    for (dataset, engine) in datasets {
        let opened = match typed.contains(dataset) {
            true => format!(
                "Ok(adapter) => {{\n\
                 \x20                   {form}{dataset}.attach(&adapter);\n\
                 \x20                   self.{dataset}_adapter = Some(adapter)\n\
                 \x20               }}\n"
            ),
            false => format!("Ok(adapter) => self.{dataset}_adapter = Some(adapter),\n"),
        };
        let open_expr = crate::targets::shared::bound_dataset_open(
            &format!("&{form}{engine}.url"),
            &format!("&{form}{dataset}.table"),
        );
        code.push_str(&format!(
            "        let {dataset}_just_opened = !self.{dataset}_opened;\n\
             \x20       if {dataset}_just_opened {{\n\
             \x20           self.{dataset}_opened = true;\n\
             \x20           match {open_expr} {{\n\
             \x20               {opened}\
             \x20               Err(err) => self.{dataset}_error = Some(err),\n\
             \x20           }}\n\
             \x20       }}\n"
        ));
    }
    code
}

#[note("targets-data-binding-model-to-widget")]
fn model_to_widget(
    controls: &[BoundControl],
    form: &str,
    typed: bool,
    push: impl Fn(&BoundControl) -> String,
) -> String {
    let mut code = String::new();
    for c in controls {
        let name = &c.node_name;
        let prop = &c.prop;
        let col = literal(&c.column);
        let ds = &c.dataset_name;
        // a check box compares in ONE spelling, "true"/"false", so a "1" from the
        // database is not written back as "true" the moment it is shown
        let (normalize, assign) = if c.class == "Edit" {
            (
                String::new(),
                format!("                {form}{name}.text = val.clone();\n"),
            )
        } else {
            (
                "            let val = (val.eq_ignore_ascii_case(\"true\") || val == \"1\").to_string();\n"
                    .to_string(),
                format!(
                    "                let is_checked = val == \"true\";\n\
                     \x20               {form}{name}.checked = is_checked;\n"
                ),
            )
        };
        let extra = push(c);
        // OneTime reads only on the open: the condition rides in the same `if`
        // (a nested one is what Clippy's `collapsible_if` refuses in the app)
        let adapter = if c.mode == BindingMode::OneTime {
            format!("self.{ds}_adapter.as_ref().filter(|_| {ds}_just_opened)")
        } else {
            format!("self.{ds}_adapter.as_ref()")
        };
        // Through the typed member when there is one: a field the dataset
        // does not declare is then a compile error, not an empty string.
        let (bind, read) = match (&c.member, typed) {
            (Some(m), true) => ("_adapter", typed_read(m, form, ds)),
            _ => ("adapter", format!("adapter.field_or_create({col}).get()")),
        };
        code.push_str(&format!(
            "        if let Some({bind}) = {adapter} {{\n\
             \x20           let val = {read};\n\
             {normalize}\
             \x20           if val != self.{name}_{prop}_bound {{\n\
             {assign}\
             {extra}\
             \x20               self.{name}_{prop}_bound = val;\n\
             \x20           }}\n\
             \x20       }}\n"
        ));
    }
    code
}

#[note("targets-data-binding-widget-to-model")]
fn widget_to_model(c: &BoundControl, form: &str, indent: &str, typed: bool) -> String {
    if !matches!(c.mode, BindingMode::TwoWay | BindingMode::OneWayToSource) {
        return String::new();
    }
    let name = &c.node_name;
    let prop = &c.prop;
    let col = literal(&c.column);
    let ds = &c.dataset_name;
    let current = if c.class == "Edit" {
        format!("{form}{name}.text.clone()")
    } else {
        format!("{form}{name}.checked.to_string()")
    };
    if let (Some(m), true) = (&c.member, typed)
        && (m.set_text.is_some() || m.validate.is_some())
    {
        return typed_write_with_events(m, &current, form, indent, ds, name, prop);
    }
    if let (Some(m), true) = (&c.member, typed) {
        let m = &m.name;
        // The field's type checks what was typed: a refusal is the dataset's
        // error to show, never a value kept in the wrong type.
        return format!(
            "{indent}let current = {current};\n\
             {indent}if current != self.{name}_{prop}_bound {{\n\
             {indent}    if self.{ds}_adapter.is_some()\n\
             {indent}        && let Err(err) = {form}{ds}.{m}.set_text(&current)\n\
             {indent}    {{\n\
             {indent}        self.{ds}_error = Some(err);\n\
             {indent}    }}\n\
             {indent}    self.{name}_{prop}_bound = current;\n\
             {indent}}}\n"
        );
    }
    format!(
        "{indent}let current = {current};\n\
         {indent}if current != self.{name}_{prop}_bound {{\n\
         {indent}    if let Some(ref adapter) = self.{ds}_adapter {{\n\
         {indent}        adapter.field_or_create({col}).set(current.clone());\n\
         {indent}    }}\n\
         {indent}    self.{name}_{prop}_bound = current;\n\
         {indent}}}\n"
    )
}

/// The read of a typed field's text, through its `OnGetText` when wired:
/// the handler gets the value and may change the text the control shows.
fn typed_read(m: &TypedMember, form: &str, ds: &str) -> String {
    let field = format!("{form}{ds}.{}", m.name);
    match &m.get_text {
        None => format!("{field}.text()"),
        Some(h) => format!(
            "{{\n\
             \x20               let mut text = {field}.text();\n\
             \x20               if let Ok(value) = {field}.value() {{\n\
             \x20                   {form}{h}(&value, &mut text);\n\
             \x20               }}\n\
             \x20               text\n\
             \x20           }}"
        ),
    }
}

/// The write of a typed field whose `Field` wires `OnSetText` or
/// `OnValidate`: the text goes through `OnSetText`, is read by the field's
/// type, and the value through `OnValidate` -- any refusal is the dataset's
/// error, and nothing is kept.
fn typed_write_with_events(
    m: &TypedMember,
    current: &str,
    form: &str,
    indent: &str,
    ds: &str,
    name: &str,
    prop: &str,
) -> String {
    let field = format!("{form}{ds}.{}", m.name);
    // `mut` only where a handler writes: the app's own build denies warnings
    let (text_let, set) = match &m.set_text {
        Some(h) => (
            "let mut text",
            format!("{indent}        {form}{h}(&mut text);\n"),
        ),
        None => ("let text", String::new()),
    };
    let check = match &m.validate {
        Some(h) => format!(
            "{indent}            Ok(value) => {{\n\
             {indent}                let mut error = String::new();\n\
             {indent}                {form}{h}(&value, &mut error);\n\
             {indent}                if error.is_empty() {{\n\
             {indent}                    {field}.set(&value)\n\
             {indent}                }} else {{\n\
             {indent}                    Err(error)\n\
             {indent}                }}\n\
             {indent}            }}\n"
        ),
        None => format!("{indent}            Ok(value) => {field}.set(&value),\n"),
    };
    format!(
        "{indent}let current = {current};\n\
         {indent}if current != self.{name}_{prop}_bound {{\n\
         {indent}    if self.{ds}_adapter.is_some() {{\n\
         {indent}        {text_let} = current.clone();\n\
         {set}\
         {indent}        let kept = match {field}.descriptor().parse(&text) {{\n\
         {check}\
         {indent}            Err(err) => Err(err),\n\
         {indent}        }};\n\
         {indent}        if let Err(err) = kept {{\n\
         {indent}            self.{ds}_error = Some(err);\n\
         {indent}        }}\n\
         {indent}    }}\n\
         {indent}    self.{name}_{prop}_bound = current;\n\
         {indent}}}\n"
    )
}

/// Effective `readonly` expression for a control bound to a `Dataset` adapter:
/// `declared_readonly || !adapter.state().get().can_modify()`.
///
/// A bound control is read-only in `Inactive` / `Browse` (or when the adapter
/// has not opened) and writable only in `Edit` / `Insert`, unless the designer
/// declared it read-only. Never wired through `enabled`: per #74 and Slint's
/// `TextInput` contract, `readonly` refuses edits without greying out or
/// blocking focus, caret, and text selection.
pub fn bound_control_readonly_expr(declared_field: &str, dataset_name: &str) -> String {
    format!(
        "self.{declared_field} || !self.{dataset_name}_adapter.as_ref().is_some_and(|adapter| adapter.state().get().can_modify())"
    )
}

/// Emits the per-sync `readonly` assignments for every bound scalar control.
pub fn bound_controls_readonly_sync(controls: &[BoundControl], form: &str) -> String {
    let mut code = String::new();
    for c in controls {
        let name = &c.node_name;
        let expr =
            bound_control_readonly_expr(&format!("{name}_declared_readonly"), &c.dataset_name);
        code.push_str(&format!("        {form}{name}.readonly = {expr};\n"));
    }
    code
}

#[note("targets-data-binding-egui-before-components-all")]
pub fn egui_before_components_all(controls: &[BoundControl], actions: &[DatasetAction]) -> String {
    let datasets = active_datasets(controls, actions);
    if datasets.is_empty() && controls.is_empty() && actions.is_empty() {
        return String::new();
    }
    let mut code = open_datasets_code(&datasets, "self.");
    for a in actions {
        if !a.has_on_update {
            let expr = dataset_action_enabled_expr(&a.operation, "adapter");
            code.push_str(&format!(
                "        self.{}.enabled = self.{}_adapter.as_ref().is_some_and(|adapter| {expr});\n",
                a.action_name, a.dataset_name
            ));
        }
    }
    code.push_str(&bound_controls_readonly_sync(controls, "self."));
    code.push_str(&model_to_widget(controls, "self.", false, |_| {
        String::new()
    }));
    code
}

#[note("targets-data-binding-egui-before-components")]
pub fn egui_before_components(controls: &[BoundControl]) -> String {
    egui_before_components_all(controls, &[])
}

#[note("targets-data-binding-egui-after-components")]
pub fn egui_after_components(controls: &[BoundControl]) -> String {
    controls
        .iter()
        .map(|c| {
            let block = widget_to_model(c, "self.", "            ", false);
            if block.is_empty() {
                block
            } else {
                format!("        {{\n{block}        }}\n")
            }
        })
        .collect()
}

#[note("targets-data-binding-makepad-app-state-all")]
pub fn makepad_app_state_all(
    controls: &[BoundControl],
    actions: &[DatasetAction],
) -> Option<crate::targets::makepad::components::codegen::AppState> {
    makepad_app_state_with(controls, actions, &[])
}

/// [`makepad_app_state_all`], with the datasets that keep persistent fields
/// (#126) opened too: a field reads nothing from a dataset nobody opens.
pub fn makepad_app_state_with(
    controls: &[BoundControl],
    actions: &[DatasetAction],
    typed: &[(String, String)],
) -> Option<crate::targets::makepad::components::codegen::AppState> {
    let datasets = with_typed(active_datasets(controls, actions), typed);
    if datasets.is_empty() && controls.is_empty() {
        return None;
    }
    let mut field = String::new();

    for (dataset, _) in datasets {
        field.push_str(&format!(
            "    #[rust]\n    pub {dataset}_adapter: Option<DatasetAdapter>,\n\
             \x20   #[rust]\n    pub {dataset}_opened: bool,\n\
             \x20   #[rust]\n    pub {dataset}_error: Option<String>,\n"
        ));
    }

    for c in controls {
        let name = &c.node_name;
        let prop = &c.prop;
        let ro_attr = if c.declared_readonly {
            "    #[rust(true)]\n"
        } else {
            "    #[rust]\n"
        };
        field.push_str(&format!(
            "    #[rust]\n    pub {name}_{prop}_bound: String,\n\
             {ro_attr}    pub {name}_declared_readonly: bool,\n"
        ));
    }

    Some(crate::targets::makepad::components::codegen::AppState {
        uses: "use crawrad_binding::DatasetAdapter;\n".to_string(),
        field,
        handle: String::new(),
    })
}

#[note("targets-data-binding-makepad-app-state")]
pub fn makepad_app_state(
    controls: &[BoundControl],
) -> Option<crate::targets::makepad::components::codegen::AppState> {
    makepad_app_state_all(controls, &[])
}

#[note("targets-data-binding-makepad-model-to-widget")]
pub fn makepad_model_to_widget(controls: &[BoundControl]) -> String {
    model_to_widget(controls, "self.form.", true, |c| {
        let name = &c.node_name;
        if c.class == "Edit" {
            format!("                self.ui.text_input(id!({name})).set_text(cx, &val);\n")
        } else {
            format!(
                "                if let Some(mut inner) = self.ui.check_box(id!({name}_box)).borrow_mut() {{\n\
                 \x20                   let state = if is_checked {{ id!(active.on) }} else {{ id!(active.off) }};\n\
                 \x20                   inner.animator_play(cx, state);\n\
                 \x20               }}\n"
            )
        }
    })
}

#[note("targets-data-binding-makepad-sync-all")]
pub fn makepad_sync_all(controls: &[BoundControl], actions: &[DatasetAction]) -> String {
    let datasets = active_datasets(controls, actions);
    if datasets.is_empty() && controls.is_empty() && actions.is_empty() {
        return String::new();
    }
    let mut code = open_datasets_code(&datasets, "self.form.");
    for a in actions {
        if !a.has_on_update {
            let expr = dataset_action_enabled_expr(&a.operation, "adapter");
            code.push_str(&format!(
                "        self.form.{}.enabled = self.{}_adapter.as_ref().is_some_and(|adapter| {expr});\n",
                a.action_name, a.dataset_name
            ));
        }
    }
    code.push_str(&bound_controls_readonly_sync(controls, "self.form."));
    code.push_str(&makepad_model_to_widget(controls));
    code
}

#[note("targets-data-binding-makepad-sync")]
pub fn makepad_sync(controls: &[BoundControl]) -> String {
    makepad_sync_all(controls, &[])
}

#[note("targets-data-binding-makepad-writeback")]
pub fn makepad_writeback(doc: &Document, node: &Node) -> Result<String, Erro> {
    Ok(collect_bound_controls(doc, &[node])?
        .first()
        .map(|c| widget_to_model(c, "self.form.", "            ", true))
        .unwrap_or_default())
}

/// A Grid bound to a table-mode Dataset whose adapter the form holds: the grid
/// and the dataset's controls show the same record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetGrid {
    /// Identifier of the Grid in generated code.
    pub grid_name: String,
    /// Identifier of the Dataset it shows.
    pub dataset_name: String,
    /// Design-time `readonly` declared on the Grid (`true` keeps it read-only
    /// even while the dataset is in `Edit`/`Insert`).
    pub declared_readonly: bool,
}

/// The emitted grids that follow (and drive) an active Dataset adapter.
///
/// # Errors
///
/// A grid name the generator cannot write.
pub fn dataset_grids(
    doc: &Document,
    emitted: &[&Node],
    datasets: &[(String, String)],
) -> Result<Vec<DatasetGrid>, Erro> {
    let mut grids = Vec::new();
    for node in emitted.iter().filter(|n| n.class == "Grid") {
        let Some(dataset) =
            crawrad_ir::design_rows::grid_binding(doc, node).and_then(|b| b.dataset)
        else {
            continue;
        };
        if !crate::targets::shared::dataset_table_mode(dataset) {
            continue;
        }
        let Ok(dataset_name) = crate::identificador(dataset.name()) else {
            continue;
        };
        if datasets.iter().any(|(d, _)| *d == dataset_name) {
            let declared_readonly = matches!(
                node.props.get("readonly"),
                Some(crawrad_ir::Value::Bool(true))
            );
            grids.push(DatasetGrid {
                grid_name: crate::identificador(node.name())?,
                dataset_name,
                declared_readonly,
            });
        }
    }
    Ok(grids)
}

/// The state a dataset grid keeps: what it last saw of the dataset and its row.
pub fn dataset_grid_fields(grids: &[DatasetGrid], attr: &str) -> String {
    grids
        .iter()
        .map(|g| {
            let n = &g.grid_name;
            let ro_attr = if attr.is_empty() {
                ""
            } else if g.declared_readonly {
                "    #[rust(true)]\n"
            } else {
                attr
            };
            format!(
                "{attr}    pub {n}_ds_seen: Option<(crawrad_binding::DatasetState, usize)>,\n\
                 {attr}    pub {n}_rec_seen: Option<usize>,\n\
                 {ro_attr}    pub {n}_declared_readonly: bool,\n"
            )
        })
        .collect()
}

/// Each frame: a dataset back in Browse after a change (Post, Cancel, Delete)
/// reloads the grid; a row the user picks in the grid moves the dataset cursor,
/// so the controls bound to the dataset follow.
///
/// A grid that (re)opens, at start or after a reload, first stands on the
/// dataset's record (clamped to the last row after a Delete) instead of row 0;
/// that row is recorded as seen, so it never moves the cursor back.
///
/// `reload` empties the grid so it reopens; `opened` says it is open;
/// `rec_no` is the grid's current row; `set_row` makes `row` the grid's row.
fn dataset_grid_follow(
    g: &DatasetGrid,
    form: &str,
    reload: &str,
    opened: &str,
    rec_no: &str,
    set_row: &str,
) -> String {
    let n = &g.grid_name;
    let ds = &g.dataset_name;
    let ro_expr = bound_control_readonly_expr(&format!("{n}_declared_readonly"), ds);
    format!(
        "        {form}{n}.readonly = {ro_expr};\n\
         \x20       if let Some(adapter) = self.{ds}_adapter.as_ref() {{\n\
         \x20           let seen = (adapter.state().get(), adapter.collection().len());\n\
         \x20           let browse = seen.0 == crawrad_binding::DatasetState::Browse;\n\
         \x20           if browse && self.{n}_ds_seen.is_some_and(|s| s != seen) {{\n\
         \x20               {reload}\n\
         \x20               self.{n}_rec_seen = None;\n\
         \x20           }} else if browse && {opened} && self.{n}_rec_seen.is_none() {{\n\
         \x20               let rows = adapter.collection();\n\
         \x20               let row = rows.cursor().unwrap_or(0).min(rows.len().saturating_sub(1));\n\
         \x20               if !rows.is_empty() && rows.cursor() != Some(row) {{\n\
         \x20                   rows.set_cursor(Some(row));\n\
         \x20               }}\n\
         \x20               {set_row}\n\
         \x20               self.{n}_rec_seen = Some(row);\n\
         \x20           }} else if browse && {opened} {{\n\
         \x20               let row = {rec_no};\n\
         \x20               if self.{n}_rec_seen != Some(row) {{\n\
         \x20                   self.{n}_rec_seen = Some(row);\n\
         \x20                   adapter.collection().set_cursor(Some(row));\n\
         \x20               }}\n\
         \x20           }}\n\
         \x20           self.{n}_ds_seen = Some(seen);\n\
         \x20       }}\n"
    )
}

/// The makepad sync lines of [`dataset_grid_follow`], before the grids open.
pub fn makepad_dataset_grid_follow(grids: &[DatasetGrid]) -> String {
    grids
        .iter()
        .map(|g| {
            let n = &g.grid_name;
            dataset_grid_follow(
                g,
                "self.form.",
                &format!("self.{n}_opened = false;"),
                &format!("self.{n}_opened"),
                &format!(
                    "crawrad_runtime_makepad::CrawradDataGridWidgetRefExt::crawrad_data_grid(&self.ui, id!({n})).rec_no()"
                ),
                &format!(
                    "crawrad_runtime_makepad::CrawradDataGridWidgetRefExt::crawrad_data_grid(&self.ui, id!({n})).set_rec_no(cx, row);"
                ),
            )
        })
        .collect()
}

/// The egui lines of [`dataset_grid_follow`], before the components draw.
pub fn egui_dataset_grid_follow(grids: &[DatasetGrid]) -> String {
    grids
        .iter()
        .map(|g| {
            let n = &g.grid_name;
            dataset_grid_follow(
                g,
                "self.",
                &format!("self.{n}_rows = None;"),
                &format!("self.{n}_rows.is_some()"),
                &format!("self.{n}_rows.as_ref().map_or(0, |rows| rows.rec_no())"),
                &format!("if let Some(grid) = self.{n}_rows.as_mut() {{ grid.set_rec_no(row); }}"),
            )
        })
        .collect()
}
