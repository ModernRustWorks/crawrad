//! **The ratchet of the IDE's icon font** (issue #181).
//!
//! Every [`Chrome`] role still answered by a character out of `codicon.ttf` is
//! counted here, and the count **only goes down**. When it reaches zero the
//! font leaves the repository and the `cmap` test that only exists because of
//! it goes with it.
//!
//! A ratchet and not a plain assertion, for the same reason the generator has
//! one (`crawrad-codegen/src/test/drawn_icons`): 49 drawings do not land in
//! one commit, and nothing else in the product can say no to the 50th glyph.

use crawrad_ir::icon::validate;

use crate::icons::Chrome;

/// **Roles still answered by a font glyph. This number only ever goes DOWN.**
///
/// 49 on 06/12/2026, when the decision was taken; 34 once the first batch of
/// drawings landed. Lower it when you draw one; raising it is the one thing
/// this file exists to refuse.
const STILL_A_GLYPH: usize = 20;

fn undrawn() -> Vec<Chrome> {
    Chrome::ALL
        .iter()
        .copied()
        .filter(|role| role.steps().is_none())
        .collect()
}

/// The ratchet itself.
#[test]
fn the_icon_font_only_loses_roles() {
    let left = undrawn();
    assert!(
        left.len() <= STILL_A_GLYPH,
        "a role went BACK to the font: {} still glyphs, {STILL_A_GLYPH} allowed. \
         The road is drawing -- `Chrome::steps` -- never another font.\n{:?}",
        left.len(),
        left
    );
    assert_eq!(
        left.len(),
        STILL_A_GLYPH,
        "{} roles are drawn now: lower STILL_A_GLYPH to {} so the ratchet keeps \
         holding at the new level",
        Chrome::ALL.len() - left.len(),
        left.len()
    );
}

/// A drawing that does not validate would be an empty hole on screen, which is
/// the very failure the font was replaced to prevent.
#[test]
fn every_chrome_drawing_is_a_valid_icon() {
    for role in Chrome::ALL {
        if let Some(steps) = role.steps() {
            validate(steps).unwrap_or_else(|err| panic!("{role:?}: {err}"));
        }
    }
}

/// **Two roles must not draw the same picture.**
///
/// The glyph side of this rule already refused a second `+`
/// (`no_chrome_role_repeats_another_ones_drawing`), and the reason carries
/// over: two roles with one drawing are usually one role with two names.
#[test]
fn no_two_chrome_roles_draw_the_same_picture() {
    let drawn: Vec<_> = Chrome::ALL
        .iter()
        .copied()
        .filter_map(|role| role.steps().map(|steps| (role, steps)))
        .collect();
    for (i, (a, steps_a)) in drawn.iter().enumerate() {
        for (b, steps_b) in &drawn[i + 1..] {
            assert_ne!(
                steps_a, steps_b,
                "{a:?} and {b:?} draw the same picture: give one of them its own, \
                 or collapse the two roles into one"
            );
        }
    }
}

/// A drawing has to put ink inside the optical box, and never on the edge of
/// the grid -- that is what keeps 49 pictures looking like one set.
#[test]
fn every_chrome_drawing_paints_inside_the_optical_box() {
    use crawrad_ir::icon::{STROKE, rasterize};

    for role in Chrome::ALL {
        let Some(steps) = role.steps() else { continue };
        let pixels = rasterize(steps, STROKE / 2.0, 16);
        assert_eq!(pixels.len(), 16 * 16, "{role:?}: the rasterizer gave up");
        let ink: f32 = pixels.iter().sum();
        assert!(ink > 2.0, "{role:?}: almost nothing was painted ({ink:.2})");
        for (i, p) in pixels.iter().enumerate() {
            let (x, y) = (i % 16, i / 16);
            if x == 0 || y == 0 || x == 15 || y == 15 {
                assert!(
                    *p < 0.02,
                    "{role:?}: ink on the edge of the grid at ({x},{y}) -- the box is 2..14"
                );
            }
        }
    }
}

/// **Every paint step has to put ink on the grid.**
///
/// This gate exists because of a defect it would have caught and the earlier
/// ones did not: three arrow heads were drawn with their vertices in the wrong
/// order, and in this rasterizer a filled polygon that winds the wrong way
/// paints **nothing at all** — no error, no warning. The icons stayed "valid",
/// the ink total stayed healthy because the strokes were there, and the heads
/// were simply missing from the picture. A step that changes nothing is either
/// a mistake or dead weight, and both deserve to be red.
#[test]
fn every_paint_step_puts_ink_on_the_grid() {
    use crawrad_ir::icon::{IconStep, STROKE, rasterize_oversampled};

    for role in Chrome::ALL {
        let Some(steps) = role.steps() else { continue };
        let mut before = 0.0_f32;
        for (i, step) in steps.iter().enumerate() {
            if !matches!(step, IconStep::Fill | IconStep::Stroke) {
                continue;
            }
            let ink: f32 = rasterize_oversampled(&steps[..=i], STROKE / 2.0, 16, 2)
                .iter()
                .sum();
            assert!(
                ink > before + 0.5,
                "{role:?}: the paint at step {i} adds nothing to the picture \
                 ({before:.2} -> {ink:.2}). A filled polygon that winds the wrong \
                 way is invisible here, and that is almost always what this is."
            );
            before = ink;
        }
    }
}
