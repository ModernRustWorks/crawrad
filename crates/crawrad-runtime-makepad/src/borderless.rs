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
}
