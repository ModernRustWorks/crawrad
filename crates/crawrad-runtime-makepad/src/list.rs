//! **A ListBox shows the items the form holds now**.
//!
//! The Makepad target used to emit one `<Button>` per DESIGN-TIME item, and
//! dispatch clicks per design-time index: an item the form added at run time
//! had no row at all, and the selected row was told apart by a `"> "` in its
//! text. Makepad 1.0.0 has the right widget, `PortalList`
//! (`makepad-widgets-1.0.0/src/portal_list.rs:65`), but it only draws the rows
//! its OWNER feeds while drawing (`set_item_range` / `next_visible_item` /
//! `item`, `:648` / `:348` / `:545`) — and a generated app has no draw loop of
//! its own, only `self.ui.handle_event`. So the feeding lives here, in a
//! widget: [`CrawradListBox`] holds the rows, draws as many as there are (the
//! visible ones), marks the selected one by colour, and reports a click as
//! [`CrawradListBoxAction::Selected`].

use crate::drop_list::{TOUCH_TARGET, is_phone};
use crate::events::ClickRecord;
use crate::faces::Face;
use crate::pagination::LoadMore;
use crate::parts::Closed;
use crate::press_travel::PressTravel;
use crate::screens::ScreenPlatform;
use makepad_widgets::*;

const PHONE_FONT_SIZE: f32 = 13.0;

/// The row template for a row: selected or not, at a finger's size on a phone.
pub fn row_template(selected: bool, phone: bool) -> LiveId {
    match (selected, phone) {
        (false, false) => live_id!(row),
        (true, false) => live_id!(row_selected),
        (false, true) => live_id!(row_phone),
        (true, true) => live_id!(row_selected_phone),
    }
}

/// Whether `template` is an unselected row, which takes the look's colours.
pub fn is_plain_row(template: LiveId) -> bool {
    template == live_id!(row) || template == live_id!(row_phone)
}

/// Effective row font size: at least `13.0` lp on a phone, or `look_font` on desktop.
pub fn effective_font_size(look_font: f32, phone: bool) -> f32 {
    if phone {
        look_font.max(PHONE_FONT_SIZE)
    } else {
        look_font
    }
}

/// Whether a tap at `x` (relative to the row's left edge) hits the fold zone `[indent, indent + TOUCH_TARGET)`.
pub fn in_fold_zone(x: f64, indent: f64) -> bool {
    x >= indent && x < indent + TOUCH_TARGET
}

