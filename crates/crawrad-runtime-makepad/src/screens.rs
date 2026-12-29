//! Screen stack host widget for Makepad.
//!
//! Renders pushed secondary forms over the main form:
//! - On Android (`cfg(target_os = "android")`), screens slide in from the right
//!   and back out over ~250 ms, stopping the animation timer when idle.
//! - On Desktop, the top pushed screen is shown as a centred modal panel at its
//!   designed size with a title bar, dimmed backdrop, and Esc-to-close.

use crawrad_runtime::screens::{PushedForm, ScreenRequest, ScreenStack, drain_requests};
use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;

    pub DrawScreenScrim = {{DrawScreenScrim}} {
        fn pixel(self) -> vec4 {
            return self.color;
        }
    }

    pub CrawradScreenHostBase = {{CrawradScreenHost}} {}

    pub CrawradScreenHost = <CrawradScreenHostBase> {
        width: Fill, height: Fill,
        draw_bg: {
            color: #00000099
        }
        modal_chrome: <RoundedView> {
            visible: false,
            width: 400.0, height: 300.0,
            flow: Down,
            show_bg: true,
            draw_bg: {
                color: (CRAWRAD_COLOR_MODAL_BG),
                border_color: (CRAWRAD_COLOR_MODAL_BORDER),
                border_size: 1.0,
                border_radius: 4.0,
            }
            header = <View> {
                width: Fill, height: 32.0,
                flow: Right,
                align: { y: 0.5 },
                padding: { left: 12.0, right: 8.0 },
                show_bg: true,
                draw_bg: { color: (CRAWRAD_COLOR_MODAL_HEADER) }
                title = <Label> {
                    width: Fill, height: Fit,
                    draw_text: {
                        color: (CRAWRAD_COLOR_MODAL_TITLE),
                        text_style: <THEME_FONT_BOLD> { font_size: 10.0 }
                    }
                    text: ""
                }
                close_btn = <Button> {
                    width: 24.0, height: 24.0,
                    padding: 0.0, margin: 0.0,
                    draw_text: { text_style: { font_size: 12.0 } }
                    text: "×"
                }
            }
        }
    }
}

/// Height of the desktop modal title bar in logical pixels.
pub const MODAL_HEADER_HEIGHT: f64 = 32.0;

/// Window width threshold (in logical pixels) below which a WebAssembly page
/// presents pushed screens as full-screen slides rather than centred modals.
pub const SLIDE_WIDTH_THRESHOLD: f64 = 600.0;

/// Platform kind for deciding whether pushed screens slide or open as modals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenPlatform {
    /// Android: always slides.
    Android,
    /// WebAssembly: slides below [`SLIDE_WIDTH_THRESHOLD`], modal at or above it.
    Web,
    /// Desktop targets: always modal.
    Desktop,
}

impl ScreenPlatform {
    /// Returns the platform of the current build target.
    pub const fn current() -> Self {
        if cfg!(target_os = "android") {
            Self::Android
        } else if cfg!(target_arch = "wasm32") {
            Self::Web
        } else {
            Self::Desktop
        }
    }
}

/// Pure decision: returns `true` when pushed screens slide in full-screen
/// rather than opening as centred modals, for `platform` and `window_width`.
pub fn slide_mode_for(platform: ScreenPlatform, window_width: f64) -> bool {
    match platform {
        ScreenPlatform::Android => true,
        ScreenPlatform::Web => window_width < SLIDE_WIDTH_THRESHOLD,
        ScreenPlatform::Desktop => false,
    }
}

/// Returns `true` when pushed screens slide in full-screen rather than opening as desktop modals.
pub const fn is_slide_mode() -> bool {
    cfg!(target_os = "android")
}

/// The size a pushed screen has for its controls, in a window with `host` free.
/// Sliding, it is the whole window; as a modal, its designed size, or what fits. Only a
/// `framed` one leaves room for the title bar and is never too small to be moved about.
pub fn content_size(slide: bool, designed: (f32, f32), host: DVec2, framed: bool) -> DVec2 {
    if slide {
        return host;
    }
    let (width, height) = (f64::from(designed.0), f64::from(designed.1));
    if !framed {
        return dvec2(width.min(host.x).max(1.0), height.min(host.y).max(1.0));
    }
    dvec2(
        width.max(200.0).min(host.x.max(200.0)),
        height
            .max(120.0)
            .min((host.y - MODAL_HEADER_HEIGHT).max(120.0)),
    )
}

