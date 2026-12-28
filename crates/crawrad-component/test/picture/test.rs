use crate::Picture;

#[test]
fn picture_default_is_empty() {
    let pic = Picture::default();
    assert!(pic.is_empty());
    assert_eq!(pic.bytes().len(), 0);
    assert_eq!(pic.to_string(), "(None)");
}

#[test]
fn picture_with_bytes() {
    let png_header = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 1, 2, 3];
    let pic = Picture::new(png_header.clone(), None);
    assert!(!pic.is_empty());
    assert_eq!(pic.bytes(), png_header.as_slice());
    assert_eq!(pic.to_string(), "(Picture: 12 bytes)");
}

#[test]
fn picture_with_source() {
    let pic = Picture::empty().with_source("assets/logo.png");
    assert_eq!(pic.source.as_deref(), Some("assets/logo.png"));
    assert_eq!(pic.to_string(), "(Picture: assets/logo.png)");
}

#[test]
fn picture_set_and_clear_pixels() {
    let mut pic = Picture::empty();
    assert_eq!(pic.frame(), None);

    let px1 = vec![0xFF11_2233, 0xFF44_5566, 0xFF77_8899, 0xFFAA_BBCC];
    pic.set_pixels(2, 2, px1.clone());
    assert!(!pic.is_empty());
    assert_eq!(pic.to_string(), "(Pixels: 2x2)");
    let (w, h, v1, slice) = pic.frame().expect("frame should be present");
    assert_eq!((w, h), (2, 2));
    assert_eq!(slice, px1.as_slice());

    let px2 = vec![0xFF00_0000; 6];
    pic.set_pixels(3, 2, px2.clone());
    let (w2, h2, v2, slice2) = pic.frame().expect("updated frame should be present");
    assert_eq!((w2, h2), (3, 2));
    assert_eq!(v2, v1.wrapping_add(1));
    assert_eq!(slice2, px2.as_slice());
    assert_eq!(pic.to_string(), "(Pixels: 3x2)");

    pic.clear_pixels();
    assert!(pic.is_empty());
    assert_eq!(pic.frame(), None);
    assert_eq!(pic.to_string(), "(None)");

    // Setting a new frame after clear advances the version past clear_pixels.
    pic.set_pixels(1, 1, vec![0xFFFF_FFFF]);
    let (_, _, v3, _) = pic.frame().expect("frame after clear");
    assert_eq!(v3, v2.wrapping_add(2));
}

#[test]
fn picture_set_pixels_length_mismatch_does_nothing() {
    let mut pic = Picture::empty();
    pic.set_pixels(2, 2, vec![0xFF00_0000; 3]);
    assert!(pic.is_empty());
    assert_eq!(pic.frame(), None);
    assert_eq!(pic.to_string(), "(None)");

    // Existing frame and version are preserved if a subsequent mismatch arrives.
    pic.set_pixels(1, 2, vec![0xFF01_0203, 0xFF04_0506]);
    let (_, _, v1, _) = pic.frame().expect("valid frame");
    pic.set_pixels(2, 2, vec![0xFF00_0000; 5]);
    let (w, h, v2, _) = pic.frame().expect("previous frame preserved");
    assert_eq!((w, h), (1, 2));
    assert_eq!(v2, v1);
}
