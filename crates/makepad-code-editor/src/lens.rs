//! Which title of a code lens row a click landed on.
//!
//! A row carries every lens of its line, joined by ` | ` -- "6 references |
//! Run", or a conflict's "Accept Current Change | Accept Incoming Change |
//! Accept Both Changes". The click knew the row; the title is what was meant.

/// What separates the titles of one lens row.
pub const SEPARATOR: &str = " | ";

/// The title under `column` (in characters from the row's start), counting
/// from 0. A click on a separator belongs to the title before it, one past
/// the end to the last.
pub fn segment_at(text: &str, column: usize) -> usize {
    let before: String = text.chars().take(column).collect();
    before.matches(SEPARATOR).count()
}

#[cfg(test)]
#[path = "test/lens/test.rs"]
mod tests;