/// Returns `true` if `event` is a pointer, touch, or keyboard input event that must
/// be routed exclusively to the top screen.
pub fn is_input_event(event: &Event) -> bool {
    matches!(
        event,
        Event::MouseDown(_)
            | Event::MouseMove(_)
            | Event::MouseUp(_)
            | Event::MouseLeave(_)
            | Event::Scroll(_)
            | Event::LongPress(_)
            | Event::TouchUpdate(_)
            | Event::KeyDown(_)
            | Event::KeyUp(_)
            | Event::KeyFocus(_)
            | Event::KeyFocusLost(_)
            | Event::TextInput(_)
            | Event::TextCopy(_)
            | Event::TextCut(_)
            | Event::Drag(_)
            | Event::Drop(_)
            | Event::DragEnd
    )
}

/// What CrawRAD's own `makepad-platform` adds to [`Cx`]. A project may be built
/// with the published one, which lacks it: an inherent method wins over a
/// trait's, so these run only there, and do nothing.
pub trait PatchedPlatform {
    /// Tells the browser how many open screens its Back button can close.
    fn set_back_depth(&mut self, _depth: u32) {}
    /// Forgets the popups and the pointer lock of the screens that closed.
    fn release_closed_screens(&mut self) {}
}

impl PatchedPlatform for Cx {}

/// Interface implemented by generated secondary form `App` structs.
pub trait ScreenApp {
    /// Initializes the screen after its form state is moved in (`OnCreate` + initial sync).
    fn init(&mut self, cx: &mut Cx);
    /// Synchronizes the screen's widgets from its form state.
    fn sync_ui(&mut self, cx: &mut Cx);
    /// Dispatches a Makepad event to this screen.
    fn handle_event(&mut self, cx: &mut Cx, event: &Event);
    /// Runs the screen's `OnBack` handler if wired, returning `true` if one ran.
    fn handle_back(&mut self, cx: &mut Cx) -> bool;
    /// Returns `true` if the screen's form has requested close (`modal_result != None`).
    fn wants_close(&self) -> bool;
    /// Returns the root `WidgetRef` of this screen's content view.
    fn ui(&self) -> &WidgetRef;
    /// Returns the bottom inset (e.g. visible `TabBar` height) for overlays on this screen.
    fn bottom_tab_bar_height(&self) -> f64 {
        0.0
    }
    /// Dispatches any pending toast action clicks to this screen's handlers.
    fn dispatch_toast_actions(&mut self, _cx: &mut Cx) {}
}

/// A live secondary screen hosted in [`CrawradScreenHost`].
pub struct ActiveScreen {
    /// Running secondary form `App`.
    pub app: Box<dyn ScreenApp>,
    /// Title shown in the desktop modal header.
    pub title: String,
    /// Designed width in logical pixels.
    pub width: f32,
    /// Designed height in logical pixels.
    pub height: f32,
    /// Whether the desktop box has a title bar and a border.
    pub framed: bool,
    /// The screen's own draw list, made when it is first drawn. Makepad adds a
    /// quad to an earlier call of the same shader in the same list, and then the
    /// screen's background is painted below what it should cover.
    list: Option<DrawList2d>,
}

/// Makes the screen of a pushed form of type `F`, run by its app `A`; `put` moves the
/// form into the app.
///
/// One function per form, and the app made straight on the heap: with many forms made
/// in one function, a debug build kept room for all of them on the stack and ran out.
#[inline(never)]
pub fn open<F: 'static, A: LiveNew + ScreenApp + 'static>(
    cx: &mut Cx,
    pushed: PushedForm,
    put: fn(&mut A, Box<F>),
) -> Option<ActiveScreen> {
    let form = pushed.form.downcast::<F>().ok()?;
    let mut app = on_the_heap::<A>(cx)?;
    put(&mut app, form);
    Some(ActiveScreen::new(
        app,
        pushed.title,
        pushed.width,
        pushed.height,
    ))
}

#[inline(never)]
fn on_the_heap<A: LiveNew>(cx: &mut Cx) -> Option<Box<A>> {
    A::new_main(cx).map(Box::new)
}

