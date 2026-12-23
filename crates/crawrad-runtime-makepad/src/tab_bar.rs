//! Bottom navigation `TabBar` widget for Makepad.

use crate::components::comum::{MAKEPAD_PANEL, MAKEPAD_PANEL_BORDER, MAKEPAD_TEXT_DIM, TAB_ACCENT};
use crate::list::ListLook;
use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use makepad_draw::shader::std::*;

    pub DrawTabIcon = {{DrawTabIcon}} {
        fn pixel(self) -> vec4 {
            let sdf = Sdf2d::viewport(self.pos * self.rect_size);
            let w = self.rect_size.x;
            let h = self.rect_size.y;
            let stroke = 1.4;
            if self.kind < 0.5 {
                // Unknown/default: hollow box
                sdf.box(w * 0.15, h * 0.15, w * 0.70, h * 0.70, 1.5);
                sdf.stroke(self.color, stroke);
            } else if self.kind < 1.5 {
                // home
                sdf.move_to(w * 0.14, h * 0.48);
                sdf.line_to(w * 0.50, h * 0.14);
                sdf.line_to(w * 0.86, h * 0.48);
                sdf.stroke(self.color, stroke);
                sdf.box(w * 0.24, h * 0.46, w * 0.52, h * 0.40, 1.0);
                sdf.stroke(self.color, stroke);
            } else if self.kind < 2.5 {
                // search
                sdf.circle(w * 0.42, h * 0.42, min(w, h) * 0.26);
                sdf.stroke(self.color, stroke);
                sdf.move_to(w * 0.61, h * 0.61);
                sdf.line_to(w * 0.86, h * 0.86);
                sdf.stroke(self.color, stroke);
            } else if self.kind < 3.5 {
                // profile
                sdf.circle(w * 0.50, h * 0.32, min(w, h) * 0.17);
                sdf.stroke(self.color, stroke);
                sdf.move_to(w * 0.16, h * 0.88);
                sdf.line_to(w * 0.20, h * 0.72);
                sdf.line_to(w * 0.36, h * 0.62);
                sdf.line_to(w * 0.64, h * 0.62);
                sdf.line_to(w * 0.80, h * 0.72);
                sdf.line_to(w * 0.84, h * 0.88);
                sdf.stroke(self.color, stroke);
            } else if self.kind < 4.5 {
                // calendar
                sdf.box(w * 0.12, h * 0.20, w * 0.76, h * 0.68, 1.5);
                sdf.stroke(self.color, stroke);
                sdf.rect(w * 0.12, h * 0.20, w * 0.76, h * 0.20);
                sdf.fill(self.color);
            } else if self.kind < 5.5 {
                // clock
                sdf.circle(w * 0.50, h * 0.50, min(w, h) * 0.38);
                sdf.stroke(self.color, stroke);
                sdf.move_to(w * 0.50, h * 0.50);
                sdf.line_to(w * 0.72, h * 0.50);
                sdf.stroke(self.color, stroke);
                sdf.move_to(w * 0.50, h * 0.50);
                sdf.line_to(w * 0.50, h * 0.24);
                sdf.stroke(self.color, stroke);
            } else if self.kind < 6.5 {
                // close
                sdf.move_to(w * 0.22, h * 0.22);
                sdf.line_to(w * 0.78, h * 0.78);
                sdf.stroke(self.color, stroke);
                sdf.move_to(w * 0.78, h * 0.22);
                sdf.line_to(w * 0.22, h * 0.78);
                sdf.stroke(self.color, stroke);
            } else if self.kind < 7.5 {
                // orders
                sdf.box(w * 0.188, h * 0.125, w * 0.625, h * 0.750, 1.0);
                sdf.stroke(self.color, stroke);
                sdf.move_to(w * 0.344, h * 0.375);
                sdf.line_to(w * 0.656, h * 0.375);
                sdf.stroke(self.color, stroke);
                sdf.move_to(w * 0.344, h * 0.594);
                sdf.line_to(w * 0.656, h * 0.594);
                sdf.stroke(self.color, stroke);
            } else if self.kind < 8.5 {
                // menu
                sdf.move_to(w * 0.156, h * 0.250);
                sdf.line_to(w * 0.844, h * 0.250);
                sdf.stroke(self.color, stroke);
                sdf.move_to(w * 0.156, h * 0.500);
                sdf.line_to(w * 0.844, h * 0.500);
                sdf.stroke(self.color, stroke);
                sdf.move_to(w * 0.156, h * 0.750);
                sdf.line_to(w * 0.844, h * 0.750);
                sdf.stroke(self.color, stroke);
            } else if self.kind < 9.5 {
                // cart
                sdf.move_to(w * 0.094, h * 0.156);
                sdf.line_to(w * 0.250, h * 0.156);
                sdf.stroke(self.color, stroke);
                sdf.box(w * 0.250, h * 0.281, w * 0.594, h * 0.344, 1.0);
                sdf.stroke(self.color, stroke);
                sdf.circle(w * 0.375, h * 0.781, min(w, h) * 0.0813);
                sdf.stroke(self.color, stroke);
                sdf.circle(w * 0.719, h * 0.781, min(w, h) * 0.0813);
                sdf.stroke(self.color, stroke);
            } else if self.kind < 10.5 {
                // settings
                sdf.move_to(w * 0.125, h * 0.312);
                sdf.line_to(w * 0.875, h * 0.312);
                sdf.stroke(self.color, stroke);
                sdf.circle(w * 0.375, h * 0.312, min(w, h) * 0.1125);
                sdf.stroke(self.color, stroke);
                sdf.move_to(w * 0.125, h * 0.688);
                sdf.line_to(w * 0.875, h * 0.688);
                sdf.stroke(self.color, stroke);
                sdf.circle(w * 0.625, h * 0.688, min(w, h) * 0.1125);
                sdf.stroke(self.color, stroke);
            }
            return sdf.result;
        }
    }

    pub CrawradTabBarBase = {{CrawradTabBar}} {}

    pub CrawradTabBar = <CrawradTabBarBase> {
        light_page: (CRAWRAD_LIGHT_PAGE),
        width: Fill, height: 56.0,
        draw_bg: {
            color: (CRAWRAD_COLOR_PANEL_BG)
        }
        draw_border: {
            color: (CRAWRAD_COLOR_CHROME_BORDER)
        }
        draw_icon: {
            color: (CRAWRAD_COLOR_MUTED_TEXT),
            kind: 0.0,
        }
        draw_text: {
            color: (CRAWRAD_COLOR_MUTED_TEXT),
            text_style: <THEME_FONT_REGULAR> { font_size: 9.0 }
        }
    }
}

