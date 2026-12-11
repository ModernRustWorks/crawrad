//! **The tabs of an area** (#200).
//!
//! The area under the editor holds several resources -- Problems, the
//! terminal, test output -- and the owner wants it as VS Code has it:
//! *"Area é o que deve ser aberto com o 'X', e dentro da area abas para
//! cada recurso"*. So these tabs have NO close button: a tab only chooses
//! which resource the area shows, and the area's own X closes the area.
//!
//! The dock's own tab bar is hidden in this IDE, so the area draws this
//! strip in its header. A strip of slots, shown as many as there are tabs:
//! an area holds a handful of resources, never a hundred.

use makepad_widgets::*;

live_design! {
    use link::widgets::*;
    use link::theme::*;
    use link::shaders::*;

    // Rounded paper, so the strip and the chosen tab read as VS Code's do.
    GroupPaper = <View> {
        show_bg: true,
        draw_bg: {
            color: #0000
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                sdf.box(0.0, 0.0, self.rect_size.x, self.rect_size.y, 4.0);
                sdf.fill(self.color);
                return sdf.result;
            }
        }
    }

    pub GroupTab = <GroupPaper> {
        width: Fit, height: Fit, flow: Right, align: { y: 0.5 }, visible: false
        // the thin line between two tabs, gone beside the chosen one
        gt_sep = <View> {
            width: 1.0, height: 14.0, show_bg: true, draw_bg: { color: #424244 }
        }
        gt_btn = <Button> {
            height: 24.0,
            padding: { left: 10.0, right: 10.0 }
            draw_bg: {
                color_dither: 0.0
                border_size: 0.0
                color: #0000, color_hover: #0000, color_down: #0000, color_focus: #0000
            }
            draw_text: {
                color: #8b8b8b, color_hover: #e8e8e8, color_down: #e8e8e8, color_focus: #8b8b8b
                text_style: <THEME_FONT_BOLD> { font_size: 9.0 }
            }
        }
    }

    // The strip: a band a shade lighter than the panel, the chosen tab in the
    // panel's own colour on it -- it comes forward, as VS Code draws it.
    pub GroupTabs = {{GroupTabs}} {
        width: Fit, height: Fit, flow: Right, align: { y: 0.5 },
        padding: 2.0,
        show_bg: true,
        draw_bg: {
            color: #202224
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                sdf.box(0.0, 0.0, self.rect_size.x, self.rect_size.y, 5.0);
                sdf.fill(self.color);
                return sdf.result;
            }
        }
        gt_0 = <GroupTab> {}
        gt_1 = <GroupTab> {}
        gt_2 = <GroupTab> {}
        gt_3 = <GroupTab> {}
        gt_4 = <GroupTab> {}
        gt_5 = <GroupTab> {}
    }
}

/// The strip's slots, in order.
const SLOTS: [LiveId; 6] = [
    live_id!(gt_0),
    live_id!(gt_1),
    live_id!(gt_2),
    live_id!(gt_3),
    live_id!(gt_4),
    live_id!(gt_5),
];

#[derive(Live, LiveHook, Widget)]
pub struct GroupTabs {
    #[deref]
    view: View,
}

impl Widget for GroupTabs {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl GroupTabs {
    /// Shows one tab per label, the `selected` one marked; the rest of the
    /// slots hide. Labels past the last slot are not drawn.
    pub fn set_tabs(&mut self, cx: &mut Cx, labels: &[&str], selected: usize) {
        for (i, slot) in SLOTS.iter().enumerate() {
            let tab = self.view.view(&[*slot]);
            tab.set_visible(cx, i < labels.len());
            let Some(label) = labels.get(i) else {
                continue;
            };
            let on = i == selected;
            let ink = if on {
                vec4(0.91, 0.91, 0.91, 1.0)
            } else {
                vec4(0.55, 0.55, 0.55, 1.0)
            };
            let paper = if on {
                vec4(0.086, 0.094, 0.098, 1.0)
            } else {
                vec4(0.0, 0.0, 0.0, 0.0)
            };
            let button = tab.button(id!(gt_btn));
            button.set_text(cx, label);
            button.apply_over(
                cx,
                live! { draw_text: { color: (ink), color_focus: (ink) } },
            );
            tab.apply_over(cx, live! { draw_bg: { color: (paper) } });
            // a separator only between two tabs neither of which is chosen
            let sep = i > 0 && !on && i - 1 != selected;
            tab.view(id!(gt_sep)).set_visible(cx, sep);
        }
        self.view.redraw(cx);
    }

    /// The tab pressed in `actions`, by its place in the strip.
    pub fn clicked(&self, actions: &Actions) -> Option<usize> {
        SLOTS.iter().position(|slot| {
            self.view
                .view(&[*slot])
                .button(id!(gt_btn))
                .clicked(actions)
        })
    }
}

impl GroupTabsRef {
    pub fn set_tabs(&self, cx: &mut Cx, labels: &[&str], selected: usize) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_tabs(cx, labels, selected);
        }
    }

    pub fn clicked(&self, actions: &Actions) -> Option<usize> {
        self.borrow().and_then(|inner| inner.clicked(actions))
    }
}
