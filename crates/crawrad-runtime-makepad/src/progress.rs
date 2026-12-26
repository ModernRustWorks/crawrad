//! **A ProgressBar shows its Position**.
//!
//! Makepad 1.0.0 has no progress widget, and the generated DSL drew the inner
//! `bar` with `width: Fill`: the bar was always full, whatever the form said.
//! The `bar` still covers the control, and [`CrawradProgressFill`] paints the part
//! of it the position stands for, from the left, or from the bottom for a vertical
//! one: a control stretched by its Anchors is filled by its size now, not by the
//! size it was designed with.

use crawrad_note::note;
use makepad_widgets::*;

live_design! {
    link widgets;
    use link::shaders::*;

    pub CrawradProgressFill = {{DrawColor}} {
        // How much of it is full, from 0 to 1
        instance part: 0.0
        // 1 fills from the bottom up
        instance upright: 0.0
        fn pixel(self) -> vec4 {
            let along = mix(self.pos.x, 1.0 - self.pos.y, self.upright);
            return vec4(self.color.xyz * self.color.w, self.color.w) * step(along, self.part);
        }
    }
}

#[note("progress-fraction")]
pub fn fraction(position: i64, min: i64, max: i64) -> f64 {
    if max <= min {
        return 0.0;
    }
    ((position - min) as f64 / (max - min) as f64).clamp(0.0, 1.0)
}

#[note("progress-apply")]
pub fn apply(cx: &mut Cx, ui: &WidgetRef, path: &[LiveId], fraction: f64, vertical: bool) {
    let upright = f64::from(u8::from(vertical));
    ui.widget(path).widget(id!(bar)).apply_over(
        cx,
        live! { draw_bg: { part: (fraction), upright: (upright) } },
    );
}

#[cfg(test)]
#[path = "test/progress/test.rs"]
mod tests;