fn tap_x_in_row(cx: &mut Cx, event: &Event, row: &WidgetRef) -> Option<f64> {
    match event.hits(cx, row.area()) {
        Hit::FingerUp(fe) => Some(fe.abs.x - row.area().rect(cx).pos.x),
        _ => None,
    }
}

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use crate::borderless::*;

    pub CrawradListBoxBase = {{CrawradListBox}} {}

    pub CrawradListBox = <CrawradListBoxBase> {
        width: Fill, height: Fill,
        show_bg: true,
        draw_bg: <CrawradEdgedFill> { color: (CRAWRAD_COLOR_INPUT_BG) }
        draw_detail: {
            color: (CRAWRAD_COLOR_TAB_INACTIVE_FG)
            text_style: <THEME_FONT_REGULAR> { font_size: 8.0 }
        }
        detail_color_selected: #ffffff
        list = <PortalList> {
            width: Fill, height: Fill,
            row = <CrawradBorderlessButton> {
                width: Fill, height: 18.0, margin: 0.0,
                align: { x: 0.0, y: 0.5 },
                padding: { left: 6.0, right: 6.0 },
                draw_bg: {
                    color: (CRAWRAD_COLOR_INPUT_BG), color_hover: (CRAWRAD_COLOR_ROW_HOVER), color_down: (CRAWRAD_COLOR_ROW_DOWN), color_focus: (CRAWRAD_COLOR_INPUT_BG),
                }
                draw_text: { color: (CRAWRAD_COLOR_TEXT_MAIN), color_hover: (CRAWRAD_COLOR_TEXT_BRIGHT), color_focus: (CRAWRAD_COLOR_TEXT_MAIN) }
            }
            row_selected = <CrawradBorderlessButton> {
                width: Fill, height: 18.0, margin: 0.0,
                align: { x: 0.0, y: 0.5 },
                padding: { left: 6.0, right: 6.0 },
                draw_bg: {
                    color: #2e477a, color_hover: #385896, color_down: #385896, color_focus: #2e477a,
                }
                draw_text: { color: #ffffff, color_hover: #ffffff, color_focus: #ffffff }
            }
            // The same rows at a finger's size (#314): a phone takes these
            // templates, so the desktop rows are never restyled back.
            row_phone = <CrawradBorderlessButton> {
                width: Fill, height: 44.0, margin: 0.0,
                align: { x: 0.0, y: 0.5 },
                padding: { left: 6.0, right: 6.0 },
                draw_bg: {
                    color: (CRAWRAD_COLOR_INPUT_BG), color_hover: (CRAWRAD_COLOR_ROW_HOVER), color_down: (CRAWRAD_COLOR_ROW_DOWN), color_focus: (CRAWRAD_COLOR_INPUT_BG),
                }
                draw_text: { color: (CRAWRAD_COLOR_TEXT_MAIN), color_hover: (CRAWRAD_COLOR_TEXT_BRIGHT), color_focus: (CRAWRAD_COLOR_TEXT_MAIN), text_style: { font_size: 13.0 } }
            }
            row_selected_phone = <CrawradBorderlessButton> {
                width: Fill, height: 44.0, margin: 0.0,
                align: { x: 0.0, y: 0.5 },
                padding: { left: 6.0, right: 6.0 },
                draw_bg: {
                    color: #2e477a, color_hover: #385896, color_down: #385896, color_focus: #2e477a,
                }
                draw_text: { color: #ffffff, color_hover: #ffffff, color_focus: #ffffff, text_style: { font_size: 13.0 } }
            }
            footer = <View> {
                width: Fill, height: 44.0, margin: 0.0,
                align: { x: 0.5, y: 0.5 },
                lbl = <Label> {
                    width: Fit, height: Fit,
                    draw_text: {
                        color: (CRAWRAD_COLOR_SUBTLE_TEXT),
                        text_style: <THEME_FONT_REGULAR> { font_size: 12.0 }
                    }
                    text: "Loading more…"
                }
            }
        }
    }
}

#[crawrad_note::note("list-rowstamps")]
type RowStamps = std::collections::HashMap<usize, (LiveId, u64)>;

#[crawrad_note::note("list-crawradlistboxaction")]
#[derive(Clone, Debug, DefaultNone)]
pub enum CrawradListBoxAction {
    /// The user clicked row `.0`.
    Selected(usize),
    /// The user tapped the fold zone of row `.0` on a phone.
    Fold(usize),
    /// The user double-clicked row `.0`; its `Selected` came first.
    DoubleClicked(usize),
    /// The keys held on the click `Selected` reports: `toggle` is Ctrl (Cmd
    /// on macOS), `extend` is Shift (`MultiSelect`).
    Keys {
        toggle: bool,
        extend: bool,
    },
    /// The user scrolled to the end of the list on a phone with `load_more` enabled.
    ReachedEnd,
    None,
}

#[crawrad_note::note("list-crawradlistbox")]
#[derive(Live, LiveHook, Widget)]
pub struct CrawradListBox {
    #[visible]
    #[live(true)]
    // Visibility toggle.
    pub visible: bool,
    #[deref]
    view: View,
    /// What a search from outside finds in here: nothing (`crate::parts`).
    #[find]
    #[rust]
    parts: Closed,
    /// The text at the right end of a row — a count, a shortcut.
    #[live]
    draw_detail: DrawText,
    #[live]
    detail_color_selected: Vec4,
    #[rust]
    items: Vec<String>,
    /// Each row's detail; a missing or empty one draws nothing.
    #[rust]
    details: Vec<String>,
    /// Each row's left padding indent.
    #[rust]
    indents: Vec<f64>,
    /// Which visible rows have children and can be folded on a phone.
    #[rust]
    foldable: Vec<bool>,
    #[rust]
    phone: bool,
    /// Tells a tap on a row from a drag that scrolled the list.
    #[rust]
    travel: PressTravel,
    /// Whether the scroll bar is hidden because every row fits;
    /// `None` until a frame measured the list.
    #[rust]
    bar_hidden: Option<bool>,
    /// The list's height on the last frame: at the start of a draw the
    /// area is not measured yet.
    #[rust]
    list_h: f64,
    /// The frame booked after the first one, to measure and hide the bar.
    #[rust]
    second_frame: NextFrame,
    #[rust]
    selected: Option<usize>,
    /// Every row marked, when the form hands them; `None` marks only
    /// `selected`.
    #[rust]
    selection: Option<Vec<usize>>,
    // The font and colour the form gave it; the default is the
    // theme's for each.
    #[rust]
    look: ListLook,
    // bumped when `look` changes, so every row takes it again.
    #[rust]
    look_epoch: u64,
    // The epoch each visible row was last styled with. `apply_over`
    // redraws, so a row is styled once per change and not on every frame.
    #[rust]
    styled: RowStamps,
    /// The rows drawn on the last frame, with where they landed: what
    /// a host reports to MCP (`view.get_dialog`) and what a test clicks.
    #[rust]
    drawn: Vec<(String, Rect)>,
    #[rust]
    last_click: ClickRecord,
    #[rust]
    load_more: LoadMore,
    #[live(false)]
    // Disabled controls refuse input; see `enabled::crawrad_disabled`.
    pub disabled: bool,
}

#[crawrad_note::note("list-listlook")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ListLook {
    pub font_size: f32,
    pub text: [u8; 4],
    pub background: [f32; 4],
    pub face: Face,
}

