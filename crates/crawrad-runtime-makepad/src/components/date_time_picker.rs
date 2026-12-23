//! A `DateTimePicker` on the designer canvas: the `Edit`'s box, showing its
//! formatted date or time string — `dd/mm/yyyy` for dates, `HH:MM:SS` for times.

use crawrad_ir::Value;
use crawrad_runtime::date_time::{DateTimeKind, iso_to_shown};
use makepad_widgets::{Rect, dvec2};

use crate::MakepadCtl;
use crate::canvas::Brush;
use crate::components::comum::*;
use crate::components::edit::draw_text_box;
use crate::components::{ComponentDrawing, Scene};
use crawrad_note::note;

#[note("components-date-time-picker-class")]
pub const CLASS: &str = "DateTimePicker";

#[note("components-date-time-picker-drawing")]
pub struct Drawing;

impl ComponentDrawing for Drawing {
    fn class_name(&self) -> &'static str {
        CLASS
    }

    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, scene: &Scene) {
        draw_text_box(
            p,
            c,
            r,
            &self.shown_text(c),
            scene,
            self.carries_floating_label(),
        );
        let side = p.medida(14.0).min(r.size.y);
        let icon = Rect {
            pos: dvec2(
                r.pos.x + r.size.x - p.medida(2.0 + PICKER_ICON * 0.5) - side * 0.5,
                r.pos.y + (r.size.y - side) * 0.5,
            ),
            size: dvec2(side, side),
        };
        if self.kind(c) == DateTimeKind::Time {
            clock(p, icon);
        } else {
            calendar(p, icon);
        }
    }

    /// **No floating label here yet, and that is on purpose** (#184).
    ///
    /// This class draws through [`draw_text_box`], so it would get the label
    /// for free — but it has an `emit_dsl` of its own, with no label in it.
    /// Painting one here would make the canvas show what the application
    /// does not, which is the lie #582 forbids. The two sides are turned on
    /// together, in #184, or not at all.
    fn carries_floating_label(&self) -> bool {
        false
    }

    fn shown_text(&self, c: &MakepadCtl) -> String {
        let kind = self.kind(c);
        let date_time = match c.props.get("date_time") {
            Some(Value::Str(s)) if !s.is_empty() => s.as_str(),
            _ => kind.default_value(),
        };
        iso_to_shown(kind, date_time)
    }
}

impl Drawing {
    fn kind(&self, c: &MakepadCtl) -> DateTimeKind {
        match c.props.get("kind") {
            Some(Value::Enum(s)) | Some(Value::Str(s)) => DateTimeKind::parse_kind(s),
            _ => DateTimeKind::Date,
        }
    }
}

/// A part of `r`, in fractions of it.
fn part(r: Rect, x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect {
        pos: r.pos + dvec2(r.size.x * x, r.size.y * y),
        size: dvec2(r.size.x * w, r.size.y * h),
    }
}

/// `CrawradIconCalendar`: the page, its bound top edge, two rings and a day.
fn calendar(p: &mut Brush, r: Rect) {
    let page = part(r, 0.08, 0.18, 0.84, 0.74);
    p.rounded_box(page, [0.0; 4], MAKEPAD_TEXT, 3.0);
    for (x, y, w, h) in [
        (0.08, 0.18, 0.84, 0.22),
        (0.28, 0.06, 0.08, 0.16),
        (0.64, 0.06, 0.08, 0.16),
        (0.26, 0.56, 0.18, 0.16),
    ] {
        p.stroke(part(r, x, y, w, h), MAKEPAD_TEXT);
    }
}

/// `CrawradIconClock`: a ring and two hands, at three o'clock.
fn clock(p: &mut Brush, r: Rect) {
    let ring = part(r, 0.08, 0.08, 0.84, 0.84);
    p.rounded_box(ring, [0.0; 4], MAKEPAD_TEXT, ring.size.x * 0.5);
    let thin = p.medida(1.2);
    let middle = r.pos + r.size * 0.5;
    let hour = Rect {
        pos: middle,
        size: dvec2(r.size.x * 0.26, thin),
    };
    let minute = Rect {
        pos: middle - dvec2(0.0, r.size.y * 0.28),
        size: dvec2(thin, r.size.y * 0.28),
    };
    p.stroke(hour, MAKEPAD_TEXT);
    p.stroke(minute, MAKEPAD_TEXT);
}
