use super::codegen::{EguiComponentCodegen, StateText};
use super::{Compartilhado, ContextoEmissao, ResultadoComponente};
use crate::targets::egui::layout::handler;
use crate::{Erro, identificador};

/// The swatch's side, and the gap between it and the field's left edge. The
/// six spaces in `selected_text` reserve the room for it -- the same trick the
/// popup rows already use for their own swatches.
const SWATCH: f32 = 14.0;
const GUTTER: f32 = 5.0;

pub struct ColorBoxCodegen;

impl EguiComponentCodegen for ColorBoxCodegen {
    fn class(&self) -> &'static str {
        "ColorBox"
    }

    // What the person changes by operating it. `ReadOnly` puts these
    // back after the frame has drawn, so the control still looks and
    // feels normal and simply does not change.
    fn value_fields(&self) -> &'static [&'static str] {
        &["selected"]
    }

    fn state_text(&self) -> Option<StateText> {
        Some(ESTADO_COLORBOX)
    }

    fn emit(&self, ctx: &ContextoEmissao) -> Result<ResultadoComponente, Erro> {
        emit(ctx)
    }
}

#[crawrad_note::note("targets-egui-components-color-box-emit")]
pub fn emit(ctx: &ContextoEmissao) -> Result<ResultadoComponente, Erro> {
    let name = ctx.nome;
    let n = ctx.node;
    let desc = ctx.reg.get("ColorBox").expect("ColorBox descriptor");
    // ONE PIECE, by the rule the maintainer stated at the ColorBox: "o
    // componente e unico, nao da para ter duas cores dentro do componente".
    // The swatch used to be painted on the FORM's background at `r.min.x + 2`
    // while the `ComboBox` started 20 px further in, so the control read as a
    // chip beside a field -- and the chip was centred on the control's
    // DECLARED rect while the field drew at whatever height egui gave it,
    // which is where the misalignment came from.
    //
    // The field now takes the whole control, and the swatch is painted AFTER
    // it, so it lands on the field's own surface (within a layer egui paints
    // in call order). Its position comes from the field's OWN rect
    // (`combo.response.rect`), so it cannot drift out of line with the thing
    // it sits in, whatever height egui chooses.
    let half = SWATCH / 2.0;
    let change = match handler(n, "on_change") {
        Some(h) => format!(
            "            if self.{name}.selected != before {{\n\
             \x20               self.{}();\n\
             \x20           }}\n",
            identificador(&h)?
        ),
        None => "            let _ = before;\n".to_string(),
    };
    let body = format!(
        "        if self.{name}.visible {{\n\
         \x20           let before = self.{name}.selected;\n\
         \x20           let swatch = |c: Color| egui::Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a);\n\
         \x20           let label = CRAWRAD_STANDARD_COLORS.iter().find(|(_, c)| *c == self.{name}.selected).map_or(\"Custom\", |(n, _)| *n);\n\
         \x20           let field = ui.add_enabled_ui(self.{name}.enabled, |ui| {{\n\
         \x20               let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));\n\
         \x20               let combo = egui::ComboBox::from_id_salt((\"crawrad-colorbox\", \"{name}\"))\n\
         \x20                   .width(r.width())\n\
         \x20                   .selected_text(format!(\"      {{label}}\"))\n\
         \x20                   .show_ui(&mut child, |ui| {{\n\
         \x20                       for (n, c) in CRAWRAD_STANDARD_COLORS.iter() {{\n\
         \x20                           let row = ui.selectable_label(self.{name}.selected == *c, format!(\"      {{n}}\"));\n\
         \x20                           let at = egui::Rect::from_min_size(row.rect.min + egui::vec2(4.0, 3.0), egui::vec2(14.0, (row.rect.height() - 6.0).max(4.0)));\n\
         \x20                           ui.painter().rect_filled(at, 2.0, swatch(*c));\n\
         \x20                           if row.clicked() {{\n\
         \x20                               self.{name}.selected = *c;\n\
         \x20                           }}\n\
         \x20                       }}\n\
         \x20                   }});\n\
         \x20               combo.response.rect\n\
         \x20           }}).inner;\n\
         \x20           let chip = egui::Rect::from_min_size(egui::pos2(field.min.x + {GUTTER:.1}, field.center().y - {half:.1}), egui::vec2({SWATCH:.1}, {SWATCH:.1}));\n\
         \x20           ui.painter().rect_filled(chip, 2.0, swatch(self.{name}.selected));\n\
         {change}\
         \x20       }}\n"
    );
    Ok(ResultadoComponente {
        campo: format!("    pub {name}: ColorBox,\n"),
        padrao: format!(
            "            {name}: {},\n",
            crate::targets::egui::state::init_of(n, desc, ctx.doc)
        ),
        constante: crate::targets::shared::standard_colors_const(),
        corpo: body,
        tipo_usado: "ColorBox",
        precisa_timer: false,
        precisa_item: false,
        compartilhado: Compartilhado::default(),
    })
}

const ESTADO_COLORBOX: StateText = StateText {
    head: r#"
/// A `ColorBox` on the form: the colour chosen from the standard ones.
#[derive(Clone, Debug)]
"#,
    tail: "",
};
