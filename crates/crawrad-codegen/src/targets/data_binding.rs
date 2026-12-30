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
    /// Component class name (`"Edit"`, `"CheckBox"`, `"ComboBox"` or `"DateTimePicker"`).
    pub class: String,
    /// Bound property name (`"text"`, `"checked"` or `"date_time"`).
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
    /// The date a `DateTimePicker` was designed with, empty for the other classes. Nobody
    /// chose it, so the first sync must not write it into a record begun in `OnCreate`.
    pub designed: String,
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

/// The handlers a `Dataset` wires: each `None` when the event is not wired.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DatasetEvents {
    /// `OnNewRecord`: a record was started, still empty.
    pub new_record: Option<String>,
    /// `OnAfterPost`: the record was saved.
    pub after_post: Option<String>,
    /// `OnAfterDelete`: the record was deleted.
    pub after_delete: Option<String>,
    /// `OnDataChange`: the record in front, its values or its state changed.
    pub data_change: Option<String>,
    /// `OnError`: an opening or an operation was refused.
    pub error: Option<String>,
}

/// The [`DatasetEvents`] of the dataset called `dataset` in the program.
///
/// # Errors
///
/// A handler name the generator cannot write.
pub fn dataset_events(doc: &Document, dataset: &str) -> Result<DatasetEvents, Erro> {
    let node = doc
        .nodes
        .values()
        .find(|n| crate::identificador(n.name()).is_ok_and(|name| name == dataset));
    let handler = |event: &str| match node.and_then(|n| n.events.get(event)) {
        Some(h) if !h.trim().is_empty() => crate::identificador(h).map(Some),
        _ => Ok(None),
    };
    Ok(DatasetEvents {
        new_record: handler("on_new_record")?,
        after_post: handler("on_after_post")?,
        after_delete: handler("on_after_delete")?,
        data_change: handler("on_data_change")?,
        error: handler("on_error")?,
    })
}

