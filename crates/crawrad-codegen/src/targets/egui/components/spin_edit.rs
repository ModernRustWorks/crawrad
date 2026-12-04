use super::codegen::{EguiComponentCodegen, StateText};
use super::{Compartilhado, ContextoEmissao, ResultadoComponente};
use crate::targets::egui::layout::handler;
use crate::{Erro, identificador};

pub struct SpinEditCodegen;

impl EguiComponentCodegen for SpinEditCodegen {
    fn class(&self) -> &'static str {
        "SpinEdit"
    }

    fn state_text(&self) -> Option<StateText> {
        Some(ESTADO_SPINEDIT)
    }

    fn emit(&self, ctx: &ContextoEmissao) -> Result<ResultadoComponente, Erro> {
        emit(ctx)
    }
}

#[crawrad_note::note("targets-egui-components-spin-edit-emit")]
pub fn emit(ctx: &ContextoEmissao) -> Result<ResultadoComponente, Erro> {
    let name = ctx.nome;
    let n = ctx.node;
    let desc = ctx.reg.get("SpinEdit").expect("SpinEdit descriptor");
    let is_inheriting = ctx.reg.get(&n.class).and_then(|d| d.inherits).is_some();
    let change = match (is_inheriting, handler(n, "on_change")) {
        (true, Some(h)) => format!(
            "            if self.{name}.value != before {{\n\
             \x20               self.{name}_ext.changed(self.{name}.value);\n\
             \x20               self.{}();\n\
             \x20           }}\n",
            identificador(&h)?
        ),
        (true, None) => format!(
            "            if self.{name}.value != before {{\n\
             \x20               self.{name}_ext.changed(self.{name}.value);\n\
             \x20           }}\n"
        ),
        (false, Some(h)) => format!(
            "            if self.{name}.value != before {{\n\
             \x20               self.{}();\n\
             \x20           }}\n",
            identificador(&h)?
        ),
        (false, None) => "            let _ = before;\n".to_string(),
    };
    let text_edit_widget = |target: &str| {
        format!(
            "egui::TextEdit::singleline({target})\
             .id(edit_id)\
             .frame(egui::Frame::NONE.inner_margin(egui::Margin {{ left: 6, right: 4, top: 2, bottom: 2 }}))\
             .desired_width(f32::INFINITY)\
             .horizontal_align(egui::Align::Min)\
             .vertical_align(egui::Align::Center)"
        )
    };
    let readonly_label = |expr: &str| {
        format!(
            "                    let text_color = if self.{name}.enabled {{ ui.visuals().text_color() }} else {{ ui.visuals().weak_text_color() }};\n\
             \x20                   ui.painter().with_clip_rect(field).text(\n\
             \x20                       egui::pos2(field.min.x + 6.0, field.center().y),\n\
             \x20                       egui::Align2::LEFT_CENTER,\n\
             \x20                       {expr},\n\
             \x20                       egui::FontId::proportional(13.0),\n\
             \x20                       text_color,\n\
             \x20                   );\n"
        )
    };
    let edit_text = text_edit_widget("&mut text");
    let edit_ro = text_edit_widget("&mut text_view");
    let editor_block = if is_inheriting {
        let label = readonly_label(&format!("self.{name}_ext.display(self.{name}.value)"));
        format!(
            "                if self.{name}.editor_enabled {{\n\
             \x20                   if self.{name}.readonly {{\n\
             \x20                       ui.data_mut(|d| d.remove::<String>(edit_id));\n\
             \x20                       let display = self.{name}_ext.display(self.{name}.value);\n\
             \x20                       let mut text_view = display.as_str();\n\
             \x20                       ui.put(field, {edit_ro});\n\
             \x20                   }} else {{\n\
             \x20                       // the typed text lives while focused and is read back on leave\n\
             \x20                       let mut text = ui.data_mut(|d| d.get_temp::<String>(edit_id)).unwrap_or_else(|| self.{name}_ext.display(self.{name}.value));\n\
             \x20                       let resp = ui.put(field, {edit_text});\n\
             \x20                       if resp.has_focus() {{\n\
             \x20                           ui.data_mut(|d| d.insert_temp(edit_id, text.clone()));\n\
             \x20                       }} else {{\n\
             \x20                           ui.data_mut(|d| d.remove::<String>(edit_id));\n\
             \x20                       }}\n\
             \x20                       if resp.lost_focus() && let Some(v) = self.{name}_ext.parse(&text) {{\n\
             \x20                           self.{name}.value = v;\n\
             \x20                       }}\n\
             \x20                   }}\n\
             \x20               }} else {{\n\
             {label}\
             \x20               }}\n"
        )
    } else {
        let label = readonly_label(&format!("self.{name}.value.to_string()"));
        format!(
            "                if self.{name}.editor_enabled {{\n\
             \x20                   if self.{name}.readonly {{\n\
             \x20                       ui.data_mut(|d| d.remove::<String>(edit_id));\n\
             \x20                       let display = self.{name}.value.to_string();\n\
             \x20                       let mut text_view = display.as_str();\n\
             \x20                       ui.put(field, {edit_ro});\n\
             \x20                   }} else {{\n\
             \x20                       // Bare TextEdit instead of DragValue: DragValue draws its own\n\
             \x20                       // centred button box when idle, which breaks both single-surface\n\
             \x20                       // framing and left alignment.\n\
             \x20                       let mut text = ui.data_mut(|d| d.get_temp::<String>(edit_id)).unwrap_or_else(|| self.{name}.value.to_string());\n\
             \x20                       let resp = ui.put(field, {edit_text});\n\
             \x20                       if resp.changed() && let Ok(v) = text.trim().parse::<i64>() {{\n\
             \x20                           self.{name}.value = v;\n\
             \x20                       }}\n\
             \x20                       if resp.has_focus() {{\n\
             \x20                           ui.data_mut(|d| d.insert_temp(edit_id, text));\n\
             \x20                       }} else {{\n\
             \x20                           ui.data_mut(|d| d.remove::<String>(edit_id));\n\
             \x20                       }}\n\
             \x20                   }}\n\
             \x20               }} else {{\n\
             {label}\
             \x20               }}\n"
        )
    };
    let body = format!(
        "        if self.{name}.visible {{\n\
         \x20           let before = self.{name}.value;\n\
         \x20           let step = self.{name}.increment.max(1);\n\
         \x20           // both 0: no range, as in the classic RAD IDE\n\
         \x20           let bounded = self.{name}.min_value != 0 || self.{name}.max_value != 0;\n\
         \x20           // ONE SURFACE: paint one outer frame around both the number and\n\
         \x20           // the two horizontal step buttons so no separate button frames or\n\
         \x20           // gaps appear on the right edge.\n\
         \x20           let edit_id = ui.make_persistent_id((\"{name}\", \"spin_edit\"));\n\
         \x20           let focused = ui.ctx().memory(|m| m.has_focus(edit_id));\n\
         \x20           // `SpinEdit` declares font properties and no colour of its own
         \x20           // (`crawrad-registry/src/components/spin_edit.rs` extends only
         \x20           // `font_props`), so the single surface is painted from the theme.
         \x20           // Reading `self.{name}.color` here does NOT compile: the state struct
         \x20           // is built from the catalogue descriptor, so that field does not
         \x20           // exist -- the generated app failed with E0609, which no codegen test
         \x20           // catches because every one of them checks the GENERATOR.\n\
         \x20           let fill = ui.visuals().extreme_bg_color;\n\
         \x20           let stroke = if focused {{ ui.visuals().selection.stroke }} else {{ ui.visuals().widgets.noninteractive.bg_stroke }};\n\
         \x20           ui.painter().rect(r, ui.visuals().widgets.inactive.corner_radius, fill, stroke, egui::StrokeKind::Inside);\n\
         \x20           // Two 16 px buttons side by side (32 px total), flush inside the right edge.\n\
         \x20           let steps_w = 32.0f32.min(r.width() * 0.5);\n\
         \x20           let btn_w = steps_w * 0.5;\n\
         \x20           let field = egui::Rect::from_min_max(r.min, egui::pos2((r.max.x - steps_w).max(r.min.x), r.max.y));\n\
         \x20           let up = egui::Rect::from_min_max(egui::pos2(field.max.x, r.min.y), egui::pos2(field.max.x + btn_w, r.max.y));\n\
         \x20           let down = egui::Rect::from_min_max(egui::pos2(field.max.x + btn_w, r.min.y), r.max);\n\
         \x20           ui.add_enabled_ui(self.{name}.enabled, |ui| {{\n\
         \x20               // EditorEnabled off: the number is shown left-aligned, not typed\n\
         {editor_block}\
         \x20               let up_resp = ui.interact(up, ui.id().with((\"{name}\", \"up\")), egui::Sense::click());\n\
         \x20               let down_resp = ui.interact(down, ui.id().with((\"{name}\", \"down\")), egui::Sense::click());\n\
         \x20               let inner_top = r.min.y + 1.0;\n\
         \x20               let inner_bottom = (r.max.y - 1.0).max(inner_top);\n\
         \x20               let up_fill = egui::Rect::from_min_max(egui::pos2(up.min.x, inner_top), egui::pos2(up.max.x, inner_bottom));\n\
         \x20               let down_fill = egui::Rect::from_min_max(egui::pos2(down.min.x, inner_top), egui::pos2((down.max.x - 1.0).max(down.min.x), inner_bottom));\n\
         \x20               let glyph_color = if self.{name}.enabled {{ ui.visuals().text_color() }} else {{ ui.visuals().weak_text_color() }};\n\
         \x20               for (btn_rect, fill_rect, resp, glyph) in [(up, up_fill, &up_resp, \"▲\"), (down, down_fill, &down_resp, \"▼\")] {{\n\
         \x20                   if self.{name}.enabled && (resp.is_pointer_button_down_on() || resp.hovered()) {{\n\
         \x20                       let bg = if resp.is_pointer_button_down_on() {{ ui.visuals().widgets.active.bg_fill }} else {{ ui.visuals().widgets.hovered.bg_fill }};\n\
         \x20                       ui.painter().rect_filled(fill_rect, 0.0, bg);\n\
         \x20                   }}\n\
         \x20                   // `Hack` (monospace) carries U+25B2/U+25BC; `Ubuntu-Light` (proportional) does not.\n\
         \x20                   ui.painter().text(btn_rect.center(), egui::Align2::CENTER_CENTER, glyph, egui::FontId::monospace(10.0), glyph_color);\n\
         \x20               }}\n\
         \x20               if up_resp.clicked() && !self.{name}.readonly {{\n\
         \x20                   self.{name}.value = self.{name}.value.saturating_add(step);\n\
         \x20                   ui.data_mut(|d| d.remove::<String>(edit_id));\n\
         \x20               }}\n\
         \x20               if down_resp.clicked() && !self.{name}.readonly {{\n\
         \x20                   self.{name}.value = self.{name}.value.saturating_sub(step);\n\
         \x20                   ui.data_mut(|d| d.remove::<String>(edit_id));\n\
         \x20               }}\n\
         \x20           }});\n\
         \x20           if bounded {{\n\
         \x20               self.{name}.value = self.{name}.value.clamp(self.{name}.min_value, self.{name}.max_value.max(self.{name}.min_value));\n\
         \x20           }}\n\
         {change}\
         \x20       }}\n"
    );
    Ok(ResultadoComponente {
        campo: format!("    pub {name}: SpinEdit,\n"),
        padrao: format!(
            "            {name}: {},\n",
            crate::targets::egui::state::init_of(n, desc, ctx.doc)
        ),
        constante: String::new(),
        corpo: body,
        tipo_usado: "SpinEdit",
        precisa_timer: false,
        precisa_item: false,
        compartilhado: Compartilhado::default(),
    })
}

const ESTADO_SPINEDIT: StateText = StateText {
    head: r#"
/// A `SpinEdit` on the form: a whole number, its range (`min_value` and
/// `max_value` both 0: none), the buttons' step, and whether it is typed.
#[derive(Clone, Debug)]
"#,
    tail: "",
};
