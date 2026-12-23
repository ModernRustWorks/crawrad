//! **A Pagination component**: a row of page buttons.

use makepad_widgets::*;

use crate::components::comum::{MAKEPAD_BORDER, MAKEPAD_TEXT};
use crate::list::ListLook;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use makepad_draw::shader::std::*;

    // A page cell: a rounded box filled with `color` and outlined with
    // `border_color` (a plain DrawQuad has no colour and paints red)
    pub DrawPageCell = {{DrawPageCell}} {
        fn pixel(self) -> vec4 {
            let sdf = Sdf2d::viewport(self.pos * self.rect_size);
            sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 3.0);
            sdf.fill_keep(self.color);
            sdf.stroke(self.border_color, 1.0);
            return sdf.result;
        }
    }

    pub CrawradPaginationBase = {{CrawradPagination}} {}

    pub CrawradPagination = <CrawradPaginationBase> {
        light_page: (CRAWRAD_LIGHT_PAGE),
        width: Fill, height: Fill,
        draw_cell: {
            color: #00000000,
            border_color: (CRAWRAD_COLOR_BORDER)
        }
        draw_cell_current: {
            color: #3a598c,
            border_color: #3a598c
        }
        draw_cell_hover: {
            color: #00000000,
            border_color: (CRAWRAD_COLOR_TAB_ACTIVE_FG)
        }
        draw_text: {
            color: (CRAWRAD_COLOR_TEXT_MAIN),
            text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
        }
        draw_current: {
            color: #ffffff,
            text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
        }
        draw_disabled: {
            color: (CRAWRAD_COLOR_SUBTLE_TEXT),
            text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
        }
    }
}

pub const PAGINATION_CELL: f32 = 28.0;
pub const PAGINATION_GAP: f32 = 4.0;

#[crawrad_note::note("pagination-pageslot")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageSlot {
    Prev,
    Page(usize),
    Gap,
    Next,
}

#[crawrad_note::note("pagination-pagination-slots")]
pub fn pagination_slots(
    page_count: usize,
    page_index: usize,
    max_buttons: usize,
    arrows: bool,
) -> Vec<PageSlot> {
    if page_count == 0 {
        return Vec::new();
    }
    let page_index = page_index.min(page_count - 1);
    let max_b = max_buttons.max(5);

    if page_count <= max_b {
        let mut slots = Vec::with_capacity(page_count + if arrows { 2 } else { 0 });
        if arrows {
            slots.push(PageSlot::Prev);
        }
        for i in 0..page_count {
            slots.push(PageSlot::Page(i));
        }
        if arrows {
            slots.push(PageSlot::Next);
        }
        return slots;
    }

    let mid_count = max_b - 4;
    let half_left = mid_count / 2;
    let half_right = mid_count - half_left - 1;

    let mut page_slots = Vec::with_capacity(max_b);
    if page_index <= half_left + 2 {
        for i in 0..(max_b - 2) {
            page_slots.push(PageSlot::Page(i));
        }
        page_slots.push(PageSlot::Gap);
        page_slots.push(PageSlot::Page(page_count - 1));
    } else if page_index + half_right >= page_count - 3 {
        page_slots.push(PageSlot::Page(0));
        page_slots.push(PageSlot::Gap);
        for i in (page_count - (max_b - 2))..page_count {
            page_slots.push(PageSlot::Page(i));
        }
    } else {
        page_slots.push(PageSlot::Page(0));
        page_slots.push(PageSlot::Gap);
        let start_mid = page_index - half_left;
        let end_mid = page_index + half_right;
        for i in start_mid..=end_mid {
            page_slots.push(PageSlot::Page(i));
        }
        page_slots.push(PageSlot::Gap);
        page_slots.push(PageSlot::Page(page_count - 1));
    }

    let mut slots = Vec::with_capacity(page_slots.len() + if arrows { 2 } else { 0 });
    if arrows {
        slots.push(PageSlot::Prev);
    }
    slots.extend(page_slots);
    if arrows {
        slots.push(PageSlot::Next);
    }
    slots
}

