use super::codegen::{EguiComponentCodegen, StateText};
use super::{Compartilhado, ContextoEmissao, ResultadoComponente};
use crate::Erro;

pub struct PaintBoxCodegen;

impl EguiComponentCodegen for PaintBoxCodegen {
    fn class(&self) -> &'static str {
        "PaintBox"
    }

    fn state_text(&self) -> Option<StateText> {
        Some(ESTADO_PAINTBOX)
    }

    fn emit(&self, ctx: &ContextoEmissao) -> Result<ResultadoComponente, Erro> {
        let nome = ctx.nome;
        let desc = ctx.reg.get("PaintBox").expect("PaintBox descriptor");

        // OnPaint draws on a Canvas of the box's size, and the
        // commands it recorded are painted in the box, clipped to it
        let paint = match crate::targets::egui::layout::handler(ctx.node, "on_paint") {
            Some(h) => {
                let h = crate::identificador(&h)?;
                format!(
                    "            let mut canvas = Canvas::new(r.width(), r.height());\n\
                     \x20           self.{h}(&mut canvas);\n\
                     {}",
                    replay("canvas", "r")
                )
            }
            None => String::new(),
        };
        let body = format!(
            "        if self.{nome}.visible {{\n\
             \x20           let is_enabled = self.{nome}.enabled;\n\
             {paint}\
             \x20           ui.add_enabled_ui(is_enabled, |ui| {{\n\
             \x20               let _ = ui.allocate_rect(r, egui::Sense::click());\n\
             \x20           }});\n\
             \x20       }}\n"
        );

        Ok(ResultadoComponente {
            campo: format!("    pub {nome}: PaintBox,\n"),
            padrao: format!(
                "            {nome}: {},\n",
                crate::targets::egui::state::init_of(ctx.node, desc, ctx.doc)
            ),
            constante: String::new(),
            corpo: body,
            tipo_usado: "PaintBox",
            precisa_timer: false,
            precisa_item: false,
            compartilhado: Compartilhado::default(),
        })
    }
}

