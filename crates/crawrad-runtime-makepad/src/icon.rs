//! **Icons that are drawn, never asked of a font** (issue #89).
//!
//! # Why this module exists
//!
//! Every icon the generator used to emit was a character: `▲`, `▼`, `×`, `📅`,
//! `🕒`. A character is only an icon while some font on the user's machine
//! happens to carry it, and when it does not, **nothing says so** — the field
//! simply looks like it never had an icon. That is how the DateTimePicker's
//! calendar vanished from a capture taken with a renderer that carries no
//! colour emoji, with no error, no fallback box and no log line.
//!
//! It is also why the same source string looked like two different icons: `📅`
//! lands as a flat monochrome glyph under one renderer and a red-and-white
//! colour emoji under another, because each resolves the character against a
//! different font. Convergence between targets is impossible while the picture
//! is chosen by whatever font answers.
//!
//! Drawn icons cannot go missing, because nothing external supplies them; they
//! are identical by construction; they take the control's foreground colour,
//! so they follow the theme and the `enabled`/`readonly` states; and they scale
//! with the control instead of with a font size.
//!
//! # The shape of this module
//!
//! One widget and one draw struct. Each icon is a **live preset** that
//! overrides `fn pixel` — the Makepad way, and the reason the DSL gate can
//! check every one of them: a wrong field inside a `fn pixel` is caught at
//! instantiation (`tests/dsl_gate.rs`).
//!
//! `Sdf2d` is used with the same calls the rest of this crate already uses
//! (`move_to`/`line_to`/`close_path`/`fill`/`stroke`/`box`/`circle`), so
//! nothing here depends on a corner of the shader language that has never run
//! in this product.
//!
//! # The default draws a warning, and that is deliberate
//!
//! `CrawradIcon` on its own paints a hollow box. An icon whose preset forgot to
//! say what to draw therefore **shows** as an empty frame instead of
//! disappearing — the house rule that what is removed must stay on screen
//! saying so. Silence is the defect this module exists to end.