/// Computes `(x_offset, cell_width)` for every pagination slot so that all slots
/// fit inside `avail_w` without truncating buttons when the control is taller or
/// narrower than the sum of natural cell widths.
pub fn pagination_slot_layout(avail_w: f32, rect_h: f32, text_widths: &[f32]) -> Vec<(f32, f32)> {
    if text_widths.is_empty() || avail_w <= 0.0 {
        return Vec::new();
    }
    let base = PAGINATION_CELL.min(rect_h.max(1.0));
    let natural: Vec<f32> = text_widths.iter().map(|&tw| base.max(tw + 8.0)).collect();
    let gap_count = text_widths.len().saturating_sub(1) as f32;
    let natural_total: f32 = natural.iter().sum::<f32>() + gap_count * PAGINATION_GAP;
    let scale = if natural_total > avail_w && natural_total > 0.0 {
        avail_w / natural_total
    } else {
        1.0
    };
    let gap = PAGINATION_GAP * scale;
    let mut x = 0.0f32;
    let mut out = Vec::with_capacity(text_widths.len());
    for w in natural {
        let cell_w = w * scale;
        out.push((x, cell_w));
        x += cell_w + gap;
    }
    out
}

/// Pure decision for infinite scroll: whether drawing up to item index `last_drawn`
/// of `n` real items should schedule a `ReachedEnd` signal.
pub fn should_signal_end(last_drawn: usize, n: usize, load_more: bool, pending: bool) -> bool {
    load_more && !pending && n > 0 && last_drawn + 1 >= n
}

/// Updates `(load_more, end_pending)` when `set_load_more` is called; clears `end_pending`
/// so the next page can signal again, and returns whether a redraw is needed.
pub fn set_load_more_state(load_more: &mut bool, end_pending: &mut bool, next: bool) -> bool {
    let changed = *load_more != next || *end_pending;
    *load_more = next;
    *end_pending = false;
    changed
}

/// What a list keeps to page itself: whether more pages exist, whether it has
/// already asked for the next one, and the frame on which it says so (an
/// action raised while drawing would be lost, so it waits one frame).
#[derive(Clone, Copy, Debug, Default)]
pub struct LoadMore {
    on: bool,
    pending: bool,
    frame: NextFrame,
}

impl LoadMore {
    /// Whether the list draws its "Loading more…" footer and watches its end.
    pub fn on(&self) -> bool {
        self.on
    }

    /// Whether the end was already reported and the next page has not come.
    pub fn pending(&self) -> bool {
        self.pending
    }

    /// The Pagination's answer; true when the list must redraw.
    pub fn set(&mut self, next: bool) -> bool {
        set_load_more_state(&mut self.on, &mut self.pending, next)
    }

    /// Asks for the frame on which the end is reported.
    pub fn request(&mut self, cx: &mut Cx) {
        self.pending = true;
        self.frame = cx.new_next_frame();
    }

    /// Whether this event is the frame [`LoadMore::request`] asked for.
    pub fn fired(&self, event: &Event) -> bool {
        self.frame.is_event(event).is_some()
    }
}

/// Compact page indicator label for phones when Pagination is not linked to a list.
pub fn phone_page_label(page_index: usize, page_count: usize) -> String {
    let count = page_count.max(1);
    let current = page_index.min(count - 1) + 1;
    format!("{current} / {count}")
}

/// Touch-target layout `(prev_x, arrow_w, next_x, arrow_w)` for compact phone Pagination.
pub fn phone_compact_arrows(avail_w: f32) -> (f32, f32, f32) {
    let arrow_w = (crate::drop_list::TOUCH_TARGET as f32)
        .min(avail_w * 0.5)
        .max(0.0);
    let next_x = (avail_w - arrow_w).max(0.0);
    (0.0, arrow_w, next_x)
}

#[crawrad_note::note("pagination-drawpagecell")]
#[derive(Live, LiveHook, LiveRegister)]
#[repr(C)]
pub struct DrawPageCell {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub color: Vec4,
    #[live]
    pub border_color: Vec4,
}

#[crawrad_note::note("pagination-crawradpaginationaction")]
#[derive(Clone, Debug, DefaultNone)]
pub enum CrawradPaginationAction {
    Changed(usize),
    None,
}

