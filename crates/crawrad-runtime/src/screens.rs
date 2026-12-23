//! Pure screen navigation stack and request queue.
//!
//! Forms push themselves onto a thread-local queue (`push` / `close`), which the
//! target host drains on the UI thread. Transition progress is a pure function
//! of elapsed time so it can be unit-tested without any UI toolkit.

use std::any::Any;
use std::cell::RefCell;
use std::collections::VecDeque;

/// Default duration of a slide transition in seconds (~250 ms).
pub const TRANSITION_DURATION_SECS: f64 = 0.25;

/// Payload of a form pushed onto the screen stack.
pub struct PushedForm {
    /// Boxed form value (e.g. `FormOrder`) moved into the secondary `App`.
    pub form: Box<dyn Any>,
    /// Designed title of the form.
    pub title: String,
    /// Designed width of the form in logical pixels.
    pub width: f32,
    /// Designed height of the form in logical pixels.
    pub height: f32,
    /// Whether the desktop box has a title bar and a border.
    pub framed: bool,
}

/// Queued navigation request emitted by form handlers and drained by the host.
pub enum ScreenRequest {
    /// Push a secondary form onto the stack over the current screen.
    Push(PushedForm),
    /// Close the top pushed screen.
    Close,
}

/// Queued request to show a form inside a container of the main form.
pub struct PageRequest {
    /// Name of the container, as the Object Inspector shows it.
    pub container: String,
    /// The form to show there, in place of the one it had.
    pub page: PushedForm,
}

thread_local! {
    static REQUESTS: RefCell<VecDeque<ScreenRequest>> = const { RefCell::new(VecDeque::new()) };
    static PAGES: RefCell<Vec<PageRequest>> = const { RefCell::new(Vec::new()) };
}

/// Queues a request to show `form` inside `container`, a `Panel` of the main
/// form. A second request for the same container replaces the first.
pub fn show_in(container: &str, form: Box<dyn Any>, title: impl Into<String>, size: (f32, f32)) {
    let request = PageRequest {
        container: container.to_string(),
        page: PushedForm {
            form,
            title: title.into(),
            width: size.0,
            height: size.1,
            framed: false,
        },
    };
    PAGES.with(|q| {
        let mut q = q.borrow_mut();
        q.retain(|r| r.container != request.container);
        q.push(request);
    });
}

/// Drains the queued [`PageRequest`] items, one per container.
pub fn drain_pages() -> Vec<PageRequest> {
    PAGES.with(|q| q.borrow_mut().drain(..).collect())
}

/// Queues a request to push `form` onto the screen stack.
pub fn push(form: Box<dyn Any>, title: impl Into<String>, width: f32, height: f32) {
    request_push(PushedForm {
        form,
        title: title.into(),
        width,
        height,
        framed: true,
    });
}

/// Like [`push`], for a form whose `border_style` is `bsNone`: the desktop box is
/// the form alone, with no title bar and no border.
pub fn push_frameless(form: Box<dyn Any>, title: impl Into<String>, width: f32, height: f32) {
    request_push(PushedForm {
        form,
        title: title.into(),
        width,
        height,
        framed: false,
    });
}

fn request_push(form: PushedForm) {
    REQUESTS.with(|q| q.borrow_mut().push_back(ScreenRequest::Push(form)));
}

/// Queues a request to close the top pushed screen.
pub fn close() {
    REQUESTS.with(|q| {
        q.borrow_mut().push_back(ScreenRequest::Close);
    });
}

/// Drains all queued screen requests in FIFO order.
pub fn drain_requests() -> Vec<ScreenRequest> {
    REQUESTS.with(|q| q.borrow_mut().drain(..).collect())
}

/// Returns `true` if there are queued screen requests waiting for the host.
pub fn has_pending_requests() -> bool {
    REQUESTS.with(|q| !q.borrow().is_empty())
}

/// Clears any queued screen requests (intended for isolated unit tests).
pub fn clear_requests() {
    REQUESTS.with(|q| q.borrow_mut().clear());
}

/// Linear transition progress in `0.0..=1.0` for `elapsed` seconds over `duration`.
pub fn transition_progress(elapsed: f64, duration: f64) -> f64 {
    if duration <= 0.0 {
        return 1.0;
    }
    (elapsed / duration).clamp(0.0, 1.0)
}