use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use makepad_draw::shader::std::*;

    // THE SHADER CLASS, DECLARED AT THE TOP LEVEL, AND IT HAS TO BE.
    // A `fn pixel` written straight into a field's block without this gives
    // `analyse_draw_shader could not find shader class` -- measured, from the
    // DSL gate, when this module was first written that way. The class is what
    // ties the Rust struct to the DrawQuad shader the presets then override.
    //
    // Its own `fn pixel` draws a hollow box: an icon whose preset forgot to say
    // what to draw is VISIBLE as an empty frame instead of silently absent.
    pub DrawCrawradIcon = {{DrawCrawradIcon}} {
        fn pixel(self) -> vec4 {
            let sdf = Sdf2d::viewport(self.pos * self.rect_size);
            sdf.box(1.0, 1.0, self.rect_size.x - 2.0, self.rect_size.y - 2.0, 1.0);
            sdf.stroke(self.color, 1.0);
            return sdf.result;
        }
    }

    pub CrawradIcon = {{CrawradIcon}} {
        width: 12,
        height: 12,
        draw_icon: {
            color: (CRAWRAD_COLOR_TEXT_MAIN),
            stroke: 1.4,
        }
    }

    // The SpinEdit's up arrow: the filled triangle that `▲` used to ask a font
    // for. Inset on every side so the point is not clipped by the quad.
    pub CrawradIconChevronUp = <CrawradIcon> {
        width: 10,
        height: 7,
        draw_icon: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let w = self.rect_size.x;
                let h = self.rect_size.y;
                sdf.move_to(w * 0.5, h * 0.18);
                sdf.line_to(w * 0.92, h * 0.82);
                sdf.line_to(w * 0.08, h * 0.82);
                sdf.close_path();
                sdf.fill(self.color);
                return sdf.result;
            }
        }
    }

    // The SpinEdit's down arrow, and the caret of anything that opens
    // downwards: what `▼` used to be.
    pub CrawradIconChevronDown = <CrawradIcon> {
        width: 10,
        height: 7,
        draw_icon: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let w = self.rect_size.x;
                let h = self.rect_size.y;
                sdf.move_to(w * 0.08, h * 0.18);
                sdf.line_to(w * 0.92, h * 0.18);
                sdf.line_to(w * 0.5, h * 0.82);
                sdf.close_path();
                sdf.fill(self.color);
                return sdf.result;
            }
        }
    }

    // The Drawer's close button: what `×` used to be. Two strokes, not a glyph,
    // so it is the same cross at every size.
    pub CrawradIconClose = <CrawradIcon> {
        width: 12,
        height: 12,
        draw_icon: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let w = self.rect_size.x;
                let h = self.rect_size.y;
                sdf.move_to(w * 0.22, h * 0.22);
                sdf.line_to(w * 0.78, h * 0.78);
                sdf.stroke(self.color, self.stroke);
                sdf.move_to(w * 0.78, h * 0.22);
                sdf.line_to(w * 0.22, h * 0.78);
                sdf.stroke(self.color, self.stroke);
                return sdf.result;
            }
        }
    }

    // The DateTimePicker on a date field: what `📅` used to be. A page with a
    // bound top edge and three marks, which is what a calendar icon IS at
    // 14 pixels -- the drawing does not try to be the emoji.
    pub CrawradIconCalendar = <CrawradIcon> {
        width: 14,
        height: 14,
        draw_icon: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let w = self.rect_size.x;
                let h = self.rect_size.y;
                // the page
                sdf.box(w * 0.08, h * 0.18, w * 0.84, h * 0.74, 1.5);
                sdf.stroke(self.color, self.stroke);
                // the bound top edge, filled so the icon reads at small sizes
                sdf.rect(w * 0.08, h * 0.18, w * 0.84, h * 0.22);
                sdf.fill(self.color);
                // the two rings of the binding
                sdf.rect(w * 0.28, h * 0.06, w * 0.08, h * 0.16);
                sdf.fill(self.color);
                sdf.rect(w * 0.64, h * 0.06, w * 0.08, h * 0.16);
                sdf.fill(self.color);
                // one day marked
                sdf.rect(w * 0.26, h * 0.56, w * 0.18, h * 0.16);
                sdf.fill(self.color);
                return sdf.result;
            }
        }
    }

    // The DateTimePicker on a time field: what `🕒` used to be. A ring and two
    // hands, drawn at three o'clock like the character it replaces.
    pub CrawradIconClock = <CrawradIcon> {
        width: 14,
        height: 14,
        draw_icon: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let w = self.rect_size.x;
                let h = self.rect_size.y;
                let cx = w * 0.5;
                let cy = h * 0.5;
                sdf.circle(cx, cy, min(w, h) * 0.42);
                sdf.stroke(self.color, self.stroke);
                // the hour hand, to three o'clock
                sdf.move_to(cx, cy);
                sdf.line_to(cx + w * 0.26, cy);
                sdf.stroke(self.color, self.stroke);
                // the minute hand, straight up
                sdf.move_to(cx, cy);
                sdf.line_to(cx, cy - h * 0.28);
                sdf.stroke(self.color, self.stroke);
                return sdf.result;
            }
        }
    }

    // The ScrollBar's left arrow, as filled as the other three.
    pub CrawradIconChevronLeft = <CrawradIcon> {
        width: 7,
        height: 10,
        draw_icon: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let w = self.rect_size.x;
                let h = self.rect_size.y;
                sdf.move_to(w * 0.82, h * 0.08);
                sdf.line_to(w * 0.82, h * 0.92);
                sdf.line_to(w * 0.18, h * 0.5);
                sdf.close_path();
                sdf.fill(self.color);
                return sdf.result;
            }
        }
    }

    // The ScrollBar's right arrow, as filled as the other three.
    pub CrawradIconChevronRight = <CrawradIcon> {
        width: 7,
        height: 10,
        draw_icon: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let w = self.rect_size.x;
                let h = self.rect_size.y;
                // clockwise, as Sdf2d fills only that way round
                sdf.move_to(w * 0.18, h * 0.08);
                sdf.line_to(w * 0.82, h * 0.5);
                sdf.line_to(w * 0.18, h * 0.92);
                sdf.close_path();
                sdf.fill(self.color);
                return sdf.result;
            }
        }
    }

    // Back arrow for `ToolBar` in `AppBar` style.
    pub CrawradIconBack = <CrawradIcon> {
        width: 14, height: 14,
        draw_icon: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let w = self.rect_size.x;
                let h = self.rect_size.y;
                sdf.move_to(w * 0.82, h * 0.5);
                sdf.line_to(w * 0.22, h * 0.5);
                sdf.stroke(self.color, self.stroke);
                sdf.move_to(w * 0.48, h * 0.22);
                sdf.line_to(w * 0.20, h * 0.5);
                sdf.line_to(w * 0.48, h * 0.78);
                sdf.stroke(self.color, self.stroke);
                return sdf.result;
            }
        }
    }



}