#[crawrad_note::note("pagination-crawradpagination")]
#[derive(Live, LiveHook, Widget)]
pub struct CrawradPagination {
    #[walk]
    walk: Walk,
    #[redraw]
    #[live]
    draw_cell: DrawPageCell,
    #[live]
    draw_cell_current: DrawPageCell,
    #[live]
    draw_cell_hover: DrawPageCell,
    #[live]
    draw_text: DrawText,
    #[live]
    draw_current: DrawText,
    #[live]
    draw_disabled: DrawText,
    /// 1 on the light page (`CRAWRAD_LIGHT_PAGE`), for the colours picked while drawing.
    #[live]
    light_page: f32,
    #[rust]
    page_count: usize,
    #[rust]
    page_index: usize,
    #[rust]
    max_buttons: usize,
    #[rust]
    show_arrows: bool,
    #[rust]
    hovered: Option<usize>,
    /// Born enabled, like a Button: a host that never calls `set_enabled`
    /// still gets clicks (the Build dialog's chips ignored every one).
    #[rust(true)]
    enabled: bool,
    #[rust]
    visible: bool,
    #[rust]
    visible_set: bool,
    #[rust]
    linked: bool,
    #[rust]
    phone: bool,
    #[area]
    #[rust]
    area: Area,
    /// Font size, text colour and background colour from the Inspector;
    /// zero values keep the theme's.
    #[rust]
    look: ListLook,
}

