//! **A ComboBox component**: a drop-down field with our own list and `DropDownCount`.

use crawrad_runtime::list_selection;
use makepad_widgets::*;

use crate::drop_list::{self, DrawListCaret, DrawListCell, DrawListCheck, ListSheet, Placement};
use crate::list::ListLook;
use crate::list_pointer::{ListPointer, ListPointerReader, scrolled};
use crate::paint::write_within;
use crate::screens::ScreenPlatform;
use crawrad_note::note;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use makepad_draw::shader::std::*;
    use crate::drop_list::*;

    pub CrawradComboBoxBase = {{CrawradComboBox}} {}

    pub CrawradComboBox = <CrawradComboBoxBase> {
        width: Fill, height: Fill,
        sheet: <ListSheet> {}
        text_input: <TextInput> {
            padding: {left: 8.0, top: 4.0, right: 4.0, bottom: 4.0}
            empty_text: ""
            draw_text: {
                text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
            }
        }
        color_field: (CRAWRAD_COLOR_INPUT_BG),
        color_field_border: (CRAWRAD_COLOR_BORDER),
        color_field_border_open: (CRAWRAD_COLOR_TAB_ACTIVE_FG),
        color_item_text: (CRAWRAD_COLOR_TEXT_MAIN),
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
        draw_text: {
            color: (CRAWRAD_COLOR_TEXT_MAIN),
            text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
        }
        draw_text_selected: {
            color: (CRAWRAD_COLOR_TAB_ACTIVE_FG),
            text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
        }
        draw_check: {
            color: (CRAWRAD_COLOR_TAB_ACTIVE_FG)
        }
        draw_chevron: {
            color: (CRAWRAD_COLOR_TEXT_MAIN)
        }
        draw_scroll_track: {
            color: (CRAWRAD_COLOR_TAB_ACTIVE_BG),
            border_color: #00000000,
            radius: 2.0
        }
        draw_scroll_thumb: {
            color: (CRAWRAD_COLOR_SUBTLE_TEXT),
            border_color: #00000000,
            radius: 2.0
        }
    }
}

#[derive(Clone, Debug, DefaultNone)]
pub enum CrawradComboBoxAction {
    Selected(usize),
    TextChanged(String),
    None,
}

/// The least size of the text in a sheet, in points.
pub(crate) const SHEET_FONT_SIZE: f32 = 12.0;

#[note("combo-box-offset-showing")]
pub fn offset_showing(row: usize, offset: usize, rows: usize, len: usize) -> usize {
    if len == 0 || rows == 0 {
        return 0;
    }
    let max_offset = len.saturating_sub(rows);
    let offset = offset.min(max_offset);
    let target_row = row.min(len.saturating_sub(1));
    let adjusted = if target_row < offset {
        target_row
    } else if target_row >= offset + rows {
        target_row + 1 - rows
    } else {
        offset
    };
    adjusted.min(max_offset)
}

#[note("combo-box-thumb")]
pub fn thumb(offset: usize, rows: usize, len: usize, track_h: f64) -> Option<(f64, f64)> {
    if len <= rows || rows == 0 || len == 0 || track_h <= 0.0 {
        return None;
    }
    let thumb_h = track_h * (rows as f64 / len as f64);
    let max_offset = len.saturating_sub(rows);
    let y = if max_offset == 0 {
        0.0
    } else {
        (track_h - thumb_h) * (offset.min(max_offset) as f64 / max_offset as f64)
    };
    Some((y, thumb_h))
}

#[note("combo-box-step")]
pub fn step(hovered: Option<usize>, key: KeyCode, rows: usize, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = len.saturating_sub(1);
    let step_size = rows.max(1);
    match key {
        KeyCode::ArrowUp => match hovered {
            Some(curr) => Some(curr.min(last).saturating_sub(1)),
            None => Some(last),
        },
        KeyCode::ArrowDown => match hovered {
            Some(curr) => Some((curr.min(last) + 1).min(last)),
            None => Some(0),
        },
        KeyCode::PageUp => match hovered {
            Some(curr) => Some(curr.min(last).saturating_sub(step_size)),
            None => Some(0),
        },
        KeyCode::PageDown => match hovered {
            Some(curr) => Some((curr.min(last) + step_size).min(last)),
            None => Some((step_size - 1).min(last)),
        },
        KeyCode::Home => Some(0),
        KeyCode::End => Some(last),
        _ => hovered.map(|curr| curr.min(last)),
    }
}

