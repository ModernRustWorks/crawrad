//! **A MultiSelect component**: a drop-down field whose list has a check box per item.

use makepad_widgets::*;

use crate::combo_box::SHEET_FONT_SIZE;
use crate::drop_list::{self, DrawListCaret, DrawListCell, DrawListCheck, ListSheet, Placement};
use crate::list::ListLook;
use crate::list_pointer::{ListPointer, ListPointerReader, scrolled};
use crate::paint::write_within;
use crate::screens::ScreenPlatform;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use crate::drop_list::*;

    pub CrawradMultiSelectBase = {{CrawradMultiSelect}} {}

    pub CrawradMultiSelect = <CrawradMultiSelectBase> {
        width: Fill, height: Fill,
        sheet: <ListSheet> {}
        sheet_done: "Done"
        draw_tick: { color: (CRAWRAD_COLOR_SURFACE_ALT) }
        draw_field: {
            color: (CRAWRAD_COLOR_INPUT_BG),
            border_color: (CRAWRAD_COLOR_BORDER),
            radius: (THEME_CORNER_RADIUS)
        }
        draw_list_bg: {
            color: (CRAWRAD_COLOR_SURFACE_ALT),
            border_color: (CRAWRAD_COLOR_POPUP_BORDER),
            radius: 4.0
        }
        draw_item_hover: {
            color: (CRAWRAD_COLOR_TAB_ACTIVE_BG),
            border_color: #00000000,
            radius: 2.0
        }
        draw_check_box: {
            color: (CRAWRAD_COLOR_INPUT_BG),
            border_color: (CRAWRAD_COLOR_SUBTLE_TEXT),
            radius: 2.0
        }
        draw_check_box_checked: {
            color: (CRAWRAD_COLOR_TAB_ACTIVE_FG),
            border_color: (CRAWRAD_COLOR_TAB_ACTIVE_FG),
            radius: 2.0
        }
        draw_text: {
            color: (CRAWRAD_COLOR_TEXT_MAIN),
            text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
        }
        draw_chevron: {
            color: (CRAWRAD_COLOR_TEXT_MAIN)
        }
    }
}

#[crawrad_note::note("multi-select-crawradmultiselectaction")]
#[derive(Clone, Debug, DefaultNone)]
pub enum CrawradMultiSelectAction {
    Changed,
    None,
}

#[crawrad_note::note("multi-select-multi-select-summary")]
pub fn multi_select_summary(
    items: &[String],
    selected: &[String],
    hint: &str,
    mut fits: impl FnMut(&str) -> bool,
) -> String {
    let checked: Vec<&str> = items
        .iter()
        .filter(|it| selected.iter().any(|s| s == *it))
        .map(|s| s.as_str())
        .collect();

    if checked.is_empty() {
        return hint.to_string();
    }

    let joined = checked.join(", ");
    if fits(&joined) {
        joined
    } else {
        format!("{} selected", checked.len())
    }
}

#[crawrad_note::note("multi-select-toggle-selected")]
pub fn toggle_selected(items: &[String], selected: &mut Vec<String>, index: usize) {
    if index >= items.len() {
        return;
    }
    let target = &items[index];
    if let Some(pos) = selected.iter().position(|s| s == target) {
        selected.remove(pos);
    } else {
        selected.push(target.clone());
        selected.sort_by_key(|s| items.iter().position(|it| it == s).unwrap_or(usize::MAX));
    }
}