/// Minimum touch target height for a tab bar item in logical pixels.
pub const MIN_TOUCH_HEIGHT: f64 = 48.0;

/// A single tab entry on a [`CrawradTabBar`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TabItem {
    /// Display label below the icon.
    pub text: String,
    /// Name of the drawn icon from the house icon set.
    pub icon: String,
}

/// The drawn icons a tab can name, in the order of the shader's kinds.
pub const TAB_ICONS: &[&str] = &[
    "home", "search", "profile", "calendar", "clock", "close", "orders", "menu", "cart", "settings",
];

/// The shader kind of a drawn icon. An unknown name is `0`, a hollow box: seen,
/// and not a tab that silently lost its icon.
pub fn tab_icon_kind(name: &str) -> f32 {
    let name = name.trim();
    TAB_ICONS
        .iter()
        .position(|icon| icon.eq_ignore_ascii_case(name))
        .map_or(0.0, |index| (index + 1) as f32)
}

/// Computes the tab index hit at horizontal offset `x` inside a bar of `width` with `count` equal-width tabs.
pub fn tab_from_x(x: f32, width: f32, count: usize) -> Option<usize> {
    if count == 0 || width <= 0.0 || x < 0.0 || x >= width {
        return None;
    }
    let tab_w = width / count as f32;
    let idx = (x / tab_w).floor() as usize;
    Some(idx.min(count - 1))
}

/// Quad shader for drawn tab bar icons.
#[derive(Live, LiveHook, LiveRegister)]
#[repr(C)]
pub struct DrawTabIcon {
    #[deref]
    pub draw_super: DrawQuad,
    #[live]
    pub color: Vec4,
    #[live]
    pub kind: f32,
}

/// Actions emitted by [`CrawradTabBar`].
#[derive(Clone, Debug, DefaultNone)]
pub enum CrawradTabBarAction {
    /// User tapped tab at index.
    Changed(usize),
    None,
}

/// Equal-width bottom navigation bar with icon-over-text tabs.
#[derive(Live, LiveHook, Widget)]
pub struct CrawradTabBar {
    #[walk]
    walk: Walk,
    #[redraw]
    #[live]
    draw_bg: DrawColor,
    #[live]
    draw_border: DrawColor,
    #[live]
    draw_icon: DrawTabIcon,
    #[live]
    draw_text: DrawText,
    /// 1 on the light page (`CRAWRAD_LIGHT_PAGE`), for the colours picked while drawing.
    #[live]
    light_page: f32,
    #[rust]
    tabs: Vec<(String, String)>,
    #[rust]
    active_tab: usize,
    #[rust]
    look: ListLook,
    #[area]
    #[rust]
    area: Area,
    #[rust(true)]
    enabled: bool,
    #[visible]
    #[live(true)]
    pub visible: bool,
}

