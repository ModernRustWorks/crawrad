//! **A terminal you type into** (#200).
//!
//! The panel showed the shell's text in a label and took commands in a box
//! under it: no cursor, no colour, no arrow to walk the history, no Tab to
//! complete, no Ctrl+C at the prompt. The owner, with VS Code's terminal
//! as the reference: *"um terminal simples como é no vscode"*.
//!
//! So this widget draws the grid the shell wrote -- each run in its own
//! colour, on its own paper -- with the cursor where the shell's is, and
//! sends every key it is given to the shell as a terminal would. It knows
//! no pty: it is handed a [`TermScreen`] and answers with bytes to send.
//! The screen's types live in `crawrad-term-screen`, MIT and without
//! dependencies: the GPL engine writes them and this MIT view draws them.
//!
//! Its size in CELLS is measured here, from the font, because only the
//! drawer knows the font: the owner of the shell reads [`TerminalView::grid`]
//! and resizes the pty when it changes, so a program wraps where the panel
//! does.

pub use crawrad_term_screen::{TermGesture, TermInk, TermRun, TermScreen};

use crate::terminal_keys::{Held, Key, bytes_of};
use makepad_widgets::*;

live_design! {
    use link::widgets::*;
    use link::theme::*;

    pub TerminalView = {{TerminalView}} {
        width: Fill, height: Fill,
        padding: 6.0,
        draw_bg: { color: #1e1e1e }
        draw_paper: { color: #1e1e1e }
        draw_cursor: { color: #aeafad }
        draw_text: {
            text_style: <THEME_FONT_CODE> {}
            color: #cccccc
        }
    }
}

/// What the view asks of whoever owns the shell.
#[derive(Clone, Debug, DefaultNone)]
pub enum TerminalViewAction {
    /// What was typed or pointed at, for the engine to carry out.
    Gesture(TermGesture),
    None,
}

/// The sixteen colours of the scheme, VS Code's dark one, by slot.
const SLOTS: [u32; 16] = [
    0x000000, 0xcd3131, 0x0dbc79, 0xe5e510, 0x2472c8, 0xbc3fbc, 0x11a8cd, 0xe5e5e5, 0x666666,
    0xf14c4c, 0x23d18b, 0xf5f543, 0x3b8eea, 0xd670d6, 0x29b8db, 0xffffff,
];

fn rgb(hex: u32) -> Vec4 {
    let [_, r, g, b] = hex.to_be_bytes();
    vec4(
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
        1.0,
    )
}

#[derive(Live, LiveHook, Widget)]
pub struct TerminalView {
    #[walk]
    walk: Walk,
    /// A split pane is a view that hides while there is no split.
    #[visible]
    #[live(true)]
    visible: bool,
    #[live]
    padding: Padding,
    #[live]
    draw_bg: DrawColor,
    #[live]
    draw_paper: DrawColor,
    #[live]
    draw_cursor: DrawColor,
    #[live]
    draw_text: DrawText,
    #[redraw]
    #[rust]
    area: Area,
    #[rust]
    screen: Option<TermScreen>,
    #[rust]
    cell: DVec2,
    #[rust]
    grid: Option<(u16, u16)>,
    #[rust]
    above: usize,
    #[rust]
    focused: bool,
    /// Where the grid starts, from the last draw: a press is read in cells.
    #[rust]
    origin: DVec2,
    #[rust]
    press: Press,
}

/// The press in progress: its clicks, the cell it began in, and whether it left it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Press {
    pub clicks: u32,
    pub cell: (usize, usize),
    pub dragged: bool,
}

impl Press {
    /// The pointer is over `cell`: answers whether that extends the selection. A hand is
    /// never still, and a click that trembled inside its cell left it selected.
    pub fn moved_to(&mut self, cell: (usize, usize)) -> bool {
        self.dragged |= cell != self.cell;
        self.dragged
    }

    /// A plain click, which selects nothing.
    pub fn is_plain_click(self) -> bool {
        self.clicks == 1 && !self.dragged
    }
}

impl Widget for TerminalView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible {
            return;
        }
        let uid = self.widget_uid();
        let act = |cx: &mut Cx, this: &mut Self, gesture: TermGesture| {
            // typing brings the view back to the prompt, as every terminal does
            if matches!(gesture, TermGesture::Send(_)) && this.above != 0 {
                this.above = 0;
                this.area.redraw(cx);
            }
            cx.widget_action(uid, &scope.path, TerminalViewAction::Gesture(gesture));
        };
        match event.hits(cx, self.area) {
            Hit::FingerDown(fe) => {
                cx.set_key_focus(self.area);
                if let Some((row, column)) = cell_of(fe.abs - self.origin, self.cell) {
                    self.press = Press {
                        clicks: fe.tap_count,
                        cell: (row, column),
                        dragged: false,
                    };
                    let line = row as i32 - self.above as i32;
                    let (clicks, block) = (fe.tap_count, fe.modifiers.alt);
                    act(
                        cx,
                        self,
                        TermGesture::Select {
                            line,
                            column,
                            clicks,
                            block,
                        },
                    );
                }
            }
            Hit::FingerMove(fe) => {
                if let Some((row, column)) = cell_of(fe.abs - self.origin, self.cell)
                    && self.press.moved_to((row, column))
                {
                    let line = row as i32 - self.above as i32;
                    act(cx, self, TermGesture::Extend { line, column });
                }
            }
            // a plain click selects nothing
            Hit::FingerUp(_) if self.press.is_plain_click() => act(cx, self, TermGesture::Clear),
            Hit::KeyFocus(_) => {
                self.focused = true;
                self.area.redraw(cx);
            }
            Hit::KeyFocusLost(_) => {
                self.focused = false;
                self.area.redraw(cx);
            }
            // Ctrl+C copies while something is selected, as VS Code does;
            // with nothing selected it is still the interrupt
            Hit::KeyDown(ke)
                if ke.key_code == KeyCode::KeyC
                    && ke.modifiers.control
                    && !ke.modifiers.shift
                    && self.screen.as_ref().is_some_and(|s| !s.selected.is_empty()) =>
            {
                act(cx, self, TermGesture::Copy);
            }
            Hit::KeyDown(ke) if !leaves_the_terminal(ke.key_code, ke.modifiers) => {
                let m = ke.modifiers;
                let held = Held {
                    ctrl: m.control,
                    alt: m.alt,
                    shift: m.shift,
                };
                if let Some(key) = key_of(ke.key_code, held)
                    && let Some(bytes) = bytes_of(key, held)
                {
                    act(cx, self, TermGesture::Send(bytes));
                }
            }
            Hit::TextInput(te) if !te.input.is_empty() => {
                act(cx, self, TermGesture::Send(te.input.clone()))
            }
            Hit::FingerScroll(fs) if self.cell.y > 0.0 => {
                let history = self.screen.as_ref().map_or(0, |s| s.history);
                let lines = (fs.scroll.y / self.cell.y).round() as i64;
                let above = (self.above as i64 - lines).clamp(0, history as i64) as usize;
                if above != self.above {
                    self.above = above;
                    self.area.redraw(cx);
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let rect = cx.walk_turtle_with_area(&mut self.area, walk);
        self.draw_bg.draw_abs(cx, rect);
        self.measure(cx);
        let origin = rect.pos + dvec2(self.padding.left, self.padding.top);
        self.origin = origin;
        let inner = rect.size
            - dvec2(
                self.padding.left + self.padding.right,
                self.padding.top + self.padding.bottom,
            );
        if self.cell.x > 0.0 && self.cell.y > 0.0 {
            let columns = (inner.x / self.cell.x).floor().clamp(2.0, 1000.0) as u16;
            let lines = (inner.y / self.cell.y).floor().clamp(1.0, 1000.0) as u16;
            self.grid = Some((columns, lines));
        }
        let Some(screen) = self.screen.take() else {
            return DrawStep::done();
        };
        let at = |col: usize, row: usize| {
            origin + dvec2(col as f64 * self.cell.x, row as f64 * self.cell.y)
        };
        // 1. the paper under the runs that have their own
        for (row, runs) in screen.rows.iter().enumerate() {
            let mut col = 0;
            for run in runs {
                let width = run.text.chars().count();
                if run.paper != TermInk::Background {
                    self.draw_paper.color = paint(run.paper, false);
                    let size = dvec2(width as f64 * self.cell.x, self.cell.y);
                    self.draw_paper.draw_abs(
                        cx,
                        Rect {
                            pos: at(col, row),
                            size,
                        },
                    );
                }
                col += width;
            }
        }
        // 1b. the selection, under the text, as VS Code marks it
        self.draw_paper.color = vec4(0.149, 0.31, 0.47, 1.0);
        for (row, first, past) in &screen.selected {
            let size = dvec2((past - first) as f64 * self.cell.x, self.cell.y);
            self.draw_paper.draw_abs(
                cx,
                Rect {
                    pos: at(*first, *row),
                    size,
                },
            );
        }
        // 2. the cursor: a block while typing goes here, an outline when not
        if let Some((row, col)) = screen.cursor {
            let pos = at(col, row);
            let size = dvec2(self.cell.x, self.cell.y);
            if self.focused {
                self.draw_cursor.draw_abs(cx, Rect { pos, size });
            } else {
                for edge in outline(pos, size) {
                    self.draw_cursor.draw_abs(cx, edge);
                }
            }
        }
        // 3. the text, and its underlines
        let lift = self.cell_lift();
        for (row, runs) in screen.rows.iter().enumerate() {
            let mut col = 0;
            for run in runs {
                let width = run.text.chars().count();
                let mut ink = paint(run.ink, run.bold);
                if run.dim {
                    ink.w = 0.6;
                }
                if run.text.trim().is_empty() {
                    col += width;
                    continue;
                }
                self.draw_text.color = ink;
                // ASCII runs are drawn as strings; every other character
                // ALONE, in its own cell -- a fallback font's wider glyph
                // (`⏵`) pushed the rest of the run into the next one. Block
                // elements are DRAWN, as xterm.js does. The cell under a
                // block cursor is drawn in the paper's colour, inverted.
                let mut segment = String::new();
                let mut start = col;
                for (i, c) in run.text.chars().enumerate() {
                    let under_cursor = self.focused && screen.cursor == Some((row, col + i));
                    if c.is_ascii() && !under_cursor {
                        segment.push(c);
                        continue;
                    }
                    if !segment.trim().is_empty() {
                        self.draw_text.color = ink;
                        self.draw_text
                            .draw_abs(cx, at(start, row) + dvec2(0.0, lift), &segment);
                    }
                    segment.clear();
                    start = col + i + 1;
                    let cell = at(col + i, row);
                    if let Some(parts) = block_parts(c) {
                        for (x, y, w, h, alpha) in parts {
                            self.draw_paper.color = vec4(ink.x, ink.y, ink.z, ink.w * alpha);
                            let pos = cell + dvec2(x * self.cell.x, y * self.cell.y);
                            let size = dvec2(w * self.cell.x, h * self.cell.y);
                            self.draw_paper.draw_abs(cx, Rect { pos, size });
                        }
                    } else if !c.is_whitespace() {
                        self.draw_text.color = if under_cursor {
                            paint(TermInk::Background, false)
                        } else {
                            ink
                        };
                        self.draw_text.draw_abs(
                            cx,
                            cell + dvec2(0.0, lift),
                            c.encode_utf8(&mut [0; 4]),
                        );
                    }
                }
                if !segment.trim().is_empty() {
                    self.draw_text.color = ink;
                    self.draw_text
                        .draw_abs(cx, at(start, row) + dvec2(0.0, lift), &segment);
                }
                if run.underline {
                    self.draw_paper.color = ink;
                    let pos = at(col, row) + dvec2(0.0, self.cell.y - 2.0);
                    self.draw_paper.draw_abs(
                        cx,
                        Rect {
                            pos,
                            size: dvec2(width as f64 * self.cell.x, 1.0),
                        },
                    );
                }
                col += width;
            }
        }
        self.screen = Some(screen);
        DrawStep::done()
    }
}

impl TerminalView {
    /// The size of one cell, from the font, the way the code editor does it.
    fn measure(&mut self, cx: &mut Cx2d) {
        let text = self
            .draw_text
            .layout(cx, 0.0, 0.0, None, false, Align::default(), "M");
        if let Some(glyph) = text.rows.first().and_then(|r| r.glyphs.first()) {
            let height = glyph.ascender_in_lpxs() - glyph.descender_in_lpxs();
            let spacing = height * self.draw_text.text_style.line_spacing;
            self.cell = dvec2(f64::from(glyph.advance_in_lpxs()), f64::from(spacing));
        }
    }

    /// How far the text sits down in its cell, to centre it in the spacing.
    fn cell_lift(&self) -> f64 {
        let spacing = self.draw_text.text_style.line_spacing.max(1.0);
        self.cell.y * (1.0 - 1.0 / f64::from(spacing)) / 2.0
    }

    /// Shows `screen`; redraws only when it CHANGED, or an idle terminal
    /// would redraw every frame for ever.
    pub fn set_screen(&mut self, cx: &mut Cx, screen: TermScreen) {
        if self.screen.as_ref() != Some(&screen) {
            self.screen = Some(screen);
            self.area.redraw(cx);
        }
    }

    /// The grid that fits, (columns, lines), once the view has been drawn.
    pub fn grid(&self) -> Option<(u16, u16)> {
        self.grid
    }

    /// How many lines up the history the view is scrolled.
    pub fn above(&self) -> usize {
        self.above
    }

    /// Whether the keyboard is in the terminal.
    pub fn focused(&self) -> bool {
        self.focused
    }

    /// Takes the keyboard, so what is typed next goes to the shell.
    pub fn focus(&mut self, cx: &mut Cx) {
        cx.set_key_focus(self.area);
    }

    /// What was typed or pointed at in `actions`, if anything.
    pub fn gesture(&self, actions: &Actions) -> Option<TermGesture> {
        match actions.find_widget_action(self.widget_uid()).cast() {
            TerminalViewAction::Gesture(gesture) => Some(gesture),
            TerminalViewAction::None => None,
        }
    }
}

impl TerminalViewRef {
    pub fn set_screen(&self, cx: &mut Cx, screen: TermScreen) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_screen(cx, screen);
        }
    }

    pub fn grid(&self) -> Option<(u16, u16)> {
        self.borrow().and_then(|inner| inner.grid())
    }

    pub fn above(&self) -> usize {
        self.borrow().map_or(0, |inner| inner.above())
    }

    pub fn focused(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.focused())
    }

    /// Whether `ke` is the terminal's: it is in focus and the key does not
    /// go past it to the IDE. The IDE must not act on such a key too.
    pub fn keeps(&self, ke: &KeyEvent) -> bool {
        self.focused() && !leaves_the_terminal(ke.key_code, ke.modifiers)
    }

    pub fn focus(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.focus(cx);
        }
    }

    pub fn gesture(&self, actions: &Actions) -> Option<TermGesture> {
        self.borrow().and_then(|inner| inner.gesture(actions))
    }
}

