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

    // A splitter with a three-dot grip in its middle; the whole bar lights up
    // while the pointer is over it or dragging. Its users give it their colours.
    pub CrawradGripSplitter = <Splitter> {
        draw_bg: {
            uniform dot_color: #888
            uniform dot_color_active: #aaa

            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                sdf.clear(self.color);

                let mid_x = self.rect_size.x * 0.5;
                let mid_y = self.rect_size.y * 0.5;
                let active = max(self.hover, self.drag);
                let dt_color = mix(self.dot_color, self.dot_color_active, active);

                // Three discreet dots in the middle of the splitter (modern-editor resize grip)
                if self.is_vertical > 0.5 {
                    // Vertical splitter between columns (is_vertical = 1.0 in Makepad): 3 dots aligned vertically
                    sdf.circle(mid_x, mid_y - 8.0, 1.8);
                    sdf.circle(mid_x, mid_y, 1.8);
                    sdf.circle(mid_x, mid_y + 8.0, 1.8);
                } else {
                    // Horizontal splitter between rows (is_vertical = 0.0 in Makepad): 3 dots aligned horizontally
                    sdf.circle(mid_x - 8.0, mid_y, 1.8);
                    sdf.circle(mid_x, mid_y, 1.8);
                    sdf.circle(mid_x + 8.0, mid_y, 1.8);
                }
                sdf.fill(dt_color);

                // Rust orange visual highlight on mouse hover or drag (entire continuous bar)
                if self.drag > 0.0 {
                    if self.is_vertical > 0.5 {
                        sdf.rect(mid_x - 1.0, 0.0, 2.0, self.rect_size.y);
                    } else {
                        sdf.rect(0.0, mid_y - 1.0, self.rect_size.x, 2.0);
                    }
                    sdf.fill(self.color_drag);
                } else if self.hover > 0.0 {
                    if self.is_vertical > 0.5 {
                        sdf.rect(mid_x - 1.0, 0.0, 2.0, self.rect_size.y);
                    } else {
                        sdf.rect(0.0, mid_y - 1.0, self.rect_size.x, 2.0);
                    }
                    sdf.fill(self.color_hover);
                }

                return sdf.result;
            }
        }
    }

    // The fill of a list's box: `edge_color` outlines it on a form (#420);
    // inside the IDE's own dialogs it stays clear.
    pub CrawradEdgedFill = {{DrawColor}} {
        instance edge_color: #0000
        fn pixel(self) -> vec4 {
            let at = self.pos * self.rect_size;
            let far = self.rect_size - at;
            let near = min(min(at.x, at.y), min(far.x, far.y));
            let ink = mix(self.color, self.edge_color, step(near, 1.0) * self.edge_color.w);
            return vec4(ink.xyz * ink.w, ink.w);
        }
    }

    // The face of a form's button: a fill and a thin outline, solid up to the edge.
    // Makepad's own draws its box inside the control and fades it inward, so a button
    // with a colour of its own had two rows of a darker shade all around it.
    pub CrawradButton = <Button> {
        draw_bg: {
            fn of_state(self, rest: vec4, focus: vec4, hover: vec4, down: vec4, off: vec4) -> vec4 {
                let lit = mix(mix(rest, focus, self.focus), hover, self.hover);
                return mix(mix(lit, down, self.down), off, self.disabled);
            }
            fn pixel(self) -> vec4 {
                let at = self.pos * self.rect_size;
                // The theme's radius is the one `Sdf2d::box` doubles
                let fill = self.of_state(
                    self.color, self.color_focus, self.color_hover, self.color_down, self.color_disabled
                );
                let edge = self.of_state(
                    self.border_color_1, self.border_color_1_focus, self.border_color_1_hover,
                    self.border_color_1_down, self.border_color_1_disabled
                );
                return CrawradCorners::boxed(at, self.rect_size, self.border_radius * 2.0, 1.0, fill, edge);
            }
        }
    }

    // The box of a form's text field, its outline as firm as the one of a ComboBox and
    // of a list. Makepad's own fades the line over two pixels, and side by side with
    // them it came out a third as strong, in the very same colour.
    pub CrawradTextField = <TextInput> {
        draw_bg: {
            fn of_state(self, rest: vec4, empty: vec4, focus: vec4, hover: vec4, down: vec4, off: vec4) -> vec4 {
                let lit = mix(mix(rest, empty, self.empty), focus, self.focus);
                return mix(mix(lit, mix(hover, down, self.down), self.hover), off, self.disabled);
            }
            fn pixel(self) -> vec4 {
                let at = self.pos * self.rect_size;
                let fill = self.of_state(
                    self.color, self.color_empty, self.color_focus,
                    self.color_hover, self.color_down, self.color_disabled
                );
                let edge = self.of_state(
                    self.border_color_1, self.border_color_1_empty, self.border_color_1_focus,
                    self.border_color_1_hover, self.border_color_1_down, self.border_color_1_disabled
                );
                return CrawradCorners::boxed(at, self.rect_size, self.border_radius * 2.0, step(0.01, self.border_size), fill, edge);
            }
        }
    }

    // The box of a Memo that scrolls, with the same outline.
    pub CrawradFieldView = <RoundedView> {
        draw_bg: {
            fn pixel(self) -> vec4 {
                let at = self.pos * self.rect_size;
                return CrawradCorners::boxed(at, self.rect_size, self.border_radius * 2.0, 1.0, self.color, self.border_color);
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

    // A title bar's button: the background answers the pointer, and `mark` picks
    // the drawing over it: 1 minimize, 2 maximize, 3 restore, 4 close.
    pub CrawradTitleButton = <Button> {
        margin: 0., padding: 0.,
        text: "",
        draw_bg: {
            uniform mark: 1.0
            uniform color_mark: #ccc
            uniform color_mark_hover: #fff
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let back = mix(self.color, self.color_hover, max(self.hover, self.down));
                let ink = mix(self.color_mark, self.color_mark_hover, self.hover);
                sdf.rect(0.0, 0.0, self.rect_size.x, self.rect_size.y);
                sdf.fill(back);
                let c = self.rect_size * 0.5;
                if self.mark < 1.5 {
                    sdf.move_to(c.x - 5.0, c.y);
                    sdf.line_to(c.x + 5.0, c.y);
                } else if self.mark < 2.5 {
                    sdf.rect(c.x - 4.5, c.y - 4.5, 9.0, 9.0);
                } else if self.mark < 3.5 {
                    // the back square, then the front one covering its corner
                    sdf.rect(c.x - 2.5, c.y - 5.5, 8.0, 8.0);
                    sdf.stroke(ink, 1.0);
                    sdf.rect(c.x - 5.5, c.y - 2.5, 8.0, 8.0);
                    sdf.fill_keep(back);
                } else {
                    sdf.move_to(c.x - 4.5, c.y - 4.5);
                    sdf.line_to(c.x + 4.5, c.y + 4.5);
                    sdf.move_to(c.x + 4.5, c.y - 4.5);
                    sdf.line_to(c.x - 4.5, c.y + 4.5);
                }
                sdf.stroke(ink, 1.0);
                return sdf.result;
            }
        }
    }

    // A microphone that turns to `color_recording` while it listens.
    pub CrawradMicrophoneButton = <Button> {
        width: 24.0, height: 26.0,
        padding: 0.,
        align: { x: 0.5, y: 0.5 }
        draw_bg: {
            instance recording: 0.0
            uniform color_recording: #f00

            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let ic = mix(
                    mix(self.color, self.color_hover, self.hover),
                    self.color_recording,
                    self.recording
                );
                let mid_x = self.rect_size.x * 0.5;
                let mid_y = self.rect_size.y * 0.5;

                // 1. Central microphone capsule
                sdf.box(mid_x - 3.0, mid_y - 7.0, 6.0, 10.0, 3.0);
                sdf.fill(ic);

                // 2. U-cradle
                sdf.move_to(mid_x - 5.5, mid_y - 2.5);
                sdf.line_to(mid_x - 5.5, mid_y + 0.5);
                sdf.line_to(mid_x - 3.0, mid_y + 4.5);
                sdf.line_to(mid_x + 3.0, mid_y + 4.5);
                sdf.line_to(mid_x + 5.5, mid_y + 0.5);
                sdf.line_to(mid_x + 5.5, mid_y - 2.5);
                sdf.stroke(ic, 1.3);

                // 3. Vertical stem
                sdf.move_to(mid_x, mid_y + 4.5);
                sdf.line_to(mid_x, mid_y + 8.5);
                sdf.stroke(ic, 1.3);

                // 4. Horizontal base
                sdf.move_to(mid_x - 3.5, mid_y + 8.5);
                sdf.line_to(mid_x + 3.5, mid_y + 8.5);
                sdf.stroke(ic, 1.3);

                return sdf.result;
            }
        }
    }

    // A round button; `disabled` paints it with `color_disabled`.
    pub CrawradRoundButton = <Button> {
        draw_bg: {
            instance disabled: 0.0
            uniform color_disabled: #555
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let base = mix(
                    mix(self.color, self.color_hover, self.hover),
                    self.color_down,
                    self.down
                );
                let c = mix(base, self.color_disabled, self.disabled);
                let r = min(self.rect_size.x, self.rect_size.y) * 0.5;
                sdf.circle(self.rect_size.x * 0.5, self.rect_size.y * 0.5, r - 0.5);
                sdf.fill(c);
                return sdf.result;
            }
        }
    }

    // A side bar's button: a frame under the pointer or while `active`, and a
    // `color_bar` mark at its left edge when active.
    pub CrawradEdgeMarkButton = <Button> {
        draw_bg: {
            instance active: 0.0
            uniform color_bar: #888
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                // **The selected one keeps the frame the mouse draws.**
                // The frame used to appear under the cursor and vanish on
                // the click that selected it, so nothing on the rail said
                // where you were: the owner had to open a panel to find
                // out which one was open.
                let lit = max(max(self.hover, self.down), self.active);
                let r = self.border_radius;
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, r);
                sdf.fill(mix(self.color, self.color_hover, lit));

                // Active tab indicator bar on the left (modern-editor style):
                if self.active > 0.5 {
                    sdf.box(0.5, 6.0, 2.5, self.rect_size.y - 12.0, 1.0);
                    sdf.fill(self.color_bar);
                }
                return sdf.result;
            }
        }
    }
}