#[crawrad_note::note("targets-egui-components-paint-box-replay")]
pub fn replay(canvas: &str, rect: &str) -> String {
    format!(
        "            let painter = ui.painter_at({rect});\n\
         \x20           let at = |x: f32, y: f32| {rect}.min + egui::vec2(x, y);\n\
         \x20           let rgba = |c: [u8; 4]| egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]);\n\
         \x20           let pen = |s: Option<([u8; 4], f32)>| s.map_or(egui::Stroke::NONE, |(c, w)| egui::Stroke::new(w, rgba(c)));\n\
         \x20           let picture = |bytes: &std::sync::Arc<[u8]>| {{\n\
         \x20               let key = egui::Id::new((\"crawrad-painted\", bytes));\n\
         \x20               let known = ui.ctx().data_mut(|d| d.get_temp::<Option<egui::TextureHandle>>(key));\n\
         \x20               known.unwrap_or_else(|| {{\n\
         \x20                   let loaded = eframe::icon_data::from_png_bytes(bytes).ok().map(|icon| {{\n\
         \x20                       let size = [icon.width as usize, icon.height as usize];\n\
         \x20                       ui.ctx().load_texture(\"painted\", egui::ColorImage::from_rgba_unmultiplied(size, &icon.rgba), Default::default())\n\
         \x20                   }});\n\
         \x20                   ui.ctx().data_mut(|d| d.insert_temp(key, loaded.clone()));\n\
         \x20                   loaded\n\
         \x20               }})\n\
         \x20           }};\n\
         \x20           let whole = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));\n\
         \x20           let font = |size: f32, mono: bool| if mono {{ egui::FontId::monospace(size) }} else {{ egui::FontId::proportional(size) }};\n\
         \x20           for c in {canvas}.commands() {{\n\
         \x20               match c {{\n\
         \x20                   PaintCommand::Rect {{ x, y, w, h, radius, fill, stroke }} => {{\n\
         \x20                       let rect = egui::Rect::from_min_size(at(*x, *y), egui::vec2(*w, *h));\n\
         \x20                       painter.rect(rect, *radius, fill.map_or(egui::Color32::TRANSPARENT, rgba), pen(*stroke), egui::StrokeKind::Inside);\n\
         \x20                   }}\n\
         \x20                   PaintCommand::Circle {{ x, y, r: radius, fill, stroke }} => {{\n\
         \x20                       painter.circle(at(*x, *y), *radius, fill.map_or(egui::Color32::TRANSPARENT, rgba), pen(*stroke));\n\
         \x20                   }}\n\
         \x20                   PaintCommand::Line {{ x0, y0, x1, y1, color, width }} => {{\n\
         \x20                       painter.line_segment([at(*x0, *y0), at(*x1, *y1)], egui::Stroke::new(*width, rgba(*color)));\n\
         \x20                   }}\n\
         \x20                   PaintCommand::Text {{ text, x, y, color, size, bold: _, mono, align, within }} => {{\n\
         \x20                       let mut job = egui::text::LayoutJob::simple_singleline(text.clone(), font(*size, *mono), rgba(*color));\n\
         \x20                       if let Some(w) = within {{\n\
         \x20                           job.wrap = egui::text::TextWrapping::truncate_at_width(*w);\n\
         \x20                       }}\n\
         \x20                       let galley = painter.layout_job(job);\n\
         \x20                       let part = match align {{ TextAlign::Left => 0.0, TextAlign::Center => 0.5, TextAlign::Right => 1.0 }};\n\
         \x20                       let left = x + (within.unwrap_or(0.0) - galley.size().x) * part;\n\
         \x20                       painter.galley(at(left, *y), galley, rgba(*color));\n\
         \x20                   }}\n\
         \x20                   PaintCommand::Row {{ pieces, x, y, w, h, align }} => {{\n\
         \x20                       let line = |text: &str, size: f32, mono: bool, color: [u8; 4]| painter.layout_no_wrap(text.to_string(), font(size, mono), rgba(color));\n\
         \x20                       let wide = |p: &RowPiece| match p {{\n\
         \x20                           RowPiece::Text {{ text, color, size, bold: _, mono }} => line(text, *size, *mono, *color).size().x,\n\
         \x20                           RowPiece::Image {{ w, .. }} => *w,\n\
         \x20                           RowPiece::Space(w) => *w,\n\
         \x20                       }};\n\
         \x20                       let part = match align {{ TextAlign::Left => 0.0, TextAlign::Center => 0.5, TextAlign::Right => 1.0 }};\n\
         \x20                       let mut left = x + (w - pieces.iter().map(wide).sum::<f32>()).max(0.0) * part;\n\
         \x20                       for p in pieces {{\n\
         \x20                           match p {{\n\
         \x20                               RowPiece::Text {{ text, color, size, bold: _, mono }} => {{\n\
         \x20                                   let galley = line(text, *size, *mono, *color);\n\
         \x20                                   painter.galley(at(left, y + (h - galley.size().y) / 2.0), galley, rgba(*color));\n\
         \x20                               }}\n\
         \x20                               RowPiece::Image {{ bytes, w: iw, h: ih, alpha }} => {{\n\
         \x20                                   if let Some(texture) = picture(bytes) {{\n\
         \x20                                       let rect = egui::Rect::from_min_size(at(left, y + (h - ih) / 2.0), egui::vec2(*iw, *ih));\n\
         \x20                                       painter.image(texture.id(), rect, whole, egui::Color32::WHITE.gamma_multiply(*alpha));\n\
         \x20                                   }}\n\
         \x20                               }}\n\
         \x20                               RowPiece::Space(_) => {{}}\n\
         \x20                           }}\n\
         \x20                           left += wide(p);\n\
         \x20                       }}\n\
         \x20                   }}\n\
         \x20                   PaintCommand::Image {{ bytes, x, y, w, h, alpha }} => {{\n\
         \x20                       let texture = picture(bytes);\n\
         \x20                       if let Some(texture) = texture {{\n\
         \x20                           let rect = egui::Rect::from_min_size(at(*x, *y), egui::vec2(*w, *h));\n\
         \x20                           painter.image(texture.id(), rect, whole, egui::Color32::WHITE.gamma_multiply(*alpha));\n\
         \x20                       }}\n\
         \x20                   }}\n\
         \x20               }}\n\
         \x20           }}\n"
    )
}

const ESTADO_PAINTBOX: StateText = StateText {
    head: r#"
/// A `PaintBox` on the form.
#[derive(Clone, Debug)]
"#,
    tail: "",
};