/// [`dataset_operation_call`] for the Makepad target: a refusal is kept for
/// `OnError` (or the message box), a saved or deleted record is told.
///
/// # Errors
///
/// A handler name the generator cannot write.
pub fn dataset_operation_told(
    doc: &Document,
    action: &DatasetAction,
    indent: &str,
) -> Result<String, Erro> {
    let (call, done) = match action.operation.as_str() {
        "Insert" => (
            "insert",
            dataset_events(doc, &action.dataset_name)?.new_record,
        ),
        "Edit" => ("edit", None),
        "Cancel" => ("cancel", None),
        // The grids over it follow the dataset, not the adapter
        "Refresh" => {
            return Ok(format!(
                "{indent}self.form.{}.refresh();\n",
                action.dataset_name
            ));
        }
        "Post" => (
            "post",
            dataset_events(doc, &action.dataset_name)?.after_post,
        ),
        "Delete" => (
            "delete",
            dataset_events(doc, &action.dataset_name)?.after_delete,
        ),
        other => {
            let adapter = format!("self.{}_adapter", action.dataset_name);
            return Ok(dataset_operation_call(other, &adapter, indent));
        }
    };
    let ds = &action.dataset_name;
    let asked = format!("self.{ds}_adapter.as_ref().map(|adapter| adapter.{call}())");
    Ok(match done {
        // two statements: a lone `if` inside the click's is what Clippy's
        // `collapsible_if` refuses in the app
        None => format!(
            "{indent}let refused = {asked}.and_then(Result::err);\n\
             {indent}if let Some(why) = refused {{\n\
             {indent}    self.{ds}_error = Some(why);\n\
             {indent}}}\n"
        ),
        Some(h) => format!(
            "{indent}match {asked} {{\n\
             {indent}    Some(Ok(())) => self.form.{h}(),\n\
             {indent}    Some(Err(why)) => self.{ds}_error = Some(why),\n\
             {indent}    None => {{}}\n\
             {indent}}}\n"
        ),
    })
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
            "ComboBox" => ("text", "ComboBox"),
            "DateTimePicker" => ("date_time", "DateTimePicker"),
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
        let designed = match node.props.get("date_time") {
            Some(crawrad_ir::Value::Str(date)) if expected_class == "DateTimePicker" => {
                date.clone()
            }
            _ => String::new(),
        };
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
            designed,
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
pub(crate) fn typed_member(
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

/// The dataset a `Chart` draws and its connection, by name; `None` when it has none.
///
/// # Errors
///
/// A name the generator cannot write.
pub fn chart_dataset(doc: &Document, node: &Node) -> Result<Option<(String, String)>, Erro> {
    let Some(crawrad_ir::Value::Ref(id)) = node.props.get("dataset") else {
        return Ok(None);
    };
    if node.class != "Chart" {
        return Ok(None);
    }
    let bound = crate::targets::shared::bound_dataset_connection(doc, id)?;
    Ok(bound.map(|b| (b.dataset_name, b.engine_name)))
}

/// `datasets` with the ones the charts of `emitted` draw.
///
/// # Errors
///
/// A name the generator cannot write.
pub fn with_charts(
    doc: &Document,
    emitted: &[&Node],
    mut datasets: Vec<(String, String)>,
) -> Result<Vec<(String, String)>, Erro> {
    for node in emitted {
        datasets.extend(chart_dataset(doc, node)?);
    }
    datasets.sort();
    datasets.dedup();
    Ok(datasets)
}

/// What the Makepad `App` keeps for each chart over a dataset: what it last read of it.
///
/// # Errors
///
/// A name the generator cannot write.
pub fn makepad_chart_fields(doc: &Document, emitted: &[&Node]) -> Result<String, Erro> {
    let mut code = String::new();
    for node in emitted {
        if chart_dataset(doc, node)?.is_some() {
            let name = crate::identificador(node.name())?;
            code.push_str(&format!(
                "    #[rust]\n    pub {name}_follow: ChartFollow,\n"
            ));
        }
    }
    Ok(code)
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
    let mut code = String::new();
    for (dataset, engine) in datasets {
        let open_expr = crate::targets::shared::bound_dataset_open(
            &format!("&{form}{engine}.url"),
            &format!("&{form}{dataset}.table"),
        );
        code.push_str(&format!(
            "        let {dataset}_just_opened = !self.{dataset}_opened;\n\
             \x20       if {dataset}_just_opened {{\n\
             \x20           self.{dataset}_opened = true;\n\
             \x20           match {open_expr} {{\n\
             \x20               Ok(adapter) => self.{dataset}_adapter = Some(adapter),\n\
             \x20               Err(err) => self.{dataset}_error = Some(err),\n\
             \x20           }}\n\
             \x20       }}\n"
        ));
    }
    code
}

/// A dataset the Makepad program follows, and what it does when the rows of
/// the dataset are read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FollowedDataset {
    /// Identifier of the `Dataset` component.
    pub name: String,
    /// Identifier of its `Connection`.
    pub engine: String,
    /// Whether the program keeps an adapter over it: a bound control, an
    /// action or a persistent field asks for one; a grid alone does not.
    pub adapter: bool,
    /// Whether its persistent fields follow the adapter (#126).
    pub typed: bool,
    /// Whether a control shows one of its fields.
    pub shown: bool,
    /// Whether a line below asks if it was just read: a grid over it, or a
    /// control that reads only then.
    pub asked: bool,
    /// The handlers it wires.
    pub events: DatasetEvents,
    /// The grids that show it.
    pub grids: Vec<String>,
}

/// The datasets of `emitted` the Makepad program follows: the ones in
/// `adapters`, and the ones only a grid reads.
///
/// # Errors
///
/// A name the generator cannot write.
pub fn followed_datasets(
    doc: &Document,
    emitted: &[&Node],
    adapters: &[(String, String)],
    typed: &[(String, String)],
    controls: &[BoundControl],
) -> Result<Vec<FollowedDataset>, Erro> {
    let grids = grids_over_datasets(doc, emitted)?;
    let mut all: Vec<(String, String)> = adapters.to_vec();
    all.extend(
        grids
            .iter()
            .map(|(_, d, engine)| (d.clone(), engine.clone())),
    );
    all.sort();
    all.dedup();
    all.into_iter()
        .map(|(name, engine)| {
            Ok(FollowedDataset {
                adapter: adapters.iter().any(|(d, _)| *d == name),
                typed: typed.iter().any(|(d, _)| *d == name),
                shown: controls.iter().any(|c| c.dataset_name == name),
                asked: grids.iter().any(|(_, d, _)| *d == name)
                    || controls
                        .iter()
                        .any(|c| c.dataset_name == name && c.mode == BindingMode::OneTime),
                events: dataset_events(doc, &name)?,
                grids: grids_of(doc, emitted, &name)?,
                name,
                engine,
            })
        })
        .collect()
}

/// Every grid over a dataset: `(grid, dataset, connection)`.
fn grids_over_datasets(
    doc: &Document,
    emitted: &[&Node],
) -> Result<Vec<(String, String, String)>, Erro> {
    let mut out = Vec::new();
    for node in emitted.iter().filter(|n| n.class == "Grid") {
        if let Some(binding) = crawrad_ir::design_rows::grid_binding(doc, node)
            && let Some(dataset) = binding.dataset
        {
            out.push((
                crate::identificador(node.name())?,
                crate::identificador(dataset.name())?,
                crate::identificador(binding.connection.name())?,
            ));
        }
    }
    Ok(out)
}

/// The grids over the dataset `dataset`, by name.
///
/// # Errors
///
/// A name the generator cannot write.
pub fn grids_of(doc: &Document, emitted: &[&Node], dataset: &str) -> Result<Vec<String>, Erro> {
    let grids = grids_over_datasets(doc, emitted)?.into_iter();
    Ok(grids
        .filter_map(|(grid, over, _)| (over == dataset).then_some(grid))
        .collect())
}

/// Whether the grids took the operation: a row being changed is the grid's until it is
/// saved, and the dataset does not know of it (#561). Saving it saves the dataset too;
/// a record of the dataset's own is still there to cancel. `None`: nothing to ask.
pub fn grids_take(operation: &str, grids: &[String], dataset: &str) -> Option<String> {
    if grids.is_empty() {
        return None;
    }
    match operation {
        "Post" => Some(asked_of_grids(grids, "save_row(cx)")),
        "Cancel" => {
            let asked = asked_of_grids(grids, "cancel_row(cx)");
            let asked = if grids.len() > 1 {
                format!("({asked})")
            } else {
                asked
            };
            Some(format!(
                "{asked} && !self.{dataset}_adapter.as_ref().is_some_and(|adapter| adapter.state().get().can_modify())"
            ))
        }
        _ => None,
    }
}

/// `call` asked of each of `grids`, as one condition.
pub fn asked_of_grids(grids: &[String], call: &str) -> String {
    let asked: Vec<String> = grids
        .iter()
        .map(|g| {
            format!(
                "crawrad_runtime_makepad::data_grid::CrawradDataGridWidgetRefExt::crawrad_data_grid(&self.ui, id!({g})).{call}"
            )
        })
        .collect();
    asked.join(" || ")
}

/// The state the Makepad `App` keeps for each followed dataset.
pub fn followed_fields(datasets: &[FollowedDataset]) -> String {
    let mut code = String::new();
    for d in datasets {
        let n = &d.name;
        code.push_str(&format!(
            "    #[rust]\n    pub {n}_reading: Option<DatasetReading>,\n"
        ));
        if d.adapter {
            code.push_str(&format!(
                "    #[rust]\n    pub {n}_adapter: Option<DatasetAdapter>,\n\
                 \x20   #[rust]\n    pub {n}_error: Option<String>,\n"
            ));
        }
        if d.shown {
            code.push_str(&format!("    #[rust]\n    pub {n}_state: DatasetState,\n"));
        }
        if d.adapter && d.events.data_change.is_some() {
            code.push_str(&format!(
                "    #[rust]\n    pub {n}_revision: Option<u64>,\n"
            ));
        }
    }
    code
}

/// Each sync: the rows are read the first time and whenever the program
/// changes where they come from or asks for them; then the dataset's handlers
/// hear of it. `{dataset}_just_opened` says so to the lines below it, and
/// `{dataset}_settled` that a record was just saved or let go.
///
/// A handler may change another dataset (a new total after a save), so the
/// datasets are looked at again after a handler ran -- a few times at most,
/// for two handlers may answer each other for ever.
pub fn follow_datasets(datasets: &[FollowedDataset]) -> String {
    let tells = |d: &FollowedDataset| {
        d.adapter && (d.events.data_change.is_some() || d.events.error.is_some())
    };
    let again = datasets.iter().any(tells);
    let mut code = String::new();
    let mut indent = "        ";
    if again {
        for d in datasets.iter().filter(|d| d.asked) {
            code.push_str(&format!(
                "        let mut {}_just_opened = false;\n",
                d.name
            ));
        }
        code.push_str("        for _ in 0..4 {\n            let mut told = false;\n");
        indent = "            ";
    }
    for d in datasets {
        let n = &d.name;
        let url = format!("&self.form.{}.url", d.engine);
        let follow = format!("self.form.{n}.follow({url}, &mut self.{n}_reading)");
        let mut block = if !again {
            format!("let {n}_just_opened = {follow};\n")
        } else if d.asked {
            format!("let {n}_read = {follow};\n{n}_just_opened |= {n}_read;\n")
        } else {
            format!("let {n}_read = {follow};\n")
        };
        let read = if again { "read" } else { "just_opened" };
        if d.adapter {
            let attach = if d.typed {
                format!("        self.form.{n}.attach(&adapter);\n")
            } else {
                String::new()
            };
            let url = crate::targets::shared::resolved_url(&url);
            block.push_str(&format!(
                "if {n}_{read} {{\n\
                 \x20   match crawrad_binding::PortaDbBridge::reopen(self.{n}_adapter.as_ref(), {url}, &self.form.{n}.table, &self.form.{n}.sql, &self.form.{n}.filter, &self.form.{n}.order_by, &self.form.{n}.params) {{\n\
                 \x20       Ok(adapter) => {{\n\
                 {attach}\
                 \x20           self.{n}_adapter = Some(adapter);\n\
                 \x20       }}\n\
                 \x20       Err(why) => self.{n}_error = Some(why),\n\
                 \x20   }}\n\
                 }}\n"
            ));
            block.push_str(&requests_done(d, again));
            block.push_str(&match &d.events.error {
                Some(h) => format!(
                    "if let Some(why) = self.{n}_error.take() {{\n\
                     \x20   self.form.{h}(&why);\n\
                     \x20   told = true;\n\
                     }}\n"
                ),
                None => format!(
                    "if let Some(why) = self.{n}_error.take() {{\n\
                     \x20   crawrad_runtime::dialogs::show_error(why);\n\
                     }}\n"
                ),
            });
            if let Some(h) = &d.events.data_change {
                block.push_str(&format!(
                    "let {n}_revision = self.{n}_adapter.as_ref().map(|adapter| adapter.revision());\n\
                     if {n}_read || {n}_revision != self.{n}_revision {{\n\
                     \x20   self.{n}_revision = {n}_revision;\n\
                     \x20   self.form.{h}();\n\
                     \x20   told = true;\n\
                     }}\n"
                ));
            }
        }
        for line in block.lines() {
            code.push_str(&format!("{indent}{line}\n"));
        }
    }
    if again {
        code.push_str("            if !told {\n                break;\n            }\n        }\n");
    }
    for d in datasets.iter().filter(|d| d.shown) {
        let n = &d.name;
        code.push_str(&format!(
            "        let {n}_state = self.{n}_adapter.as_ref().map(|adapter| adapter.state().get()).unwrap_or_default();\n\
             \x20       let {n}_settled = {n}_state == crawrad_binding::DatasetState::Browse && self.{n}_state != {n}_state;\n\
             \x20       self.{n}_state = {n}_state;\n"
        ));
    }
    code
}

/// What the code asked of the dataset `d` (`dst1.delete()`), done as an Action does.
fn requests_done(d: &FollowedDataset, again: bool) -> String {
    let n = &d.name;
    let told = if again { "    told = true;\n" } else { "" };
    let events = [
        ("Insert", &d.events.new_record),
        ("Post", &d.events.after_post),
        ("Delete", &d.events.after_delete),
    ];
    let done: String = events
        .iter()
        .filter_map(|(op, h)| h.as_ref().map(|h| (op, h)))
        .map(|(op, h)| format!("        (DatasetRequest::{op}, Ok(())) => self.form.{h}(),\n"))
        .collect();
    let answer = if done.is_empty() {
        format!(
            "    if let Err(why) = answer {{\n\
             \x20       self.{n}_error = Some(why);\n\
             \x20   }}\n"
        )
    } else {
        format!(
            "    match (request, answer) {{\n\
             \x20       (_, Err(why)) => self.{n}_error = Some(why),\n\
             {done}\
             \x20       _ => {{}}\n\
             \x20   }}\n"
        )
    };
    let takes = |operation| grids_take(operation, &d.grids, n);
    let in_grids = match (takes("Post"), takes("Cancel")) {
        (Some(post), Some(cancel)) => format!(
            "    // a row being changed in a grid is the grid's to save or forget\n\
             \x20   let in_grid = match request {{\n\
             \x20       DatasetRequest::Post => {post},\n\
             \x20       DatasetRequest::Cancel => {cancel},\n\
             \x20       _ => false,\n\
             \x20   }};\n\
             \x20   if in_grid {{\n\
             \x20       continue;\n\
             \x20   }}\n"
        ),
        _ => String::new(),
    };
    format!(
        "for request in std::mem::take(&mut self.form.{n}.requests) {{\n\
         {in_grids}\
         \x20   let Some(adapter) = self.{n}_adapter.as_ref() else {{\n\
         \x20       break;\n\
         \x20   }};\n\
         \x20   let answer = match request {{\n\
         \x20       DatasetRequest::Insert => adapter.insert(),\n\
         \x20       DatasetRequest::Edit => adapter.edit(),\n\
         \x20       DatasetRequest::Post => adapter.post(),\n\
         \x20       DatasetRequest::Cancel => adapter.cancel(),\n\
         \x20       DatasetRequest::Delete => adapter.delete(),\n\
         \x20   }};\n\
         {answer}\
         {told}\
         }}\n"
    )
}

/// The grids read their rows again with their dataset.
///
/// # Errors
///
/// A name the generator cannot write.
pub fn grids_follow_datasets(doc: &Document, emitted: &[&Node]) -> Result<String, Erro> {
    let mut code = String::new();
    for (grid, dataset, _) in grids_over_datasets(doc, emitted)? {
        code.push_str(&format!(
            "        if {dataset}_just_opened {{\n\
             \x20           self.{grid}_opened = false;\n\
             \x20       }}\n"
        ));
    }
    Ok(code)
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
        let (normalize, assign) = if c.class != "CheckBox" {
            (
                String::new(),
                format!("                {form}{name}.{prop} = val.clone();\n"),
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
        // What a field refused leaves the control with the record it belonged to
        let settled = if typed && c.mode != BindingMode::OneTime {
            format!("{ds}_settled || ")
        } else {
            String::new()
        };
        code.push_str(&format!(
            "        if let Some({bind}) = {adapter} {{\n\
             \x20           let val = {read};\n\
             {normalize}\
             \x20           if {settled}val != self.{name}_{prop}_bound {{\n\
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
    let current = match c.class.as_str() {
        "CheckBox" => format!("{form}{name}.checked.to_string()"),
        _ => format!("{form}{name}.{prop}.clone()"),
    };
    // A date changes by typing and by stepping its fields: it is written when
    // the sync sees another one: into a record being changed, or one it may start
    // to change -- not when the dataset just came to it and shows it below.
    let guard = if c.class == "DateTimePicker" {
        format!(
            "({ds}_state.can_modify() || !{ds}_settled && !{form}{name}.readonly) && {form}{name}.{prop} != self.{name}_{prop}_bound && "
        )
    } else {
        String::new()
    };
    if let (Some(m), true) = (&c.member, typed)
        && (m.set_text.is_some() || m.validate.is_some())
    {
        return typed_write_with_events(c, m, &current, &guard, form, indent);
    }
    if let (Some(m), true) = (&c.member, typed) {
        let m = &m.name;
        // The field's type checks what was typed; a refusal is kept by the
        // field (`error()`) and holds the save back.
        let bound = bound_after_write(&typed_read_of(c, form, ds), c, &current);
        return format!(
            "{indent}if {guard}self.{ds}_adapter.is_some() {{\n\
             {indent}    let _ = {form}{ds}.{m}.set_text(&{current});\n\
             {indent}    self.{name}_{prop}_bound = {bound};\n\
             {indent}}}\n"
        );
    }
    format!(
        "{indent}let current = {current};\n\
         {indent}if {guard}current != self.{name}_{prop}_bound {{\n\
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
    c: &BoundControl,
    m: &TypedMember,
    current: &str,
    guard: &str,
    form: &str,
    indent: &str,
) -> String {
    let (ds, name, prop) = (&c.dataset_name, &c.node_name, &c.prop);
    let field = format!("{form}{ds}.{}", m.name);
    // `mut` only where a handler writes: the app's own build denies warnings
    let (text_let, set) = match &m.set_text {
        Some(h) => (
            "let mut text",
            format!("{indent}    {form}{h}(&mut text);\n"),
        ),
        None => ("let text", String::new()),
    };
    let check = match &m.validate {
        Some(h) => format!(
            "{indent}        Ok(value) => {{\n\
             {indent}            let mut error = String::new();\n\
             {indent}            {form}{h}(&value, &mut error);\n\
             {indent}            if error.is_empty() {{\n\
             {indent}                {field}.set(&value)\n\
             {indent}            }} else {{\n\
             {indent}                Err(error)\n\
             {indent}            }}\n\
             {indent}        }}\n"
        ),
        None => format!("{indent}        Ok(value) => {field}.set(&value),\n"),
    };
    let bound = bound_after_write(&typed_read_of(c, form, ds), c, current);
    format!(
        "{indent}if {guard}self.{ds}_adapter.is_some() {{\n\
         {indent}    {text_let} = {current};\n\
         {set}\
         {indent}    let kept = match {field}.descriptor().parse(&text) {{\n\
         {check}\
         {indent}        Err(why) => Err(why),\n\
         {indent}    }};\n\
         {indent}    if let Err(why) = kept {{\n\
         {indent}        {field}.refuse(why);\n\
         {indent}    }}\n\
         {indent}    self.{name}_{prop}_bound = {bound};\n\
         {indent}}}\n"
    )
}

/// The read of the typed member of `c`, as [`typed_read`] writes it.
fn typed_read_of(c: &BoundControl, form: &str, ds: &str) -> String {
    c.member
        .as_ref()
        .map(|m| typed_read(m, form, ds))
        .unwrap_or_default()
}

/// What a control remembers after its text was given to a typed field: the
/// text the FIELD now shows, never the one typed. `1.` is the number `1`, and
/// `-` is not one yet; remembering the typed text would put the field's back
/// in the box under the fingers. A check box has only two texts.
fn bound_after_write(read: &str, c: &BoundControl, current: &str) -> String {
    if c.class == "CheckBox" { current } else { read }.to_string()
}

/// Effective `readonly` expression for a control bound to a `Dataset` adapter:
/// `declared_readonly || !adapter.takes_changes(auto_edit)`.
///
/// A bound control is writable in `Edit` / `Insert`, and in `Browse` when the
/// dataset has `AutoEdit`: what is typed starts the edit. Never when the
/// designer declared it read-only. Never wired through `enabled`: per #74 and Slint's
/// `TextInput` contract, `readonly` refuses edits without greying out or
/// blocking focus, caret, and text selection.
pub fn bound_control_readonly_expr(declared_field: &str, dataset_name: &str, form: &str) -> String {
    format!(
        "self.{declared_field} || !self.{dataset_name}_adapter.as_ref().is_some_and(|adapter| adapter.takes_changes({form}{dataset_name}.auto_edit))"
    )
}

/// Emits the per-sync `readonly` assignments for every bound scalar control.
pub fn bound_controls_readonly_sync(controls: &[BoundControl], form: &str) -> String {
    let mut code = String::new();
    for c in controls {
        let name = &c.node_name;
        let expr = bound_control_readonly_expr(
            &format!("{name}_declared_readonly"),
            &c.dataset_name,
            form,
        );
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

/// What the Makepad `App` keeps for the followed `datasets` and the bound
/// `controls`.
pub fn makepad_app_state_with(
    controls: &[BoundControl],
    datasets: &[FollowedDataset],
) -> Option<crate::targets::makepad::components::codegen::AppState> {
    if datasets.is_empty() && controls.is_empty() {
        return None;
    }
    let mut field = followed_fields(datasets);

    for c in controls {
        let name = &c.node_name;
        let prop = &c.prop;
        let ro_attr = if c.declared_readonly {
            "    #[rust(true)]\n"
        } else {
            "    #[rust]\n"
        };
        let first = match c.designed.as_str() {
            "" => String::new(),
            date => format!("({}.to_string())", literal(date)),
        };
        field.push_str(&format!(
            "    #[rust{first}]\n    pub {name}_{prop}_bound: String,\n\
             {ro_attr}    pub {name}_declared_readonly: bool,\n"
        ));
    }

    Some(crate::targets::makepad::components::codegen::AppState {
        // By their names alone: Makepad's `Live` refuses a path as a field's type
        uses: [
            (
                !datasets.is_empty(),
                "use portadb_crawrad::Reading as DatasetReading;\n",
            ),
            (
                datasets.iter().any(|d| d.adapter),
                "use crawrad_binding::DatasetAdapter;\nuse portadb_crawrad::DatasetRequest;\n",
            ),
            (
                datasets.iter().any(|d| d.shown),
                "use crawrad_binding::DatasetState;\n",
            ),
        ]
        .into_iter()
        .filter_map(|(used, line)| used.then_some(line))
        .collect(),
        field,
        handle: String::new(),
    })
}

#[note("targets-data-binding-makepad-model-to-widget")]
pub fn makepad_model_to_widget(controls: &[BoundControl]) -> String {
    model_to_widget(controls, "self.form.", true, |c| {
        let name = &c.node_name;
        if c.class == "Edit" {
            format!("                self.ui.text_input(id!({name})).set_text(cx, &val);\n")
        } else if c.class == "ComboBox" {
            // its own sync shows it
            format!(
                "                self.form.{name}.selected = self.form.{name}.items.iter().position(|item| *item == val);\n"
            )
        } else if c.class == "DateTimePicker" {
            // an empty box is not told apart from one being typed in: the
            // text goes in here, not in the control's own sync
            format!(
                "                let kind = crawrad_runtime::date_time::DateTimeKind::parse_kind(&self.form.{name}.kind);\n\
                 \x20               self.form.{name}.shown = crawrad_runtime::date_time::iso_to_shown(kind, &val);\n\
                 \x20               self.ui.text_input(id!({name}_edit)).set_text(cx, &self.form.{name}.shown);\n"
            )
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

/// The dates written into their datasets, before the sync shows the record.
pub fn makepad_dates_to_model(controls: &[BoundControl]) -> String {
    controls
        .iter()
        .filter(|c| c.class == "DateTimePicker")
        .map(|c| widget_to_model(c, "self.form.", "        ", true))
        .collect()
}

#[note("targets-data-binding-makepad-writeback")]
pub fn makepad_writeback(doc: &Document, node: &Node) -> Result<String, Erro> {
    Ok(collect_bound_controls(doc, &[node])?
        .first()
        .map(|c| widget_to_model(c, "self.form.", "            ", true))
        .unwrap_or_default())
}

/// A Grid bound to a Dataset whose adapter the form holds: the grid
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
    queries: bool,
) -> Result<Vec<DatasetGrid>, Erro> {
    let mut grids = Vec::new();
    for node in emitted.iter().filter(|n| n.class == "Grid") {
        let Some(dataset) =
            crawrad_ir::design_rows::grid_binding(doc, node).and_then(|b| b.dataset)
        else {
            continue;
        };
        if !queries && !crate::targets::shared::dataset_table_mode(dataset) {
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
    // This grid writes past the dataset's records: only when they are being changed.
    let ro_expr = format!(
        "self.{n}_declared_readonly || !self.{ds}_adapter.as_ref().is_some_and(|adapter| adapter.state().get().can_modify())"
    );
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

/// The Makepad grids over a dataset with an adapter read its records and stand on
/// its record, whatever their order (`crawrad_binding::GridFollow`). It goes before
/// the grids open by themselves, which is left for a dataset that did not open.
///
/// # Errors
///
/// A name the generator cannot write.
pub fn makepad_dataset_grid_follow(
    doc: &Document,
    emitted: &[&Node],
    grids: &[DatasetGrid],
) -> Result<String, Erro> {
    let mut code = String::new();
    for g in grids {
        let (n, ds) = (&g.grid_name, &g.dataset_name);
        let ro_expr = format!(
            "self.{n}_declared_readonly || !self.{ds}_adapter.as_ref().is_some_and(|adapter| adapter.takes_rows(self.form.{ds}.auto_edit))"
        );
        let Some(node) = emitted.iter().find(|e| {
            e.class == "Grid" && crate::identificador(e.name()).is_ok_and(|name| name == *n)
        }) else {
            continue;
        };
        let specs = crate::targets::shared::column_specs_literal(doc, node);
        let lookups =
            crate::targets::shared::grid_lookups_code(doc, node, "self.form.", "        ")?
                + &crate::targets::makepad::components::grid::texts_hook(doc, node, "        ")?;
        let columns = if lookups.is_empty() {
            "columns"
        } else {
            "mut columns"
        };
        code.push_str(&format!(
            "        self.form.{n}.readonly = {ro_expr};\n\
             \x20       if let Some(adapter) = self.{ds}_adapter.as_ref() {{\n\
             \x20           let grid = crawrad_runtime_makepad::CrawradDataGridWidgetRefExt::crawrad_data_grid(&self.ui, id!({n}));\n\
             \x20           if let Some(source) = self.{n}_follow.rows(adapter) {{\n\
             \x20               let {columns} = crawrad_runtime::grid::GridColumn::from_schema_and_design(datagrid::RowSource::schema(source.as_ref()), {specs});\n\
             {lookups}\
             \x20               grid.read_again(cx, source, columns);\n\
             \x20               grid.set_row_height(self.form.{n}.default_row_height as f64);\n\
             \x20               grid.set_group_bar(cx, self.form.{n}.group_bar);\n\
             \x20           }}\n\
             \x20           self.{n}_opened = true;\n\
             \x20           let record = adapter.collection().cursor();\n\
             \x20           if let Some(row) = self.{n}_follow.row(adapter, grid.query().as_ref(), grid.rec_no()) {{\n\
             \x20               grid.set_rec_no(cx, row);\n\
             \x20           }}\n\
             \x20           if adapter.collection().cursor() != record {{\n\
             \x20               crawrad_runtime_makepad::data_grid::dataset_moved(cx);\n\
             \x20           }}\n\
             \x20       }}\n"
        ));
    }
    Ok(code)
}

/// The state a Makepad grid keeps to follow its dataset.
pub fn makepad_dataset_grid_fields(grids: &[DatasetGrid]) -> String {
    grids
        .iter()
        .map(|g| {
            let n = &g.grid_name;
            let born = if g.declared_readonly {
                "#[rust(true)]"
            } else {
                "#[rust]"
            };
            format!(
                "    #[rust]\n    pub {n}_follow: GridFollow,\n\
                 \x20   {born}\n    pub {n}_declared_readonly: bool,\n"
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