impl CrawradTabBar {
    /// The tab the finger or the mouse was released on.
    fn released_tab(&self, cx: &mut Cx, event: &Event) -> Option<usize> {
        let Hit::FingerUp(release) = event.hits(cx, self.area) else {
            return None;
        };
        let bar = self.area.rect(cx);
        let below = release.abs.y - bar.pos.y;
        let reachable = (0.0..=bar.size.y.max(MIN_TOUCH_HEIGHT)).contains(&below);
        if !(release.is_over && release.is_primary_hit() && reachable) {
            return None;
        }
        let x = (release.abs.x - bar.pos.x) as f32;
        tab_from_x(x, bar.size.x as f32, self.tabs.len())
    }
}

impl Widget for CrawradTabBar {
    crate::crawrad_disabled!(enabled);

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.visible || !self.enabled {
            return;
        }
        if let Some(index) = self.released_tab(cx, event) {
            self.active_tab = index;
            let changed = CrawradTabBarAction::Changed(index);
            cx.widget_action(self.widget_uid(), &scope.path, changed);
            self.redraw(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let rect = cx.walk_turtle_with_area(&mut self.area, walk);
        let alpha = if self.enabled { 1.0 } else { 0.5 };

        let [red, green, blue, opacity] = self.look.background;
        self.draw_bg.color = if opacity > 0.0 {
            vec4(red, green, blue, opacity * alpha)
        } else {
            crate::page_vec4(self.light_page, MAKEPAD_PANEL, alpha)
        };
        self.draw_bg.draw_abs(cx, rect);

        self.draw_border.color = crate::page_vec4(self.light_page, MAKEPAD_PANEL_BORDER, alpha);
        self.draw_border.draw_abs(
            cx,
            Rect {
                pos: rect.pos,
                size: dvec2(rect.size.x, 1.0),
            },
        );

        let count = self.tabs.len();
        if count == 0 {
            return DrawStep::done();
        }

        let font_size = if self.look.font_size > 0.0 {
            self.look.font_size
        } else {
            9.0
        };
        self.draw_text.text_style.font_size = font_size;

        let tab_w = rect.size.x / count as f64;
        for (i, (label, icon)) in self.tabs.iter().enumerate() {
            let is_active = i == self.active_tab;
            let color = if is_active {
                crate::pair_vec4(self.light_page, TAB_ACCENT, alpha)
            } else {
                crate::page_vec4(self.light_page, MAKEPAD_TEXT_DIM, alpha)
            };
            let cell_x = rect.pos.x + i as f64 * tab_w;

            if !icon.is_empty() {
                let icon_side = 20.0;
                let ix = cell_x + (tab_w - icon_side) * 0.5;
                let iy = rect.pos.y + 7.0;
                self.draw_icon.color = color;
                self.draw_icon.kind = tab_icon_kind(icon);
                self.draw_icon.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(ix, iy),
                        size: dvec2(icon_side, icon_side),
                    },
                );
            }

            if !label.is_empty() {
                let text_size = self
                    .draw_text
                    .layout(cx, 0.0, 0.0, None, false, Align::default(), label)
                    .size_in_lpxs;
                let tx = cell_x + (tab_w - text_size.width as f64) * 0.5;
                let ty = if icon.is_empty() {
                    rect.pos.y + (rect.size.y - text_size.height as f64) * 0.5
                } else {
                    rect.pos.y + 32.0
                };
                self.draw_text.color = color;
                self.draw_text.draw_abs(cx, dvec2(tx, ty), label);
            }
        }

        DrawStep::done()
    }
}

crate::palette::palette_glue!(CrawradTabBarRef, enabled);

impl crate::palette::TakesLook for CrawradTabBar {
    fn take_look(&mut self, cx: &mut Cx, look: ListLook) {
        crate::faces::dress(cx, look.face, [&mut self.draw_text]);
        self.draw_text.text_style.font_size = look.font_size;
    }
}

impl CrawradTabBarRef {
    /// Returns `true` when the tab bar is visible.
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    /// Shows or hides the tab bar.
    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.visible != visible
        {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }

    /// Replaces the displayed tabs (`(text, icon)` pairs).
    pub fn set_tabs(&self, cx: &mut Cx, tabs: &[(String, String)]) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.tabs != tabs
        {
            inner.tabs = tabs.to_vec();
            inner.redraw(cx);
        }
    }

    /// Sets the active tab index.
    pub fn set_active_tab(&self, cx: &mut Cx, index: usize) {
        if let Some(mut inner) = self.borrow_mut()
            && inner.active_tab != index
        {
            inner.active_tab = index;
            inner.redraw(cx);
        }
    }

    /// Returns the tapped tab index if this widget emitted `Changed` in `actions`.
    pub fn changed(&self, actions: &Actions) -> Option<usize> {
        match actions.find_widget_action(self.widget_uid()).cast() {
            CrawradTabBarAction::Changed(i) => Some(i),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "test/tab_bar/test.rs"]
mod test;
