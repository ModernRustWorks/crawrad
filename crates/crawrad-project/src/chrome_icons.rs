//! **The chrome icons, drawn** — the IDE's own 49 roles leaving the font
//! behind (issue #181).
//!
//! # Why this file exists
//!
//! [`crate::icons::Chrome`] answers *what does this button do?*, and until now
//! it answered with a **character** out of `codicon.ttf`. The owner delegated
//! the choice between an icon font and real icons with one ruler — licence,
//! usability, distribution — and the answer was: **icons are drawings of
//! ours, and an icon font lives nowhere**, not in the IDE and not in a
//! generated application.
//!
//! The vocabulary is the one [`crate::icons::ClassIcon`] already draws in:
//! [`IconStep`] on a 16×16 grid, one ink, rasterized by an exact CPU port of
//! Makepad's `Sdf2d`. So a chrome icon is **code**: a missing one is a compile
//! error instead of an empty box on a machine nobody tested on, it takes the
//! theme's colour, and it is resolution independent.
//!
//! # The grid, so 49 drawings look like one set
//!
//! - the optical box is **2..14**: nothing touches the edge of the grid;
//! - a stroked shape is drawn with [`crawrad_ir::icon::STROKE`], never thicker
//!   — weight is what makes a set look like a set;
//! - a shape that is CONCEPTUALLY filled (a dot, an arrow head, a play
//!   triangle) is filled; everything else is stroked, as the VS Code set the
//!   owner has been looking at does it;
//! - there are **no arcs in the vocabulary**, so a curve is a polyline, and
//!   four to six points is plenty at 16 px.
//!
//! # Two traps of this rasterizer, both measured here on 06/12/2026
//!
//! 1. **A filled polygon that winds the wrong way paints NOTHING**, with no
//!    error of any kind. Three arrow heads were simply absent from the contact
//!    sheet while the test that counts ink stayed green, because the rest of
//!    the icon had ink to spare. `every_paint_step_puts_ink_on_the_grid` now
//!    refuses a paint step that changes nothing.
//! 2. **A `Box` whose radius approaches half its width is a LOZENGE**, not a
//!    rounded rectangle: the first lock came out a diamond sitting on a
//!    pillow. Keep `r` well under `w / 2`, or use a stroked `Circle` and paint
//!    over the half you do not want.
//!
//! # Two roles must never draw the same picture
//!
//! `no_chrome_role_repeats_another_ones_drawing` already refused that once for
//! the glyphs, and the rule carries over here: two roles that draw the same
//! thing are usually one role with two names.

use crawrad_ir::icon::IconStep::{self, *};
use crawrad_note::note;

use crate::icons::Chrome;

