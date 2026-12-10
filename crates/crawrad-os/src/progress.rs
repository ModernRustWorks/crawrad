//! **What a slow step is working on right now**, for a splash to show.
//!
//! The splash runs on its own thread and polls; the work runs on the main one
//! and cannot stop to draw. So the work leaves a note here and carries on,
//! and the splash reads it at its own pace. The same shape the IDE already
//! uses for the opening step and for Makepad's shader count.
//!
//! It lives in THIS crate because it is the only one both sides reach: the
//! splash and the crates that do the slow work all depend on it, and none of
//! them depends on another.
//!
//! A step that says nothing is not a failure: `said` answers `None`, the
//! splash shows the plain label, and nothing waits.

use crawrad_note::note;
use std::sync::Mutex;

/// What is being worked on, and how far: the name of the thing, then done
/// out of total.
type Doing = (String, usize, usize);

/// Written by whoever is working, read by whoever is drawing.
///
/// A `Mutex` and not an atomic because the interesting part is a NAME -- the
/// file being read, the crate being walked -- which is what makes a frozen
/// bar read as work instead of as a hang. Held for one assignment at a time,
/// by one writer, so a reader never waits long enough to drop a frame.
static DOING: Mutex<Option<Doing>> = Mutex::new(None);

/// **Says what is being worked on**, and how far along it is.
///
/// Fire and forget: a poisoned lock means a writer panicked mid-assignment,
/// and a splash line is never worth propagating that.
#[note("progress-say")]
pub fn say(what: &str, done: usize, total: usize) {
    if let Ok(mut slot) = DOING.lock() {
        *slot = Some((what.to_string(), done, total));
    }
}

/// **What is being worked on**, or `None` when nothing said so.
#[note("progress-said")]
pub fn said() -> Option<Doing> {
    DOING.lock().ok()?.clone()
}

/// **Takes the note down**: the step that was speaking has finished.
#[note("progress-done")]
pub fn done() {
    if let Ok(mut slot) = DOING.lock() {
        *slot = None;
    }
}

#[cfg(test)]
#[path = "test/progress/test.rs"]
mod test;
