//! View widget for the New Project dialog's template options wizard.
//!
//! Draws the step list on the left and the active question, radio choices,
//! and "Why" explanation in the middle, emitting [`OptionsWizardAction`].

use makepad_widgets::*;

/// `(steps, step_line, question, choices, teaches)`.
pub type OptionsWizardParts = (
    Vec<(String, String, bool)>,
    String,
    String,
    Vec<(String, bool)>,
    String,
);

/// User interaction emitted by [`OptionsWizardView`].
#[derive(Clone, Debug, DefaultNone, PartialEq)]
pub enum OptionsWizardAction {
    None,
    Go(usize),
    Choose(usize),
}

live_design! {
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;
    use crate::form_check_view::*;

    WizardStepRow = <View> {
        width: Fill, height: Fit,
        flow: Overlay,
        show_bg: true,
        draw_bg: {
            color: #x1f2229
            instance picked: 0.0
            uniform picked_color: #x2d3a46
            fn pixel(self) -> vec4 {
                return mix(self.color, self.picked_color, self.picked);
            }
        }
        <View> {
            width: Fill, height: Fit,
            flow: Down, spacing: 2.0,
            padding: { left: 10.0, right: 10.0, top: 8.0, bottom: 8.0 },
            title = <CheckText> {
                width: Fill, height: Fit,
                draw_text: { color: #dfe1e5, text_style: <THEME_FONT_BOLD> { font_size: 9.5 } }
            }
            chosen = <CheckMuted> {
                width: Fill, height: Fit,
                draw_text: { wrap: Word, color: #x8d9093, text_style: <THEME_FONT_REGULAR> { font_size: 8.5 } }
            }
        }
        hit = <Button> {
            width: Fill, height: Fill, text: ""
            draw_bg: { color: #00000000, color_hover: #ffffff0a, color_down: #ffffff14, border_size: 0.0 }
        }
    }

    WizardChoiceRow = <View> {
        width: Fill, height: Fit,
        padding: { bottom: 6.0 },
        box_bg = <RoundedView> {
            width: Fill, height: Fit,
            flow: Overlay,
            draw_bg: {
                color: #x23262e
                border_radius: 4.0
                border_size: 1.0
                border_color: #x3a3f4b
            }
            <View> {
                width: Fill, height: Fit,
                flow: Right, align: { y: 0.5 }, spacing: 10.0,
                padding: { left: 12.0, right: 12.0, top: 11.0, bottom: 11.0 },
                radio = <RoundedView> {
                    width: 14.0, height: 14.0,
                    draw_bg: {
                        color: #00000000
                        border_radius: 3.5
                        border_size: 1.5
                        border_color: #x8d9093
                    }
                }
                label = <CheckText> {
                    width: Fill, height: Fit,
                    draw_text: { wrap: Word, color: #dfe1e5, text_style: <THEME_FONT_REGULAR> { font_size: 9.5 } }
                }
            }
            hit = <Button> {
                width: Fill, height: Fill, text: ""
                draw_bg: { color: #00000000, color_hover: #ffffff0a, color_down: #ffffff14, border_size: 0.0 }
            }
        }
    }

    pub OptionsWizardView = {{OptionsWizardView}} {
        width: Fill, height: Fill,
        flow: Right, spacing: 14.0,
        steps_panel = <View> {
            width: 210.0, height: Fill,
            flow: Down,
            show_bg: true,
            draw_bg: { color: #x1f2229 }
            steps = <PortalList> {
                width: Fill, height: Fill,
                scroll_bar: <ScrollBar> {}
                WizardStepRow = <WizardStepRow> {}
            }
        }
        main_panel = <View> {
            width: Fill, height: Fill,
            flow: Down, spacing: 10.0,
            padding: { left: 4.0, right: 4.0, top: 4.0, bottom: 4.0 },
            step_line = <CheckMuted> {
                width: Fill, height: Fit,
                draw_text: { color: #x8d9093, text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } }
            }
            question = <CheckText> {
                width: Fill, height: Fit,
                draw_text: { wrap: Word, color: #dfe1e5, text_style: <THEME_FONT_BOLD> { font_size: 14.0 } }
            }
            // At most six choices: fixed rows, sized to their content, so Why follows them.
            choices = <View> {
                width: Fill, height: Fit, flow: Down,
                choice_0 = <WizardChoiceRow> {}
                choice_1 = <WizardChoiceRow> {}
                choice_2 = <WizardChoiceRow> {}
                choice_3 = <WizardChoiceRow> {}
                choice_4 = <WizardChoiceRow> {}
                choice_5 = <WizardChoiceRow> {}
            }
            why_box = <RoundedView> {
                width: Fill, height: Fit,
                flow: Down, spacing: 4.0,
                padding: { left: 12.0, right: 12.0, top: 10.0, bottom: 10.0 },
                draw_bg: {
                    color: #x1b2b33
                    border_radius: 4.0
                    border_size: 1.0
                    border_color: #x2a4a59
                }
                <CheckText> {
                    width: Fit, height: Fit,
                    draw_text: { color: #x4fc3f7, text_style: <THEME_FONT_BOLD> { font_size: 9.0 } }
                    text: "Why"
                }
                teaches = <CheckText> {
                    width: Fill, height: Fit,
                    draw_text: { wrap: Word, color: #dfe1e5, text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } }
                }
            }
        }
    }
}

const CHOICE_ROWS: usize = 6;
const ACCENT: Vec4 = vec4(0.310, 0.765, 0.969, 1.0);
const MUTED: Vec4 = vec4(0.553, 0.565, 0.576, 1.0);

/// The path of choice row `i` inside the view.
fn choice_row(i: usize) -> [LiveId; 3] {
    [
        live_id!(main_panel),
        live_id!(choices),
        LiveId::from_str(&format!("choice_{i}")),
    ]
}

#[derive(Live, LiveHook, Widget)]
pub struct OptionsWizardView {
    #[deref]
    view: View,
    #[rust]
    steps: Vec<(String, String, bool)>,
    #[rust]
    choices: Vec<(String, bool)>,
}

impl Widget for OptionsWizardView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        let act = self.action(&actions);
        if act != OptionsWizardAction::None {
            cx.widget_action(self.widget_uid(), &scope.path, act);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let steps_list = self.view.portal_list(id!(steps));
        while let Some(step) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = steps_list.borrow_mut_if_eq(&step) {
                list.set_item_range(cx, 0, self.steps.len());
                while let Some(i) = list.next_visible_item(cx) {
                    let Some((title, chosen, is_current)) = self.steps.get(i) else {
                        continue;
                    };
                    let item = list.item(cx, i, live_id!(WizardStepRow));
                    let picked = f64::from(u8::from(*is_current));
                    item.apply_over(cx, live! { draw_bg: { picked: (picked) } });
                    item.label(id!(title)).set_text(cx, title);
                    let chosen_lbl = item.label(id!(chosen));
                    chosen_lbl.set_text(cx, chosen);
                    let chosen_color = if *is_current { ACCENT } else { MUTED };
                    chosen_lbl.apply_over(cx, live! { draw_text: { color: (chosen_color) } });
                    item.draw_all(cx, scope);
                }
            }
        }
        DrawStep::done()
    }
}

impl OptionsWizardView {
    /// Updates the wizard view from `(steps, step_line, question, choices, teaches)`.
    pub fn set_view(
        &mut self,
        cx: &mut Cx,
        (steps, step_line, question, choices, teaches): OptionsWizardParts,
    ) {
        self.steps = steps;
        self.choices = choices;
        self.view
            .label(id!(main_panel.step_line))
            .set_text(cx, &step_line);
        self.view
            .label(id!(main_panel.question))
            .set_text(cx, &question);
        self.view
            .label(id!(main_panel.why_box.teaches))
            .set_text(cx, &teaches);
        self.view.portal_list(id!(steps_panel.steps)).redraw(cx);
        for i in 0..CHOICE_ROWS {
            let row = self.view.view(&choice_row(i));
            let Some((label, is_chosen)) = self.choices.get(i) else {
                row.set_visible(cx, false);
                continue;
            };
            row.set_visible(cx, true);
            let (border, fill, ring) = if *is_chosen {
                (ACCENT, ACCENT, ACCENT)
            } else {
                (
                    vec4(0.227, 0.247, 0.294, 1.0),
                    vec4(0.0, 0.0, 0.0, 0.0),
                    MUTED,
                )
            };
            row.view(id!(box_bg))
                .apply_over(cx, live! { draw_bg: { border_color: (border) } });
            row.view(id!(box_bg.radio)).apply_over(
                cx,
                live! { draw_bg: { color: (fill), border_color: (ring) } },
            );
            row.label(id!(box_bg.label)).set_text(cx, label);
        }
        self.redraw(cx);
    }

    /// Reads the user action emitted this frame, if any.
    pub fn action(&mut self, actions: &Actions) -> OptionsWizardAction {
        for (i, item) in self
            .view
            .portal_list(id!(steps_panel.steps))
            .items_with_actions(actions)
        {
            if item.button(id!(hit)).clicked(actions) {
                return OptionsWizardAction::Go(i);
            }
        }
        for i in 0..CHOICE_ROWS {
            if self
                .view
                .view(&choice_row(i))
                .button(id!(box_bg.hit))
                .clicked(actions)
            {
                return OptionsWizardAction::Choose(i);
            }
        }
        OptionsWizardAction::None
    }
}

impl OptionsWizardViewRef {
    /// Updates the wizard view from plain parts.
    pub fn set_view(&self, cx: &mut Cx, parts: OptionsWizardParts) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_view(cx, parts);
        }
    }

    /// Reads the user action emitted this frame, if any.
    pub fn action(&self, actions: &Actions) -> OptionsWizardAction {
        let own = actions
            .find_widget_action(self.widget_uid())
            .cast::<OptionsWizardAction>();
        if own != OptionsWizardAction::None {
            return own;
        }
        self.borrow_mut()
            .map_or(OptionsWizardAction::None, |mut inner| inner.action(actions))
    }
}