/// Forgets what the screens that closed left in the window.
pub(crate) fn release_closed(cx: &mut Cx) {
    cx.release_closed_screens();
}

/// Draws `screen` at `walk`, over everything drawn before it.
pub(crate) fn draw_over(cx: &mut Cx2d, scope: &mut Scope, screen: &mut ActiveScreen, walk: Walk) {
    let list = screen.list.get_or_insert_with(|| DrawList2d::new(cx));
    list.begin_always(cx);
    let _ = screen.app.ui().draw_walk(cx, scope, walk);
    list.end(cx);
}

/// A whole-window walk, `offset` to the right of its place.
fn slid(offset: f64) -> Walk {
    Walk {
        width: Size::Fill,
        height: Size::Fill,
        margin: Margin {
            left: offset,
            ..Margin::default()
        },
        ..Walk::default()
    }
}

impl ActiveScreen {
    /// Whether `area` was drawn by this screen, in its list or in one inside it.
    pub(crate) fn drew(&self, cx: &Cx, area: Area) -> bool {
        let Some(own) = self.list.as_ref().map(|list| list.id()) else {
            return false;
        };
        let mut at = area.draw_list_id();
        while let Some(id) = at {
            if id == own {
                return true;
            }
            at = cx.draw_lists[id].codeflow_parent_id;
        }
        false
    }

    /// Wraps a secondary form `App` with its title and designed dimensions.
    pub fn new(app: Box<dyn ScreenApp>, title: String, width: f32, height: f32) -> Self {
        Self {
            app,
            title,
            width,
            height,
            framed: true,
            list: None,
        }
    }
}

/// Quad shader used by [`CrawradScreenHost`] for its full-window backdrop.
#[derive(Live, LiveHook, LiveRegister)]
#[repr(C)]
pub struct DrawScreenScrim {
    /// Underlying quad shader.
    #[deref]
    pub draw_super: DrawQuad,
    /// Backdrop colour.
    #[live]
    pub color: Vec4,
}

/// Internal runtime state of [`CrawradScreenHost`].
pub struct ScreenHostState {
    /// Active and closing screens.
    pub stack: ScreenStack<ActiveScreen>,
    /// Whether transitions slide in full-screen (Android) or open as centred modals (Desktop).
    pub slide_mode: bool,
    anim_timer: Option<Timer>,
    modal_rect: Option<Rect>,
    /// The window's last geometry. It is announced only when it changes, and a
    /// screen pushed later would never hear it.
    geometry: Option<WindowGeomChangeEvent>,
    /// The form under every screen was covered (`false`) or came back (`true`), and has
    /// not heard it yet.
    turn: Option<bool>,
}

impl Default for ScreenHostState {
    fn default() -> Self {
        Self {
            stack: ScreenStack::new(),
            slide_mode: is_slide_mode(),
            anim_timer: None,
            modal_rect: None,
            geometry: None,
            turn: None,
        }
    }
}

impl ScreenHostState {
    fn sync_timer(&mut self, cx: &mut Cx) {
        if self.stack.is_animating() {
            if self.anim_timer.is_none() {
                self.anim_timer = Some(cx.start_interval(1.0 / 60.0));
            }
        } else if let Some(timer) = self.anim_timer.take() {
            cx.stop_timer(timer);
        }
    }

    /// In the browser, keeps one history entry per open screen, so the Back
    /// button closes the top one instead of leaving the page.
    fn sync_back_depth(&self, cx: &mut Cx) {
        crate::drop_list::set_screen_depth(cx, self.stack.len());
    }

    /// Re-evaluates `slide_mode` from the last known window geometry, returning
    /// `true` if the mode changed. Never changes mode while a slide transition
    /// is in course so an active opening or closing animation is not broken.
    pub fn sync_slide_mode(&mut self, platform: ScreenPlatform) -> bool {
        if self.stack.is_animating() {
            return false;
        }
        let Some(window) = &self.geometry else {
            return false;
        };
        let next = slide_mode_for(platform, window.new_geom.inner_size.x);
        if next == self.slide_mode {
            return false;
        }
        self.slide_mode = next;
        true
    }

