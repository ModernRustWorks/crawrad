//! Makepad component implementation for `PaintBox`.

use super::codegen::{AppState, MakepadComponentCodegen};
use crate::identificador;
use crate::targets::makepad::layout;
use crate::targets::makepad::state;
use crawrad_ir::{Document, Node};

pub struct PaintBoxCodegen;

impl MakepadComponentCodegen for PaintBoxCodegen {
    fn class(&self) -> &'static str {
        "PaintBox"
    }

    // Its widget takes `disabled` and draws exactly the same: measured, 22 of
    // our 26 widgets that declare `crawrad_disabled!` change nothing on
    // screen, and only `breadcrumb`, `chips`, `combo_box` and `pagination`
    // fade to alpha 0.5. It already REFUSES input, so what is missing is the
    // appearance, and the `{name}_dim` layer is exactly that.
    fn needs_dim_overlay(&self) -> bool {
        true
    }

    fn struct_definition(&self) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("PaintBox").expect("PaintBox desc");
        let fields = state::fields_of(desc);
        let body = crate::targets::makepad::state::struct_lines(&fields);
        format!("#[derive(Debug, Clone, Default)]\npub struct PaintBox {{\n{body}\n}}\n")
    }

    fn emit_default(&self, node: &Node) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("PaintBox").expect("PaintBox desc");
        let inits = state::inits_of(node, desc);
        let body = inits
            .iter()
            .map(|(n, v)| format!("{n}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("PaintBox {{ {body} }}")
    }

    fn emit_sync(&self, _doc: &Document, node: &Node, field: &str) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("PaintBox").expect("PaintBox desc");
        let reads = state::fields_of(desc)
            .iter()
            .map(|(f, _)| format!("&self.form.{field}.{f}"))
            .collect::<Vec<_>>()
            .join(", ");
        let mut out = format!("        let _ = ({reads});\n");
        out.push_str(&paint(node).unwrap_or_default());
        out
    }

    #[crawrad_note::note("targets-makepad-components-paint-box-paintboxcodegen-app-state")]
    fn app_state(&self, node: &Node, _field: &str) -> Result<Option<AppState>, crate::Erro> {
        if layout::handler(node, "on_paint").is_none() {
            return Ok(None);
        }
        Ok(Some(AppState {
            uses: "use crawrad_runtime_makepad::paint::CrawradPaintBoxWidgetRefExt;\n".to_string(),
            ..AppState::default()
        }))
    }

    fn emit_actions(
        &self,
        _doc: &Document,
        _node: &Node,
        _field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        Ok(String::new())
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
        // The box that draws what OnPaint drew
        // (`crawrad_runtime_makepad::paint::CrawradPaintBox`)
        Ok(format!(
            "            {name} = <CrawradPaintBox> {{\n\
             \x20               {pos}\n\
             \x20               width: {w}, height: {h},\n\
             \x20           }}\n"
        ))
    }
}

/// Runs the box's `OnPaint` on a Canvas of its size; the commands go to the
/// `CrawradPaintBox`, which draws them (and redraws on a change). Nothing for a
/// control that is not a PaintBox, or has no `OnPaint`.
pub fn paint(node: &Node) -> Result<String, crate::Erro> {
    let Some(h) = layout::handler(node, "on_paint").filter(|_| node.class == "PaintBox") else {
        return Ok(String::new());
    };
    let (h, field) = (identificador(&h)?, identificador(node.name())?);
    Ok(canvas_to_box(
        &format!("self.form.{h}(&mut canvas);"),
        &format!("self.form.{field}.width.max(1.0)"),
        &format!("self.form.{field}.height.max(1.0)"),
        &field,
    ))
}

#[crawrad_note::note("targets-makepad-components-paint-box-canvas-to-box")]
pub fn canvas_to_box(call: &str, w: &str, h: &str, path: &str) -> String {
    format!(
        "        {{\n\
         \x20           let mut canvas = Canvas::new({w}, {h});\n\
         \x20           canvas.set_text_measure(self.ui.crawrad_paint_box(id!({path})).text_measure(cx));\n\
         \x20           {call}\n\
         \x20           use crawrad_runtime_makepad::paint::{{Command, Piece}};\n\
         \x20           let commands = canvas.commands().iter().map(|c| match c {{\n\
         \x20               PaintCommand::Rect {{ x, y, w, h, radius, fill, stroke }} => Command::Rect {{ x: *x, y: *y, w: *w, h: *h, radius: *radius, fill: *fill, stroke: *stroke }},\n\
         \x20               PaintCommand::Circle {{ x, y, r, fill, stroke }} => Command::Circle {{ x: *x, y: *y, r: *r, fill: *fill, stroke: *stroke }},\n\
         \x20               PaintCommand::Line {{ x0, y0, x1, y1, color, width }} => Command::Line {{ x0: *x0, y0: *y0, x1: *x1, y1: *y1, color: *color, width: *width }},\n\
         \x20               PaintCommand::Text {{ text, x, y, color, size, bold, mono, align, within }} => Command::Text {{\n\
         \x20                   text: text.clone(), x: *x, y: *y, color: *color, size: *size, bold: *bold, mono: *mono, within: *within,\n\
         \x20                   align: match align {{ TextAlign::Left => 0.0, TextAlign::Center => 0.5, TextAlign::Right => 1.0 }},\n\
         \x20               }},\n\
         \x20               PaintCommand::Row {{ pieces, x, y, w, h, align }} => Command::Row {{\n\
         \x20                   pieces: pieces.iter().map(|p| match p {{\n\
         \x20                       RowPiece::Text {{ text, color, size, bold, mono }} => Piece::Text {{ text: text.clone(), color: *color, size: *size, bold: *bold, mono: *mono }},\n\
         \x20                       RowPiece::Image {{ bytes, w, h, alpha }} => Piece::Image {{ bytes: bytes.clone(), w: *w, h: *h, alpha: *alpha }},\n\
         \x20                       RowPiece::Space(w) => Piece::Space(*w),\n\
         \x20                   }}).collect(),\n\
         \x20                   x: *x, y: *y, w: *w, h: *h,\n\
         \x20                   align: match align {{ TextAlign::Left => 0.0, TextAlign::Center => 0.5, TextAlign::Right => 1.0 }},\n\
         \x20               }},\n\
         \x20               PaintCommand::Path(drawing) => Command::Path(drawing.clone()),\n\
         \x20               PaintCommand::Image {{ bytes, x, y, w, h, alpha }} => Command::Image {{ bytes: bytes.clone(), x: *x, y: *y, w: *w, h: *h, alpha: *alpha }},\n\
         \x20           }}).collect();\n\
         \x20           self.ui.crawrad_paint_box(id!({path})).set_commands(cx, commands);\n\
         \x20       }}\n"
    )
}
