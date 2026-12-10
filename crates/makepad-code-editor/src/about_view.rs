//! The About dialog view: who the IDE is, and what it runs on.
//!
//! It holds no facts of its own. `crawrad_project::about` works them out --
//! pure, and testable without a window -- and this paints them. The box has
//! to open AT ONCE, so nothing here probes the machine: the Environment Check
//! is where a slow question belongs.

use makepad_widgets::*;

/// What the About dialog asks the IDE to do.
#[derive(Clone, Debug, DefaultNone, PartialEq)]
pub enum AboutViewAction {
    /// The box was dismissed.
    Close,
    /// The home address was clicked: open it in the browser.
    OpenHome,
    None,
}

live_design! {
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;

    AboutText = <Label> {
        width: Fit, height: Fit,
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.75 } color: #e7e7ea }
        text: ""
    }
    AboutMuted = <AboutText> { draw_text: { color: #98989b } }

    AboutCloseButton = <Button> {
        width: 26.0, height: 26.0, margin: 0.0, padding: 0.0,
        align: { x: 0.5, y: 0.5 },
        draw_bg: { color: #00000000, color_hover: #2f3133, color_down: #3a3c3f, border_size: 0.0 }
        draw_text: { color: #b7b7ba, color_hover: #f5f5f8, text_style: <THEME_FONT_REGULAR> { font_size: 11.0 } }
        text: "×"
    }

    AboutButton = <Button> {
        height: 26.0, margin: 0.0,
        padding: { left: 10.0, right: 10.0, top: 0.0, bottom: 0.0 },
        align: { x: 0.5, y: 0.5 },
        draw_bg: {
            border_size: 1.0, border_radius: 2.0,
            color: #2b2b2d, color_hover: #343437, color_down: #2c455d,
            border_color_1: #4d4f52, border_color_2: #4d4f52,
        }
        draw_text: {
            color: #e7e7ea, color_hover: #f5f5f8, color_down: #f5f5f8,
            text_style: <THEME_FONT_REGULAR> { font_size: 9.75 }
        }
    }

    // A fact: its name on the left, in a column of its own so every value
    // starts at the same x, and what it says beside it.
    AboutRow = <View> {
        visible: false,
        width: Fill, height: Fit, flow: Right, align: { y: 0.5 }, spacing: 8.0,
        name = <AboutMuted> { width: 96.0, height: Fit, text: "" }
        said = <AboutText> { width: Fill, height: Fit, text: "" }
    }

    pub AboutView = {{AboutView}} {
        width: 460.0, height: Fit,
        flow: Down,

        title_bar = <View> {
            width: Fill, height: 30.0,
            flow: Right, align: { y: 0.5 },
            padding: { left: 10.0, right: 4.0, top: 0.0, bottom: 0.0 },
            show_bg: true,
            draw_bg: { color: #161819 }
            <AboutText> {
                draw_text: { color: #f5f5f8, text_style: <THEME_FONT_BOLD> { font_size: 9.75 } }
                text: "About CrawRAD"
            }
            <View> { width: Fill, height: 1.0 }
            about_close = <AboutCloseButton> {}
        }

        body = <View> {
            width: Fill, height: Fit, flow: Down, spacing: 10.0,
            padding: { left: 16.0, right: 16.0, top: 14.0, bottom: 12.0 },
            show_bg: true,
            draw_bg: { color: #1e2021 }

            about_heading = <AboutText> {
                width: Fill, height: Fit,
                draw_text: { color: #f5f5f8, text_style: <THEME_FONT_BOLD> { font_size: 15.0 } }
                text: "CrawRAD"
            }
            <AboutMuted> { width: Fill, height: Fit, text: "Visual RAD for Rust" }

            <View> { width: Fill, height: 1.0, show_bg: true, draw_bg: { color: #2b2b2d } }

            facts = <View> {
                width: Fill, height: Fit, flow: Down, spacing: 5.0,
                about_row_0 = <AboutRow> {}
                about_row_1 = <AboutRow> {}
                about_row_2 = <AboutRow> {}
                about_row_3 = <AboutRow> {}
                about_row_4 = <AboutRow> {}
                about_row_5 = <AboutRow> {}
            }

            <View> {
                width: Fill, height: Fit, flow: Right, align: { y: 0.5 }, spacing: 8.0,
                <View> { width: Fill, height: 1.0 }
                btn_home = <AboutButton> { text: "Open Home Page" }
                btn_about_ok = <AboutButton> { text: "OK" }
            }
        }
    }
}

/// How many facts the dialog has room for: the DSL declares this many rows,
/// and a fact past the last one would be worked out and never shown.
pub const ROWS: usize = 6;

const ROW_IDS: [LiveId; ROWS] = [
    live_id!(about_row_0),
    live_id!(about_row_1),
    live_id!(about_row_2),
    live_id!(about_row_3),
    live_id!(about_row_4),
    live_id!(about_row_5),
];

/// The About dialog view.
#[derive(Live, LiveHook, Widget)]
pub struct AboutView {
    #[deref]
    view: View,
}

impl Widget for AboutView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        let act = self.action(&actions);
        if act != AboutViewAction::None {
            cx.widget_action(self.widget_uid(), &scope.path, act);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl AboutView {
    /// **Puts the heading and the facts on screen.**
    ///
    /// A row past the last one the DSL declares is not shown, so the count is
    /// clamped here rather than being silently dropped: see [`ROWS`].
    pub fn set_view(&mut self, cx: &mut Cx, heading: &str, facts: &[(String, String)]) {
        self.view.label(id!(about_heading)).set_text(cx, heading);
        for (i, row_id) in ROW_IDS.iter().enumerate() {
            let row = self.view.view(&[*row_id]);
            match facts.get(i) {
                Some((name, said)) => {
                    row.label(id!(name)).set_text(cx, name);
                    row.label(id!(said)).set_text(cx, said);
                    row.set_visible(cx, true);
                }
                None => row.set_visible(cx, false),
            }
        }
        self.view.redraw(cx);
    }

    /// What the dialog was asked to do, from the actions of one event.
    pub fn action(&self, actions: &Actions) -> AboutViewAction {
        if self.view.button(id!(about_close)).clicked(actions)
            || self.view.button(id!(btn_about_ok)).clicked(actions)
        {
            return AboutViewAction::Close;
        }
        if self.view.button(id!(btn_home)).clicked(actions) {
            return AboutViewAction::OpenHome;
        }
        AboutViewAction::None
    }
}

impl AboutViewRef {
    /// Puts the heading and the facts on screen, if the widget is there.
    pub fn set_view(&self, cx: &mut Cx, heading: &str, facts: &[(String, String)]) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_view(cx, heading, facts);
        }
    }

    /// What the dialog was asked to do.
    pub fn action(&self, actions: &Actions) -> AboutViewAction {
        // The view captures its buttons' actions and re-emits one of its own
        // (see `handle_event`): a click only reaches the caller as that action.
        let own = actions
            .find_widget_action(self.widget_uid())
            .cast::<AboutViewAction>();
        if own != AboutViewAction::None {
            return own;
        }
        self.borrow()
            .map_or(AboutViewAction::None, |inner| inner.action(actions))
    }
}