    /// Tells every screen its own size, for `Align` and `Anchors`: never the
    /// window's, which is not the size of a modal.
    fn announce_geometry(&mut self, cx: &mut Cx) {
        let Some(window) = self.geometry.clone() else {
            return;
        };
        let slide = self.slide_mode;
        let mut host = window.new_geom.inner_size;
        if !slide {
            host.y -= crate::anchors::CAPTION_BAR;
        }
        for screen in self.stack.screens_mut() {
            let mut own = window.clone();
            let designed = (screen.width, screen.height);
            own.new_geom.inner_size = content_size(slide, designed, host, screen.framed);
            screen.app.handle_event(cx, &Event::WindowGeomChange(own));
        }
    }

    /// The form on top became the active one, or is no longer: the same event the
    /// window's focus gives it, so its `OnActivate` and `OnDeactivate` run. The one under
    /// every screen is the program's own, which asks with `take_turn`.
    fn tell_top(&mut self, cx: &mut Cx, active: bool) {
        if let Some(top) = self.stack.top_mut() {
            let event = if active {
                Event::AppGotFocus
            } else {
                Event::AppLostFocus
            };
            top.app.handle_event(cx, &event);
        } else {
            self.turn = Some(active);
            cx.new_next_frame();
        }
    }

    fn close_top(&mut self, cx: &mut Cx) -> bool {
        let now = cx.seconds_since_app_start();
        if !self.stack.is_empty() {
            self.tell_top(cx, false);
        }
        let closed = self.stack.close_top(now, self.slide_mode);
        if closed {
            self.tell_top(cx, true);
            // a list still open was on the screen that closed
            crate::drop_list::close_any(cx);
            self.sync_timer(cx);
            self.sync_back_depth(cx);
        }
        closed
    }

    fn prune_closed(&mut self, cx: &mut Cx) -> bool {
        if self.stack.top().is_some_and(|s| s.app.wants_close()) {
            return self.close_top(cx);
        }
        false
    }

    fn pointer_outside_modal(&self, event: &Event) -> bool {
        // an open list may reach past the modal, and closes by a click outside
        if self.slide_mode || crate::drop_list::is_open() {
            return false;
        }
        let Some(rect) = self.modal_rect else {
            return false;
        };
        match event {
            Event::MouseDown(e) => !rect.contains(e.abs),
            Event::MouseUp(e) => !rect.contains(e.abs),
            Event::Scroll(e) => !rect.contains(e.abs),
            Event::TouchUpdate(e) => e.touches.iter().any(|t| !rect.contains(t.abs)),
            _ => false,
        }
    }
}

/// Overlay widget that draws and routes events for pushed secondary screens.
#[derive(Live, LiveHook, Widget)]
pub struct CrawradScreenHost {
    /// Full-window backdrop that blocks pointer hits to the form below.
    #[redraw]
    #[live]
    pub draw_bg: DrawScreenScrim,
    /// Layout walk for the host overlay.
    #[walk]
    pub walk: Walk,
    /// Hides every pushed screen while `false`.
    #[visible]
    #[live(true)]
    pub visible: bool,
    /// Pushed screens refuse input while `true`.
    #[live(false)]
    pub disabled: bool,
    /// Title bar and frame rendered behind the top screen on desktop.
    #[live]
    pub modal_chrome: View,
    /// Stack, animation timer, and modal geometry state.
    #[rust]
    pub state: ScreenHostState,
}

impl CrawradScreenHost {
    fn has_any_visible(&self) -> bool {
        !self.state.stack.is_empty() || self.state.stack.closing().is_some()
    }
}

