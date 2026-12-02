//! `DateTimePicker` in the egui target: a single-line text box shaped by
//! the date or time mask (`crawrad_runtime::mask`), validating on completion and
//! supporting caret-relative field stepping on ArrowUp / ArrowDown.

use super::codegen::{EguiComponentCodegen, StateText};
use super::{Compartilhado, ContextoEmissao, ResultadoComponente};
use crate::targets::egui::layout::handler;
use crate::{Erro, identificador};

pub struct DateTimePickerCodegen;

impl EguiComponentCodegen for DateTimePickerCodegen {
    fn class(&self) -> &'static str {
        "DateTimePicker"
    }

    // What the person changes by operating it. `ReadOnly` puts these
    // back after the frame has drawn, so the control still looks and
    // feels normal and simply does not change.
    fn value_fields(&self) -> &'static [&'static str] {
        &["date_time", "shown"]
    }

    fn state_text(&self) -> Option<StateText> {
        Some(STATE)
    }

    fn emit(&self, ctx: &ContextoEmissao) -> Result<ResultadoComponente, Erro> {
        emit(ctx)
    }
}

pub fn emit(ctx: &ContextoEmissao) -> Result<ResultadoComponente, Erro> {
    let name = ctx.nome;
    let n = ctx.node;
    let desc = ctx
        .reg
        .get("DateTimePicker")
        .expect("DateTimePicker descriptor");

    let change = match handler(n, "on_change") {
        Some(h) => {
            let h_name = identificador(&h)?;
            format!(
                "            if self.{name}.date_time != before_val {{\n\
                 \x20               self.{h_name}();\n\
                 \x20           }}\n"
            )
        }
        None => "            let _ = before_val;\n".to_string(),
    };

    let body = format!(
        "        if self.{name}.visible {{\n\
         \x20           let before_val = self.{name}.date_time.clone();\n\
         \x20           let before = self.{name}.shown.clone();\n\
         \x20           let is_enabled = self.{name}.enabled;\n\
         \x20           let kind = crawrad_runtime::date_time::DateTimeKind::parse_kind(&self.{name}.kind);\n\
         \x20           let mask_str = kind.mask();\n\
         \x20           if let Some(t) = crawrad_runtime::date_time::box_text(kind, &self.{name}.shown, &self.{name}.date_time) {{\n\
         \x20               self.{name}.shown = t;\n\
         \x20           }}\n\
         \x20           // ONE SURFACE: egui 0.36 leaves `widgets.inactive.bg_stroke` empty in\n\
         \x20           // both themes, so a bare `TextEdit` has no visible frame when idle and\n\
         \x20           // cannot host a trailing icon inside the same outline. Paint one field\n\
         \x20           // rect matching `Edit`'s fill and `noninteractive.bg_stroke` border,\n\
         \x20           // then place a frameless `TextEdit` on the left and the icon on the right.\n\
         \x20           let c = self.{name}.color;\n\
         \x20           let fill = if !self.{name}.parent_color && c.a > 0 {{\n\
         \x20               egui::Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)\n\
         \x20           }} else {{\n\
         \x20               ui.visuals().extreme_bg_color\n\
         \x20           }};\n\
         \x20           let edit_id = ui.make_persistent_id((\"{name}\", \"date_time\"));\n\
         \x20           let focused = ui.ctx().memory(|m| m.has_focus(edit_id));\n\
         \x20           let stroke = if focused {{\n\
         \x20               ui.visuals().selection.stroke\n\
         \x20           }} else {{\n\
         \x20               ui.visuals().widgets.noninteractive.bg_stroke\n\
         \x20           }};\n\
         \x20           ui.painter().rect(\n\
         \x20               r,\n\
         \x20               ui.visuals().widgets.inactive.corner_radius,\n\
         \x20               fill,\n\
         \x20               stroke,\n\
         \x20               egui::StrokeKind::Inside,\n\
         \x20           );\n\
         \x20           let icon = if self.{name}.kind == \"dtkTime\" {{ \"🕒\" }} else {{ \"📅\" }};\n\
         \x20           let icon_w = 22.0f32.min(r.width() * 0.5);\n\
         \x20           let text_rect = egui::Rect::from_min_max(\n\
         \x20               r.min,\n\
         \x20               egui::pos2((r.max.x - icon_w).max(r.min.x), r.max.y),\n\
         \x20           );\n\
         \x20           let res = ui.add_enabled_ui(is_enabled, |ui| {{\n\
         \x20               let mut __ro_copy = self.{name}.shown.clone();\n\
         \x20               let __ro_target = if self.{name}.readonly {{ &mut __ro_copy }} else {{ &mut self.{name}.shown }};\n\
         \x20               ui.put(\n\
         \x20                   text_rect,\n\
         \x20                   egui::TextEdit::singleline(__ro_target)\n\
         \x20                       .id(edit_id)\n\
         \x20                       .frame(egui::Frame::NONE.inner_margin(egui::Margin {{ left: 6, right: 2, top: 2, bottom: 2 }}))\n\
         \x20                       .desired_width(f32::INFINITY)\n\
         \x20                       .vertical_align(egui::Align::Center),\n\
         \x20               )\n\
         \x20           }}).inner;\n\
         \x20           let icon_color = if is_enabled {{\n\
         \x20               ui.visuals().text_color()\n\
         \x20           }} else {{\n\
         \x20               ui.visuals().weak_text_color()\n\
         \x20           }};\n\
         \x20           ui.painter().text(\n\
         \x20               egui::pos2(r.max.x - 8.0, r.center().y),\n\
         \x20               egui::Align2::RIGHT_CENTER,\n\
         \x20               icon,\n\
         \x20               egui::FontId::proportional(13.0),\n\
         \x20               icon_color,\n\
         \x20           );\n\
         \x20           if res.has_focus() {{\n\
         \x20               let (up, down) = ui.input(|i| {{\n\
         \x20                   (i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown))\n\
         \x20               }});\n\
         \x20               if up || down {{\n\
         \x20                   let cursor = text_cursor(ui.ctx(), res.id, &self.{name}.shown);\n\
         \x20                   if let Some(iso) = crawrad_runtime::date_time::shown_to_iso(kind, &self.{name}.shown)\n\
         \x20                       && let Some(stepped) = crawrad_runtime::date_time::step_iso(\n\
         \x20                           kind,\n\
         \x20                           &iso,\n\
         \x20                           cursor,\n\
         \x20                           up,\n\
         \x20                           &self.{name}.min_date,\n\
         \x20                           &self.{name}.max_date,\n\
         \x20                       )\n\
         \x20                   {{\n\
         \x20                       self.{name}.date_time = stepped;\n\
         \x20                       self.{name}.shown = crawrad_runtime::date_time::iso_to_shown(kind, &self.{name}.date_time);\n\
         \x20                       set_text_cursor(ui.ctx(), res.id, cursor);\n\
         \x20                   }}\n\
         \x20               }}\n\
         \x20           }}\n\
         \x20           if res.changed() {{\n\
         \x20               hold_text(ui.ctx(), res.id, &mut self.{name}.shown, |t, at| crawrad_runtime::mask::EditMask::parse(mask_str).hold_edit(&before, t, at));\n\
         \x20               if let Some(iso) = crawrad_runtime::date_time::shown_to_iso(kind, &self.{name}.shown) {{\n\
         \x20                   self.{name}.date_time = crawrad_runtime::date_time::clamp_iso(\n\
         \x20                       &iso,\n\
         \x20                       &self.{name}.min_date,\n\
         \x20                       &self.{name}.max_date,\n\
         \x20                   );\n\
         \x20               }}\n\
         \x20           }}\n\
         {change}\
         \x20       }}\n"
    );

    Ok(ResultadoComponente {
        campo: format!("    pub {name}: DateTimePicker,\n"),
        padrao: format!(
            "            {name}: {},\n",
            crate::targets::egui::state::init_of(n, desc, ctx.doc)
        ),
        constante: String::new(),
        corpo: body,
        tipo_usado: "DateTimePicker",
        precisa_timer: false,
        precisa_item: false,
        compartilhado: Compartilhado::default(),
    })
}

const STATE: StateText = StateText {
    head: r#"
/// A `DateTimePicker` on the form (#21). Stores canonical ISO-8601 strings
/// in `date_time` (`YYYY-MM-DD` or `HH:MM:SS`), shaped by its mask at display time.
#[derive(Clone, Debug)]
"#,
    tail: "",
};