/// **Whether a key goes past the terminal to the IDE.** In focus, the
/// terminal takes every key -- an arrow in the shell must not also move a
/// control on the form (seen 11/12/2026) -- except F1-F12 and Ctrl+Shift
/// chords, the IDE's own (`Ctrl+Shift+'` opens a terminal, F5 runs). The
/// view never sends those to the shell, so no key goes to both.
pub fn leaves_the_terminal(code: KeyCode, m: KeyModifiers) -> bool {
    use KeyCode::*;
    let function = matches!(
        code,
        F1 | F2 | F3 | F4 | F5 | F6 | F7 | F8 | F9 | F10 | F11 | F12
    );
    function || (m.control && m.shift)
}

/// A rectangle of a cell: x, y, width, height as fractions, and alpha.
pub type BlockPart = (f64, f64, f64, f64, f32);

/// **The rectangles a block element fills**, as fractions of its cell:
/// (x, y, width, height, alpha). `None` for any other character, which the
/// font draws. U+2580..=U+259F: halves, eighths, shades and quadrants.
pub fn block_parts(c: char) -> Option<Vec<BlockPart>> {
    let e = |n: f64| n / 8.0;
    let rect = |x, y, w, h| vec![(x, y, w, h, 1.0)];
    let quads = |ul: bool, ur: bool, ll: bool, lr: bool| {
        let all = [
            (ul, 0.0, 0.0),
            (ur, 0.5, 0.0),
            (ll, 0.0, 0.5),
            (lr, 0.5, 0.5),
        ];
        all.iter()
            .filter(|q| q.0)
            .map(|q| (q.1, q.2, 0.5, 0.5, 1.0))
            .collect()
    };
    Some(match c {
        '\u{2580}' => rect(0.0, 0.0, 1.0, 0.5),
        '\u{2581}'..='\u{2587}' => {
            let n = f64::from(c as u32 - 0x2580);
            rect(0.0, 1.0 - e(n), 1.0, e(n))
        }
        '\u{2588}' => rect(0.0, 0.0, 1.0, 1.0),
        '\u{2589}'..='\u{258F}' => rect(0.0, 0.0, e(f64::from(0x2590 - c as u32)), 1.0),
        '\u{2590}' => rect(0.5, 0.0, 0.5, 1.0),
        '\u{2591}'..='\u{2593}' => {
            let alpha = (c as u32 - 0x2590) as f32 * 0.25;
            vec![(0.0, 0.0, 1.0, 1.0, alpha)]
        }
        '\u{2594}' => rect(0.0, 0.0, 1.0, e(1.0)),
        '\u{2595}' => rect(e(7.0), 0.0, e(1.0), 1.0),
        '\u{2596}' => quads(false, false, true, false),
        '\u{2597}' => quads(false, false, false, true),
        '\u{2598}' => quads(true, false, false, false),
        '\u{2599}' => quads(true, false, true, true),
        '\u{259A}' => quads(true, false, false, true),
        '\u{259B}' => quads(true, true, true, false),
        '\u{259C}' => quads(true, true, false, true),
        '\u{259D}' => quads(false, true, false, false),
        '\u{259E}' => quads(false, true, true, false),
        '\u{259F}' => quads(false, true, true, true),
        _ => return None,
    })
}