#[derive(Live, LiveHook, Widget)]
pub struct CrawradComboBox {
    #[walk]
    walk: Walk,
    #[live]
    text_input: TextInput,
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
    draw_scroll_track: DrawListCell,
    #[live]
    draw_scroll_thumb: DrawListCell,
    #[live]
    draw_text: DrawText,
    #[live]
    draw_text_selected: DrawText,
    #[live]
    draw_check: DrawListCheck,
    #[live]
    draw_chevron: DrawListCaret,
    // The theme's own colours: `draw_walk` mixes them with the Inspector's.
    #[live]
    color_field: Vec4,
    #[live]
    color_field_border: Vec4,
    #[live]
    color_field_border_open: Vec4,
    #[live]
    color_item_text: Vec4,
    #[live]
    sheet: ListSheet,
    /// From the border of the field to its text.
    #[live(8.0)]
    text_margin: f64,
    /// What a phone's list is called at its top; empty, it has no title.
    #[live]
    sheet_title: String,
    #[rust]
    pointer: ListPointerReader,
    /// Where the open list was last drawn.
    #[rust]
    place: Placement,
    /// The list has just opened: the next drawing brings the chosen row in sight.
    #[rust]
    reveal: bool,
    #[rust]
    items: Vec<String>,
    #[rust]
    selected: Option<usize>,
    #[rust(8usize)]
    drop_down_count: usize,
    #[rust]
    is_open: bool,
    #[rust]
    hovered_row: Option<usize>,
    #[rust]
    scroll_offset: usize,
    #[rust(true)]
    enabled: bool,
    #[visible]
    #[live(true)]
    // Visibility toggle.
    pub visible: bool,
    #[rust]
    editable: bool,
    #[rust]
    read_only: bool,
    #[rust]
    filtered_indices: Vec<usize>,
    #[area]
    #[rust]
    area: Area,
    #[rust]
    look: ListLook,
    #[live(false)]
    // Disabled controls refuse input; see `enabled::crawrad_disabled`.
    pub disabled: bool,
}

impl Widget for CrawradComboBox {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.disabled {
            // Disabled, refuse input.
            return;
        }
        if !self.visible || !self.enabled {
            // hidden or disabled while open: the list goes with it
            self.close_drop_down(cx);
            return;
        }

        self.follow_open_list(cx);
        if self.is_open && self.sheet.wants_redraw(event) {
            self.redraw(cx);
        }

        let field_rect = self.area.rect(cx);
        let caret_rect = Rect {
            pos: dvec2(
                field_rect.pos.x + (field_rect.size.x - 22.0).max(0.0),
                field_rect.pos.y,
            ),
            size: dvec2(22.0, field_rect.size.y),
        };
        let place = self.place;
        let (visible_count, list_rect) = (place.rows, place.rect);

