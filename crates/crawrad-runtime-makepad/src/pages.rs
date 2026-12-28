//! A secondary form shown inside a `Panel` of the main one.
//!
//! Every `Panel` carries one of these, empty and drawing nothing until the
//! user's code calls `show_in`. The form then fills the panel, is told the
//! panel's size as if it were its window, and is dropped when another takes
//! its place. The rest of the main form keeps working.

use std::cell::Cell;

use crawrad_runtime::screens::{PushedForm, drain_pages};
use makepad_widgets::event::WindowGeom;
use makepad_widgets::*;

use crate::screens::{ActiveScreen, draw_over, release_closed};

live_design! {
    link widgets;
    use link::widgets::*;

    pub CrawradPageBase = {{CrawradPage}} {}

    pub CrawradPage = <CrawradPageBase> {
        width: Fill, height: Fill
    }
}

thread_local! {
    /// The place of the page whose control has the keyboard.
    static KEYBOARD: Cell<Area> = const { Cell::new(Area::Empty) };
    /// Whether a page answered the pointer event being handled.
    static POINTER: Cell<bool> = const { Cell::new(false) };
}

/// Whether a control of a page on screen has the keyboard.
pub fn has_keyboard(cx: &Cx) -> bool {
    KEYBOARD.get().is_valid(cx)
}

/// Whether the pointer event just handled was over a page. Asking clears it.
pub fn took_pointer() -> bool {
    POINTER.replace(false)
}

/// Told by a page when another form takes its place.
#[derive(Clone, Debug, DefaultNone)]
pub enum CrawradPageAction {
    None,
    /// The form asked for with `show_in` is the one shown now.
    Shown,
}

/// Whether `page` told, in `actions`, that it shows another form.
pub fn form_shown(page: &WidgetRef, actions: &Actions) -> bool {
    actions
        .filter_widget_actions(page.widget_uid())
        .any(|action| matches!(action.cast(), CrawradPageAction::Shown))
}

/// Shows the forms asked for with `show_in`, each in its `Panel` of `ui`.
pub fn show_requested(
    cx: &mut Cx,
    ui: &WidgetRef,
    factory: fn(&mut Cx, PushedForm) -> Option<ActiveScreen>,
) {
    for request in drain_pages() {
        let panel = LiveId::from_str(&request.container);
        let place = ui.crawrad_page(&[panel, live_id!(crawrad_page)]);
        if place.is_empty() {
            error!("`{}` is not a Panel of the main form", request.container);
            continue;
        }
        match factory(cx, request.page) {
            Some(page) => {
                place.show(cx, page);
                ui.widget(&[panel]).redraw(cx);
            }
            None => error!("a form to show is not one of this project's secondary forms"),
        }
    }
}

/// The place of a form inside a `Panel`.
#[derive(Live, LiveHook, Widget)]
pub struct CrawradPage {
    /// Layout walk of the page, the whole panel.
    #[walk]
    pub walk: Walk,
    /// Hides the page while `false`, without closing it.
    #[visible]
    #[live(true)]
    pub visible: bool,
    /// The page refuses input while `true`.
    #[live(false)]
    pub disabled: bool,
    #[redraw]
    #[rust]
    area: Area,
    #[rust]
    page: Option<ActiveScreen>,
    /// The size last announced to the page.
    #[rust]
    size: DVec2,
    /// The window's last geometry, which the announcement starts from.
    #[rust]
    window: Option<WindowGeomChangeEvent>,
    /// Whether a control of the page has the keyboard.
    #[rust]
    has_keyboard: bool,
}

impl CrawradPage {
    fn close(&mut self, cx: &mut Cx) {
        if self.page.take().is_none() {
            return;
        }
        // a list still open was on the page that closed
        crate::drop_list::close_any(cx);
        if self.has_keyboard {
            cx.set_key_focus(Area::Empty);
        }
        self.set_keyboard(false);
        self.redraw(cx);
    }

    fn set_keyboard(&mut self, has: bool) {
        if has {
            KEYBOARD.set(self.area);
        } else if self.has_keyboard {
            KEYBOARD.set(Area::Empty);
        }
        self.has_keyboard = has;
    }

    /// Tells the page the size of the panel, for its `Align` and `Anchors`.
    fn announce(&mut self, cx: &mut Cx, size: DVec2) {
        if size == self.size {
            return;
        }
        let Some(page) = &mut self.page else {
            return;
        };
        self.size = size;
        let geom = WindowGeom {
            inner_size: size,
            outer_size: size,
            dpi_factor: self
                .window
                .as_ref()
                .map_or(1.0, |window| window.new_geom.dpi_factor),
            ..WindowGeom::default()
        };
        let event = WindowGeomChangeEvent {
            window_id: self
                .window
                .as_ref()
                .map_or_else(CxWindowPool::id_zero, |window| window.window_id),
            old_geom: geom.clone(),
            new_geom: geom,
        };
        page.app.handle_event(cx, &Event::WindowGeomChange(event));
    }
}

impl Widget for CrawradPage {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if self.disabled && crate::screens::is_input_event(event) {
            return;
        }
        match event {
            // the page's window is the panel: it hears that size when drawn
            Event::WindowGeomChange(window) => {
                self.window = Some(window.clone());
                return;
            }
            Event::KeyFocus(change) => {
                let has = self
                    .page
                    .as_ref()
                    .is_some_and(|page| page.drew(cx, change.focus));
                self.set_keyboard(has);
            }
            Event::MouseMove(e) if self.page.is_some() && self.area.rect(cx).contains(e.abs) => {
                POINTER.set(true);
            }
            _ => {}
        }
        if !self.visible && crate::screens::is_input_event(event) {
            return;
        }
        let Some(page) = &mut self.page else {
            return;
        };
        page.app.handle_event(cx, event);
        if crawrad_runtime::toast::has_pending_actions() {
            page.app.dispatch_toast_actions(cx);
        }
        if page.app.wants_close() {
            self.close(cx);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible || self.page.is_none() {
            return DrawStep::done();
        }
        release_closed(cx);
        cx.begin_turtle(walk, Layout::flow_overlay());
        let size = cx.turtle().rect().size;
        self.announce(cx, size);
        if let Some(page) = &mut self.page {
            draw_over(cx, scope, page, Walk::fill());
        }
        cx.end_turtle_with_area(&mut self.area);
        if self.has_keyboard {
            KEYBOARD.set(self.area);
        }
        DrawStep::done()
    }
}

impl CrawradPageRef {
    /// Whether the page is drawn.
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    /// Shows or hides the page without closing it.
    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }

    /// Puts `page` here, in place of the one shown before.
    pub fn show(&self, cx: &mut Cx, mut page: ActiveScreen) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.close(cx);
            page.app.init(cx);
            inner.size = DVec2::default();
            inner.page = Some(page);
            let uid = inner.widget_uid();
            cx.widget_action(uid, &HeapLiveIdPath::default(), CrawradPageAction::Shown);
        }
    }
}