/// **The cell under a point**, `offset` from the grid's top-left, as
/// (row, column); `None` above or left of the grid, or before it is measured.
pub fn cell_of(offset: DVec2, cell: DVec2) -> Option<(usize, usize)> {
    if offset.x < 0.0 || offset.y < 0.0 || cell.x <= 0.0 || cell.y <= 0.0 {
        return None;
    }
    Some(((offset.y / cell.y) as usize, (offset.x / cell.x) as usize))
}

/// The four thin edges of a cell, for the cursor of a terminal not in focus.
fn outline(pos: DVec2, size: DVec2) -> [Rect; 4] {
    let t = 1.0;
    [
        Rect {
            pos,
            size: dvec2(size.x, t),
        },
        Rect {
            pos: pos + dvec2(0.0, size.y - t),
            size: dvec2(size.x, t),
        },
        Rect {
            pos,
            size: dvec2(t, size.y),
        },
        Rect {
            pos: pos + dvec2(size.x - t, 0.0),
            size: dvec2(t, size.y),
        },
    ]
}

/// The colour an ink stands for in this scheme. Bold lifts the eight dark
/// slots to their bright twins, as VS Code does by default.
fn paint(ink: TermInk, bold: bool) -> Vec4 {
    match ink {
        TermInk::Foreground => rgb(0xcccccc),
        TermInk::Background => rgb(0x1e1e1e),
        TermInk::Slot(n) if bold && n < 8 => rgb(SLOTS[usize::from(n) + 8]),
        TermInk::Slot(n) => rgb(SLOTS[usize::from(n) % 16]),
        TermInk::Rgb(r, g, b) => rgb(u32::from_be_bytes([0, r, g, b])),
    }
}

