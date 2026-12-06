//! **The gates over the IDE's own icons** (issue #181).
//!
//! These started as a ratchet counting the [`Chrome`] roles still answered by
//! a character out of `codicon.ttf`: 49, then 34, then 20, then zero. At zero
//! the ratchet retired itself -- `Chrome::steps` is total, so a role nobody
//! draws does not compile -- and what is left here are the rules a drawing has
//! to meet, two of which exist because of defects they caught the day they
//! were written.

use crawrad_ir::icon::validate;

use crate::icons::Chrome;

/// A drawing that does not validate would be an empty hole on screen, which is
/// the very failure the font was replaced to prevent.
#[test]
fn every_chrome_drawing_is_a_valid_icon() {
    for role in Chrome::ALL {
        validate(role.steps()).unwrap_or_else(|err| panic!("{role:?}: {err}"));
    }
}

/// **Two roles must not draw the same picture.**
///
/// The glyph side of this rule already refused a second `+`
/// (`no_chrome_role_repeats_another_ones_drawing`), and the reason carries
/// over: two roles with one drawing are usually one role with two names.
#[test]
fn no_two_chrome_roles_draw_the_same_picture() {
    let drawn: Vec<_> = Chrome::ALL.iter().map(|&r| (r, r.steps())).collect();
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
        let steps = role.steps();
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
        let steps = role.steps();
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

/// **The catalogue's icons answer to the same two rules.**
///
/// The chrome set was gated first and the catalogue turned out to be carrying
/// the worse defect: `SpeedButton`'s bolt was one CONCAVE path, so for as long
/// as that icon existed it painted a two-pixel speck inside an empty box, and
/// nothing said so. Nothing was watching `ClassIcon` at all — the gates next
/// door check that the class round-trips and that the shader kind is unique,
/// which says nothing about whether a picture appears.
#[test]
fn every_class_icon_draws_what_it_says() {
    use crawrad_ir::icon::{IconStep, STROKE, rasterize_oversampled};

    use crate::icons::ClassIcon;

    for icon in ClassIcon::ALL {
        let steps = icon.steps();
        validate(steps).unwrap_or_else(|err| panic!("{}: {err}", icon.class()));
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
                "{}: the paint at step {i} adds nothing to the picture \
                 ({before:.2} -> {ink:.2})",
                icon.class()
            );
            before = ink;
        }
    }
}

/// `ALL` is the list everything else counts on: the strip's cells, the gates
/// above, and `chrome_kind`, which panics if a role is missing from it.
#[test]
fn the_chrome_roles_are_all_in_all() {
    use crate::icon_strip::chrome_kind;

    let mut seen = Vec::new();
    for role in Chrome::ALL {
        let k = chrome_kind(*role);
        assert!(
            !seen.contains(&(k as i64)),
            "{role:?} shares a cell with another"
        );
        seen.push(k as i64);
    }
    assert_eq!(seen.len(), Chrome::ALL.len());
}
