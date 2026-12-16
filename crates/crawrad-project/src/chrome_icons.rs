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
    /// **The drawing of this role.** Every role has one.
    ///
    /// It began as an `Option`, with a ratchet counting the roles still
    /// answered by a glyph (49, then 34, then 20). At zero the `None` arm
    /// became unreachable code, and the ratchet with it: a new role that
    /// nobody draws is now a **compile error**, which is a stronger guard than
    /// any test and costs nothing to keep.
    #[note("chrome-icons-steps")]
    pub fn steps(self) -> &'static [IconStep] {
        match self {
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

            // ---- maximize: four corners opening out, as VS Code draws it --
            Self::Maximize => &[
                MoveTo(3.0, 6.0),
                LineTo(3.0, 3.0),
                LineTo(6.0, 3.0),
                Stroke,
                MoveTo(10.0, 3.0),
                LineTo(13.0, 3.0),
                LineTo(13.0, 6.0),
                Stroke,
                MoveTo(13.0, 10.0),
                LineTo(13.0, 13.0),
                LineTo(10.0, 13.0),
                Stroke,
                MoveTo(6.0, 13.0),
                LineTo(3.0, 13.0),
                LineTo(3.0, 10.0),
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

            // ---- undo and redo: one arc, mirrored ---------------------------
            // The curve is an ARC, not four straight segments: the first
            // draft bent like a stick and the owner saw it at once (07/12).
            // Ten points over a 165-degree sweep read as round at 16 px, and
            // the head is small on purpose -- a big triangle eats the curve.
            Self::Undo => &[
                MoveTo(5.0, 7.3),
                LineTo(9.4, 7.3),
                LineTo(10.39, 7.5),
                LineTo(11.24, 8.06),
                LineTo(11.8, 8.91),
                LineTo(12.0, 9.9),
                LineTo(12.0, 11.7),
                Stroke,
                MoveTo(2.6, 7.3),
                LineTo(5.6, 5.6),
                LineTo(5.6, 9.0),
                ClosePath,
                Fill,
            ],
            Self::Redo => &[
                MoveTo(11.0, 7.3),
                LineTo(6.6, 7.3),
                LineTo(5.61, 7.5),
                LineTo(4.76, 8.06),
                LineTo(4.2, 8.91),
                LineTo(4.0, 9.9),
                LineTo(4.0, 11.7),
                Stroke,
                MoveTo(13.4, 7.3),
                LineTo(10.4, 9.0),
                LineTo(10.4, 5.6),
                ClosePath,
                Fill,
            ],

            // ---- the wrench of Build ------------------------------------------
            //
            // Two drafts failed on the contact sheet: a thin outlined wrench
            // read as a PEN, and a hammer read as a letter T. This one is the
            // wrench as a silhouette -- a diagonal handle with two prongs --
            // and a silhouette is what survives 16 px.
            Self::Build => &[
                MoveTo(3.2, 11.4),
                LineTo(8.4, 6.2),
                LineTo(10.0, 7.8),
                LineTo(4.8, 13.0),
                ClosePath,
                Fill,
                MoveTo(8.2, 2.6),
                LineTo(10.0, 4.4),
                LineTo(7.8, 6.6),
                LineTo(6.0, 4.8),
                ClosePath,
                Fill,
                MoveTo(11.6, 2.8),
                LineTo(13.4, 4.6),
                LineTo(11.2, 6.8),
                LineTo(9.4, 5.0),
                ClosePath,
                Fill,
                MoveTo(8.6, 5.4),
                LineTo(10.6, 7.4),
                LineTo(9.4, 8.6),
                LineTo(7.4, 6.6),
                ClosePath,
                Fill,
            ],

            // ---- the eye of Preview ------------------------------------------
            Self::Preview => &[
                MoveTo(2.2, 8.0),
                LineTo(4.6, 5.4),
                LineTo(8.0, 4.4),
                LineTo(11.4, 5.4),
                LineTo(13.8, 8.0),
                LineTo(11.4, 10.6),
                LineTo(8.0, 11.6),
                LineTo(4.6, 10.6),
                ClosePath,
                Stroke,
                Circle {
                    x: 8.0,
                    y: 8.0,
                    r: 1.8,
                },
                Fill,
            ],

            // ---- the rail's four destinations --------------------------------
            // Two pages for the files, three books for the library, a property
            // row for the inspector, a crate for the packages.
            Self::Explorer => &[
                MoveTo(2.4, 4.2),
                LineTo(6.6, 4.2),
                LineTo(8.8, 6.4),
                LineTo(8.8, 13.4),
                LineTo(2.4, 13.4),
                ClosePath,
                Stroke,
                MoveTo(6.2, 2.6),
                LineTo(10.4, 2.6),
                LineTo(13.0, 5.2),
                LineTo(13.0, 11.0),
                LineTo(10.2, 11.0),
                Stroke,
            ],
            // Three bars read as a BAR CHART; then a box with three shapes in
            // it was legible at 48 px and a crowd at 16. Three shapes with air
            // between them is the most this grid holds: a square, a circle, a
            // triangle. A fourth made it a cluster of blobs at actual size.
            Self::Components => &[
                Rect {
                    x: 2.4,
                    y: 2.4,
                    w: 5.2,
                    h: 5.2,
                },
                Stroke,
                Circle {
                    x: 11.2,
                    y: 5.0,
                    r: 2.6,
                },
                Stroke,
                MoveTo(4.6, 13.6),
                LineTo(8.0, 7.8),
                LineTo(11.4, 13.6),
                ClosePath,
                Stroke,
            ],
            Self::Inspector => &[
                Rect {
                    x: 2.4,
                    y: 3.2,
                    w: 4.0,
                    h: 4.0,
                },
                Stroke,
                MoveTo(8.0, 4.2),
                LineTo(13.4, 4.2),
                Stroke,
                MoveTo(8.0, 6.4),
                LineTo(11.6, 6.4),
                Stroke,
                Rect {
                    x: 2.4,
                    y: 9.0,
                    w: 4.0,
                    h: 4.0,
                },
                Stroke,
                MoveTo(8.0, 10.0),
                LineTo(13.4, 10.0),
                Stroke,
                MoveTo(8.0, 12.2),
                LineTo(11.6, 12.2),
                Stroke,
            ],
            Self::Packages => &[
                MoveTo(8.0, 2.6),
                LineTo(13.6, 5.4),
                LineTo(13.6, 10.8),
                LineTo(8.0, 13.6),
                LineTo(2.4, 10.8),
                LineTo(2.4, 5.4),
                ClosePath,
                Stroke,
                MoveTo(2.4, 5.4),
                LineTo(8.0, 8.2),
                LineTo(13.6, 5.4),
                Stroke,
                MoveTo(8.0, 8.2),
                LineTo(8.0, 13.6),
                Stroke,
            ],
            Self::ExtensionViews => &[
                Rect {
                    x: 2.4,
                    y: 2.4,
                    w: 4.6,
                    h: 4.6,
                },
                Stroke,
                Rect {
                    x: 9.0,
                    y: 2.4,
                    w: 4.6,
                    h: 4.6,
                },
                Stroke,
                Rect {
                    x: 2.4,
                    y: 9.0,
                    w: 4.6,
                    h: 4.6,
                },
                Stroke,
                MoveTo(11.3, 8.6),
                LineTo(13.8, 11.1),
                LineTo(11.3, 13.6),
                LineTo(8.8, 11.1),
                ClosePath,
                Fill,
            ],
            // A branch: the trunk between two nodes, and one growing off it.
            // Measured against the gates, not guessed: a node any higher puts
            // ink on row 0, which `paints_inside_the_optical_box` refuses.
            Self::SourceControl => &[
                Circle {
                    x: 4.5,
                    y: 4.0,
                    r: 1.8,
                },
                Stroke,
                Circle {
                    x: 4.5,
                    y: 12.0,
                    r: 1.8,
                },
                Stroke,
                Circle {
                    x: 11.5,
                    y: 4.0,
                    r: 1.8,
                },
                Stroke,
                MoveTo(4.5, 5.8),
                LineTo(4.5, 10.2),
                Stroke,
                MoveTo(4.5, 8.0),
                LineTo(11.5, 8.0),
                LineTo(11.5, 5.8),
                Stroke,
            ],
            Self::Tests => &[
                MoveTo(6.2, 2.6),
                LineTo(6.2, 6.6),
                LineTo(3.2, 12.0),
                LineTo(12.8, 12.0),
                LineTo(9.8, 6.6),
                LineTo(9.8, 2.6),
                Stroke,
                MoveTo(5.2, 2.6),
                LineTo(10.8, 2.6),
                Stroke,
                MoveTo(4.6, 9.6),
                LineTo(11.4, 9.6),
                Stroke,
            ],

            // ---- the gear ----------------------------------------------------
            //
            // The first draft put the teeth on as plain radial strokes and the
            // thing read as a SUN on the contact sheet. A gear is recognised
            // by the teeth having WIDTH: each one is a convex quad from the
            // ring out, and the ring is drawn over them.
            // **A gear, not a snowflake.** Eight thin spokes around a
            // small body read as a star at the size the rail draws it:
            // the owner photographed it. Shorter and wider teeth, a
            // body with a real ring, and a hole big enough to see.
            Self::Settings => &[
                MoveTo(12.00, 6.45),
                LineTo(13.80, 6.85),
                LineTo(13.80, 9.15),
                LineTo(12.00, 9.55),
                ClosePath,
                Fill,
                MoveTo(11.92, 9.73),
                LineTo(12.91, 11.29),
                LineTo(11.29, 12.91),
                LineTo(9.73, 11.92),
                ClosePath,
                Fill,
                MoveTo(9.55, 12.00),
                LineTo(9.15, 13.80),
                LineTo(6.85, 13.80),
                LineTo(6.45, 12.00),
                ClosePath,
                Fill,
                MoveTo(6.27, 11.92),
                LineTo(4.71, 12.91),
                LineTo(3.09, 11.29),
                LineTo(4.08, 9.73),
                ClosePath,
                Fill,
                MoveTo(4.00, 9.55),
                LineTo(2.20, 9.15),
                LineTo(2.20, 6.85),
                LineTo(4.00, 6.45),
                ClosePath,
                Fill,
                MoveTo(4.08, 6.27),
                LineTo(3.09, 4.71),
                LineTo(4.71, 3.09),
                LineTo(6.27, 4.08),
                ClosePath,
                Fill,
                MoveTo(6.45, 4.00),
                LineTo(6.85, 2.20),
                LineTo(9.15, 2.20),
                LineTo(9.55, 4.00),
                ClosePath,
                Fill,
                MoveTo(9.73, 4.08),
                LineTo(11.29, 3.09),
                LineTo(12.91, 4.71),
                LineTo(11.92, 6.27),
                ClosePath,
                Fill,
                Circle {
                    x: 8.0,
                    y: 8.0,
                    r: 4.3,
                },
                Stroke,
                Circle {
                    x: 8.0,
                    y: 8.0,
                    r: 1.9,
                },
                Stroke,
            ],

            // ---- the chat's tools ---------------------------------------------
            // The paperclip, as one line: down the long side, round the
            // bottom, up the short side. The first draft doubled back twice
            // and read as a leaf.
            Self::Attach => &[
                MoveTo(11.6, 3.4),
                LineTo(11.6, 11.0),
                LineTo(11.0, 12.8),
                LineTo(9.4, 13.6),
                LineTo(7.4, 13.2),
                LineTo(6.4, 11.6),
                LineTo(6.4, 4.2),
                LineTo(7.0, 2.8),
                LineTo(8.4, 2.4),
                LineTo(9.6, 3.0),
                LineTo(10.0, 4.4),
                LineTo(10.0, 11.2),
                Stroke,
            ],
            Self::Memory => &[
                Circle {
                    x: 8.0,
                    y: 6.6,
                    r: 3.4,
                },
                Stroke,
                MoveTo(6.2, 10.4),
                LineTo(9.8, 10.4),
                Stroke,
                MoveTo(6.6, 12.2),
                LineTo(9.4, 12.2),
                Stroke,
            ],
            Self::Mcp => &[
                Box {
                    x: 5.0,
                    y: 6.4,
                    w: 6.0,
                    h: 4.4,
                    r: 1.0,
                },
                Stroke,
                MoveTo(6.4, 6.4),
                LineTo(6.4, 3.0),
                Stroke,
                MoveTo(9.6, 6.4),
                LineTo(9.6, 3.0),
                Stroke,
                MoveTo(8.0, 10.8),
                LineTo(8.0, 13.4),
                Stroke,
            ],
            Self::History => &[
                Circle {
                    x: 8.0,
                    y: 8.0,
                    r: 5.2,
                },
                Stroke,
                MoveTo(8.0, 4.6),
                LineTo(8.0, 8.2),
                LineTo(10.8, 9.6),
                Stroke,
            ],
            Self::Agent => &[
                Box {
                    x: 3.2,
                    y: 5.2,
                    w: 9.6,
                    h: 7.6,
                    r: 1.6,
                },
                Stroke,
                Circle {
                    x: 6.2,
                    y: 8.6,
                    r: 1.0,
                },
                Fill,
                Circle {
                    x: 9.8,
                    y: 8.6,
                    r: 1.0,
                },
                Fill,
                MoveTo(8.0, 2.4),
                LineTo(8.0, 5.2),
                Stroke,
                Circle {
                    x: 8.0,
                    y: 2.4,
                    r: 0.9,
                },
                Fill,
            ],
            // A star is CONCAVE, and a concave fill paints a speck here. So
            // the sparkle is two convex rhombi crossed over each other, which
            // is the same picture and is a shape this rasterizer can make.
            Self::Sparkle => &[
                MoveTo(7.6, 2.2),
                LineTo(9.2, 7.8),
                LineTo(7.6, 13.4),
                LineTo(6.0, 7.8),
                ClosePath,
                Fill,
                MoveTo(2.0, 7.8),
                LineTo(7.6, 6.2),
                LineTo(13.2, 7.8),
                LineTo(7.6, 9.4),
                ClosePath,
                Fill,
            ],
            Self::Queue => &[
                MoveTo(8.0, 2.4),
                LineTo(13.8, 5.4),
                LineTo(8.0, 8.4),
                LineTo(2.2, 5.4),
                ClosePath,
                Stroke,
                MoveTo(2.8, 8.4),
                LineTo(8.0, 11.0),
                LineTo(13.2, 8.4),
                Stroke,
                MoveTo(2.8, 11.0),
                LineTo(8.0, 13.6),
                LineTo(13.2, 11.0),
                Stroke,
            ],
            Self::NewForm => &[
                Box {
                    x: 2.2,
                    y: 3.0,
                    w: 11.6,
                    h: 10.0,
                    r: 1.2,
                },
                Stroke,
                MoveTo(2.2, 6.2),
                LineTo(13.8, 6.2),
                Stroke,
                Circle {
                    x: 4.2,
                    y: 4.6,
                    r: 0.7,
                },
                Fill,
                Circle {
                    x: 6.4,
                    y: 4.6,
                    r: 0.7,
                },
                Fill,
            ],
            Self::CollapseAll => &[
                MoveTo(4.4, 6.4),
                LineTo(8.0, 2.8),
                LineTo(11.6, 6.4),
                Stroke,
                MoveTo(4.4, 9.6),
                LineTo(8.0, 13.2),
                LineTo(11.6, 9.6),
                Stroke,
                MoveTo(3.0, 8.0),
                LineTo(13.0, 8.0),
                Stroke,
            ],
            Self::Data => &[
                // Top ellipse (full closed oval).
                MoveTo(3.4, 4.4),
                LineTo(5.0, 3.0),
                LineTo(8.0, 2.6),
                LineTo(11.0, 3.0),
                LineTo(12.6, 4.4),
                LineTo(11.0, 5.8),
                LineTo(8.0, 6.2),
                LineTo(5.0, 5.8),
                ClosePath,
                Stroke,
                // Left and right cylinder walls.
                MoveTo(3.4, 4.4),
                LineTo(3.4, 11.6),
                Stroke,
                MoveTo(12.6, 4.4),
                LineTo(12.6, 11.6),
                Stroke,
                // Middle ellipse arc.
                MoveTo(3.4, 8.0),
                LineTo(5.0, 9.2),
                LineTo(8.0, 9.6),
                LineTo(11.0, 9.2),
                LineTo(12.6, 8.0),
                Stroke,
                // Bottom ellipse arc.
                MoveTo(3.4, 11.6),
                LineTo(5.0, 12.8),
                LineTo(8.0, 13.2),
                LineTo(11.0, 12.8),
                LineTo(12.6, 11.6),
                Stroke,
            ],
        }
    }
}

#[cfg(test)]
#[path = "test/chrome_icons/test.rs"]
mod test;
