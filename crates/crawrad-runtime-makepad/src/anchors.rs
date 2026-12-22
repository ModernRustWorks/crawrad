//! **The form's controls follow the window by their `Anchors`**, as
//! in classic RAD and as the egui target does.
//!
//! The DSL places each control at its design rect (`margin` + `width` /
//! `height`), which is right at design size and nowhere else. When the
//! window's geometry changes, the generated `handle_event` hands each
//! anchored control to [`place`] with how much the form grew; the sum is
//! `crawrad_component::pieces::anchors::anchored`, the ONE the designer and the
//! egui target spend. The size handed to [`grown`] is the on-screen one from
//! [`on_screen`].
//!
//! As in the egui target, only the form's own controls follow the window: a
//! control inside a container is placed relative to the container, which
//! already took it along.

pub use crawrad_component::pieces::anchors::Anchors;
use crawrad_note::note;
use makepad_widgets::event::WindowGeom;
use makepad_widgets::*;

#[note("anchors-caption-bar")]
pub const CAPTION_BAR: f64 = 27.0;

#[note("anchors-grown")]
pub fn grown(inner: DVec2, caption: bool, design: DVec2) -> DVec2 {
    let bar = if caption { CAPTION_BAR } else { 0.0 };
    dvec2(inner.x - design.x, inner.y - bar - design.y)
}

#[note("anchors-on-screen")]
pub fn on_screen(geom: &WindowGeom) -> DVec2 {
    trimmed(geom, cfg!(windows))
}

/// The part of `geom.inner_size` that is on screen: on Windows a maximized
/// window hangs over every edge by its frame, which Makepad counts in.
fn trimmed(geom: &WindowGeom, windows: bool) -> DVec2 {
    if !(windows && geom.is_fullscreen) {
        return geom.inner_size;
    }
    let dpi = if geom.dpi_factor > 0.0 {
        geom.dpi_factor
    } else {
        1.0
    };
    let over = dvec2((-geom.position.x).max(0.0), (-geom.position.y).max(0.0)) / dpi;
    geom.inner_size - over * 2.0
}

#[note("anchors-rect")]
pub fn rect(design: (f64, f64, f64, f64), a: Anchors, grown: DVec2) -> (f64, f64, f64, f64) {
    let (x, y, w, h) = design;
    let (x, y, w, h) = crawrad_component::pieces::anchors::anchored(
        x as f32,
        y as f32,
        w as f32,
        h as f32,
        a,
        grown.x as f32,
        grown.y as f32,
    );
    (x as f64, y as f64, (w as f64).max(1.0), (h as f64).max(1.0))
}

#[note("anchors-place")]
pub fn place(
    cx: &mut Cx,
    widget: &WidgetRef,
    design: (f64, f64, f64, f64),
    a: Anchors,
    grown: DVec2,
) {
    let (x, y, w, h) = rect(design, a, grown);
    widget.apply_over(
        cx,
        live! {
            margin: { left: (x), top: (y) },
            width: (w),
            height: (h),
        },
    );
}

/// Puts a button's glyph view where `glyph` puts it at design time — 5 px in
/// from the button's left edge, centred on its height — but on the button's
/// anchored rect, so the picture moves with its button (#393).
#[note("anchors-place-glyph")]
pub fn place_glyph(
    cx: &mut Cx,
    glyph: &WidgetRef,
    button: (f64, f64, f64, f64),
    a: Anchors,
    grown: DVec2,
    centred: bool,
) {
    let (left, top) = glyph_origin(rect(button, a, grown), centred);
    glyph.apply_over(cx, live! { margin: { left: (left), top: (top) } });
}

/// Where a 16 px glyph sits on a button rect: 5 px in beside a caption, or
/// centred when the button has none (#406); always centred on the height.
#[note("anchors-glyph-origin")]
pub fn glyph_origin(button: (f64, f64, f64, f64), centred: bool) -> (f64, f64) {
    let (x, y, w, h) = button;
    let left = if centred {
        x + ((w - GLYPH_SIDE) / 2.0).max(0.0)
    } else {
        x + 5.0
    };
    (left, y + ((h - GLYPH_SIDE) / 2.0).max(0.0))
}

const GLYPH_SIDE: f64 = 16.0;

#[cfg(test)]
#[path = "test/anchors/test.rs"]
mod tests;
