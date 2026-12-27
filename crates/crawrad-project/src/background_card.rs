//! **The card of work done in the background**: a Run in the browser or on a device, a
//! publish. The task writes it, and the window reads it when it draws.
//!
//! It is shared and not sent through the task's channel, because that channel carries one
//! answer per frame: cargo writes its lines faster than the window draws, and a card fed
//! from a channel that collapses would count the crates wrong.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::build_progress::{BuildProgress, Finish};

/// The end of a task the person stopped.
pub(crate) const STOPPED: &str = "cancelled";

/// What the task writes, and where it reads that it must stop.
#[derive(Clone)]
pub(crate) struct Card {
    progress: Arc<Mutex<BuildProgress>>,
    stop: Arc<AtomicBool>,
}

impl Card {
    /// Whether the person asked for it to stop.
    pub(crate) fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    fn read(&self) -> BuildProgress {
        let now = self.progress.lock();
        now.unwrap_or_else(|e| e.into_inner()).clone()
    }
}

/// Changes the card, through a panic in another thread if need be.
///
/// A poisoned lock means some other step panicked while holding it. The card is a progress
/// report: losing the rest of it, and with it the person's only sight of what the work is
/// doing, is a worse answer than writing to a card whose last line may be odd.
pub(crate) fn write_card(card: &Card, change: impl FnOnce(&mut BuildProgress)) {
    let mut now = card.progress.lock().unwrap_or_else(|e| e.into_inner());
    change(&mut now);
    drop(now);
    // The window draws when it is woken: without this the card would be right and the
    // screen a minute behind
    crawrad_os::tasks::wake();
}

/// The card of the last work that began, and when that was.
#[derive(Default)]
pub(crate) struct BackgroundCard(Option<(Card, Instant)>);

impl BackgroundCard {
    /// The card of work that begins now, for its task to write.
    pub(crate) fn begin(&mut self, action: &str, package: &str, command: &str) -> Card {
        let card = Card {
            progress: Arc::new(Mutex::new(BuildProgress::new(action, package, command))),
            stop: Arc::default(),
        };
        self.0 = Some((card.clone(), Instant::now()));
        card
    }

    /// The card as it stands. One that ended is told once: it does not come back over
    /// what the window shows next.
    pub(crate) fn news(&mut self) -> Option<BuildProgress> {
        let (card, _) = self.0.as_ref()?;
        let now = card.read();
        if now.finished().is_some() {
            self.0 = None;
        }
        Some(now)
    }

    /// Asks the task to stop.
    pub(crate) fn stop(&self) {
        if let Some((card, _)) = &self.0 {
            card.stop.store(true, Ordering::SeqCst);
        }
    }

    /// Ends it with its last line. The time is of the whole work, from the click, and not
    /// of the build alone: the rest is part of what the person waited for.
    pub(crate) fn end(&self, success: bool, last: &str) {
        let Some((card, started)) = &self.0 else {
            return;
        };
        let (elapsed, cancelled) = (started.elapsed(), !success && card.stopped());
        write_card(card, |c| {
            c.append_log_line(last.to_string());
            c.finish(Finish {
                success,
                cancelled,
                errors: usize::from(!success && !cancelled),
                warnings: 0,
                elapsed,
            });
        });
    }
}

#[cfg(test)]
#[path = "test/background_card/test.rs"]
mod test;