        if self.is_open {
            if let Event::KeyDown(ke) = event {
                match ke.key_code {
                    KeyCode::Escape => {
                        self.close_drop_down(cx);
                        return;
                    }
                    KeyCode::ReturnKey => {
                        if self.read_only {
                            self.close_drop_down(cx);
                        } else if let Some(row) = self.hovered_row {
                            self.pick_item(cx, scope, row);
                        } else {
                            if self.editable {
                                let typed = self.text_input.text();
                                self.selected = self.items.iter().position(|it| it == &typed);
                            }
                            self.close_drop_down(cx);
                        }
                        return;
                    }
                    key => {
                        if let Some(next) =
                            step(self.hovered_row, key, visible_count, self.rows_count())
                        {
                            if self.hovered_row != Some(next) {
                                self.hovered_row = Some(next);
                                self.scroll_offset = offset_showing(
                                    next,
                                    self.scroll_offset,
                                    visible_count,
                                    self.rows_count(),
                                );
                                self.redraw(cx);
                            }
                            return;
                        }
                    }
                }
            }

            if let Event::Scroll(se) = event
                && list_rect.contains(se.abs)
                && self.rows_count() > visible_count
            {
                if se.scroll.y > 0.0 {
                    if self.scroll_offset + visible_count < self.rows_count() {
                        self.scroll_offset += 1;
                        self.redraw(cx);
                    }
                } else if se.scroll.y < 0.0 && self.scroll_offset > 0 {
                    self.scroll_offset -= 1;
                    self.redraw(cx);
                }
            }

            let step = self.pointer.read(event, place.row_h);
            let (offset, len) = (self.scroll_offset, self.rows_count());
            let row_at = |abs: DVec2| {
                place
                    .row_at(abs)
                    .map(|row| row + offset)
                    .filter(|row| *row < len)
            };

            match step {
                // the mouse moves the highlight only over a row: leaving the list
                // keeps it, so the arrow keys go on from the row last shown
                Some(ListPointer::Hover(at)) => {
                    if let Some(row) = row_at(at)
                        && self.hovered_row != Some(row)
                    {
                        self.hovered_row = Some(row);
                        self.redraw(cx);
                    }
                }
                Some(ListPointer::Pick(at)) => {
                    if let Some(row_idx) = row_at(at) {
                        self.pick_item(cx, scope, row_idx);
                        return;
                    } else if !list_rect.contains(at)
                        && (place.sheet || caret_rect.contains(at) || !field_rect.contains(at))
                    {
                        self.close_drop_down(cx);
                        return;
                    }
                }
                Some(ListPointer::Scroll { from, rows }) if list_rect.contains(from) => {
                    if rows < 0 && place.is_pulled_from(from, len) {
                        self.close_drop_down(cx);
                        return;
                    }
                    let offset =
                        scrolled(self.scroll_offset, rows, visible_count, self.rows_count());
                    if offset != self.scroll_offset {
                        self.scroll_offset = offset;
                        self.redraw(cx);
                    }
                }
                _ => {}
            }

            // a sheet may lie over the field: a tap on a row is not one on it
            if !self.editable
                && !place.sheet
                && matches!(event.hits(cx, self.area), Hit::FingerUp(fe) if field_rect.contains(fe.abs))
            {
                self.close_drop_down(cx);
                return;
            }
        } else if self.editable {
            if let Some(ListPointer::Pick(at)) = self.pointer.read(event, place.row_h)
                && caret_rect.contains(at)
                && !drop_list::took_event(cx)
            {
                self.filtered_indices = (0..self.items.len()).collect();
                self.open_drop_down(cx);
                return;
            }
        } else if matches!(event.hits(cx, self.area), Hit::FingerUp(fe) if field_rect.contains(fe.abs))
        {
            self.open_drop_down(cx);
            return;
        }

        if self.editable {
            if let Event::MouseDown(me) = event
                && field_rect.contains(me.abs)
                && !caret_rect.contains(me.abs)
            {
                self.text_input.set_key_focus(cx);
            }
            let text_before = self.text_input.text();
            self.text_input.handle_event(cx, event, scope);
            let text_after = self.text_input.text();
            if !self.read_only && text_after != text_before {
                self.filtered_indices = list_selection::matching(&self.items, &text_after);
                if !self.filtered_indices.is_empty() {
                    self.is_open = true;
                    self.hovered_row = Some(0);
                    self.scroll_offset = 0;
                    drop_list::opened(cx, self.widget_uid());
                } else {
                    self.close_drop_down(cx);
                }
                cx.widget_action(
                    self.widget_uid(),
                    &scope.path,
                    CrawradComboBoxAction::TextChanged(text_after),
                );
                self.redraw(cx);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            // Invisible, skip draw.
            return DrawStep::done();
        }
        self.follow_open_list(cx);

        let font_size = if self.look.font_size > 0.0 {
            self.look.font_size
        } else {
            9.0
        };
        let font_px = crawrad_component::text_line::font_px(font_size);

        let field_fill = if self.look.background[3] > 0.0 {
            let [r, g, b, a] = self.look.background;
            vec4(r, g, b, a)
        } else {
            self.color_field
        };

        let field_border = if self.is_open {
            self.color_field_border_open
        } else {
            self.color_field_border
        };

        let field_text_color = if self.look.text != [0, 0, 0, 0] {
            let [r, g, b, a] = self.look.text;
            vec4(
                r as f32 / 255.0,
                g as f32 / 255.0,
                b as f32 / 255.0,
                a as f32 / 255.0,
            )
        } else {
            self.color_item_text
        };

        let alpha_factor = if self.enabled { 1.0 } else { 0.5 };

        self.draw_field.color = vec4(
            field_fill.x,
            field_fill.y,
            field_fill.z,
            field_fill.w * alpha_factor,
        );
        self.draw_field.border_color = vec4(
            field_border.x,
            field_border.y,
            field_border.z,
            field_border.w * alpha_factor,
        );

        self.draw_field.begin(cx, walk, Layout::default());
        let field_rect = cx.turtle().rect();
        self.draw_field.end(cx);
        self.area = self.draw_field.area();

        let field_h = field_rect.size.y as f32;
        let text_top = field_rect.pos.y as f32
            + crawrad_component::text_line::cap_centred_top(field_h, font_px);

        if self.editable {
            let input_walk = Walk {
                abs_pos: Some(dvec2(field_rect.pos.x, field_rect.pos.y)),
                width: Size::Fixed((field_rect.size.x - 22.0).max(0.0)),
                height: Size::Fixed(field_rect.size.y),
                margin: Margin::default(),
            };
            let _ = self.text_input.draw_walk(cx, _scope, input_walk);
        } else {
            let selected_text = self
                .selected
                .and_then(|idx| self.items.get(idx))
                .map(|s| s.as_str())
                .unwrap_or("");

            self.draw_text.color = vec4(
                field_text_color.x,
                field_text_color.y,
                field_text_color.z,
                field_text_color.w * alpha_factor,
            );
            // the text stops where the arrow begins, as in the designer
            write_within(
                cx,
                &mut self.draw_text,
                dvec2(field_rect.pos.x + self.text_margin, text_top as f64),
                field_rect.size.x - 18.0 - 2.0 - self.text_margin,
                selected_text,
            );
        }

        let caret = Rect {
            pos: dvec2(
                field_rect.pos.x + field_rect.size.x - 18.0,
                field_rect.pos.y + field_rect.size.y * 0.5 - 3.0,
            ),
            size: dvec2(9.0, 6.0),
        };
        self.draw_chevron.color = vec4(
            field_text_color.x,
            field_text_color.y,
            field_text_color.z,
            field_text_color.w * alpha_factor,
        );
        self.draw_chevron.draw_abs(cx, caret);

        if self.is_open && self.rows_count() > 0 {
            self.draw_open_list(cx, field_rect, font_size);
        }

        DrawStep::done()
    }
}