#[crawrad_note::note("multi-select-crawradmultiselect")]
#[derive(Live, LiveHook, Widget)]
pub struct CrawradMultiSelect {
    #[walk]
    walk: Walk,
    #[live]
    draw_list: DrawList2d,
    #[redraw]
    #[live]
    draw_field: DrawListCell,
    #[live]
    draw_list_bg: DrawListCell,
    #[live]
    draw_item_hover: DrawListCell,
    #[live]
    draw_check_box: DrawListCell,
    #[live]
    draw_check_box_checked: DrawListCell,
    #[live]
    draw_text: DrawText,
    #[live]
    draw_chevron: DrawListCaret,
    /// The mark in a checked box of a sheet, where there is room for one.
    #[live]
    draw_tick: DrawListCheck,
    #[live]
    sheet: ListSheet,
    /// From the border of the field to its text.
    #[live(8.0)]
    text_margin: f64,
    /// What a phone's list is called at its top.
    #[live]
    sheet_title: String,
    /// The word that closes a phone's list, keeping what was checked.
    #[live]
    sheet_done: String,
    #[rust]
    pointer: ListPointerReader,
    /// Where the open list was last drawn.
    #[rust]
    place: Placement,
    #[rust]
    items: Vec<String>,
    #[rust]
    selected_items: Vec<String>,
    #[rust]
    text_hint: String,
    #[rust]
    drop_down_count: usize,
    #[rust]
    is_open: bool,
    #[rust]
    hovered_row: Option<usize>,
    #[rust]
    scroll_offset: usize,
    /// Born enabled, like a Button: a host that never calls `set_enabled`
    /// still gets clicks (the Build dialog's chips ignored every one).
    #[rust(true)]
    enabled: bool,
    #[rust]
    visible: bool,
    #[rust]
    visible_set: bool,
    #[area]
    #[rust]
    area: Area,
    /// Font size, text colour and background colour from the Inspector.
    #[rust]
    look: ListLook,
}

impl Widget for CrawradMultiSelect {
    crate::crawrad_disabled!(enabled);

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.enabled || (self.visible_set && !self.visible) {
            // hidden or disabled while open: the list goes with it
            self.close_drop_down(cx);
            return;
        }
        self.follow_open_list(cx);
        if self.is_open && self.sheet.wants_redraw(event) {
            self.redraw(cx);
        }

        let field_rect = self.area.rect(cx);
        let place = self.place;
        let list_rect = place.rect;

        if self.is_open {
            if let Event::KeyDown(ke) = event
                && ke.key_code == KeyCode::Escape
            {
                self.close_drop_down(cx);
                return;
            }
            if let Event::Scroll(se) = event
                && list_rect.contains(se.abs)
                && self.items.len() > place.rows
            {
                if se.scroll.y > 0.0 {
                    if self.scroll_offset + place.rows < self.items.len() {
                        self.scroll_offset += 1;
                        self.redraw(cx);
                    }
                } else if se.scroll.y < 0.0 && self.scroll_offset > 0 {
                    self.scroll_offset -= 1;
                    self.redraw(cx);
                }
            }

            // While open, the list lives in an overlay outside the field's
            // area, so hits on the field never see it: read the raw pointer
            // position and test it against the field and the list.
            let step = self.pointer.read(event, place.row_h);
            let (offset, len) = (self.scroll_offset, self.items.len());
            let row_at = |abs: DVec2| {
                place
                    .row_at(abs)
                    .map(|row| row + offset)
                    .filter(|row| *row < len)
            };
            match step {
                Some(ListPointer::Hover(at)) => {
                    let hovered = row_at(at);
                    if self.hovered_row != hovered {
                        self.hovered_row = hovered;
                        self.redraw(cx);
                    }
                }
                Some(ListPointer::Pick(at)) => {
                    if let Some(item_idx) = row_at(at) {
                        toggle_selected(&self.items, &mut self.selected_items, item_idx);
                        cx.widget_action(
                            self.widget_uid(),
                            &scope.path,
                            CrawradMultiSelectAction::Changed,
                        );
                        self.redraw(cx);
                    } else if place.sheet && self.sheet.is_done_at(at) {
                        self.close_drop_down(cx);
                    } else if !list_rect.contains(at) && (place.sheet || !field_rect.contains(at)) {
                        // anywhere else closes it (the field's own click is below)
                        self.close_drop_down(cx);
                    }
                }
                Some(ListPointer::Scroll { from, rows }) if list_rect.contains(from) => {
                    if rows < 0 && place.is_pulled_from(from, len) {
                        self.close_drop_down(cx);
                        return;
                    }
                    let offset = scrolled(self.scroll_offset, rows, place.rows, self.items.len());
                    if offset != self.scroll_offset {
                        self.scroll_offset = offset;
                        self.redraw(cx);
                    }
                }
                _ => {}
            }
            // a sheet may lie over the field: a tap on a row is not one on it
            if !place.sheet
                && matches!(event.hits(cx, self.area), Hit::FingerUp(fe) if field_rect.contains(fe.abs))
            {
                self.close_drop_down(cx);
            }
        } else if matches!(event.hits(cx, self.area), Hit::FingerUp(fe) if field_rect.contains(fe.abs))
        {
            self.open_drop_down(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if self.visible_set && !self.visible {
            return DrawStep::done();
        }
        self.follow_open_list(cx);

        self.draw_field.begin(cx, walk, Layout::default());
        let field_rect = cx.turtle().rect();
        self.draw_field.end(cx);
        self.area = self.draw_field.area();

        // Calculate font size in px
        let font_size = if self.look.font_size > 0.0 {
            self.look.font_size
        } else {
            9.0
        };
        let font_px = crawrad_component::text_line::font_px(font_size);
        let summary_text = self.summary_text(cx, field_rect.size.x as f32);

        // Center text on capitals: top = row_h / 2.0 - 0.567 * font_px
        let field_h = field_rect.size.y as f32;
        let text_top = field_rect.pos.y as f32
            + crawrad_component::text_line::cap_centred_top(field_h, font_px);

        // Draw summary text: one long name alone still stops before the arrow
        write_within(
            cx,
            &mut self.draw_text,
            dvec2(field_rect.pos.x + self.text_margin, text_top as f64),
            field_rect.size.x - 18.0 - 2.0 - self.text_margin,
            &summary_text,
        );

        // Draw the "▾" at the right, centred on the field's height
        let caret = Rect {
            pos: dvec2(
                field_rect.pos.x + field_rect.size.x - 18.0,
                field_rect.pos.y + field_rect.size.y * 0.5 - 3.0,
            ),
            size: dvec2(9.0, 6.0),
        };
        self.draw_chevron.draw_abs(cx, caret);

        // Draw open drop-down overlay if active
        if self.is_open && !self.items.is_empty() {
            self.draw_open_list(cx, field_rect, font_size);
        }

        DrawStep::done()
    }
}

impl CrawradMultiSelect {
    /// Back, or another list that opened, closed this one.
    fn follow_open_list(&mut self, cx: &mut Cx) {
        if self.is_open && !drop_list::is_open_for(self.widget_uid()) {
            self.close_drop_down(cx);
        }
    }

