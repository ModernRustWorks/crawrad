//! **A drop-down whose arrow is seen over an opaque background.**
//!
//! Makepad's own draws the arrow first and the box after it: with a background that
//! hides what is behind, the arrow is gone and the field reads as a text box.

use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use makepad_draw::shader::std::*;

    pub CrawradDropDown = <DropDown> {
        draw_bg: {
            fn state(self, rest: vec4, focus: vec4, hover: vec4, down: vec4, off: vec4) -> vec4 {
                let live = mix(mix(rest, focus, self.focus), mix(hover, down, self.down), self.hover);
                return mix(live, off, self.disabled);
            }

            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let b = self.border_size;
                sdf.box(b, b, self.rect_size.x - b * 2.0, self.rect_size.y - b * 2.0, max(1.0, self.border_radius));
                sdf.fill_keep(self.state(self.color, self.color_focus, self.color_hover, self.color_down, self.color_disabled));
                sdf.stroke(self.state(self.border_color_1, self.border_color_1_focus, self.border_color_1_hover, self.border_color_1_down, self.border_color_1_disabled), b);

                let c = vec2(self.rect_size.x - 11.0, self.rect_size.y * 0.5 - 0.5);
                sdf.move_to(c.x - 3.5, c.y - 1.5);
                sdf.line_to(c.x, c.y + 2.0);
                sdf.line_to(c.x + 3.5, c.y - 1.5);
                sdf.stroke(self.state(self.arrow_color, self.arrow_color_focus, self.arrow_color_hover, self.arrow_color_down, self.arrow_color_disabled), 1.2);
                return sdf.result;
            }
        }
    }
}