impl Widget for CrawradPagination {
    crate::crawrad_disabled!(enabled);

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.enabled || (self.visible_set && !self.visible) || (self.phone && self.linked) {
            return;
        }
        let page_count = self.effective_page_count();
        if self.phone {
            match event.hits(cx, self.area) {
                Hit::FingerHoverIn(fe) | Hit::FingerHoverOver(fe) => {
                    let slot = self.compact_arrow(cx, fe.abs, page_count).map(|(s, _)| s);
                    self.set_hovered(cx, slot);
                }
                Hit::FingerHoverOut(_) => self.set_hovered(cx, None),
                Hit::FingerUp(fe) if fe.is_over && fe.is_primary_hit() => {
                    if let Some((_, idx)) = self.compact_arrow(cx, fe.abs, page_count) {
                        self.page_index = idx;
                        cx.widget_action(
                            self.widget_uid(),
                            &scope.path,
                            CrawradPaginationAction::Changed(idx),
                        );
                        self.redraw(cx);
                    }
                }
                _ => {}
            }
            return;
        }
        let max_buttons = self.effective_max_buttons();
        let slots = pagination_slots(page_count, self.page_index, max_buttons, self.show_arrows);

        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(fe) | Hit::FingerHoverOver(fe) => {
                let r = self.area.rect(cx);
                let rel_x = (fe.abs.x - r.pos.x) as f32;
                let rel_y = (fe.abs.y - r.pos.y) as f32;
                let h = r.size.y as f32;

                let mut hovered_slot = None;
                if rel_y >= 0.0 && rel_y <= h {
                    let text_widths: Vec<f32> = slots
                        .iter()
                        .map(|slot| {
                            let label = match slot {
                                PageSlot::Prev => "‹".to_string(),
                                PageSlot::Next => "›".to_string(),
                                PageSlot::Gap => "…".to_string(),
                                PageSlot::Page(p) => (p + 1).to_string(),
                            };
                            self.measure_text_width(cx, &label)
                        })
                        .collect();
                    let layout = pagination_slot_layout(r.size.x as f32, h, &text_widths);
                    for (slot_idx, (slot, (x, cell_w))) in
                        slots.iter().zip(layout.iter().copied()).enumerate()
                    {
                        if rel_x >= x && rel_x < x + cell_w {
                            let is_clickable = match slot {
                                PageSlot::Prev => self.page_index > 0,
                                PageSlot::Next => self.page_index + 1 < page_count,
                                PageSlot::Page(_) => true,
                                PageSlot::Gap => false,
                            };
                            if is_clickable {
                                hovered_slot = Some(slot_idx);
                            }
                            break;
                        }
                    }
                }
                if self.hovered != hovered_slot {
                    self.hovered = hovered_slot;
                    self.redraw(cx);
                }
            }
            Hit::FingerHoverOut(_) if self.hovered.is_some() => {
                self.hovered = None;
                self.redraw(cx);
            }
            Hit::FingerUp(fe) => {
                if !fe.is_over || !fe.is_primary_hit() {
                    return;
                }
                let r = self.area.rect(cx);
                let rel_x = (fe.abs.x - r.pos.x) as f32;
                let rel_y = (fe.abs.y - r.pos.y) as f32;
                let h = r.size.y as f32;

                if rel_y >= 0.0 && rel_y <= h {
                    let text_widths: Vec<f32> = slots
                        .iter()
                        .map(|slot| {
                            let label = match slot {
                                PageSlot::Prev => "‹".to_string(),
                                PageSlot::Next => "›".to_string(),
                                PageSlot::Gap => "…".to_string(),
                                PageSlot::Page(p) => (p + 1).to_string(),
                            };
                            self.measure_text_width(cx, &label)
                        })
                        .collect();
                    let layout = pagination_slot_layout(r.size.x as f32, h, &text_widths);
                    for (slot, (x, cell_w)) in slots.iter().zip(layout.iter().copied()) {
                        if rel_x >= x && rel_x < x + cell_w {
                            let new_index = match slot {
                                PageSlot::Prev if self.page_index > 0 => Some(self.page_index - 1),
                                PageSlot::Next if self.page_index + 1 < page_count => {
                                    Some(self.page_index + 1)
                                }
                                PageSlot::Page(p) => Some(*p),
                                _ => None,
                            };
                            if let Some(idx) = new_index
                                && idx != self.page_index
                            {
                                self.page_index = idx;
                                cx.widget_action(
                                    self.widget_uid(),
                                    &scope.path,
                                    CrawradPaginationAction::Changed(idx),
                                );
                                self.redraw(cx);
                            }
                            return;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if self.visible_set && !self.visible {
            return DrawStep::done();
        }
        self.phone = crate::drop_list::is_phone(
            crate::screens::ScreenPlatform::current(),
            cx.current_pass_size().x,
        );
        if self.phone && self.linked {
            return DrawStep::done();
        }
        let rect = cx.walk_turtle_with_area(&mut self.area, walk);
        let page_count = self.effective_page_count();
        let max_buttons = self.effective_max_buttons();
        let slots = pagination_slots(page_count, self.page_index, max_buttons, self.show_arrows);

        let alpha = if self.enabled { 1.0 } else { 0.5 };

        let look = self.look;
        let font_size = if look.font_size > 0.0 {
            look.font_size
        } else {
            9.0
        };
        let font_px = crawrad_component::text_line::font_px(font_size);
        let height = rect.size.y as f32;
        let text_top = f64::from(crawrad_component::text_line::cap_centred_top(
            height, font_px,
        ));

        if look.font_size > 0.0 {
            self.draw_text.text_style.font_size = look.font_size;
            self.draw_current.text_style.font_size = look.font_size;
            self.draw_disabled.text_style.font_size = look.font_size;
        }

        let mut current_fg = vec4(1.0, 1.0, 1.0, alpha);
        let mut normal_fg = crate::page_vec4(self.light_page, MAKEPAD_TEXT, alpha);
        let disabled_fg = crate::page_vec4(self.light_page, MAKEPAD_BORDER, alpha);

        if look.text[3] > 0 {
            let custom_fg = vec4(
                f32::from(look.text[0]) / 255.0,
                f32::from(look.text[1]) / 255.0,
                f32::from(look.text[2]) / 255.0,
                f32::from(look.text[3]) / 255.0 * alpha,
            );
            normal_fg = custom_fg;
            current_fg = custom_fg;
        }

        self.draw_text.color = normal_fg;
        self.draw_current.color = current_fg;
        self.draw_disabled.color = disabled_fg;

        if self.phone {
            let (prev_x, arrow_w, next_x) = phone_compact_arrows(rect.size.x as f32);
            let prev_rect = Rect {
                pos: dvec2(rect.pos.x + prev_x as f64, rect.pos.y),
                size: dvec2(arrow_w as f64, rect.size.y),
            };
            let next_rect = Rect {
                pos: dvec2(rect.pos.x + next_x as f64, rect.pos.y),
                size: dvec2(arrow_w as f64, rect.size.y),
            };
            let prev_w = self.measure_text_width(cx, "‹");
            let prev_pos = dvec2(
                prev_rect.pos.x + (prev_rect.size.x - prev_w as f64) * 0.5,
                prev_rect.pos.y + text_top,
            );
            if self.page_index == 0 {
                self.draw_cell.draw_abs(cx, prev_rect);
                self.draw_disabled.draw_abs(cx, prev_pos, "‹");
            } else if self.hovered == Some(0) {
                self.draw_cell_hover.draw_abs(cx, prev_rect);
                self.draw_text.draw_abs(cx, prev_pos, "‹");
            } else {
                self.draw_cell.draw_abs(cx, prev_rect);
                self.draw_text.draw_abs(cx, prev_pos, "‹");
            }

            let label = phone_page_label(self.page_index, page_count);
            let label_w = self.measure_text_width(cx, &label);
            let label_pos = dvec2(
                rect.pos.x + (rect.size.x - label_w as f64) * 0.5,
                rect.pos.y + text_top,
            );
            self.draw_text.draw_abs(cx, label_pos, &label);

            let next_w = self.measure_text_width(cx, "›");
            let next_pos = dvec2(
                next_rect.pos.x + (next_rect.size.x - next_w as f64) * 0.5,
                next_rect.pos.y + text_top,
            );
            if self.page_index + 1 >= page_count {
                self.draw_cell.draw_abs(cx, next_rect);
                self.draw_disabled.draw_abs(cx, next_pos, "›");
            } else if self.hovered == Some(1) {
                self.draw_cell_hover.draw_abs(cx, next_rect);
                self.draw_text.draw_abs(cx, next_pos, "›");
            } else {
                self.draw_cell.draw_abs(cx, next_rect);
                self.draw_text.draw_abs(cx, next_pos, "›");
            }
            return DrawStep::done();
        }

        let labels: Vec<String> = slots
            .iter()
            .map(|slot| match slot {
                PageSlot::Prev => "‹".to_string(),
                PageSlot::Next => "›".to_string(),
                PageSlot::Gap => "…".to_string(),
                PageSlot::Page(p) => (p + 1).to_string(),
            })
            .collect();
        let text_widths: Vec<f32> = labels
            .iter()
            .map(|label| self.measure_text_width(cx, label))
            .collect();
        let layout = pagination_slot_layout(rect.size.x as f32, height, &text_widths);

        for (slot_idx, (((slot, label), text_w), (x, cell_w))) in slots
            .iter()
            .zip(labels.iter())
            .zip(text_widths.iter().copied())
            .zip(layout.iter().copied())
            .enumerate()
        {
            let cell_rect = Rect {
                pos: dvec2(rect.pos.x + x as f64, rect.pos.y),
                size: dvec2(cell_w as f64, rect.size.y),
            };

            let text_x = cell_rect.pos.x + (cell_rect.size.x - text_w as f64) * 0.5;
            let text_pos = dvec2(text_x, cell_rect.pos.y + text_top);

            match slot {
                PageSlot::Page(p) if *p == self.page_index => {
                    self.draw_cell_current.draw_abs(cx, cell_rect);
                    self.draw_current.draw_abs(cx, text_pos, label);
                    self.draw_current
                        .draw_abs(cx, dvec2(text_pos.x + 0.5, text_pos.y), label);
                }
                PageSlot::Gap => {
                    self.draw_disabled.draw_abs(cx, text_pos, label);
                }
                PageSlot::Prev => {
                    let is_disabled = self.page_index == 0;
                    if is_disabled {
                        self.draw_cell.draw_abs(cx, cell_rect);
                        self.draw_disabled.draw_abs(cx, text_pos, label);
                    } else if self.hovered == Some(slot_idx) {
                        self.draw_cell_hover.draw_abs(cx, cell_rect);
                        self.draw_text.draw_abs(cx, text_pos, label);
                    } else {
                        self.draw_cell.draw_abs(cx, cell_rect);
                        self.draw_text.draw_abs(cx, text_pos, label);
                    }
                }
                PageSlot::Next => {
                    let is_disabled = self.page_index + 1 >= page_count;
                    if is_disabled {
                        self.draw_cell.draw_abs(cx, cell_rect);
                        self.draw_disabled.draw_abs(cx, text_pos, label);
                    } else if self.hovered == Some(slot_idx) {
                        self.draw_cell_hover.draw_abs(cx, cell_rect);
                        self.draw_text.draw_abs(cx, text_pos, label);
                    } else {
                        self.draw_cell.draw_abs(cx, cell_rect);
                        self.draw_text.draw_abs(cx, text_pos, label);
                    }
                }
                PageSlot::Page(_) => {
                    if self.hovered == Some(slot_idx) {
                        self.draw_cell_hover.draw_abs(cx, cell_rect);
                        self.draw_text.draw_abs(cx, text_pos, label);
                    } else {
                        self.draw_cell.draw_abs(cx, cell_rect);
                        self.draw_text.draw_abs(cx, text_pos, label);
                    }
                }
            }
        }

        DrawStep::done()
    }
}

impl CrawradPagination {
    /// The compact phone arrow under `abs`, as `(slot, page it opens)`: slot 0
    /// is `‹`, slot 1 is `›`; an arrow with no page beyond it is not a target.
    fn compact_arrow(&self, cx: &Cx, abs: DVec2, page_count: usize) -> Option<(usize, usize)> {
        let r = self.area.rect(cx);
        let rel_x = (abs.x - r.pos.x) as f32;
        let rel_y = (abs.y - r.pos.y) as f32;
        if rel_y < 0.0 || rel_y > r.size.y as f32 {
            return None;
        }
        let (prev_x, arrow_w, next_x) = phone_compact_arrows(r.size.x as f32);
        if rel_x >= prev_x && rel_x < prev_x + arrow_w && self.page_index > 0 {
            Some((0, self.page_index - 1))
        } else if rel_x >= next_x && rel_x < next_x + arrow_w && self.page_index + 1 < page_count {
            Some((1, self.page_index + 1))
        } else {
            None
        }
    }

    fn set_hovered(&mut self, cx: &mut Cx, hovered: Option<usize>) {
        if self.hovered != hovered {
            self.hovered = hovered;
            self.redraw(cx);
        }
    }

    fn effective_page_count(&self) -> usize {
        if self.page_count == 0 {
            10
        } else {
            self.page_count
        }
    }

    fn effective_max_buttons(&self) -> usize {
        if self.max_buttons == 0 {
            7
        } else {
            self.max_buttons.max(5)
        }
    }

    fn measure_text_width(&self, cx: &mut Cx, text: &str) -> f32 {
        self.draw_text
            .layout(cx, 0.0, 0.0, None, false, Align::default(), text)
            .size_in_lpxs
            .width
    }
}

crate::palette::palette_glue!(CrawradPaginationRef, enabled);

impl crate::palette::TakesLook for CrawradPagination {
    fn take_look(&mut self, cx: &mut Cx, look: ListLook) {
        crate::faces::dress(
            cx,
            look.face,
            [
                &mut self.draw_text,
                &mut self.draw_current,
                &mut self.draw_disabled,
            ],
        );
        if look.font_size > 0.0 {
            self.draw_text.text_style.font_size = look.font_size;
            self.draw_current.text_style.font_size = look.font_size;
            self.draw_disabled.text_style.font_size = look.font_size;
        }
    }
}

impl CrawradPaginationRef {
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    pub fn set_page_count(&self, cx: &mut Cx, count: i64) {
        if let Some(mut inner) = self.borrow_mut() {
            let count = (count.max(1)) as usize;
            if inner.page_count != count {
                inner.page_count = count;
                inner.redraw(cx);
            }
        }
    }

    pub fn set_page_index(&self, cx: &mut Cx, index: i64) {
        if let Some(mut inner) = self.borrow_mut() {
            let index = (index.max(0)) as usize;
            if inner.page_index != index {
                inner.page_index = index;
                inner.redraw(cx);
            }
        }
    }

    pub fn set_max_buttons(&self, cx: &mut Cx, max: i64) {
        if let Some(mut inner) = self.borrow_mut() {
            let max = (max.max(5)) as usize;
            if inner.max_buttons != max {
                inner.max_buttons = max;
                inner.redraw(cx);
            }
        }
    }

    pub fn set_show_arrows(&self, cx: &mut Cx, show: bool) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.show_arrows != show
        {
            inner.show_arrows = show;
            inner.redraw(cx);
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

    pub fn set_linked(&self, cx: &mut Cx, linked: bool) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.linked != linked
        {
            inner.linked = linked;
            inner.redraw(cx);
        }
    }

    pub fn changed(&self, actions: &Actions) -> Option<usize> {
        match actions.find_widget_action(self.widget_uid()).cast() {
            CrawradPaginationAction::Changed(i) => Some(i),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "test/pagination/test.rs"]
mod test;
