//! The Color dialog of the IDE: the shared model, and where the colour goes.

pub use crawrad_ir::color_dialog::*;
use crawrad_note::note;

#[note("color-dialog-colortarget")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorTarget {
    /// A component or form property in the Object Inspector.
    Property { node: String, key: String },
    /// A 0-based field in the Color Scheme options page.
    SchemeField(usize),
}
