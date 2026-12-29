//! Tests for clipboard image encoding and decoding.

use super::*;

#[test]
fn rgba_to_png_round_trips_2x1_image() {
    let rgba = [255, 0, 0, 255, 0, 255, 0, 255];
    let png_bytes = rgba_to_png(2, 1, &rgba).expect("png encoding should succeed");

    let decoder = png::Decoder::new(&png_bytes[..]);
    let mut reader = decoder.read_info().expect("png header read should succeed");
    assert_eq!(reader.info().width, 2);
    assert_eq!(reader.info().height, 1);

    let mut buf = vec![0u8; reader.output_buffer_size()];
    let output_info = reader
        .next_frame(&mut buf)
        .expect("reading frame should succeed");
    assert_eq!(&buf[..output_info.buffer_size()], &rgba);
}

#[test]
fn rgba_to_png_rejects_empty_or_mismatched_dimensions() {
    assert!(rgba_to_png(0, 0, &[]).is_none());
    assert!(rgba_to_png(0, 1, &[]).is_none());
    assert!(rgba_to_png(1, 0, &[]).is_none());
    assert!(rgba_to_png(2, 1, &[255, 0, 0, 255]).is_none());
    assert!(rgba_to_png(1, 1, &[255, 0, 0]).is_none());
}

/// **What is copied is what is read**, also after the call that copied it (#597).
///
/// It replaces what the clipboard holds, so it runs where nobody is working:
/// in CI (`CI` is set there), or when asked for with `CRAWRAD_TEST_CLIPBOARD`.
#[test]
fn what_is_copied_is_still_there() {
    let asked = ["CI", "CRAWRAD_TEST_CLIPBOARD"];
    if !asked.iter().any(|v| std::env::var_os(v).is_some()) {
        eprintln!("SKIPPED: it would replace what you have on the clipboard");
        return;
    }
    if !write_text("CrawRAD") {
        if cfg!(all(unix, not(target_os = "macos"))) {
            eprintln!("SKIPPED: this Linux has no desktop");
            return;
        }
        panic!("this system always has a clipboard");
    }
    assert_eq!(read_text().as_deref(), Some("CrawRAD"));
}