impl CrawradComboBox {
    fn rows_count(&self) -> usize {
        if self.editable {
            self.filtered_indices.len()
        } else {
            self.items.len()
        }
    }

    fn item_index_at(&self, row_idx: usize) -> Option<usize> {
        if self.editable {
            self.filtered_indices.get(row_idx).copied()
        } else if row_idx < self.items.len() {
            Some(row_idx)
        } else {
            None
        }
    }

    /// Where the list goes: a sheet on a phone, or hanging from the field. One
    /// that is typed into keeps its list by the text it filters.
    fn list_placement(&self, window: DVec2, field: Rect) -> Placement {
        let len = self.rows_count();
        if !self.editable && drop_list::is_phone(ScreenPlatform::current(), window.x) {
            drop_list::sheet(window, !self.sheet_title.is_empty(), len)
        } else {
            drop_list::hanging(field, window, self.drop_down_count, len)
        }
    }

    /// Back, or another list that opened, closed this one.
    fn follow_open_list(&mut self, cx: &mut Cx) {
        if self.is_open && !drop_list::is_open_for(self.widget_uid()) {
            self.close_drop_down(cx);
        }
    }

    fn draw_open_list(&mut self, cx: &mut Cx2d, field: Rect, font_size: f32) {
        let len = self.rows_count();
        let place = self.list_placement(cx.current_pass_size(), field);
        self.place = place;
        self.scroll_offset = match self.selected {
            Some(row) if std::mem::take(&mut self.reveal) && !self.editable => {
                offset_showing(row, 0, place.rows, len)
            }
            _ => self.scroll_offset.min(len.saturating_sub(place.rows)),
        };

        drop_list::begin_over(cx, &mut self.draw_list);
        let place = if place.sheet {
            let moving = self.sheet.draw_back(cx, place);
            let title = std::mem::take(&mut self.sheet_title);
            self.sheet.draw_header(cx, moving, &title, "");
            self.sheet_title = title;
            moving
        } else {
            self.draw_list_bg.draw_abs(cx, place.rect);
            place
        };
        let (list_rect, row_h) = (place.rect, place.row_h);
        let row_y = |i: usize| place.rows_top + i as f64 * row_h;
        // a sheet's highlight goes from edge to edge, and its text is larger
        let (pad, text_x, check_size, check_gap, points) = if place.sheet {
            (0.0, 18.0, 16.0, 18.0, font_size.max(SHEET_FONT_SIZE))
        } else {
            (4.0, 10.0, 12.0, 4.0, font_size)
        };
        let font_px = crawrad_component::text_line::font_px(points);
        let has_scroll_bar = len > place.rows;
        let bar_w = if has_scroll_bar { 8.0 } else { 0.0 };
        let row_w = (list_rect.size.x - 2.0 * pad - bar_w).max(1.0);

        if let Some(hovered) = self.hovered_row
            && hovered >= self.scroll_offset
            && hovered < self.scroll_offset + place.rows
        {
            let row_rect = Rect {
                pos: dvec2(list_rect.pos.x + pad, row_y(hovered - self.scroll_offset)),
                size: dvec2(row_w, row_h),
            };
            self.draw_item_hover.draw_abs(cx, row_rect);
        }

        if has_scroll_bar {
            let track_x = list_rect.pos.x + list_rect.size.x - 8.0;
            let track_y = place.rows_top;
            let track_h = (place.rows as f64 * row_h).max(1.0);
            let track_rect = Rect {
                pos: dvec2(track_x, track_y),
                size: dvec2(4.0, track_h),
            };
            self.draw_scroll_track.draw_abs(cx, track_rect);

            if let Some((thumb_y, thumb_h)) = thumb(self.scroll_offset, place.rows, len, track_h) {
                let thumb_rect = Rect {
                    pos: dvec2(track_x, track_y + thumb_y),
                    size: dvec2(4.0, thumb_h),
                };
                self.draw_scroll_thumb.draw_abs(cx, thumb_rect);
            }
        }

        self.draw_text.color = self.color_item_text;
        self.draw_text.text_style.font_size = points;
        self.draw_text_selected.text_style.font_size = points;
        for i in 0..place.rows {
            let Some(item_idx) = self.item_index_at(self.scroll_offset + i) else {
                break;
            };
            let top = row_y(i)
                + f64::from(crawrad_component::text_line::cap_centred_top(
                    row_h as f32,
                    font_px,
                ));
            let at = dvec2(list_rect.pos.x + text_x, top);
            let room = pad + row_w - check_gap - text_x;
            if self.selected == Some(item_idx) {
                let check_rect = Rect {
                    pos: dvec2(
                        list_rect.pos.x + pad + row_w - check_size - check_gap,
                        row_y(i) + (row_h - check_size) * 0.5,
                    ),
                    size: dvec2(check_size, check_size),
                };
                self.draw_check.draw_abs(cx, check_rect);
                let room = room - check_size - check_gap;
                let pen = &mut self.draw_text_selected;
                write_within(cx, pen, at, room, &self.items[item_idx]);
            } else {
                write_within(cx, &mut self.draw_text, at, room, &self.items[item_idx]);
            }
        }
        self.draw_text.text_style.font_size = font_size;
        self.draw_text_selected.text_style.font_size = font_size;

        drop_list::end_over(cx, &mut self.draw_list, self.draw_field.area(), field);
    }

