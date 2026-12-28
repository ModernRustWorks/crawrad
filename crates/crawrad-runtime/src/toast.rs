//! Pure transient toast queue, timing, and cross-screen request/action queues.
//!
//! Any form (main or pushed screen) can call [`show`], which queues a request
//! drained by the host overlay on the UI thread. Only one toast is shown at a
//! time; a new toast replaces any active one.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};

/// Default display duration for a toast in seconds.
pub const DEFAULT_DURATION_SECS: u64 = 3;

static NEXT_SOURCE_ID: AtomicU64 = AtomicU64::new(1);

/// Returns a fresh unique identifier for a `Toast` component instance.
pub fn next_id() -> u64 {
    NEXT_SOURCE_ID.fetch_add(1, Ordering::Relaxed)
}

/// Queued request to display a toast on the top-most screen.
#[derive(Debug, Clone, PartialEq)]
pub struct ToastRequest {
    /// Unique identifier of the `Toast` component that emitted this request.
    pub source_id: u64,
    /// Message text shown in the toast.
    pub text: String,
    /// Optional action button label (empty hides the button).
    pub action: String,
    /// Display duration in seconds.
    pub duration_secs: f64,
}

/// Currently visible toast state.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveToast {
    /// Unique identifier of the `Toast` component that emitted this toast.
    pub source_id: u64,
    /// Message text shown in the toast.
    pub text: String,
    /// Optional action button label (empty hides the button).
    pub action: String,
    /// Timestamp (`seconds_since_app_start`) when this toast started showing.
    pub started_at: f64,
    /// Display duration in seconds.
    pub duration_secs: f64,
}

impl ActiveToast {
    /// Returns `true` if this toast has reached or exceeded its duration at `now`.
    pub fn is_expired(&self, now: f64) -> bool {
        (now - self.started_at) >= self.duration_secs.max(0.0)
    }

    /// Returns the remaining seconds before expiration at `now`, clamped to `>= 0.0`.
    pub fn remaining_secs(&self, now: f64) -> f64 {
        (self.duration_secs - (now - self.started_at)).max(0.0)
    }
}

/// Windows narrower than this are a phone's, where the toast goes edge to edge.
const WIDE_WINDOW: f64 = 600.0;
/// Room beside the text: the paddings, and the action's own.
const TOAST_SIDES: f64 = 56.0;
/// A generous width for a letter of the toast's text.
const TOAST_LETTER: f64 = 7.5;

/// How wide the toast is in a window `window` wide: the whole of it on a phone,
/// as wide as its text in a larger one, where a bar from edge to edge would hide
/// the bottom of the screen to say a few words.
pub fn bar_width(window: f64, text: &str, action: &str) -> f64 {
    let whole = (window - 28.0).max(80.0);
    if window < WIDE_WINDOW {
        return whole;
    }
    let letters = text.chars().count() + action.chars().count();
    (letters as f64 * TOAST_LETTER + TOAST_SIDES)
        .clamp(344.0, 672.0)
        .min(whole)
}

/// Pure single-slot toast queue where a new toast replaces the current one.
#[derive(Debug, Clone, Default)]
pub struct ToastQueue {
    current: Option<ActiveToast>,
}

impl ToastQueue {
    /// Creates an empty toast queue.
    pub fn new() -> Self {
        Self { current: None }
    }

    /// Shows `req` starting at `now`, replacing any currently active toast.
    pub fn push(&mut self, req: ToastRequest, now: f64) {
        self.current = Some(ActiveToast {
            source_id: req.source_id,
            text: req.text,
            action: req.action,
            started_at: now,
            duration_secs: req.duration_secs.max(0.1),
        });
    }

    /// Advances the queue to `now`, dismissing the active toast if expired.
    ///
    /// Returns `true` if the active toast was dismissed.
    pub fn advance(&mut self, now: f64) -> bool {
        if self.current.as_ref().is_some_and(|t| t.is_expired(now)) {
            self.current = None;
            true
        } else {
            false
        }
    }

    /// Dismisses the active toast immediately, returning its `source_id` if one was active.
    pub fn dismiss(&mut self) -> Option<u64> {
        self.current.take().map(|t| t.source_id)
    }

    /// Returns the currently active toast, if any.
    pub fn current(&self) -> Option<&ActiveToast> {
        self.current.as_ref()
    }

    /// Returns `true` if a toast is currently active.
    pub fn is_active(&self) -> bool {
        self.current.is_some()
    }
}

thread_local! {
    static REQUESTS: RefCell<VecDeque<ToastRequest>> = const { RefCell::new(VecDeque::new()) };
    static ACTION_CLICKS: RefCell<VecDeque<u64>> = const { RefCell::new(VecDeque::new()) };
}

/// Queues a request to show a toast notification.
pub fn show(
    source_id: u64,
    text: impl Into<String>,
    action: impl Into<String>,
    duration_secs: f64,
) {
    REQUESTS.with(|q| {
        q.borrow_mut().push_back(ToastRequest {
            source_id,
            text: text.into(),
            action: action.into(),
            duration_secs: duration_secs.max(0.1),
        });
    });
}

/// Drains all queued toast requests in FIFO order.
pub fn drain_requests() -> Vec<ToastRequest> {
    REQUESTS.with(|q| q.borrow_mut().drain(..).collect())
}

/// Returns `true` if there are queued toast requests waiting for the host.
pub fn has_pending_requests() -> bool {
    REQUESTS.with(|q| !q.borrow().is_empty())
}

/// Returns `true` if there are pending toast action clicks waiting to be dispatched.
pub fn has_pending_actions() -> bool {
    ACTION_CLICKS.with(|q| !q.borrow().is_empty())
}

/// Records that the user clicked the action button of the toast owned by `source_id`.
pub fn notify_action(source_id: u64) {
    ACTION_CLICKS.with(|q| {
        q.borrow_mut().push_back(source_id);
    });
}

/// Consumes a pending action click for `source_id`, returning `true` if one was queued.
pub fn take_action(source_id: u64) -> bool {
    ACTION_CLICKS.with(|q| {
        let mut q = q.borrow_mut();
        if let Some(pos) = q.iter().position(|&id| id == source_id) {
            q.remove(pos);
            true
        } else {
            false
        }
    })
}

/// Clears all queued toast requests and action clicks (intended for isolated unit tests).
pub fn clear_all() {
    REQUESTS.with(|q| q.borrow_mut().clear());
    ACTION_CLICKS.with(|q| q.borrow_mut().clear());
}

/// What one event means to a press on the toast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressStep {
    /// Not a pointer event: a draw, a timer, a key.
    Unrelated,
    /// A finger or a button went down, on the toast or elsewhere.
    Down {
        /// Whether it landed on the toast.
        inside: bool,
    },
    /// The pointer moved.
    Move,
    /// The last finger, or the button, went up.
    Up,
}

/// Who owns the press in course: the toast, from a press on it to its release,
/// or whatever is underneath.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PressOwner {
    held: bool,
}

impl PressOwner {
    /// Takes one step. `true` when the event is the toast's alone.
    ///
    /// An unrelated event changes nothing: draws and timers arrive between a
    /// press and its release, and ending the press there left the action button
    /// down for ever.
    pub fn take(&mut self, step: PressStep) -> bool {
        match step {
            PressStep::Unrelated => false,
            PressStep::Down { inside } => {
                self.held = inside;
                inside
            }
            PressStep::Move => self.held,
            PressStep::Up => std::mem::take(&mut self.held),
        }
    }
}

#[cfg(test)]
#[path = "test/toast/test.rs"]
mod test;
