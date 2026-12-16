//! The Data Explorer's view types, shared by `crawrad-host`, which fills them,
//! and the widgets in `makepad-code-editor`, which draw them and answer
//! [`Command`]s.
//!
//! Plain data and nothing else: the widgets are licensed for user apps, so the
//! types they read must not come from a GPL crate.

#![forbid(unsafe_code)]

pub mod command;
pub mod view;

pub use command::{Command, ConnectField, ConnectKindView};
pub use view::{
    ConnectView, GridView, MessageLine, QueryProblemView, QueryView, SqlHighlight,
    SqlHighlightKind, Tone, TreeRow, TreeRowKind,
};
