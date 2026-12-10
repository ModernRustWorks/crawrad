//! **Who the chat is talking to** -- the one list with the one mark.
//!
//! It lives here, beside the About box, for the same two reasons: it is a
//! widget rather than shell plumbing, and the shell's line ratchet is paid
//! by keeping widgets out of it (ADR 0043).
//!
//! The rule it carries is the whole point. A list with one mark cannot show
//! three agents in use at once, which is what the IDE showed before (#252).

use makepad_widgets::*;

live_design! {
    use link::widgets::*;
    use link::theme::*;

    // One agent. The mark is DRAWN, never a glyph, and only the chosen
    // row shows it.
    AgentChoiceRow = <View> {
        visible: false,
        width: Fill, height: 26.0,
        flow: Right, align: { y: 0.5 }, spacing: 6.0,
        padding: { left: 6.0 },
        who_mark = <RoundedView> {
            visible: false,
            width: 8.0, height: 8.0,
            draw_bg: { color: #de5a2b, border_radius: 4.0 }
        }
        who_btn = <Button> {
            width: Fill, height: 24.0,
            draw_text: { text_style: { font_size: 9.5 } }
            text: ""
        }
    }

    pub AgentChoiceView = {{AgentChoiceView}} {
        width: Fill, height: Fit, flow: Down, spacing: 2.0,

        <View> {
            width: Fill, height: 1.0, show_bg: true,
            margin: { top: 4.0, bottom: 4.0 },
            draw_bg: { color: #2b2b2d }
        }
        <Label> {
            margin: { left: 4.0, bottom: 2.0 },
            draw_text: {
                color: #8b8b90,
                text_style: <THEME_FONT_BOLD> { font_size: 9.0 }
            }
            text: "Agent in use"
        }

        who_0 = <AgentChoiceRow> {}
        who_1 = <AgentChoiceRow> {}
        who_2 = <AgentChoiceRow> {}
        who_3 = <AgentChoiceRow> {}
        who_4 = <AgentChoiceRow> {}
        who_5 = <AgentChoiceRow> {}

        who_none = <View> {
            visible: false,
            width: Fill, height: Fit,
            margin: { left: 8.0, top: 2.0, bottom: 2.0 },
            <Label> {
                draw_text: { color: #8b8b90, text_style: { font_size: 9.0 } }
                text: "None installed yet"
            }
        }
        btn_manage_agents = <Button> {
            width: Fill, height: 26.0,
            margin: { top: 2.0 },
            text: "Manage ACP Registry…"
        }
    }


}

/// **The most agents the list offers at once.**
///
/// Makepad needs every row named in the DSL, so the list has a ceiling.
/// Six fills the panel without scrolling; the whole registry is browsed in
/// Options, which is the page for that question.
pub const ROWS: usize = 6;

const SLOTS: [&[LiveId]; ROWS] = [
    id!(who_0),
    id!(who_1),
    id!(who_2),
    id!(who_3),
    id!(who_4),
    id!(who_5),
];

/// **What the reader just asked for.**
#[derive(Clone, Debug, DefaultNone)]
pub enum AgentChoiceAction {
    /// Talk to the agent at this place in the list.
    Pick(usize),
    /// Open the page where agents are installed and removed.
    Manage,
    None,
}

#[derive(Live, LiveHook, Widget)]
pub struct AgentChoiceView {
    #[deref]
    view: View,
    /// How many rows are showing, so a click on a hidden one is impossible.
    #[rust]
    shown: usize,
}

impl Widget for AgentChoiceView {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }
}

impl AgentChoiceView {
    /// **Shows the agents, marking the one that works now.**
    ///
    /// Anything past the last row is simply not offered, rather than
    /// silently standing in for a different agent.
    pub fn set_agents(&mut self, cx: &mut Cx, agents: &[(String, bool)]) {
        self.shown = agents.len().min(ROWS);
        for (i, slot) in SLOTS.iter().enumerate() {
            let row = self.view.view(slot);
            match agents.get(i).filter(|_| i < ROWS) {
                Some((name, chosen)) => {
                    row.set_visible(cx, true);
                    row.view(id!(who_mark)).set_visible(cx, *chosen);
                    row.button(id!(who_btn)).set_text(cx, name);
                }
                None => row.set_visible(cx, false),
            }
        }
        self.view
            .view(id!(who_none))
            .set_visible(cx, agents.is_empty());
    }

    /// **What was clicked**, if anything was.
    pub fn action(&self, actions: &Actions) -> AgentChoiceAction {
        if self.view.button(id!(btn_manage_agents)).clicked(actions) {
            return AgentChoiceAction::Manage;
        }
        for (i, slot) in SLOTS.iter().enumerate().take(self.shown) {
            if self.view.view(slot).button(id!(who_btn)).clicked(actions) {
                return AgentChoiceAction::Pick(i);
            }
        }
        AgentChoiceAction::None
    }
}

impl AgentChoiceViewRef {
    /// [`AgentChoiceView::set_agents`], through the reference.
    pub fn set_agents(&self, cx: &mut Cx, agents: &[(String, bool)]) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_agents(cx, agents);
        }
    }

    /// [`AgentChoiceView::action`], through the reference.
    pub fn action(&self, actions: &Actions) -> AgentChoiceAction {
        match self.borrow() {
            Some(inner) => inner.action(actions),
            None => AgentChoiceAction::None,
        }
    }
}
