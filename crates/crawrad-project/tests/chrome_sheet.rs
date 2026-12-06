//! A contact sheet of the drawn chrome icons — for the eye, not for the gate.
//!
//! The gate (`src/test/chrome_icons`) can tell that a drawing is valid, lands
//! inside the optical box and is not a copy of another. It cannot tell whether
//! the picture READS as the thing it names, and nothing automatic can. So this
//! writes a PNG: every drawn role at 16 px (the size the IDE paints it) and at
//! 48 px (the size that shows what is wrong with it).
//!
//! ```text
//! cargo test -p crawrad-project --test chrome_sheet -- --ignored --nocapture
//! ```

use std::path::PathBuf;

use crawrad_ir::icon::{STROKE, ink_alpha, rasterize_oversampled};
use crawrad_project::icons::Chrome;

/// Paints one icon into the sheet at `side` pixels, top-left at `(ox, oy)`.
fn paint(buf: &mut [u8], w: usize, ox: usize, oy: usize, steps: &[IconStepRef], side: usize) {
    const F: u32 = 4;
    let px = rasterize_oversampled(steps, STROKE / 2.0, side as u32, F);
    let s = side * F as usize;
    for y in 0..side {
        for x in 0..side {
            let mut sum = 0.0;
            for sy in 0..F as usize {
                for sx in 0..F as usize {
                    sum += px[(y * F as usize + sy) * s + x * F as usize + sx];
                }
            }
            let a = ink_alpha(sum / (F * F) as f32).clamp(0.0, 1.0);
            // ink #cdd6f4 over the panel's #1e1e2e
            let i = ((oy + y) * w + ox + x) * 3;
            for (c, (bg, fg)) in [(0x1e, 0xcd), (0x1e, 0xd6), (0x2e, 0xf4)]
                .iter()
                .enumerate()
            {
                buf[i + c] = (*bg as f32 + (*fg - *bg) as f32 * a).round() as u8;
            }
        }
    }
}

type IconStepRef = crawrad_ir::icon::IconStep;

#[test]
#[ignore = "writes a picture for a human; run with --ignored --nocapture"]
fn write_the_drawn_chrome_icons() {
    let drawn: Vec<_> = Chrome::ALL
        .iter()
        .copied()
        .filter_map(|r| r.steps().map(|s| (r, s)))
        .collect();

    const COLS: usize = 8;
    const CELL: usize = 64;
    let rows = drawn.len().div_ceil(COLS);
    let w = COLS * CELL;
    let h = rows * CELL;
    let mut buf = vec![0u8; w * h * 3];
    for p in buf.chunks_exact_mut(3) {
        p.copy_from_slice(&[0x18, 0x18, 0x24]);
    }

    for (n, (_role, steps)) in drawn.iter().enumerate() {
        let (cx, cy) = ((n % COLS) * CELL, (n / COLS) * CELL);
        // 48 px: what the drawing really looks like.
        paint(&mut buf, w, cx + 4, cy + 4, steps, 48);
        // 16 px: what the IDE paints, at actual size, in the corner.
        paint(&mut buf, w, cx + CELL - 20, cy + CELL - 20, steps, 16);
    }

    let out: PathBuf =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/chrome-sheet.png");
    let file = std::fs::File::create(&out).expect("create the sheet");
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .expect("png header")
        .write_image_data(&buf)
        .expect("png data");

    println!("{} icons -> {}", drawn.len(), out.display());
    for (n, (role, _)) in drawn.iter().enumerate() {
        println!("  {n:2}  {role:?}");
    }
}