    fn draw_open_list(&mut self, cx: &mut Cx2d, field: Rect, font_size: f32) {
        let window = cx.current_pass_size();
        let len = self.items.len();
        let place = if drop_list::is_phone(ScreenPlatform::current(), window.x) {
            drop_list::sheet(window, true, len)
        } else {
            let wanted = if self.drop_down_count == 0 {
                6
            } else {
                self.drop_down_count
            };
            drop_list::hanging(field, window, wanted, len)
        };
        self.place = place;
        self.scroll_offset = self.scroll_offset.min(len.saturating_sub(place.rows));

        drop_list::begin_over(cx, &mut self.draw_list);
        let place = if place.sheet {
            let moving = self.sheet.draw_back(cx, place);
            self.sheet
                .draw_header(cx, moving, &self.sheet_title, &self.sheet_done);
            moving
        } else {
            self.draw_list_bg.draw_abs(cx, place.rect);
            place
        };
        let (left, width, row_h) = (place.rect.pos.x, place.rect.size.x, place.row_h);
        let row_y = |i: usize| place.rows_top + i as f64 * row_h;
        // a sheet's highlight goes from edge to edge, and its boxes are larger
        let (pad, box_x, box_size, points) = if place.sheet {
            (0.0, 18.0, 20.0, font_size.max(SHEET_FONT_SIZE))
        } else {
            (4.0, 10.0, 14.0, font_size)
        };
        let text_x = box_x + box_size + if place.sheet { 14.0 } else { 8.0 };
        let font_px = crawrad_component::text_line::font_px(points);

        // The hovered row's background BEFORE any row: Makepad batches each
        // draw object into one call per draw list, in order of first use,
        // so a highlight first drawn after row 1's text would cover all text
        if let Some(hovered) = self.hovered_row
            && hovered >= self.scroll_offset
            && hovered < self.scroll_offset + place.rows
        {
            let row_rect = Rect {
                pos: dvec2(left + pad, row_y(hovered - self.scroll_offset)),
                size: dvec2((width - 2.0 * pad).max(1.0), row_h),
            };
            self.draw_item_hover.draw_abs(cx, row_rect);
        }

        self.draw_text.text_style.font_size = points;
        for (i, item_text) in self
            .items
            .iter()
            .skip(self.scroll_offset)
            .take(place.rows)
            .enumerate()
        {
            let box_rect = Rect {
                pos: dvec2(left + box_x, row_y(i) + (row_h - box_size) * 0.5),
                size: dvec2(box_size, box_size),
            };
            let inner = |size: f64| Rect {
                pos: box_rect.pos + dvec2((box_size - size) * 0.5, (box_size - size) * 0.5),
                size: dvec2(size, size),
            };
            if !self.selected_items.contains(item_text) {
                self.draw_check_box.draw_abs(cx, box_rect);
            } else {
                self.draw_check_box_checked.draw_abs(cx, box_rect);
                if place.sheet {
                    self.draw_tick.draw_abs(cx, inner(14.0));
                } else {
                    self.draw_list_bg.draw_abs(cx, inner(8.0));
                }
            }
            let top = row_y(i)
                + f64::from(crawrad_component::text_line::cap_centred_top(
                    row_h as f32,
                    font_px,
                ));
            let room = width - pad - text_x - 4.0;
            let at = dvec2(left + text_x, top);
            write_within(cx, &mut self.draw_text, at, room, item_text);
        }
        self.draw_text.text_style.font_size = font_size;

        drop_list::end_over(cx, &mut self.draw_list, self.draw_field.area(), field);
    }

