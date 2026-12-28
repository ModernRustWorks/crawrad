//! Makepad ScrollBox component, drawn on the canvas.

use makepad_widgets::Rect;

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::bar::{Bars, ScrollBarState, paint_inner_bars};
use crate::components::comum::{MAKEPAD_PANEL_BORDER, MAKEPAD_SCROLL_SURFACE};
use crate::components::{ComponentDrawing, Scene, fill_of};
use crawrad_note::note;

#[note("components-scroll-box-classe")]
pub const CLASSE: &str = "ScrollBox";

#[note("components-scroll-box-desenho")]
pub struct Desenho;

impl ComponentDrawing for Desenho {
    fn class_name(&self) -> &'static str {
        CLASSE
    }

    #[note("components-scroll-box-desenho-draw")]
    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, _scene: &Scene) {
        p.rounded_box(
            r,
            fill_of(c, MAKEPAD_SCROLL_SURFACE),
            MAKEPAD_PANEL_BORDER,
            2.0,
        );
    }

    /// It fills its own rectangle, so it is what shows behind a control
    /// standing on it -- the floating label of #33 cuts the field's border in
    /// this colour.
    fn fills_background(&self) -> Option<[f32; 4]> {
        Some(MAKEPAD_SCROLL_SURFACE)
    }

    fn draws_over_children(&self) -> bool {
        true
    }

    #[note("components-scroll-box-desenho-draw-over")]
    fn draw_over(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, scene: &Scene) {
        // **THE REGIME IS AUTOMATIC, and the calculation does not live here.**
        //
        // It was previously written here that both bars were shown whenever the
        // document enabled them, with the reason: *"saying WHEN it fits requires a
        // property that `crawrad-registry` does not yet have; inventing it here
        // would mean deciding model inside drawing"*.
        //
        // A property was not missing — CALCULATION was missing, and it was born neutral in
        // `crawrad_ir::rolagem` so that both adapters do the same.
        // The owner saw the defect on screen on 2026-09-17: the designer with both
        // bars and the generated application with none.
        //
        // The two document properties still rule, and rule
        // first: disabled `VertScrollBar`/`HorzScrollBar` is the user
        // saying that this axis does not scroll, so not even overflowing content makes
        // the bar appear.
        let conteudo = crawrad_ir::scrolling::content_extent(
            (c.rect.x, c.rect.y),
            scene
                .children(c)
                .map(|f| (f.rect.x, f.rect.y, f.rect.w, f.rect.h)),
        );
        let precisa = crawrad_ir::scrolling::bars_needed((c.rect.w, c.rect.h), conteudo);
        paint_inner_bars(
            p,
            crate::canvas::shrink(r, 1.0),
            Bars {
                vertical: ScrollBarState::when_needed(c.barra_v && precisa.vertical),
                horizontal: ScrollBarState::when_needed(c.barra_h && precisa.horizontal),
            },
            0.0,
        );
    }
}