impl Chrome {
    /// **The drawing of this role**, or `None` while it is still a glyph.
    ///
    /// The `None` arm is the debt the ratchet counts
    /// (`crate::test::chrome_icons`): it only ever shrinks, and when it
    /// reaches zero `codicon.ttf` leaves the repository.
    #[note("chrome-icons-steps")]
    pub fn steps(self) -> Option<&'static [IconStep]> {
        Some(match self {
            // ---- the pointing set: one chevron, turned ---------------------
            Self::ChevronDown => &[
                MoveTo(4.5, 6.5),
                LineTo(8.0, 10.0),
                LineTo(11.5, 6.5),
                Stroke,
            ],
            Self::ChevronRight => &[
                MoveTo(6.5, 4.5),
                LineTo(10.0, 8.0),
                LineTo(6.5, 11.5),
                Stroke,
            ],
            Self::ArrowRight => &[
                MoveTo(3.0, 8.0),
                LineTo(12.0, 8.0),
                Stroke,
                MoveTo(8.5, 4.5),
                LineTo(12.0, 8.0),
                LineTo(8.5, 11.5),
                Stroke,
            ],

            // ---- the plain marks -------------------------------------------
            Self::New => &[
                MoveTo(8.0, 3.5),
                LineTo(8.0, 12.5),
                Stroke,
                MoveTo(3.5, 8.0),
                LineTo(12.5, 8.0),
                Stroke,
            ],
            Self::Close => &[
                MoveTo(4.0, 4.0),
                LineTo(12.0, 12.0),
                Stroke,
                MoveTo(12.0, 4.0),
                LineTo(4.0, 12.0),
                Stroke,
            ],
            Self::Check => &[
                MoveTo(3.5, 8.5),
                LineTo(6.5, 11.5),
                LineTo(12.5, 4.5),
                Stroke,
            ],
            Self::More => &[
                Circle {
                    x: 3.5,
                    y: 8.0,
                    r: 1.0,
                },
                Fill,
                Circle {
                    x: 8.0,
                    y: 8.0,
                    r: 1.0,
                },
                Fill,
                Circle {
                    x: 12.5,
                    y: 8.0,
                    r: 1.0,
                },
                Fill,
            ],

            // ---- the dot of unsaved work ------------------------------------
            Self::Unsaved => &[
                Circle {
                    x: 8.0,
                    y: 8.0,
                    r: 3.5,
                },
                Fill,
            ],

            // ---- the two runs, and which is which ---------------------------
            //
            // Measured, because the names mislead: `Start` is `project.run` --
            // the big Run of the toolbar -- and `Run` is
            // `project.run_without_debugging`. So the PLAIN play goes to
            // `Start`, which is the button the eye looks for, and the one that
            // runs without a debugger wears the frame.
            Self::Start => &[
                MoveTo(5.0, 3.5),
                LineTo(12.5, 8.0),
                LineTo(5.0, 12.5),
                ClosePath,
                Fill,
            ],
            Self::Run => &[
                Box {
                    x: 2.5,
                    y: 2.5,
                    w: 11.0,
                    h: 11.0,
                    r: 2.0,
                },
                Stroke,
                MoveTo(6.3, 5.0),
                LineTo(11.0, 8.0),
                LineTo(6.3, 11.0),
                ClosePath,
                Fill,
            ],

            // ---- the debugger's transport -----------------------------------
            Self::DebugContinue => &[
                MoveTo(3.5, 4.0),
                LineTo(3.5, 12.0),
                Stroke,
                MoveTo(6.5, 4.5),
                LineTo(12.5, 8.0),
                LineTo(6.5, 11.5),
                ClosePath,
                Fill,
            ],
            Self::DebugPause => &[
                Rect {
                    x: 5.0,
                    y: 4.0,
                    w: 2.0,
                    h: 8.0,
                },
                Fill,
                Rect {
                    x: 9.0,
                    y: 4.0,
                    w: 2.0,
                    h: 8.0,
                },
                Fill,
            ],
            Self::DebugStop => &[
                Box {
                    x: 4.5,
                    y: 4.5,
                    w: 7.0,
                    h: 7.0,
                    r: 0.8,
                },
                Fill,
            ],
            // The bug: a body, a head and the legs, which is as much as 16 px
            // holds.
            // The bug: a head, a body, three legs a side. Two drafts failed
            // on the contact sheet before this one -- a splat, then something
            // that read as an eye -- and both failed the same way: a `Box`
            // with `r` near half its width is a lozenge here, and a lozenge
            // with a line down it is not an insect.
            Self::Debug => &[
                Circle {
                    x: 8.0,
                    y: 4.4,
                    r: 1.5,
                },
                Stroke,
                Box {
                    x: 5.2,
                    y: 6.2,
                    w: 5.6,
                    h: 6.6,
                    r: 1.6,
                },
                Stroke,
                MoveTo(3.0, 7.0),
                LineTo(5.2, 8.0),
                Stroke,
                MoveTo(13.0, 7.0),
                LineTo(10.8, 8.0),
                Stroke,
                MoveTo(2.8, 9.6),
                LineTo(5.2, 9.6),
                Stroke,
                MoveTo(13.2, 9.6),
                LineTo(10.8, 9.6),
                Stroke,
                MoveTo(3.0, 12.2),
                LineTo(5.2, 11.2),
                Stroke,
                MoveTo(13.0, 12.2),
                LineTo(10.8, 11.2),
                Stroke,
            ],
            // Over, into, out of: one dot on the line, and the arrow says where
            // the step goes relative to it.
            Self::StepOver => &[
                MoveTo(3.0, 10.0),
                LineTo(3.6, 7.6),
                LineTo(5.6, 5.8),
                LineTo(8.0, 5.2),
                LineTo(10.4, 5.8),
                LineTo(12.4, 7.6),
                LineTo(13.0, 10.0),
                Stroke,
                MoveTo(13.4, 7.6),
                LineTo(13.0, 10.2),
                LineTo(10.6, 9.6),
                ClosePath,
                Fill,
                Circle {
                    x: 8.0,
                    y: 11.6,
                    r: 1.6,
                },
                Fill,
            ],
            Self::StepInto => &[
                MoveTo(8.0, 2.8),
                LineTo(8.0, 8.4),
                Stroke,
                MoveTo(10.4, 6.6),
                LineTo(8.0, 9.2),
                LineTo(5.6, 6.6),
                ClosePath,
                Fill,
                Circle {
                    x: 8.0,
                    y: 12.2,
                    r: 1.6,
                },
                Fill,
            ],
            Self::StepOut => &[
                MoveTo(8.0, 9.2),
                LineTo(8.0, 3.6),
                Stroke,
                MoveTo(5.6, 5.4),
                LineTo(8.0, 2.8),
                LineTo(10.4, 5.4),
                ClosePath,
                Fill,
                Circle {
                    x: 8.0,
                    y: 12.2,
                    r: 1.6,
                },
                Fill,
            ],

            // ---- the file set -------------------------------------------------
            // The page is the same rectangle everywhere, and what is ON it says
            // which role it is.
            Self::Save => &[
                Box {
                    x: 2.8,
                    y: 2.8,
                    w: 10.4,
                    h: 10.4,
                    r: 1.0,
                },
                Stroke,
                Rect {
                    x: 5.6,
                    y: 2.8,
                    w: 4.8,
                    h: 3.4,
                },
                Fill,
                Rect {
                    x: 5.0,
                    y: 8.6,
                    w: 6.0,
                    h: 4.6,
                },
                Stroke,
            ],
            Self::SaveAll => &[
                Box {
                    x: 2.2,
                    y: 2.2,
                    w: 8.6,
                    h: 8.6,
                    r: 1.0,
                },
                Stroke,
                Rect {
                    x: 4.6,
                    y: 2.2,
                    w: 3.8,
                    h: 2.8,
                },
                Fill,
                Box {
                    x: 5.4,
                    y: 5.4,
                    w: 8.4,
                    h: 8.4,
                    r: 1.0,
                },
                Stroke,
                Rect {
                    x: 7.8,
                    y: 5.4,
                    w: 3.6,
                    h: 2.6,
                },
                Fill,
            ],
            Self::NewFile => &[
                MoveTo(3.5, 2.6),
                LineTo(9.0, 2.6),
                LineTo(12.0, 5.6),
                LineTo(12.0, 13.4),
                LineTo(3.5, 13.4),
                ClosePath,
                Stroke,
                MoveTo(7.8, 7.4),
                LineTo(7.8, 11.4),
                Stroke,
                MoveTo(5.8, 9.4),
                LineTo(9.8, 9.4),
                Stroke,
            ],
            Self::NewFolder => &[
                MoveTo(2.4, 12.6),
                LineTo(2.4, 3.6),
                LineTo(6.4, 3.6),
                LineTo(7.6, 5.4),
                LineTo(13.6, 5.4),
                LineTo(13.6, 12.6),
                ClosePath,
                Stroke,
                MoveTo(8.0, 7.4),
                LineTo(8.0, 11.0),
                Stroke,
                MoveTo(6.2, 9.2),
                LineTo(9.8, 9.2),
                Stroke,
            ],
            Self::ClearChat => &[
                MoveTo(2.8, 4.6),
                LineTo(13.2, 4.6),
                Stroke,
                MoveTo(6.2, 4.6),
                LineTo(6.6, 2.8),
                LineTo(9.4, 2.8),
                LineTo(9.8, 4.6),
                Stroke,
                MoveTo(4.2, 6.2),
                LineTo(5.0, 13.2),
                LineTo(11.0, 13.2),
                LineTo(11.8, 6.2),
                Stroke,
            ],
            Self::Edit => &[
                MoveTo(3.0, 13.0),
                LineTo(3.8, 10.2),
                LineTo(10.6, 3.4),
                LineTo(12.6, 5.4),
                LineTo(5.8, 12.2),
                ClosePath,
                Stroke,
                MoveTo(9.2, 4.8),
                LineTo(11.2, 6.8),
                Stroke,
            ],
            Self::Refresh => &[
                MoveTo(12.4, 5.4),
                LineTo(11.2, 4.0),
                LineTo(9.4, 3.2),
                LineTo(7.4, 3.2),
                LineTo(5.4, 4.0),
                LineTo(4.0, 5.6),
                LineTo(3.4, 7.6),
                LineTo(3.6, 9.6),
                LineTo(4.8, 11.4),
                LineTo(6.6, 12.5),
                LineTo(8.8, 12.6),
                LineTo(10.8, 11.8),
                Stroke,
                MoveTo(13.2, 2.4),
                LineTo(13.2, 5.6),
                LineTo(9.4, 5.6),
                ClosePath,
                Fill,
            ],

            // ---- the state marks --------------------------------------------
            Self::Error => &[
                Circle {
                    x: 8.0,
                    y: 8.0,
                    r: 5.0,
                },
                Stroke,
                MoveTo(5.8, 5.8),
                LineTo(10.2, 10.2),
                Stroke,
                MoveTo(10.2, 5.8),
                LineTo(5.8, 10.2),
                Stroke,
            ],
            Self::Warning => &[
                MoveTo(8.0, 2.8),
                LineTo(14.0, 13.0),
                LineTo(2.0, 13.0),
                ClosePath,
                Stroke,
                MoveTo(8.0, 6.5),
                LineTo(8.0, 9.5),
                Stroke,
                Circle {
                    x: 8.0,
                    y: 11.3,
                    r: 0.6,
                },
                Fill,
            ],

            // ---- the magnifier ----------------------------------------------
            // A bigger lens and a shorter plus: at 16 px the first draft's plus
            // filled the glass and the whole thing read as a blot.
            Self::Zoom => &[
                Circle {
                    x: 6.8,
                    y: 6.8,
                    r: 4.2,
                },
                Stroke,
                MoveTo(10.0, 10.0),
                LineTo(13.0, 13.0),
                Stroke,
                MoveTo(5.2, 6.8),
                LineTo(8.4, 6.8),
                Stroke,
                MoveTo(6.8, 5.2),
                LineTo(6.8, 8.4),
                Stroke,
            ],

            // ---- the panel that splits ---------------------------------------
            Self::SplitHorizontal => &[
                Box {
                    x: 2.5,
                    y: 3.5,
                    w: 11.0,
                    h: 9.0,
                    r: 1.0,
                },
                Stroke,
                MoveTo(8.0, 3.5),
                LineTo(8.0, 12.5),
                Stroke,
            ],

            // ---- the lock: the shackle first, the body over it ----------------
            //
            // The first draft read as a MUSHROOM on the contact sheet: a tiny
            // shackle on a body nine wide. A lock is recognised by the shackle
            // being nearly as wide as the body and standing clear above it.
            // MEASURED on the contact sheet: a `Box` whose radius approaches
            // half its width is not a rounded rectangle in this SDF, it is a
            // LOZENGE -- the first lock came out a diamond on a pillow. The
            // arch is a stroked circle with the body painted over its lower
            // half, which is the shape a padlock actually has.
            Self::Lock => &[
                Circle {
                    x: 8.0,
                    y: 6.6,
                    r: 3.0,
                },
                Stroke,
                Box {
                    x: 3.8,
                    y: 7.6,
                    w: 8.4,
                    h: 5.2,
                    r: 0.8,
                },
                Fill,
            ],

            _ => return None,
        })
    }
}

#[cfg(test)]
#[path = "test/chrome_icons/test.rs"]
mod test;
