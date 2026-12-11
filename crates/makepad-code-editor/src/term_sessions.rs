//! **The terminal's session list** (#257): one row per open shell, as VS
//! Code shows it on the right of its terminal -- the shell's name and
//! folder, and on the row a split and a trash, drawn in the shader (an icon
//! is ink, never a character borrowed from a font).
//!
//! It knows text only: the IDE hands it the rows and reads back which row
//! was asked to show, split or close.

pub use crawrad_term_screen::{SessionAsk, TermGesture};
use makepad_widgets::*;

live_design! {
    use link::widgets::*;
    use link::theme::*;
    use link::shaders::*;
    use crate::terminal_view::TerminalView;

    TermSessionIcon = <Button> {
        width: 22.0, height: 22.0, padding: 0.0, text: ""
        draw_bg: {
            instance kind: 0.0
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let c = self.rect_size * 0.5;
                let ink = mix(#9d9d9d, #ffffff, self.hover);
                if self.kind < 0.5 {
                    // split: a pane with its divider
                    sdf.rect(c.x - 6.0, c.y - 5.0, 12.0, 10.0);
                    sdf.stroke(ink, 1.0);
                    sdf.move_to(c.x, c.y - 5.0);
                    sdf.line_to(c.x, c.y + 5.0);
                    sdf.stroke(ink, 1.0);
                } else {
                    // trash: lid, handle, can
                    sdf.move_to(c.x - 5.0, c.y - 3.5);
                    sdf.line_to(c.x + 5.0, c.y - 3.5);
                    sdf.stroke(ink, 1.0);
                    sdf.move_to(c.x - 1.5, c.y - 5.5);
                    sdf.line_to(c.x + 1.5, c.y - 5.5);
                    sdf.stroke(ink, 1.0);
                    sdf.rect(c.x - 3.5, c.y - 2.5, 7.0, 8.0);
                    sdf.stroke(ink, 1.0);
                }
                return sdf.result;
            }
        }
    }

    TermSessionRow = <View> {
        width: Fill, height: Fit, flow: Right, align: { y: 0.5 }, visible: false
        ts_pick = <Button> {
            width: Fill, height: 22.0,
            align: { x: 0.0, y: 0.5 }, padding: { left: 8.0, right: 4.0 }
            draw_bg: {
                color_dither: 0.0, border_size: 0.0
                color: #0000, color_hover: #ffffff10, color_down: #ffffff10, color_focus: #0000
            }
            draw_text: {
                color: #cccccc, color_hover: #ffffff, color_down: #ffffff, color_focus: #cccccc
                text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
            }
        }
        ts_split = <TermSessionIcon> { draw_bg: { kind: 0.0 } }
        ts_kill = <TermSessionIcon> { draw_bg: { kind: 1.0 } }
    }

    pub TermSessions = {{TermSessions}} {
        width: 220.0, height: Fill, flow: Down, visible: false
        padding: { top: 4.0, left: 4.0, right: 4.0 }
        show_bg: true, draw_bg: { color: #0000 }
        tr_0 = <TermSessionRow> {}
        tr_1 = <TermSessionRow> {}
        tr_2 = <TermSessionRow> {}
        tr_3 = <TermSessionRow> {}
        tr_4 = <TermSessionRow> {}
        tr_5 = <TermSessionRow> {}
        tr_6 = <TermSessionRow> {}
        tr_7 = <TermSessionRow> {}
    }

    ShellMenuButton = <Button> {
        height: 24.0, padding: { left: 10.0, right: 10.0 }
        draw_bg: { color_dither: 0.0, border_size: 1.0, border_radius: 3.0, color: #2a2d2e, color_hover: #37373d }
        draw_text: { color: #cccccc, color_hover: #ffffff, text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } }
    }

    // The choice of shell under the arrow beside `+` (#257).
    pub ShellMenu = {{ShellMenu}} {
        width: Fill, height: Fit, visible: false, flow: Right, spacing: 6.0,
        padding: { left: 12.0, bottom: 6.0 }
        sm_0 = <ShellMenuButton> { text: "PowerShell" }
        sm_1 = <ShellMenuButton> { text: "Command Prompt" }
        sm_2 = <ShellMenuButton> { text: "WSL" }
        sm_3 = <ShellMenuButton> { text: "Git Bash" }
    }

    // The terminal's working area: the shown shell, the one split beside
    // it, and the list of all of them (#257).
    pub TermPanes = {{TermPanes}} {
        width: Fill, height: Fill, flow: Right
        term_view = <TerminalView> {}
        term_view_b = <TerminalView> { visible: false }
        term_sessions = <TermSessions> {}
    }
}

const ROWS: [LiveId; 8] = [
    live_id!(tr_0),
    live_id!(tr_1),
    live_id!(tr_2),
    live_id!(tr_3),
    live_id!(tr_4),
    live_id!(tr_5),
    live_id!(tr_6),
    live_id!(tr_7),
];

#[derive(Live, LiveHook, Widget)]
pub struct TermSessions {
    #[deref]
    view: View,
    #[rust]
    shown: Vec<(String, bool)>,
}

impl Widget for TermSessions {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl TermSessions {
    /// Shows one row per (label, active); the list itself shows when there
    /// is somewhere else to go, as VS Code's does. Redraws on change.
    pub fn set_rows(&mut self, cx: &mut Cx, rows: Vec<(String, bool)>) {
        if rows == self.shown {
            return;
        }
        // two rows or more, or one not on show (an agent's, #258)
        self.view
            .set_visible(cx, rows.len() > 1 || rows.iter().any(|r| !r.1));
        for (i, id) in ROWS.iter().enumerate() {
            let row = self.view.view(&[*id]);
            row.set_visible(cx, i < rows.len());
            if let Some((label, active)) = rows.get(i) {
                let pick = row.button(id!(ts_pick));
                pick.set_text(cx, label);
                let paper = if *active {
                    vec4(1.0, 1.0, 1.0, 0.09)
                } else {
                    vec4(0.0, 0.0, 0.0, 0.0)
                };
                pick.apply_over(
                    cx,
                    live! { draw_bg: { color: (paper), color_focus: (paper) } },
                );
            }
        }
        self.shown = rows;
        self.view.redraw(cx);
    }

    /// What a row was asked in `actions`, if anything.
    pub fn asked(&self, actions: &Actions) -> Option<SessionAsk> {
        ROWS.iter().enumerate().find_map(|(i, id)| {
            let row = self.view.view(&[*id]);
            let hit = |part: &[LiveId]| row.button(part).clicked(actions);
            if hit(id!(ts_pick)) {
                Some(SessionAsk::Show(i))
            } else if hit(id!(ts_split)) {
                Some(SessionAsk::Split(i))
            } else if hit(id!(ts_kill)) {
                Some(SessionAsk::Close(i))
            } else {
                None
            }
        })
    }
}

impl TermSessionsRef {
    pub fn set_rows(&self, cx: &mut Cx, rows: Vec<(String, bool)>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_rows(cx, rows);
        }
    }

    pub fn asked(&self, actions: &Actions) -> Option<SessionAsk> {
        self.borrow().and_then(|inner| inner.asked(actions))
    }
}

/// The terminal's working area as one widget: the IDE hands it a frame and
/// reads back gestures and session-row asks, from either pane.
#[derive(Live, LiveHook, Widget)]
pub struct TermPanes {
    #[deref]
    view: View,
}

impl Widget for TermPanes {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

/// The screen one pane shows: `beside` is the split pane; the grid it
/// measured and how far up it is scrolled go in, the screen comes back.
pub type PaneScreen<'a> =
    &'a mut dyn FnMut(bool, Option<(u16, u16)>, usize) -> Option<crate::terminal_view::TermScreen>;

impl TermPanes {
    /// One frame: the session rows, whether the split pane shows, and each
    /// pane's screen from `screen`.
    pub fn frame(
        &mut self,
        cx: &mut Cx,
        rows: Vec<(String, bool)>,
        split: bool,
        screen: PaneScreen,
    ) {
        use crate::terminal_view::TerminalViewWidgetExt;
        self.view
            .term_sessions(id!(term_sessions))
            .set_rows(cx, rows);
        let beside = self.view.terminal_view(id!(term_view_b));
        beside.set_visible(cx, split);
        for (pane, b) in [
            (self.view.terminal_view(id!(term_view)), false),
            (beside, true),
        ] {
            if let Some(shown) = screen(b, pane.grid(), pane.above()) {
                pane.set_screen(cx, shown);
            }
        }
    }

    /// A gesture in `actions`, and whether it came from the split pane.
    pub fn gesture(&self, actions: &Actions) -> Option<(TermGesture, bool)> {
        use crate::terminal_view::TerminalViewWidgetExt;
        let from = |id: &[LiveId]| self.view.terminal_view(id).gesture(actions);
        from(id!(term_view))
            .map(|g| (g, false))
            .or_else(|| from(id!(term_view_b)).map(|g| (g, true)))
    }

    /// What a session row was asked in `actions`.
    pub fn asked(&self, actions: &Actions) -> Option<SessionAsk> {
        self.view.term_sessions(id!(term_sessions)).asked(actions)
    }
}

impl TermPanesRef {
    pub fn frame(&self, cx: &mut Cx, rows: Vec<(String, bool)>, split: bool, screen: PaneScreen) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.frame(cx, rows, split, screen);
        }
    }

    pub fn gesture(&self, actions: &Actions) -> Option<(TermGesture, bool)> {
        self.borrow().and_then(|inner| inner.gesture(actions))
    }

    pub fn asked(&self, actions: &Actions) -> Option<SessionAsk> {
        self.borrow().and_then(|inner| inner.asked(actions))
    }
}

/// **The choice of shell** (#257): four buttons, in the order the IDE knows
/// its shells -- PowerShell, Command Prompt, WSL, Git Bash.
#[derive(Live, LiveHook, Widget)]
pub struct ShellMenu {
    #[deref]
    view: View,
}

impl Widget for ShellMenu {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl ShellMenuRef {
    /// The shell chosen in `actions`, by its place in the menu.
    pub fn chosen(&self, actions: &Actions) -> Option<usize> {
        let inner = self.borrow()?;
        let ids = [
            live_id!(sm_0),
            live_id!(sm_1),
            live_id!(sm_2),
            live_id!(sm_3),
        ];
        ids.iter()
            .position(|id| inner.view.button(&[*id]).clicked(actions))
    }

    /// Opens the menu if closed, closes it if open.
    pub fn toggle(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            let shown = inner.view.visible;
            inner.view.set_visible(cx, !shown);
        }
    }

    pub fn close(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.view.set_visible(cx, false);
        }
    }
}
