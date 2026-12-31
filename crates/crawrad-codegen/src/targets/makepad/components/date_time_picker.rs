//! Makepad component implementation for `DateTimePicker`: a date or time
//! input box shaped by its mask (`crawrad_runtime_makepad::edit::hold_mask` over `crawrad_runtime::mask`).

use super::codegen::{AppState, EnterKey, MakepadComponentCodegen};
use super::util;
use crate::identificador;
use crate::targets::makepad::{layout, state};
use crawrad_ir::{Document, Node};

pub struct DateTimePickerCodegen;

impl MakepadComponentCodegen for DateTimePickerCodegen {
    fn class(&self) -> &'static str {
        "DateTimePicker"
    }

    // Its id lands on an overlay `View`, which has no `set_disabled` of its
    // own in Makepad 1.0, so `enabled::apply` reaches an empty default. It
    // greys out and blocks clicks through the `{name}_dim` layer instead.
    fn needs_dim_overlay(&self) -> bool {
        true
    }

    fn default_cursor(&self) -> &'static str {
        "text"
    }

    // The component's id sits on the outer overlay `View`; keyboard focus,
    // Enter swallowing, and font styling belong on the inner `TextInput`.
    fn text_path(&self, _node: &Node, field: &str) -> String {
        format!("{field}_edit")
    }

    fn enter_key(&self) -> EnterKey {
        EnterKey::Swallowed
    }

    fn struct_definition(&self) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("DateTimePicker").expect("DateTimePicker desc");
        let body = state::fields_of(desc)
            .iter()
            .map(|(n, t)| format!("    pub {n}: {t},"))
            .collect::<Vec<_>>()
            .join("\n");
        format!("#[derive(Debug, Clone, Default)]\npub struct DateTimePicker {{\n{body}\n}}\n")
    }

    fn emit_default(&self, node: &Node) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("DateTimePicker").expect("DateTimePicker desc");
        let mut inits = state::inits_of(node, desc);
        let shown = crawrad_ir::date_time::shown_of(node);
        inits.push((
            "shown".to_string(),
            format!("{}.to_string()", crate::literal(&shown)),
        ));
        let body = inits
            .into_iter()
            .map(|(n, v)| format!("{n}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("DateTimePicker {{ {body} }}")
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        let flags_sync: String = util::text_input_flags_sync(field, false)
            .lines()
            .map(|l| format!("    {l}\n"))
            .collect();
        format!(
            "        {{\n\
             \x20           let ti = self.ui.text_input(id!({field}_edit));\n\
             \x20           let kind = crawrad_runtime::date_time::DateTimeKind::parse_kind(&self.form.{field}.kind);\n\
             \x20           if let Some(t) = crawrad_runtime::date_time::box_text(kind, &ti.text(), &self.form.{field}.date_time) {{\n\
             \x20               self.form.{field}.shown = t.clone();\n\
             \x20               ti.set_text(cx, &t);\n\
             \x20           }}\n\
             {flags_sync}\
             \x20           // the DRAWN icon follows `kind`: both are in the tree\n\
             \x20           // and one is hidden, because a preset is the shader\n\
             \x20           // and a shader is not a string to reassign (#89)\n\
             \x20           let is_time = self.form.{field}.kind == \"dtkTime\";\n\
             \x20           self.ui.widget(id!({field}_icon_date)).set_visible(cx, !is_time);\n\
             \x20           self.ui.widget(id!({field}_icon_time)).set_visible(cx, is_time);\n\
             \x20           let rgba = if self.form.{field}.parent_color {{ [0.0; 4] }} else {{ self.form.{field}.color.to_f32() }};\n\
             \x20           crawrad_runtime_makepad::look::background(cx, &self.ui.widget(id!({field}_edit)), rgba, false);\n\
             \x20       }}\n"
        )
    }

    fn app_state(&self, node: &Node, field: &str) -> Result<Option<AppState>, crate::Erro> {
        let on_change_call = match layout::handler(node, "on_change") {
            Some(h) => {
                let h_name = identificador(&h)?;
                format!("            self.form.{h_name}();\n")
            }
            None => String::new(),
        };
        let handle = format!(
            "        if self.form.{field}.enabled\n\
             \x20           && !self.form.{field}.readonly\n\
             \x20           && crawrad_runtime_makepad::edit::step_date_time_input(\n\
             \x20               cx,\n\
             \x20               &self.ui.text_input(id!({field}_edit)),\n\
             \x20               event,\n\
             \x20               &self.form.{field}.kind,\n\
             \x20               &mut self.form.{field}.date_time,\n\
             \x20               &self.form.{field}.min_date,\n\
             \x20               &self.form.{field}.max_date,\n\
             \x20           )\n\
             \x20       {{\n\
             \x20           self.form.{field}.shown = crawrad_runtime::date_time::iso_to_shown(\n\
             \x20               crawrad_runtime::date_time::DateTimeKind::parse_kind(&self.form.{field}.kind),\n\
             \x20               &self.form.{field}.date_time,\n\
             \x20           );\n\
             {on_change_call}\
             \x20           self.sync_ui(cx);\n\
             \x20           return;\n\
             \x20       }}\n"
        );
        Ok(Some(AppState {
            handle,
            ..Default::default()
        }))
    }

    fn emit_actions(
        &self,
        _document: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        let on_change_call = match layout::handler(node, "on_change") {
            Some(h) => {
                let h_name = identificador(&h)?;
                format!("            self.form.{h_name}();\n")
            }
            None => String::new(),
        };
        Ok(format!(
            "        if let Some(_val) = self.ui.text_input(id!({field}_edit)).changed(actions) {{\n\
             \x20           let kind = crawrad_runtime::date_time::DateTimeKind::parse_kind(&self.form.{field}.kind);\n\
             \x20           let _val = crawrad_runtime_makepad::edit::hold_mask(cx, &self.ui.text_input(id!({field}_edit)), &self.form.{field}.shown, &_val, kind.mask()).unwrap_or(_val);\n\
             \x20           self.form.{field}.shown = _val.clone();\n\
             \x20           if let Some(iso) = crawrad_runtime::date_time::shown_to_iso(kind, &_val) {{\n\
             \x20               let clamped = crawrad_runtime::date_time::clamp_iso(&iso, &self.form.{field}.min_date, &self.form.{field}.max_date);\n\
             \x20               if self.form.{field}.date_time != clamped {{\n\
             \x20                   self.form.{field}.date_time = clamped;\n\
             {on_change_call}\
             \x20               }}\n\
             \x20           }}\n\
             \x20       }}\n"
        ))
    }

    fn emit_dsl(
        &self,
        doc: &Document,
        _reg: &crawrad_registry::Registry,
        node: &Node,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Result<String, crate::Erro> {
        use crate::targets::makepad::shared_geometry::PICKER_ICON as ICON_WIDTH;
        const INSET: f32 = 2.0;

        let pos = layout::posicao(x, y);
        let name = identificador(node.name())?;
        let shown = crawrad_ir::date_time::shown_of(node);
        let kind = match node.props.get("kind") {
            Some(crawrad_ir::Value::Enum(s)) | Some(crawrad_ir::Value::Str(s)) => s.as_str(),
            _ => "dtkDate",
        };
        // THE ICON IS DRAWN, NOT TYPED (#89), and this control is where the
        // defect was first seen: the calendar `U+1F4C5` vanished from a capture
        // taken with a renderer that carries no colour emoji -- no error, no
        // fallback box, no log line -- and showed as a flat monochrome glyph
        // under one renderer and a red-and-white emoji under another, because
        // each resolved the same character against a different font.
        //
        // BOTH icons are emitted and one is hidden, instead of one icon that
        // changes picture: a live preset IS the shader, chosen when the DSL is
        // expanded, so `kind` switching at runtime toggles `visible` (the sync
        // below) rather than swapping a string.
        let is_time = kind == "dtkTime";
        let date_visible = !is_time;
        let time_visible = is_time;
        let flags =
            util::text_input_flags(node).replace("                ", "                    ");
        // Capitals centred in the box by `Edit`'s rule; explicit `height: {h}`
        // because `Fill` drew the inner `TextInput` shorter in `SpinEdit`.
        let top = super::edit::text_top(node, h);
        // ONE SURFACE: the `TextInput` provides the single frame and fills the
        // control rect, while `{name}_icon` overlays its right edge (same
        // overlay pattern as `SpinEdit`'s `_steps` strip) so the outline stays
        // unbroken.
        // **The label the canvas was already painting** (#184). This class
        // draws through the shared frame, so `Date of birth` floated on the
        // designer and was ABSENT in the running app -- measured on both
        // sides on 06/12. A class that paints a label on the canvas and not
        // in the application is worse than one that paints it nowhere: it
        // breaks the rule that the designer draws what the app draws (#582).
        let floats = !shown.is_empty();
        let label_dsl = super::field_label::floating_label_dsl(
            doc,
            node,
            &name,
            x,
            y,
            super::edit::font_points(node),
            floats,
        );
        Ok(format!(
            "            {name} = <View> {{\n\
             \x20               {pos}\n\
             \x20               width: {w}, height: {h}\n\
             \x20               flow: Overlay, align: {{ x: 1.0, y: 0.0 }}\n\
             \x20               {name}_edit = <CrawradTextField> {{\n\
             \x20                   width: Fill, height: {h}\n\
             \x20                   margin: 0.0\n\
             \x20                   padding: {{ top: {top:.1}, bottom: 0.0, left: {left:.1}, right: {right:.1} }}\n\
             \x20                   empty_text: \"\"\n\
             \x20                   text: \"{shown}\"\n\
             {flags}\
             \x20               }}\n\
             \x20               {name}_icon = <View> {{\n\
             \x20                   width: {ICON_WIDTH:.1}, height: Fill\n\
             \x20                   flow: Overlay, align: {{ x: 0.5, y: 0.5 }}\n\
             \x20                   margin: {{ top: {INSET:.1}, right: {INSET:.1}, bottom: {INSET:.1} }}\n\
             \x20                   {name}_icon_date = <CrawradIconCalendar> {{ visible: {date_visible} }}\n\
             \x20                   {name}_icon_time = <CrawradIconClock> {{ visible: {time_visible} }}\n\
             \x20               }}\n\
             \x20           }}\n\
             {label_dsl}",
            left = crawrad_ir::text_margin(&node.props),
            right = ICON_WIDTH + INSET + 4.0,
        ))
    }
}