/// The terminal key a Makepad key code stands for. A letter counts only
/// with Ctrl -- plain, it comes again as typed text -- and Ctrl+V is left
/// to the paste, which arrives as text.
fn key_of(code: KeyCode, held: Held) -> Option<Key> {
    Some(match code {
        KeyCode::ReturnKey | KeyCode::NumpadEnter => Key::Enter,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Tab => Key::Tab,
        KeyCode::Escape => Key::Escape,
        KeyCode::ArrowUp => Key::Up,
        KeyCode::ArrowDown => Key::Down,
        KeyCode::ArrowLeft => Key::Left,
        KeyCode::ArrowRight => Key::Right,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::Insert => Key::Insert,
        KeyCode::Delete => Key::Delete,
        KeyCode::KeyV => return None,
        _ if held.ctrl => Key::Char(letter_of(code)?),
        _ => return None,
    })
}

fn letter_of(code: KeyCode) -> Option<char> {
    let letters = [
        (KeyCode::KeyA, 'a'),
        (KeyCode::KeyB, 'b'),
        (KeyCode::KeyC, 'c'),
        (KeyCode::KeyD, 'd'),
        (KeyCode::KeyE, 'e'),
        (KeyCode::KeyF, 'f'),
        (KeyCode::KeyG, 'g'),
        (KeyCode::KeyH, 'h'),
        (KeyCode::KeyI, 'i'),
        (KeyCode::KeyJ, 'j'),
        (KeyCode::KeyK, 'k'),
        (KeyCode::KeyL, 'l'),
        (KeyCode::KeyM, 'm'),
        (KeyCode::KeyN, 'n'),
        (KeyCode::KeyO, 'o'),
        (KeyCode::KeyP, 'p'),
        (KeyCode::KeyQ, 'q'),
        (KeyCode::KeyR, 'r'),
        (KeyCode::KeyS, 's'),
        (KeyCode::KeyT, 't'),
        (KeyCode::KeyU, 'u'),
        (KeyCode::KeyW, 'w'),
        (KeyCode::KeyX, 'x'),
        (KeyCode::KeyY, 'y'),
        (KeyCode::KeyZ, 'z'),
        (KeyCode::LBracket, '['),
        (KeyCode::Backslash, '\\'),
        (KeyCode::RBracket, ']'),
        (KeyCode::Space, ' '),
    ];
    letters.iter().find(|(k, _)| *k == code).map(|(_, c)| *c)
}
