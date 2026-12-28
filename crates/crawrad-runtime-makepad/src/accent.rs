//! Check box, radio button and slider that show their value in a colour of
//! the form's own, and what fades a control that is off.

use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::shaders::*;

    // Over a control that is off: what is painted behind it, half there, so that the
    // control fades and what is around it stays as it is. The cursor stops the clicks.
    pub CrawradDimLayer = <View> {
        visible: false
        cursor: Arrow
        show_bg: true
        draw_bg: {
            fn pixel(self) -> vec4 {
                return vec4(self.color.xyz * 0.55, 0.55);
            }
        }
    }

    // Nothing chosen yet: a dark box with a light border. Chosen: the accent,
    // with a mark that is dark over a light colour and light over a dark one.
    pub CrawradAccentCheckBox = <CheckBox> {
        draw_bg: {
            uniform accent: #89B4FA
            uniform empty_face: #3B3B3B
            uniform empty_line: #858585

            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let side = self.size;
                let top = floor((self.rect_size.y - side) * 0.5);
                let light = dot(self.accent.xyz, vec3(0.299, 0.587, 0.114));
                let mark = mix(#FFFFFF, #1A1405, step(0.55, light));
                let line = mix(self.empty_line, self.accent, self.active);
                let face = mix(self.empty_face, self.accent, self.active);
                let lit = 0.12 * self.hover * (1.0 - self.disabled);
                sdf.box(0.5, top + 0.5, side - 1.0, side - 1.0, 1.25);
                sdf.fill_keep(mix(face, #FFFFFF, lit));
                sdf.stroke(mix(line, #FFFFFF, max(lit, 0.5 * self.focus)), 1.0);
                sdf.move_to(side * 0.22, top + side * 0.53);
                sdf.line_to(side * 0.41, top + side * 0.72);
                sdf.line_to(side * 0.78, top + side * 0.28);
                sdf.stroke(mix(vec4(0.0, 0.0, 0.0, 0.0), mark, self.active), side * 0.1);
                return sdf.result * mix(1.0, 0.4, self.disabled);
            }
        }
    }

    pub CrawradAccentRadioButton = <RadioButton> {
        draw_bg: {
            uniform accent: #89B4FA
            uniform empty_face: #3B3B3B
            uniform empty_line: #858585

            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let half = self.size * 0.5;
                let middle = floor((self.rect_size.y - self.size) * 0.5) + half;
                let line = mix(self.empty_line, self.accent, self.active);
                let lit = 0.12 * self.hover * (1.0 - self.disabled);
                sdf.circle(half, middle, half - 0.75);
                sdf.fill_keep(mix(self.empty_face, #FFFFFF, lit));
                sdf.stroke(mix(line, #FFFFFF, max(lit, 0.5 * self.focus)), 1.0);
                sdf.circle(half, middle, half * 0.55);
                sdf.fill(mix(vec4(0.0, 0.0, 0.0, 0.0), self.accent, self.active));
                return sdf.result * mix(1.0, 0.4, self.disabled);
            }
        }
    }

    // A groove along the middle, filled up to a round knob. The knob stays
    // whole at both ends.
    pub CrawradKnobSlider = <SliderMinimal> {
        draw_bg: {
            uniform accent: #89B4FA
            uniform empty_face: #3B3B3B
            uniform empty_line: #858585
            uniform upright: 0.0
            uniform knob: 16.0
            uniform groove: 8.0

            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let size = self.rect_size;
                let long = mix(size.x, size.y, self.upright);
                let wide = mix(size.y, size.x, self.upright);
                let at = self.knob * 0.5 + self.slide_pos * (long - self.knob);
                let middle = wide * 0.5;
                let side = middle - self.groove * 0.5;
                let alive = 1.0 - self.disabled;
                let accent = mix(self.accent, #FFFFFF, 0.12 * self.hover * alive);
                let round = self.groove * 0.25 - 0.25;
                if self.upright > 0.5 {
                    sdf.box(side + 0.5, 0.5, self.groove - 1.0, long - 1.0, round);
                    sdf.fill_keep(self.empty_face);
                    sdf.stroke(self.empty_line, 1.0);
                    sdf.box(side, long - at, self.groove, at, round);
                    sdf.fill(accent);
                    sdf.circle(middle, long - at, self.knob * 0.5 - 0.5);
                } else {
                    sdf.box(0.5, side + 0.5, long - 1.0, self.groove - 1.0, round);
                    sdf.fill_keep(self.empty_face);
                    sdf.stroke(self.empty_line, 1.0);
                    sdf.box(0.0, side, at, self.groove, round);
                    sdf.fill(accent);
                    sdf.circle(at, middle, self.knob * 0.5 - 0.5);
                }
                sdf.fill_keep(accent);
                sdf.stroke(mix(accent, #FFFFFF, 0.6 * self.focus * alive), 1.0);
                return sdf.result * mix(1.0, 0.4, self.disabled);
            }
        }
    }
}

#[cfg(test)]
#[path = "test/accent/test.rs"]
mod tests;
