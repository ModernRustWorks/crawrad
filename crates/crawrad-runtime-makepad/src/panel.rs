//! **The surface of a `Panel`**: a fill, an outline of any width and colour,
//! and rounded corners, all read at run time.
//!
//! Makepad's `RoundedView` never draws a square corner (its radius is at least
//! 1), so two panels side by side would show a notch where they meet. Here a
//! radius of 0 is a plain rectangle, solid up to its edge (see `corners`).

use crawrad_note::note;
use makepad_widgets::*;

live_design! {
    link widgets;
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;

    pub CrawradFormPanel = <View> {
        show_bg: true,
        draw_bg: {
            instance edge_width: 0.0
            instance border_radius: 0.0
            instance border_color: (CRAWRAD_COLOR_CHROME_BORDER)
            fn pixel(self) -> vec4 {
                let at = self.pos * self.rect_size;
                let edge = self.edge_width;
                let shape = CrawradCorners::cover(at, self.rect_size, self.border_radius);
                let fill = Pal::premul(self.color);
                if edge < 0.01 {
                    return fill * shape;
                }
                let inside = CrawradCorners::cover(
                    at - vec2(edge, edge),
                    self.rect_size - vec2(edge, edge) * 2.0,
                    max(self.border_radius - edge, 0.0)
                );
                return mix(Pal::premul(self.border_color), fill, inside) * shape;
            }
        }
        // empty until a form is shown in the panel; below the panel's controls
        crawrad_page = <CrawradPage> {}
    }
}

#[note("panel-set-border")]
pub fn set_border(cx: &mut Cx, panel: &WidgetRef, width: i64, radius: i64, color: [f32; 4]) {
    let (width, radius) = (width.max(0) as f64, radius.max(0) as f64);
    panel.apply_over(
        cx,
        live! { draw_bg: { edge_width: (width), border_radius: (radius) } },
    );
    if color[3] > 0.0 {
        let c = vec4(color[0], color[1], color[2], color[3]);
        panel.apply_over(cx, live! { draw_bg: { border_color: (c) } });
    }
}