    fn open_drop_down(&mut self, cx: &mut Cx) {
        self.is_open = true;
        self.pointer.reset();
        self.sheet.restart();
        self.reveal = true;
        self.scroll_offset = 0;
        self.hovered_row = if self.editable {
            (self.rows_count() > 0).then_some(0)
        } else {
            self.selected
        };
        drop_list::opened(cx, self.widget_uid());
        cx.sweep_lock(self.draw_field.area());
        if !self.editable {
            cx.set_key_focus(self.area);
        }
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

    fn pick_item(&mut self, cx: &mut Cx, scope: &mut Scope, row_idx: usize) {
        if self.read_only {
            self.close_drop_down(cx);
            return;
        }
        if let Some(item_idx) = self.item_index_at(row_idx) {
            self.selected = Some(item_idx);
            if self.editable {
                let picked_text = self.items[item_idx].clone();
                self.text_input.set_text(cx, &picked_text);
                self.filtered_indices = list_selection::matching(&self.items, &picked_text);
            }
            cx.widget_action(
                self.widget_uid(),
                &scope.path,
                CrawradComboBoxAction::Selected(item_idx),
            );
            self.close_drop_down(cx);
        }
    }
}

crate::palette::palette_glue!(CrawradComboBoxRef, enabled);

impl crate::palette::TakesLook for CrawradComboBox {
    // the colours are the look's at draw time (`draw_walk`); only the font is kept
    fn take_look(&mut self, cx: &mut Cx, look: ListLook) {
        crate::faces::dress(
            cx,
            look.face,
            [&mut self.draw_text, &mut self.draw_text_selected],
        );
        let over = crate::faces::over(cx, look.face);
        if !over.is_empty() {
            self.text_input.apply_over(cx, &over);
        }
        if look.font_size > 0.0 {
            self.draw_text.text_style.font_size = look.font_size;
            self.draw_text_selected.text_style.font_size = look.font_size;
            self.text_input.apply_over(
                cx,
                live! {
                    draw_text: {
                        text_style: { font_size: (look.font_size) }
                    }
                },
            );
        }
    }
}

impl CrawradComboBoxRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }

    /// Sets the drop-down items, retaining valid selection index.
    pub fn set_items(&self, cx: &mut Cx, items: &[String]) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.items != items
        {
            inner.items = items.to_vec();
            if inner.editable {
                let current_text = inner.text_input.text();
                inner.filtered_indices = list_selection::matching(&inner.items, &current_text);
            }
            if let Some(sel) = inner.selected
                && sel >= inner.items.len()
            {
                inner.selected = None;
            }
            inner.redraw(cx);
        }
    }

    /// Sets the selected item index.
    pub fn set_selected(&self, cx: &mut Cx, selected: Option<usize>) {
        if let Some(mut inner) = self.borrow_mut() {
            let valid = selected.filter(|i| *i < inner.items.len());
            if inner.selected != valid {
                inner.selected = valid;
                if inner.editable
                    && let Some(idx) = valid
                {
                    let text = inner.items[idx].clone();
                    inner.text_input.set_text(cx, &text);
                    inner.filtered_indices = list_selection::matching(&inner.items, &text);
                }
                inner.redraw(cx);
            }
        }
    }

    /// Sets whether the drop-down is editable (DropDown) or pick-only.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// combo_box.set_editable(cx, true);
    /// ```
    pub fn set_editable(&self, cx: &mut Cx, editable: bool) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.editable != editable
        {
            inner.editable = editable;
            if editable {
                let current_text = inner.text_input.text();
                inner.filtered_indices = list_selection::matching(&inner.items, &current_text);
            }
            inner.redraw(cx);
        }
    }

    /// Whether the combo box is read-only.
    pub fn is_read_only(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.read_only)
    }

    /// Sets whether the combo box is read-only: refuses text edits and item
    /// selection changes without disabling, greying, or blocking text selection
    /// and copy.
    pub fn set_read_only(&self, cx: &mut Cx, read_only: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            if inner.text_input.is_read_only() != read_only {
                inner.text_input.set_is_read_only(cx, read_only);
            }
            if inner.read_only != read_only {
                inner.read_only = read_only;
                if read_only {
                    inner.close_drop_down(cx);
                }
                inner.redraw(cx);
            }
        }
    }

    /// Sets the text box text when different, avoiding cursor reset while typing.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// combo_box.set_text(cx, "hello");
    /// ```
    pub fn set_text(&self, cx: &mut Cx, text: &str) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.text_input.text() != text
        {
            inner.text_input.set_text(cx, text);
            if inner.editable {
                inner.filtered_indices = list_selection::matching(&inner.items, text);
            }
            inner.redraw(cx);
        }
    }

    /// Returns the updated text from actions if text changed.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// if let Some(text) = combo_box.text_changed(actions) {
    ///     println!("{text}");
    /// }
    /// ```
    pub fn text_changed(&self, actions: &Actions) -> Option<String> {
        if let Some(action) = actions.find_widget_action(self.widget_uid()) {
            match action.cast() {
                CrawradComboBoxAction::TextChanged(s) => Some(s),
                _ => None,
            }
        } else {
            None
        }
    }

    /// Returns the selected item index from widget actions.
    pub fn selected(&self, actions: &Actions) -> Option<usize> {
        if let Some(action) = actions.find_widget_action(self.widget_uid()) {
            match action.cast() {
                CrawradComboBoxAction::Selected(i) => Some(i),
                _ => None,
            }
        } else {
            None
        }
    }

    /// Returns the currently selected item index.
    pub fn selected_item(&self) -> Option<usize> {
        self.borrow().and_then(|inner| inner.selected)
    }

    /// Sets maximum rows shown in drop-down; zero means no limit.
    pub fn set_drop_down_count(&self, cx: &mut Cx, count: i64) {
        if let Some(mut inner) = self.borrow_mut() {
            let count = count.max(0) as usize;
            if inner.drop_down_count != count {
                inner.drop_down_count = count;
                inner.redraw(cx);
            }
        }
    }
}

#[cfg(test)]
#[path = "test/combo_box/test.rs"]
mod test;