impl Widget for CrawradScreenHost {
    crate::crawrad_disabled!();

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if self.disabled || !self.visible {
            return;
        }
        // Input reaches the screens through `handle_input_event`: the generated
        // application never hands it to the form below, so nothing is locked here.
        if !self.state.slide_mode && !self.state.stack.is_empty() {
            let actions = cx.capture_actions(|cx| {
                self.modal_chrome.handle_event(cx, event, scope);
            });
            if self.modal_chrome.button(id!(close_btn)).clicked(&actions)
                && self.state.close_top(cx)
            {
                self.redraw(cx);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        // Every screen that closes is followed by a redraw of this host.
        release_closed(cx);
        if !self.visible || !self.has_any_visible() {
            self.state.modal_rect = None;
            return DrawStep::done();
        }
        if self.state.slide_mode {
            self.draw_bg.color = vec4(0.0, 0.0, 0.0, 0.0);
        } else {
            self.draw_bg.color = vec4(0.0, 0.0, 0.0, 0.6);
        }
        self.draw_bg.begin(cx, walk, Layout::flow_overlay());
        let host = cx.turtle().rect();
        if self.state.slide_mode {
            self.state.modal_rect = None;
            let now = cx.seconds_since_app_start();
            let host_w = host.size.x.max(1.0);
            let count = self.state.stack.len();
            let top_offset = host_w * self.state.stack.top_offset_fraction(now);
            let closing_offset =
                host_w * self.state.stack.closing_offset_fraction(now).unwrap_or(0.0);
            for (index, screen) in self.state.stack.screens_mut().iter_mut().enumerate() {
                let offset = if index + 1 == count { top_offset } else { 0.0 };
                draw_over(cx, scope, screen, slid(offset));
            }
            if let Some(closing) = self.state.stack.closing_mut() {
                draw_over(cx, scope, closing, slid(closing_offset));
            }
        } else if let Some(screen) = self.state.stack.top_mut() {
            let body = content_size(
                false,
                (screen.width, screen.height),
                host.size,
                screen.framed,
            );
            let (panel_w, body_h) = (body.x, body.y);
            let header = if screen.framed {
                MODAL_HEADER_HEIGHT
            } else {
                0.0
            };
            let panel_h = body_h + header;
            let left = ((host.size.x - panel_w) * 0.5).max(0.0);
            let top = ((host.size.y - panel_h) * 0.5).max(0.0);
            self.state.modal_rect = Some(Rect {
                pos: dvec2(host.pos.x + left, host.pos.y + top),
                size: dvec2(panel_w, panel_h),
            });
            self.modal_chrome.set_visible(cx, screen.framed);
            self.modal_chrome
                .label(id!(title))
                .set_text(cx, &screen.title);
            let chrome_walk = Walk {
                width: Size::Fixed(panel_w),
                height: Size::Fixed(panel_h),
                margin: Margin {
                    left,
                    top,
                    right: 0.0,
                    bottom: 0.0,
                },
                ..Walk::default()
            };
            let _ = self.modal_chrome.draw_walk(cx, scope, chrome_walk);
            let body_walk = Walk {
                width: Size::Fixed(panel_w),
                height: Size::Fixed(body_h),
                margin: Margin {
                    left,
                    top: top + header,
                    right: 0.0,
                    bottom: 0.0,
                },
                ..Walk::default()
            };
            draw_over(cx, scope, screen, body_walk);
        }
        self.draw_bg.end(cx);
        DrawStep::done()
    }
}

impl CrawradScreenHostRef {
    /// Whether the pushed screens are drawn.
    pub fn is_visible(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.visible)
    }