/// The quad every icon is drawn into.
///
/// `color` is the foreground the control hands it, so an icon follows the theme
/// and the disabled state instead of staying fully opaque; `stroke` is the pen
/// width in pixels, kept a live value so a preset or a theme can thin it
/// without touching the shader.
#[derive(Live, LiveHook, LiveRegister)]
#[repr(C)]
pub struct DrawCrawradIcon {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub color: Vec4,
    #[live]
    pub stroke: f32,
}

/// How much of the colour is left when the control is disabled.
///
/// The same proportion the rest of this crate dims text by, so an icon and the
/// caption beside it grey out together instead of one of them staying bright.
const DISABLED_ALPHA: f32 = 0.4;

/// An icon: a quad with one of the shaders above in it.
///
/// It consumes no event on purpose. An icon sits over the control it belongs to
/// — a button keeps every click, exactly as the button picture of
/// [`crate::glyph`] does. It still honours `visible` and the disabled pair,
/// because this crate's guards require every widget to, and because an icon
/// that stays bright on a disabled field is the same lie in a smaller size.
#[derive(Live, LiveHook, Widget)]
pub struct CrawradIcon {
    #[walk]
    walk: Walk,
    #[redraw]
    #[live]
    draw_icon: DrawCrawradIcon,
    #[visible]
    #[live(true)]
    // Visibility toggle.
    pub visible: bool,
    #[live(false)]
    // Disabled controls refuse input; see `enabled::crawrad_disabled`.
    pub disabled: bool,
}

impl Widget for CrawradIcon {
    crate::crawrad_disabled!();

    // An icon consumes no event by design: the control under it does, and that
    // is what keeps a button's whole surface clickable with a picture over it.
    // The guards of this crate ask for the disabled pair (the macro above) and
    // for `draw_walk` to honour `visible` -- measured by reading them, not
    // assumed -- and neither asks for a check here. One written anyway cost a
    // `clippy::needless_return`, which is the house rule against decoration.
    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            // Invisible, skip draw.
            return DrawStep::done();
        }
        // Disabled dims the drawing instead of hiding it -- which is the whole
        // point of a drawn icon: it follows the control's state, something a
        // font character could never do.
        let full = self.draw_icon.color;
        if self.disabled {
            self.draw_icon.color.w = full.w * DISABLED_ALPHA;
        }
        self.draw_icon.draw_walk(cx, walk);
        self.draw_icon.color = full;
        DrawStep::done()
    }
}

impl CrawradIcon {
    /// Paints the icon in `color` — what lets a control hand it the same
    /// foreground its text uses.
    pub fn set_color(&mut self, cx: &mut Cx, color: Vec4) {
        if self.draw_icon.color != color {
            self.draw_icon.color = color;
            self.redraw(cx);
        }
    }
}

impl CrawradIconRef {
    /// The same, through the `WidgetRef` a generated app holds.
    pub fn set_color(&self, cx: &mut Cx, color: Vec4) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_color(cx, color);
        }
    }

    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }
}