impl Widget for CrawradListBox {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.disabled {
            // Disabled, refuse input.
            return;
        }
        if !self.visible {
            // Invisible, skip event.
            return;
        }
        if self.second_frame.is_event(event).is_some() {
            self.view.redraw(cx);
        }
        if self.load_more.fired(event) {
            cx.widget_action(
                self.widget_uid(),
                &scope.path,
                CrawradListBoxAction::ReachedEnd,
            );
        }
        let _lifted = self.travel.observe(event, self.view.area().rect(cx));
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        let list = self.view.portal_list(id!(list));
        // the row a drag lifted on was scrolled to, not picked
        let clicked = list
            .items_with_actions(&actions)
            .into_iter()
            .find_map(|(i, row)| {
                row.as_button()
                    .clicked_modifiers(&actions)
                    .map(|m| (i, row, m))
            })
            .filter(|_| !self.travel.dragged());
        if let Some((i, row, keys)) = clicked {
            if self.phone
                && self.foldable.get(i).copied().unwrap_or(false)
                && let Some(rel_x) = tap_x_in_row(cx, event, &row)
                && in_fold_zone(rel_x, self.indents.get(i).copied().unwrap_or(0.0))
            {
                cx.widget_action(
                    self.widget_uid(),
                    &scope.path,
                    CrawradListBoxAction::Fold(i),
                );
                self.view.redraw(cx);
                return;
            }
            self.selected = Some(i);
            cx.widget_action(
                self.widget_uid(),
                &scope.path,
                CrawradListBoxAction::Selected(i),
            );
            cx.widget_action(
                self.widget_uid(),
                &scope.path,
                CrawradListBoxAction::Keys {
                    toggle: keys.control || keys.logo,
                    extend: keys.shift,
                },
            );
            let now = cx.seconds_since_app_start();
            if crate::events::second_click(&mut self.last_click, i, now) {
                cx.widget_action(
                    self.widget_uid(),
                    &scope.path,
                    CrawradListBoxAction::DoubleClicked(i),
                );
            }
            self.view.redraw(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            // Invisible, skip draw.
            return DrawStep::done();
        }
        // Makepad's PortalList draws its scroll bar even when every row fits
        // (its `view_window` is the visible rows minus 3), over the rows'
        // right end; it shows only when the rows overflow.
        let row_h = self.drawn.first().map_or(0.0, |(_, r)| r.size.y);
        let bar = sync_scroll_bar(
            cx,
            &mut self.view,
            &mut self.bar_hidden,
            (self.items.len(), row_h, self.list_h),
        );
        let phone = is_phone(ScreenPlatform::current(), cx.current_pass_size().x);
        self.phone = phone;
        let show_footer = phone && self.load_more.on() && !self.items.is_empty();
        let total = if show_footer {
            self.items.len() + 1
        } else {
            self.items.len()
        };
        let mut last_drawn: Option<usize> = None;
        while let Some(step) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = step.as_portal_list().borrow_mut() {
                list.set_item_range(cx, 0, total);
                // drawn after every row: a row's background is its own draw
                // call when its look differs (the selected one), and a detail
                // drawn before it would end up under it
                let mut details = Vec::new();
                while let Some(i) = list.next_visible_item(cx) {
                    if show_footer && i == self.items.len() {
                        let footer = list.item(cx, i, live_id!(footer));
                        footer.draw_all(cx, scope);
                        last_drawn = Some(last_drawn.map_or(i, |m| m.max(i)));
                        continue;
                    }
                    let Some(text) = self.items.get(i) else {
                        continue;
                    };
                    last_drawn = Some(last_drawn.map_or(i, |m| m.max(i)));
                    let template = row_template(self.marked(i), phone);
                    let (row, existed) = list.item_with_existed(cx, i, template);
                    let stamp = (template, self.look_epoch);
                    if !existed || self.styled.get(&i) != Some(&stamp) {
                        self.styled.insert(i, stamp);
                        self.style_row(cx, i, &row, is_plain_row(template));
                    }
                    row.set_text(cx, text);
                    row.draw_all(cx, scope);
                    let rect = row.area().rect(cx);
                    if let Some(detail) = self.details.get(i).filter(|d| !d.is_empty()) {
                        let mut r = rect;
                        r.size.x -= bar;
                        details.push((r, detail.clone(), self.marked(i)));
                    }
                    // by index, not cleared per frame: a frame that skips the
                    // rows must not leave the list looking empty
                    if self.drawn.len() <= i {
                        self.drawn.resize(i + 1, (String::new(), Rect::default()));
                    }
                    self.drawn[i] = (text.clone(), rect);
                }
                draw_details(
                    cx,
                    &mut self.draw_detail,
                    self.detail_color_selected,
                    self.look.font_size,
                    details,
                );
            }
        }
        self.list_h = self.view.area().rect(cx).size.y;
        // the first frame measures the list; a still app sends no event that
        // would draw a second one, and a redraw asked for DURING a draw is
        // dropped with it — so the next frame is booked, and it hides the bar
        if self.bar_hidden.is_none() && self.list_h > 0.0 && !self.drawn.is_empty() {
            self.second_frame = cx.new_next_frame();
        }
        if let Some(last) = last_drawn
            && crate::pagination::should_signal_end(
                last,
                self.items.len(),
                show_footer,
                self.load_more.pending(),
            )
        {
            self.load_more.request(cx);
        }
        DrawStep::done()
    }
}

