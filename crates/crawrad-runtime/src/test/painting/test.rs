//! What a canvas says of a text before it is drawn.

use crate::painting::Canvas;

#[test]
fn a_text_is_measured_with_the_size_and_the_face_there_are() {
    let mut canvas = Canvas::new(100.0, 50.0);
    canvas.set_text_measure(|text, size, bold, mono| {
        let faces = if bold { 1.0 } else { 0.0 } + if mono { 100.0 } else { 0.0 };
        text.len() as f32 * size + faces
    });
    canvas.set_font_size(10.0);
    assert_eq!(canvas.measure_text("abc"), 30.0);
    canvas.set_font_bold(true);
    assert_eq!(canvas.measure_text("abc"), 31.0);
    canvas.set_font_mono(true);
    canvas.set_font_size(20.0);
    assert_eq!(canvas.measure_text("abc"), 161.0);
    assert!(
        canvas.commands().is_empty(),
        "nothing is drawn by measuring"
    );
}

#[test]
fn a_canvas_nobody_draws_gives_a_guess_that_grows_with_the_text() {
    let mut canvas = Canvas::new(100.0, 50.0);
    let short = canvas.measure_text("a word");
    assert!(short > 0.0 && canvas.measure_text("a word and more") > short);
    assert_eq!(canvas.measure_text(""), 0.0);
    canvas.set_font_size(24.0);
    assert_eq!(canvas.measure_text("a word"), short * 2.0);
}