    /// Shows or hides every pushed screen without closing any.
    pub fn set_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.visible = visible;
            inner.redraw(cx);
        }
    }

    /// Drains queued [`ScreenRequest`] items from `crawrad_runtime::screens` and updates the host.
    pub fn drain_requests(
        &self,
        cx: &mut Cx,
        factory: fn(&mut Cx, PushedForm) -> Option<ActiveScreen>,
    ) {
        let requests = drain_requests();
        if requests.is_empty() {
            return;
        }
        let Some(mut inner) = self.borrow_mut() else {
            return;
        };
        let mut changed = false;
        for req in requests {
            match req {
                ScreenRequest::Push(pushed) => {
                    let framed = pushed.framed;
                    if let Some(mut screen) = factory(cx, pushed) {
                        screen.framed = framed;
                        screen.app.init(cx);
                        let now = cx.seconds_since_app_start();
                        let animated = inner.state.slide_mode;
                        inner.state.tell_top(cx, false);
                        inner.state.stack.push(screen, now, animated);
                        inner.state.tell_top(cx, true);
                        inner.state.sync_back_depth(cx);
                        inner.state.announce_geometry(cx);
                        changed = true;
                    } else {
                        error!("a pushed form is not one of this project's secondary forms");
                    }
                }
                ScreenRequest::Close => {
                    if inner.state.close_top(cx) {
                        changed = true;
                    }
                }
            }
        }
        if changed {
            inner.state.sync_timer(cx);
            inner.redraw(cx);
        }
    }

    /// Returns `true` if at least one pushed screen is currently active.
    pub fn has_screens(&self) -> bool {
        self.borrow()
            .is_some_and(|inner| !inner.state.stack.is_empty())
    }

    /// Whether the form under the screens was covered (`false`) or came back (`true`)
    /// since the last call: what runs its `OnDeactivate` and `OnActivate`.
    pub fn take_turn(&self) -> Option<bool> {
        self.borrow_mut()
            .and_then(|mut inner| inner.state.turn.take())
    }

    /// Returns the bottom inset of the top-most pushed screen (e.g. a visible `TabBar`).
    pub fn top_bottom_inset(&self) -> f64 {
        self.borrow()
            .and_then(|inner| {
                inner
                    .state
                    .stack
                    .top()
                    .map(|s| s.app.bottom_tab_bar_height())
            })
            .unwrap_or(0.0)
    }

    /// Dispatches pending toast action clicks to the top pushed screen.
    pub fn dispatch_toast_actions(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut()
            && let Some(top) = inner.state.stack.top_mut()
        {
            top.app.dispatch_toast_actions(cx);
        }
    }

    /// Handles Back, Android's or the browser's: runs the top screen's `OnBack` handler first if present,
    /// otherwise pops the top screen. `Event::back_pressed` already marked it handled.
    pub fn handle_back(&self, cx: &mut Cx) {
        let Some(mut inner) = self.borrow_mut() else {
            return;
        };
        if inner.state.stack.is_empty() {
            return;
        }
        let handled_by_form = inner
            .state
            .stack
            .top_mut()
            .is_some_and(|top| top.app.handle_back(cx));
        if handled_by_form {
            if inner.state.prune_closed(cx) {
                inner.redraw(cx);
            }
        } else if inner.state.close_top(cx) {
            inner.redraw(cx);
        }
    }

    /// On desktop, closes the top pushed screen when `Esc` is pressed.
    pub fn handle_escape(&self, cx: &mut Cx, event: &Event) -> bool {
        let Event::KeyDown(ke) = event else {
            return false;
        };
        if ke.key_code != KeyCode::Escape {
            return false;
        }
        let Some(mut inner) = self.borrow_mut() else {
            return false;
        };
        if inner.state.slide_mode || inner.state.stack.is_empty() {
            return false;
        }
        // Esc closes an open list, or undoes a row being changed, first: they hear it as input
        if crate::drop_list::is_open() || crate::data_grid::takes_escape() {
            return false;
        }
        if inner.state.close_top(cx) {
            inner.redraw(cx);
        }
        true
    }

    /// Routes pointer, touch, and keyboard input exclusively to the top pushed screen.
    pub fn handle_input_event(&self, cx: &mut Cx, event: &Event) {
        let Some(mut inner) = self.borrow_mut() else {
            return;
        };
        if inner.disabled || inner.state.pointer_outside_modal(event) {
            return;
        }
        inner.handle_event(cx, event, &mut Scope::empty());
        if let Some(top) = inner.state.stack.top_mut() {
            top.app.handle_event(cx, event);
        }
        if inner.state.prune_closed(cx) {
            inner.redraw(cx);
        }
    }

    /// Advances the slide animation timer and forwards resize, draw, timer, and lifecycle
    /// events to all pushed screens.
    pub fn handle_background_event(&self, cx: &mut Cx, event: &Event) {
        let Some(mut inner) = self.borrow_mut() else {
            return;
        };
        if let Some(timer) = inner.state.anim_timer
            && timer.is_event(event).is_some()
        {
            let now = cx.seconds_since_app_start();
            inner.state.stack.advance(now);
            inner.state.sync_timer(cx);
            if !inner.state.stack.is_animating()
                && inner.state.sync_slide_mode(ScreenPlatform::current())
            {
                inner.state.announce_geometry(cx);
            }
            inner.redraw(cx);
        }
        if let Event::WindowGeomChange(window) = event {
            inner.state.geometry = Some(window.clone());
            let mode_changed = inner.state.sync_slide_mode(ScreenPlatform::current());
            inner.state.announce_geometry(cx);
            if mode_changed && inner.has_any_visible() {
                inner.redraw(cx);
            }
            return;
        }
        for screen in inner.state.stack.screens_mut() {
            screen.app.handle_event(cx, event);
        }
        if let Some(closing) = inner.state.stack.closing_mut() {
            closing.app.handle_event(cx, event);
        }
        if inner.state.prune_closed(cx) {
            inner.redraw(cx);
        }
    }
}