#[crawrad_note::note("list-scroll-bar-size")]
const SCROLL_BAR_SIZE: f64 = 10.0;

#[crawrad_note::note("list-sync-scroll-bar")]
pub fn sync_scroll_bar(
    cx: &mut Cx,
    view: &mut View,
    bar_hidden: &mut Option<bool>,
    rows: (usize, f64, f64),
) -> f64 {
    let (count, row_h, list_h) = rows;
    if row_h > 0.0 && list_h > 0.0 {
        let fits = rows_fit(count, row_h, list_h);
        if *bar_hidden != Some(fits) {
            *bar_hidden = Some(fits);
            let size = if fits { 0.0 } else { SCROLL_BAR_SIZE };
            view.portal_list(id!(list))
                .apply_over(cx, live! { scroll_bar: { bar_size: (size) } });
            view.redraw(cx);
        }
    }
    if *bar_hidden == Some(true) {
        0.0
    } else {
        SCROLL_BAR_SIZE
    }
}

#[crawrad_note::note("list-draw-details")]
pub fn draw_details(
    cx: &mut Cx2d,
    draw: &mut DrawText,
    selected_color: Vec4,
    font_size: f32,
    details: Vec<(Rect, String, bool)>,
) {
    let size = if font_size > 0.0 {
        font_size - 1.0
    } else {
        DETAIL_FONT_SIZE
    };
    draw.text_style.font_size = size;
    let plain = draw.color;
    for (r, detail, selected) in details {
        draw.color = if selected { selected_color } else { plain };
        draw.draw_abs(cx, detail_pos(r, &detail, size), &detail);
    }
    draw.color = plain;
}