    fn open_drop_down(&mut self, cx: &mut Cx) {
        self.is_open = true;
        self.pointer.reset();
        self.sheet.restart();
        self.hovered_row = None;
        self.scroll_offset = 0;
        drop_list::opened(cx, self.widget_uid());
        cx.sweep_lock(self.draw_field.area());
        self.redraw(cx);
    }

    fn close_drop_down(&mut self, cx: &mut Cx) {
        if self.is_open {
            self.is_open = false;
            self.pointer.reset();
            self.hovered_row = None;
            cx.sweep_unlock(self.draw_field.area());
            drop_list::closed(cx, self.widget_uid());
            self.redraw(cx);
        }
    }

    fn summary_text(&self, cx: &mut Cx, field_width: f32) -> String {
        let hint = if self.text_hint.is_empty() {
            "Select…"
        } else {
            &self.text_hint
        };
        let available_w = (field_width - 20.0 - self.text_margin as f32).max(0.0);
        multi_select_summary(&self.items, &self.selected_items, hint, |s| {
            let measured = self
                .draw_text
                .layout(cx, 0.0, 0.0, None, false, Align::default(), s)
                .size_in_lpxs
                .width;
            measured <= available_w
        })
    }
}

crate::palette::palette_glue!(CrawradMultiSelectRef, enabled);

impl crate::palette::TakesLook for CrawradMultiSelect {
    fn take_look(&mut self, cx: &mut Cx, look: ListLook) {
        crate::faces::dress(cx, look.face, [&mut self.draw_text]);
        if look.font_size > 0.0 {
            self.draw_text.text_style.font_size = look.font_size;
        }
    }
}

impl CrawradMultiSelectRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_items(&self, cx: &mut Cx, items: &[String]) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.items != items
        {
            inner.items = items.to_vec();
            inner.redraw(cx);
        }
    }

    pub fn set_selected_items(&self, cx: &mut Cx, selected: &[String]) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.selected_items != selected
        {
            inner.selected_items = selected.to_vec();
            inner.redraw(cx);
        }
    }

    pub fn selected_items(&self) -> Vec<String> {
        self.borrow()
            .map(|inner| inner.selected_items.clone())
            .unwrap_or_default()
    }

    pub fn set_text_hint(&self, cx: &mut Cx, hint: &str) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.text_hint != hint
        {
            inner.text_hint = hint.to_string();
            inner.redraw(cx);
        }
    }

    pub fn set_drop_down_count(&self, cx: &mut Cx, count: i64) {
        if let Some(mut inner) = self.borrow_mut() {
            let count = count.max(1) as usize;
            if inner.drop_down_count != count {
                inner.drop_down_count = count;
                inner.redraw(cx);
            }
        }
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut()
            && (!inner.visible_set || inner.visible != visible)
        {
            inner.visible = visible;
            inner.visible_set = true;
            inner.redraw(cx);
        }
    }

    pub fn changed(&self, actions: &Actions) -> bool {
        if let Some(action) = actions.find_widget_action(self.widget_uid()) {
            matches!(action.cast(), CrawradMultiSelectAction::Changed)
        } else {
            false
        }
    }
}

#[cfg(test)]
#[path = "test/multi_select/test.rs"]
mod test;
