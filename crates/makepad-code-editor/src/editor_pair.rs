//! Two code editors side by side, with a bar between them that is dragged.
//!
//! One is always in front: the person is in it, and the IDE's tabs, menus and
//! footer speak of it. When both show one file they edit one document.

use crate::code_view::CodeView;
use makepad_widgets::*;

live_design! {
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;
    use crate::code_view::CodeView;

    pub EditorSide = <View> {
        width: Fill, height: Fill, flow: Down,
        // Which file this is: only while there are two.
        head = <View> {
            visible: false,
            width: Fill, height: 22.0, padding: { left: 12.0 }, align: { y: 0.5 },
            show_bg: true,
            name = <Label> {
                draw_text: {
                    text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
                    instance in_front: 0.0
                    uniform color_front: #ffffff
                    fn get_color(self) -> vec4 {
                        return mix(self.color, self.color_front, self.in_front);
                    }
                }
            }
        }
        code_view = <CodeView> {}
    }

    pub EditorPair = {{EditorPair}} {
        width: Fill, height: Fill, flow: Right,
        first = <EditorSide> {}
        bar = <View> { visible: false, width: 5.0, height: Fill, show_bg: true }
        second = <EditorSide> { visible: false }
    }
}

const SIDES: [&[LiveId]; 2] = [id!(first), id!(second)];

/// The colour scheme and the options both editors are drawn with.
pub struct EditorLook {
    /// Thirteen of the text, in `CodeEditor::token_colors`' order, and the
    /// background.
    pub colors: [Vec4; 14],
    /// Error, warning and info: the marks, then their bands.
    pub diagnostics: [Vec4; 6],
    pub line_numbers: bool,
    pub current_line: bool,
}

#[derive(Live, LiveHook, Widget)]
pub struct EditorPair {
    #[deref]
    view: View,
    /// The left one's share of the width, in thousandths.
    #[rust(500u16)]
    left: u16,
}

/// The share `left` thousandths ask for, with room for both editors.
pub fn left_share(x: f64, width: f64) -> u16 {
    if width <= 0.0 {
        return 500;
    }
    ((x / width * 1000.0) as u16).clamp(150, 850)
}

impl EditorPair {
    fn code(&self, right: bool) -> WidgetRef {
        let side = self.view.view(SIDES[usize::from(right)]);
        side.widget(id!(code_view))
    }

    /// `f` on the editor in front and on the other, in this order.
    fn both<R>(&self, right: bool, f: impl FnOnce(&mut CodeView, &mut CodeView) -> R) -> Option<R> {
        let (front, other) = (self.code(right), self.code(!right));
        let (mut front, mut other) = (front.borrow_mut()?, other.borrow_mut()?);
        Some(f(&mut front, &mut other))
    }
}

impl Widget for EditorPair {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let bar = self.view.view(id!(bar));
        let room = cx.peek_walk_turtle(walk).size.x - 5.0;
        let width = match bar.visible() && room > 0.0 {
            true => Size::Fixed((room * (1.0 - f64::from(self.left) / 1000.0)).round()),
            false => Size::Fill,
        };
        if let Some(mut second) = self.view.view(id!(second)).borrow_mut() {
            second.walk.width = width;
        }
        self.view.draw_walk(cx, scope, walk)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        let bar = self.view.view(id!(bar));
        if bar.visible() {
            match event.hits(cx, bar.area()) {
                Hit::FingerHoverIn(_) | Hit::FingerDown(_) => cx.set_cursor(MouseCursor::ColResize),
                Hit::FingerMove(at) => {
                    let whole = self.view.area().rect(cx);
                    self.left = left_share(at.abs.x - whole.pos.x, whole.size.x);
                    self.view.redraw(cx);
                }
                _ => {}
            }
        }
        self.view.handle_event(cx, event, scope);
    }
}

impl EditorPairRef {
    /// The editor on the right, or the one on the left.
    pub fn code(&self, right: bool) -> WidgetRef {
        self.borrow().map(|p| p.code(right)).unwrap_or_default()
    }