#[crawrad_note::note("list-rows-fit")]
pub fn rows_fit(count: usize, row_h: f64, list_h: f64) -> bool {
    count as f64 * row_h <= list_h + 0.5
}

#[crawrad_note::note("list-detail-font-size")]
pub const DETAIL_FONT_SIZE: f32 = 8.0;
#[crawrad_note::note("list-detail-char-w-per-pt")]
const DETAIL_CHAR_W_PER_PT: f64 = 0.75;
const DETAIL_PAD_RIGHT: f64 = 8.0;

#[crawrad_note::note("list-detail-pos")]
pub fn detail_pos(row: Rect, detail: &str, font_size: f32) -> DVec2 {
    let size = f64::from(font_size);
    let width = detail.chars().count() as f64 * size * DETAIL_CHAR_W_PER_PT;
    dvec2(
        row.pos.x + row.size.x - DETAIL_PAD_RIGHT - width,
        row.pos.y + (row.size.y - size * 1.4) / 2.0,
    )
}

#[crawrad_note::note("list-to-list-space")]
pub fn to_list_space(rows: &[(usize, (String, Rect))], top: DVec2) -> Vec<(String, Rect)> {
    let Some((i0, (_, r0))) = rows.first() else {
        return Vec::new();
    };
    let offset = top - dvec2(r0.pos.x, r0.pos.y - r0.size.y * *i0 as f64);
    rows.iter()
        .map(|(_, (t, r))| {
            (
                t.clone(),
                Rect {
                    pos: r.pos + offset,
                    size: r.size,
                },
            )
        })
        .collect()
}

impl CrawradListBox {
    #[crawrad_note::note("list-crawradlistbox-marked")]
    fn marked(&self, i: usize) -> bool {
        match &self.selection {
            Some(rows) => rows.contains(&i),
            None => self.selected == Some(i),
        }
    }

    #[crawrad_note::note("list-crawradlistbox-style-row")]
    fn style_row(&self, cx: &mut Cx, i: usize, row: &WidgetRef, plain: bool) {
        if let Some(&left) = self.indents.get(i) {
            row.apply_over(cx, live! { padding: { left: (left) } });
        }
        let look = self.look;
        let font_size = effective_font_size(look.font_size, self.phone);
        if font_size > 0.0 {
            let s = f64::from(font_size);
            row.apply_over(cx, live! { draw_text: { text_style: { font_size: (s) } } });
        }
        crate::faces::apply(cx, row, look.face);
        if !plain {
            return;
        }
        if look.text[3] > 0 {
            let [r, g, b, a] = look.text.map(|v| f32::from(v) / 255.0);
            let c = vec4(r, g, b, a);
            row.apply_over(
                cx,
                live! { draw_text: { color: (c), color_hover: (c), color_focus: (c) } },
            );
        }
        if look.background[3] > 0.0 {
            let [r, g, b, a] = look.background;
            let c = vec4(r, g, b, a);
            row.apply_over(cx, live! { draw_bg: { color: (c), color_focus: (c) } });
        }
    }
}

crate::palette::palette_glue!(CrawradListBoxRef);

impl crate::palette::TakesLook for CrawradListBox {
    fn take_look(&mut self, cx: &mut Cx, look: ListLook) {
        self.look_epoch += 1;
        if look.background[3] > 0.0 {
            let [r, g, b, a] = look.background;
            let c = vec4(r, g, b, a);
            self.view.apply_over(cx, live! { draw_bg: { color: (c) } });
        }
    }
}