/// Cubic ease-out curve for smooth screen slides.
pub fn ease_out_cubic(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Transition {
    started_at: f64,
    duration: f64,
    start_progress: f64,
}

impl Transition {
    fn new(now: f64, duration: f64, start_progress: f64) -> Self {
        Self {
            started_at: now,
            duration,
            start_progress: start_progress.clamp(0.0, 1.0),
        }
    }

    fn progress(&self, now: f64) -> f64 {
        let remaining = 1.0 - self.start_progress;
        if remaining <= 0.0 || self.duration <= 0.0 {
            return 1.0;
        }
        let effective_duration = self.duration * remaining;
        let elapsed = (now - self.started_at).max(0.0);
        let frac = transition_progress(elapsed, effective_duration);
        (self.start_progress + remaining * frac).clamp(0.0, 1.0)
    }
}

struct ClosingScreen<T> {
    screen: T,
    transition: Transition,
}

/// Pure screen stack supporting arbitrary depth and time-based slide transitions.
pub struct ScreenStack<T> {
    stack: Vec<T>,
    opening: Option<Transition>,
    closing: Option<ClosingScreen<T>>,
    duration: f64,
}

impl<T> Default for ScreenStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ScreenStack<T> {
    /// Creates an empty screen stack using [`TRANSITION_DURATION_SECS`].
    pub fn new() -> Self {
        Self::with_duration(TRANSITION_DURATION_SECS)
    }

    /// Creates an empty screen stack with a custom transition duration in seconds.
    pub fn with_duration(duration: f64) -> Self {
        Self {
            stack: Vec::new(),
            opening: None,
            closing: None,
            duration: duration.max(0.0),
        }
    }

    /// Returns `true` when there are no active screens on the stack.
    pub fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }

    /// Returns the number of active screens on the stack.
    pub fn len(&self) -> usize {
        self.stack.len()
    }

    /// Returns all active screens from bottom to top.
    pub fn screens(&self) -> &[T] {
        &self.stack
    }

    /// Returns mutable access to all active screens from bottom to top.
    pub fn screens_mut(&mut self) -> &mut [T] {
        &mut self.stack
    }

    /// Returns the top active screen, if any.
    pub fn top(&self) -> Option<&T> {
        self.stack.last()
    }

    /// Returns mutable access to the top active screen, if any.
    pub fn top_mut(&mut self) -> Option<&mut T> {
        self.stack.last_mut()
    }

    /// Returns the screen currently animating out, if any.
    pub fn closing(&self) -> Option<&T> {
        self.closing.as_ref().map(|c| &c.screen)
    }

    /// Returns mutable access to the screen currently animating out, if any.
    pub fn closing_mut(&mut self) -> Option<&mut T> {
        self.closing.as_mut().map(|c| &mut c.screen)
    }

    /// Returns `true` while an opening or closing slide transition is active.
    pub fn is_animating(&self) -> bool {
        self.opening.is_some() || self.closing.is_some()
    }

    /// Pushes `screen` onto the top of the stack.
    ///
    /// When `animated` is `true`, the new top screen starts sliding in from the right.
    pub fn push(&mut self, screen: T, now: f64, animated: bool) {
        self.closing = None;
        self.stack.push(screen);
        self.opening = if animated && self.duration > 0.0 {
            Some(Transition::new(now, self.duration, 0.0))
        } else {
            None
        };
    }

    /// Pops the top screen from the stack.
    ///
    /// Returns `false` if the stack is empty. If `animated` is `true` and the
    /// top screen was still sliding in, the closing slide begins from its
    /// current visual position rather than jumping.
    pub fn close_top(&mut self, now: f64, animated: bool) -> bool {
        let Some(screen) = self.stack.pop() else {
            return false;
        };
        let open_progress = self.opening.take().map(|t| t.progress(now)).unwrap_or(1.0);
        if animated && self.duration > 0.0 && open_progress > 0.0 {
            let start_close = 1.0 - open_progress;
            self.closing = Some(ClosingScreen {
                screen,
                transition: Transition::new(now, self.duration, start_close),
            });
        } else {
            self.closing = None;
        }
        true
    }

    /// Advances active transitions to `now`, returning any closing screen that has finished.
    pub fn advance(&mut self, now: f64) -> Option<T> {
        if let Some(t) = self.opening
            && t.progress(now) >= 1.0
        {
            self.opening = None;
        }
        if let Some(c) = &self.closing
            && c.transition.progress(now) >= 1.0
        {
            return self.closing.take().map(|c| c.screen);
        }
        None
    }

    /// Horizontal offset fraction (`0.0` settled, `1.0` off-screen right) for the top screen.
    pub fn top_offset_fraction(&self, now: f64) -> f64 {
        match self.opening {
            Some(t) => 1.0 - ease_out_cubic(t.progress(now)),
            None => 0.0,
        }
    }

    /// Horizontal offset fraction (`0.0` settled, `1.0` off-screen right) for the closing screen.
    pub fn closing_offset_fraction(&self, now: f64) -> Option<f64> {
        self.closing
            .as_ref()
            .map(|c| ease_out_cubic(c.transition.progress(now)))
    }
}

/// Returns whether an `AppBar`-style `ToolBar` should show its Back arrow.
pub fn should_show_back(show_back: &str, is_pushed_screen: bool) -> bool {
    match show_back {
        "Always" => true,
        "Never" => false,
        _ => is_pushed_screen,
    }
}