    /// The left one's share of the width, in thousandths.
    pub fn left(&self) -> u16 {
        self.borrow().map_or(500, |p| p.left)
    }

    pub fn set_left(&self, left: u16) {
        if let Some(mut p) = self.borrow_mut() {
            p.left = left.clamp(150, 850);
        }
    }

    /// Shows the one in front, and the other when there are `two`, each under
    /// the name of its file.
    pub fn show(&self, cx: &mut Cx, right: bool, two: bool, names: [&str; 2]) {
        let Some(p) = self.borrow() else { return };
        p.view.view(id!(bar)).set_visible(cx, two);
        for (is_right, side) in SIDES.into_iter().enumerate() {
            let in_front = (is_right == 1) == right;
            let side = p.view.view(side);
            side.set_visible(cx, two || in_front);
            side.view(id!(head)).set_visible(cx, two);
            let name = names[usize::from(!in_front)];
            let lit = f64::from(u8::from(in_front));
            let label = side.label(id!(head.name));
            label.set_text(cx, name);
            label.apply_over(cx, live! { draw_text: { in_front: (lit) } });
        }
        drop(p);
        self.redraw(cx);
    }

    pub fn paint(&self, cx: &mut Cx, look: &EditorLook) {
        let (c, d) = (look.colors, look.diagnostics);
        let (line_numbers, current_line) = (look.line_numbers, look.current_line);
        for right in [false, true] {
            let view = self.code(right);
            view.apply_over(
                cx,
                live! {
                    editor: {
                        show_gutter: (line_numbers),
                        highlight_current_line: (current_line),
                        draw_bg: { color: (c[13]) },
                        token_colors: {
                            branch_keyword: (c[0]),
                            loop_keyword: (c[1]),
                            other_keyword: (c[2]),
                            typename: (c[3]),
                            function: (c[4]),
                            identifier: (c[5]),
                            comment: (c[6]),
                            number: (c[7]),
                            string: (c[8]),
                            constant: (c[9]),
                            delimiter: (c[10]),
                            delimiter_highlight: (c[11]),
                            punctuator: (c[12]),
                        }
                        diagnostic_colors: {
                            error: (d[0]),
                            warning: (d[1]),
                            info: (d[2]),
                            error_band: (d[3]),
                            warning_band: (d[4]),
                            info_band: (d[5]),
                        }
                    }
                },
            );
            view.redraw(cx);
        }
    }

    /// The one in front turned: the other takes its document and its place.
    pub fn split_from(&self, cx: &mut Cx, was_right: bool) {
        if let Some(p) = self.borrow() {
            p.both(was_right, |was, other| other.share(cx, was));
        }
    }

    /// The person went to the editor now in front, and finds it as it was.
    pub fn settle(&self, right: bool) {
        if let Some(p) = self.borrow() {
            p.both(right, |front, _| front.settle());
        }
    }

    /// Before `text` goes to the one in front. On the `same` file as the other
    /// it joins the document that is already open there; on another file it
    /// leaves the document they shared.
    pub fn before_text(&self, cx: &mut Cx, right: bool, same: bool, text: &str) {
        let Some(p) = self.borrow() else { return };
        p.both(right, |front, other| {
            if !same && front.shares(other) {
                front.part();
            } else if same && other.live_text().as_deref() == Some(text) {
                front.share(cx, other);
            }
        });
    }

    /// After the one in front has its text: the other shows the `same`
    /// document, or `text`, which is its own file's.
    pub fn follow(&self, cx: &mut Cx, right: bool, text: Option<&str>) {
        let Some(p) = self.borrow() else { return };
        p.both(right, |front, other| match text {
            None => other.share(cx, front),
            Some(text) => {
                if front.shares(other) {
                    other.part();
                }
                other.follow_text(cx, text);
            }
        });
    }
}

#[cfg(test)]
#[path = "test/editor_pair/test.rs"]
mod tests;
