//! **The Output tab** (#257): the last build's whole output, as VS Code's
//! OUTPUT shows it -- a scrolling column of monospace text. The owner moved
//! it out of a "Full output" chip of Problems into a tab of its own.

use makepad_widgets::*;

live_design! {
    use link::widgets::*;
    use link::theme::*;

    pub OutputView = {{OutputView}} {
        width: Fill, height: Fill,
        out_scroll = <ScrollYView> {
            width: Fill, height: Fill, padding: { left: 12.0, right: 12.0, top: 4.0 }
            out_text = <Label> {
                width: Fill,
                draw_text: { color: #9d9d9d, text_style: <THEME_FONT_CODE> {}, wrap: Word }
                text: "No build has run yet."
            }
        }
    }
}

#[derive(Live, LiveHook, Widget)]
pub struct OutputView {
    #[deref]
    view: View,
}

impl Widget for OutputView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl OutputViewRef {
    /// Shows `lines`, one per line; nothing at all reads "No output".
    pub fn set_lines(&self, cx: &mut Cx, lines: &[String]) {
        if let Some(inner) = self.borrow_mut() {
            let text = match lines.is_empty() {
                true => "No output.".to_string(),
                false => lines.join("\n"),
            };
            inner.view.label(id!(out_text)).set_text(cx, &text);
        }
    }
}
