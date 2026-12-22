use makepad_widgets::*;

live_design! {
    link widgets;
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;

    // An editable TextInput that asks for the I-beam cursor while hovered or
    // pressed. Makepad's `TextInput` plays `hover.on` / `hover.down` on pointer
    // entry/press (`makepad-widgets-1.0.0/src/text_input.rs:1389`, `:1494`), and
    // `Animator::animate_to` applies any `cursor:` on the target state
    // (`makepad-platform-1.0.0/src/animator.rs:1053-1056`). `hover.off` leaves
    // the cursor untouched so moving directly from one field to an adjacent
    // field or onto the column splitter does not clobber the incoming cursor.
    pub CrawradEditableTextInput = <TextInput> {
        animator: {
            hover = {
                on = { cursor: Text }
                down = { cursor: Text }
            }
        }
    }

    // A button that draws no border in any state; its users give it their own colours.
    pub CrawradBorderlessButton = <Button> {
        draw_bg: {
            border_color_1: #0000, border_color_2: #0000,
            border_color_1_hover: #0000, border_color_2_hover: #0000,
            border_color_1_down: #0000, border_color_2_down: #0000,
            border_color_1_focus: #0000, border_color_2_focus: #0000,
        }
    }

    // A band whose TOP corners are rounded like the code editor's tab bar; the
    // bottom ones stay square so it sits on whatever comes below.
    pub CrawradTopRounded = <View> {
        show_bg: true,
        draw_bg: {
            uniform radius: 5.0
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                sdf.box(0.0, 0.0, self.rect_size.x, self.rect_size.y + self.radius * 2.0, self.radius);
                sdf.fill(self.color);
                return sdf.result;
            }
        }
    }

    // A generated window's caption buttons, drawn like the IDE's (#404):
    // see `caption.rs`.
    pub CrawradCaptionMax = <DesktopButton> {
        draw_bg: {
            button_type: WindowsMax,
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                sdf.rect(0.0, 0.0, self.rect_size.x, self.rect_size.y);
                sdf.fill(mix(#0000, #ffffff1f, max(self.hover, self.down)));
                let c = self.rect_size * 0.5;
                let mark = mix(self.color, self.color_hover, self.hover);
                match self.button_type {
                    DesktopButtonType::WindowsMaxToggled => {
                        // Front square, then the back one's visible corner.
                        sdf.rect(c.x - 5.5, c.y - 2.5, 8.0, 8.0);
                        sdf.stroke(mark, 1.0);
                        sdf.move_to(c.x - 2.5, c.y - 2.5);
                        sdf.line_to(c.x - 2.5, c.y - 5.5);
                        sdf.line_to(c.x + 5.5, c.y - 5.5);
                        sdf.line_to(c.x + 5.5, c.y + 2.5);
                        sdf.line_to(c.x + 2.5, c.y + 2.5);
                        sdf.stroke(mark, 1.0);
                        return sdf.result;
                    }
                    DesktopButtonType::WindowsMax => {
                        sdf.rect(c.x - 4.5, c.y - 4.5, 9.0, 9.0);
                        sdf.stroke(mark, 1.0);
                        return sdf.result;
                    }
                }
                return sdf.result;
            }
        }
    }

    pub CrawradCaptionClose = <DesktopButton> {
        draw_bg: {
            button_type: WindowsClose,
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let on = max(self.hover, self.down);
                sdf.rect(0.0, 0.0, self.rect_size.x, self.rect_size.y);
                sdf.fill(mix(#0000, #c42b1c, on));
                let c = self.rect_size * 0.5;
                sdf.move_to(c.x - 4.5, c.y - 4.5);
                sdf.line_to(c.x + 4.5, c.y + 4.5);
                sdf.move_to(c.x + 4.5, c.y - 4.5);
                sdf.line_to(c.x - 4.5, c.y + 4.5);
                sdf.stroke(mix(self.color, #fff, on), 1.0);
                return sdf.result;
            }
        }
    }
}
