//! Makepad component implementation for `Chart`.

use super::codegen::{AppState, MakepadComponentCodegen};
use super::util;
use crate::identificador;
use crate::targets::data_binding::chart_dataset;
use crate::targets::makepad::{layout, state};
use crawrad_ir::{Document, Node};

pub struct ChartCodegen;

const WIDGET: &str = "crawrad_runtime_makepad::chart::CrawradChartWidgetRefExt::crawrad_chart";

impl MakepadComponentCodegen for ChartCodegen {
    fn class(&self) -> &'static str {
        "Chart"
    }

    // It refuses input when disabled; the layer over it is what shows so.
    fn needs_dim_overlay(&self) -> bool {
        true
    }

    fn struct_definition(&self) -> String {
        let desc = crawrad_registry::components::chart();
        let body = state::struct_lines(&state::fields_of(&desc));
        format!("#[derive(Debug, Clone, Default)]\npub struct Chart {{\n{body}\n}}\n")
    }

    fn emit_default(&self, node: &Node) -> String {
        let desc = crawrad_registry::components::chart();
        let body: Vec<String> = state::inits_of(node, &desc)
            .iter()
            .map(|(name, value)| format!("{name}: {value}"))
            .collect();
        format!("Chart {{ {}, ..Default::default() }}", body.join(", "))
    }

    fn emit_sync(&self, doc: &Document, node: &Node, field: &str) -> String {
        let look = "crawrad_runtime::chart";
        let form = format!("self.form.{field}");
        // A name the generator cannot write was refused where the fields are declared.
        let read = match chart_dataset(doc, node) {
            Ok(Some((dataset, _))) => format!(
                "        if let Some(adapter) = self.{dataset}_adapter.as_ref()\n\
                 \x20           && let Some(records) = self.{field}_follow.records(adapter, &format!(\"{{}}:{{}}\", {form}.label_field, {form}.value_fields))\n\
                 \x20       {{\n\
                 \x20           {form}.data = {look}::ChartData::from_rows(records.len(), &{form}.label_field, &{form}.value_fields, |row, name| records.text(row, name));\n\
                 \x20       }}\n"
            ),
            _ => format!(
                "        let _ = (&{form}.dataset, &{form}.label_field, &{form}.value_fields);\n"
            ),
        };
        let rest = unread(field);
        format!(
            "{read}\
             \x20       {WIDGET}(&self.ui, id!({field})).set_chart(\n\
             \x20           cx,\n\
             \x20           {look}::ChartLook {{\n\
             \x20               kind: {look}::ChartKind::from_key(&{form}.chart_kind),\n\
             \x20               stacked: {form}.stacked,\n\
             \x20               title: {form}.title.clone(),\n\
             \x20               subtitle: {form}.subtitle.clone(),\n\
             \x20               legend: {look}::LegendPlace::from_key(&{form}.legend),\n\
             \x20               palette: {look}::palette(&{form}.palette),\n\
             \x20               show_values: {form}.show_values,\n\
             \x20               value_format: {form}.value_format.clone(),\n\
             \x20               grid_lines: {form}.grid_lines,\n\
             \x20               hole_size: {form}.hole_size,\n\
             \x20               max_points: usize::try_from({form}.max_points).unwrap_or(0),\n\
             \x20               total_text: {form}.total_text.clone(),\n\
             \x20               other_text: {form}.other_text.clone(),\n\
             \x20               ..Default::default()\n\
             \x20           }},\n\
             \x20           &{form}.data,\n\
             \x20       );\n\
             {rest}"
        )
    }

    fn app_state(&self, _node: &Node, _field: &str) -> Result<Option<AppState>, crate::Erro> {
        Ok(None)
    }

    fn emit_actions(
        &self,
        _doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        let Some(handler) = layout::handler(node, "on_point_click") else {
            return Ok(String::new());
        };
        let handler = identificador(&handler)?;
        Ok(format!(
            "        if let Some(spot) = {WIDGET}(&self.ui, id!({field})).clicked(actions) {{\n\
             \x20           self.form.{handler}(spot.series, spot.index);\n\
             \x20       }}\n"
        ))
    }

    fn emit_dsl(
        &self,
        _doc: &Document,
        _reg: &crawrad_registry::Registry,
        node: &Node,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Result<String, crate::Erro> {
        let pos = layout::posicao(x, y);
        let name = identificador(node.name())?;
        Ok(format!(
            "            {name} = <CrawradChart> {{\n\
             \x20               {pos}\n\
             \x20               width: {w}, height: {h},\n\
             \x20           }}\n"
        ))
    }
}

/// The fields the drawing has no use for, read all the same: the form keeps them for
/// the program.
fn unread(field: &str) -> String {
    let own = crawrad_registry::components::chart();
    let own: Vec<&str> = own.props.iter().map(|p| p.key).collect();
    let common: Vec<String> = util::common_control_fields()
        .iter()
        .filter_map(|line| line.trim().strip_prefix("pub ")?.split(':').next())
        .filter(|name| !own.contains(name))
        .map(|name| format!("&self.form.{field}.{name}"))
        .collect();
    match common.is_empty() {
        true => String::new(),
        false => format!("        let _ = ({},);\n", common.join(", ")),
    }
}
