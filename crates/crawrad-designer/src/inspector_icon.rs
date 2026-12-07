//! The drawings the Object Inspector puts on a row.
//!
//! # Why a table of its own, and why constants
//!
//! The same two arguments `ide_app/explorer/icon.rs` makes, and they hold here
//! for the same reasons. A `match` would pull the choice back into one place —
//! the editor would say *which kind it is* and this file would decide what it
//! looks like, which is the central switch `super::editors` exists to
//! remove. A constant is additive.
//!
//! And it is not `Chrome` (`ide_app/icon.rs`): that table answers *what does
//! this button DO?* and is compared character by character against the egui
//! shell's `icones.rs`, so a role added there means editing the other binary's
//! file. These answer *what shape is this row?*, and no other shell draws them.
//!
//! What keeps them honest is the same oracle as the Explorer's:
//! `every_inspector_icon_exists_in_codicons` reads the `cmap` of the font file
//! and charges every drawing. A code point the font does not have is an
//! **empty box** on screen, and nothing complains.

use crawrad_note::note;
#[note("inspector-icon-rowicon")]
/// **The chrome role each row icon IS** (#194).
///
/// These four were code points of `codicon.ttf` -- a SECOND font set
/// beside `Chrome`, which is why they outlived the first migration
/// (#181). They are roles of the one catalogue now, so the Inspector's
/// rows draw from the same strip as every other icon in the IDE, and the
/// font has one fewer reason to exist.
/// **What a row of the Inspector shows in its gutter** (#194).
///
/// These four were CODE POINTS of `codicon.ttf` -- a second font set
/// beside `Chrome`, which is why they outlived the first migration
/// (#181). They are names now, and the IDE turns a name into a drawing
/// from the one strip, so nothing here knows what a font is.
///
/// The enum lives in this crate and the mapping lives in the IDE because
/// `crawrad-project`, where `Chrome` is, depends on `crawrad-actions`,
/// which depends on this one: pointing at it from here closes a cycle.
/// The IDE sees both and is the right place to join them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowIcon {
    /// A branch that is folded.
    FoldClosed,
    /// A branch that is open.
    FoldOpen,
    /// "Open this in the editor".
    OpenEditor,
    /// "Empty this".
    Clear,
}

/// A branch that is folded.
pub const FOLD_CLOSED: RowIcon = RowIcon::FoldClosed;

/// A branch that is open.
pub const FOLD_OPEN: RowIcon = RowIcon::FoldOpen;

/// "Open this in the editor".
pub const OPEN_EDITOR: RowIcon = RowIcon::OpenEditor;

/// "Empty this".
pub const CLEAR: RowIcon = RowIcon::Clear;

/// Every row icon, for whoever draws them all.
pub const ALL: &[RowIcon] = &[FOLD_CLOSED, FOLD_OPEN, OPEN_EDITOR, CLEAR];