impl CrawradListBoxRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.view.set_visible(cx, visible);
            inner.view.redraw(cx);
        }
    }

    #[crawrad_note::note("list-crawradlistboxref-set-items")]
    pub fn set_items(&self, cx: &mut Cx, items: &[String]) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.items != items
        {
            inner.items = items.to_vec();
            inner.drawn.clear();
            inner.view.redraw(cx);
        }
    }

    #[crawrad_note::note("list-crawradlistboxref-set-details")]
    pub fn set_details(&self, cx: &mut Cx, details: &[String]) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.details != details
        {
            inner.details = details.to_vec();
            inner.view.redraw(cx);
        }
    }

    #[crawrad_note::note("list-crawradlistboxref-set-indents")]
    pub fn set_indents(&self, cx: &mut Cx, indents: &[f64]) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.indents != indents
        {
            inner.indents = indents.to_vec();
            inner.look_epoch += 1;
            inner.view.redraw(cx);
        }
    }

    pub fn set_foldable(&self, cx: &mut Cx, rows: &[bool]) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.foldable != rows
        {
            inner.foldable = rows.to_vec();
            inner.view.redraw(cx);
        }
    }

    #[crawrad_note::note("list-crawradlistboxref-set-selected")]
    pub fn set_selected(&self, cx: &mut Cx, selected: Option<usize>) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.selected != selected
        {
            inner.selected = selected;
            inner.view.redraw(cx);
        }
    }

    #[crawrad_note::note("list-crawradlistboxref-set-selection")]
    pub fn set_selection(&self, cx: &mut Cx, rows: &[usize]) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.selection.as_deref() != Some(rows)
        {
            inner.selection = Some(rows.to_vec());
            inner.view.redraw(cx);
        }
    }

    #[crawrad_note::note("list-crawradlistboxref-drawn-rows")]
    pub fn drawn_rows(&self, cx: &Cx) -> Vec<(String, Rect)> {
        let Some(inner) = self.borrow() else {
            return Vec::new();
        };
        let rows: Vec<(usize, (String, Rect))> = (inner.drawn.iter().cloned().enumerate())
            .take(inner.items.len())
            .filter(|(_, (t, _))| !t.is_empty())
            .collect();
        let top = inner.view.area().rect(cx).pos;
        to_list_space(&rows, top)
    }

    #[crawrad_note::note("list-crawradlistboxref-selected")]
    pub fn selected(&self, actions: &Actions) -> Option<usize> {
        self.first(actions, |a| match a {
            CrawradListBoxAction::Selected(i) => Some(i),
            _ => None,
        })
    }

    pub fn folded(&self, actions: &Actions) -> Option<usize> {
        self.first(actions, |a| match a {
            CrawradListBoxAction::Fold(i) => Some(i),
            _ => None,
        })
    }

    #[crawrad_note::note("list-crawradlistboxref-double-clicked")]
    pub fn double_clicked(&self, actions: &Actions) -> Option<usize> {
        self.first(actions, |a| match a {
            CrawradListBoxAction::DoubleClicked(i) => Some(i),
            _ => None,
        })
    }

    #[crawrad_note::note("list-crawradlistboxref-keys")]
    pub fn keys(&self, actions: &Actions) -> Option<(bool, bool)> {
        actions
            .filter_widget_actions(self.widget_uid())
            .map(|a| a.cast())
            .find_map(|a| match a {
                CrawradListBoxAction::Keys { toggle, extend } => Some((toggle, extend)),
                _ => None,
            })
    }

    pub fn set_load_more(&self, cx: &mut Cx, load_more: bool) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.load_more.set(load_more)
        {
            inner.view.redraw(cx);
        }
    }

    pub fn reached_end(&self, actions: &Actions) -> bool {
        actions
            .filter_widget_actions(self.widget_uid())
            .map(|a| a.cast())
            .any(|a| matches!(a, CrawradListBoxAction::ReachedEnd))
    }

    #[crawrad_note::note("list-crawradlistboxref-first")]
    fn first(
        &self,
        actions: &Actions,
        pick: impl Fn(CrawradListBoxAction) -> Option<usize>,
    ) -> Option<usize> {
        actions
            .filter_widget_actions(self.widget_uid())
            .map(|a| a.cast())
            .find_map(pick)
    }
}

#[cfg(test)]
#[path = "test/list/test.rs"]
mod tests;
