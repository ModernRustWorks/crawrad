//! Where the text and the rows of an `OnPaint` go. Every letter here is 10 points wide.

use super::{Command, Ink, Layers, Piece, join, place_row, place_text};
use makepad_widgets::makepad_draw::text::layouter::{
    BorrowedLayoutParams, LayoutOptions, Layouter, Settings, Span, Style,
};
use makepad_widgets::makepad_draw::text::loader::{FontDefinition, FontFamilyDefinition};

fn wide(text: &str) -> f64 {
    text.chars().count() as f64 * 10.0
}

#[test]
fn a_line_is_at_its_x_by_its_left_its_middle_or_its_right() {
    assert_eq!(place_text("abcd", 100.0, 0.0, None, wide).0, 100.0);
    assert_eq!(place_text("abcd", 100.0, 0.5, None, wide).0, 80.0);
    assert_eq!(place_text("abcd", 100.0, 1.0, None, wide).0, 60.0);
}

#[test]
fn inside_a_room_the_line_is_aligned_in_it() {
    assert_eq!(place_text("abcd", 10.0, 0.0, Some(100.0), wide).0, 10.0);
    assert_eq!(place_text("abcd", 10.0, 0.5, Some(100.0), wide).0, 40.0);
    assert_eq!(place_text("abcd", 10.0, 1.0, Some(100.0), wide).0, 70.0);
}

#[test]
fn a_line_wider_than_its_room_ends_in_an_ellipsis_and_stays_in_it() {
    let (left, shown) = place_text("Main camera", 10.0, 1.0, Some(60.0), wide);
    assert_eq!(shown, "Main…", "no space before the ellipsis");
    assert_eq!(left, 20.0);
    assert_eq!(place_text("Main", 0.0, 0.0, Some(40.0), wide).1, "Main");
    assert_eq!(place_text("Main", 0.0, 0.0, Some(0.0), wide).1, "…");
}

#[test]
fn the_pieces_of_a_row_are_side_by_side_and_placed_together() {
    // an icon, a gap and a caption, 60 wide in 100
    let widths = [16.0, 4.0, 40.0];
    assert_eq!(place_row(&widths, 10.0, 100.0, 0.5), [30.0, 46.0, 50.0]);
    assert_eq!(place_row(&widths, 10.0, 100.0, 1.0), [50.0, 66.0, 70.0]);
    assert_eq!(
        place_row(&widths, 10.0, 40.0, 0.5),
        [10.0, 26.0, 30.0],
        "with no room to spare it starts at the left"
    );
}

#[test]
fn every_picture_of_a_command_is_found() {
    let icon: std::sync::Arc<[u8]> = std::sync::Arc::from([1u8, 2, 3]);
    let (x, y, w, h) = (0.0, 0.0, 16.0, 16.0);
    let image = Piece::Image {
        bytes: icon.clone(),
        w,
        h,
        alpha: 1.0,
    };
    let row = Command::Row {
        pieces: vec![image.clone(), Piece::Space(4.0), image],
        x,
        y,
        w,
        h,
        align: 0.0,
    };
    assert_eq!(row.pictures().count(), 2);
    let bytes = icon;
    assert_eq!(
        Command::Image {
            bytes,
            x,
            y,
            w,
            h,
            alpha: 1.0
        }
        .pictures()
        .count(),
        1
    );
    assert_eq!(Command::text("a", x, y, [0; 4], 12.0).pictures().count(), 0);
}

#[test]
fn what_is_painted_later_is_drawn_over_what_came_before() {
    let mut layers = Layers::default();
    // a row's background and its words, twice: the second background must cover
    // nothing of its own words, so all four open a draw call
    let opened = [Ink::Shape, Ink::Regular, Ink::Shape, Ink::Regular].map(|i| layers.opens(i));
    assert_eq!(opened, [true; 4]);
}

#[test]
fn drawings_of_one_layer_share_a_draw_call() {
    let mut layers = Layers::default();
    let inks = [
        (Ink::Shape, true),
        (Ink::Shape, false),
        (Ink::Regular, true),
        (Ink::Bold, true),
        (Ink::Regular, false),
        (Ink::Picture, true),
        (Ink::Regular, true),
    ];
    for (at, (ink, opens)) in inks.into_iter().enumerate() {
        assert_eq!(layers.opens(ink), opens, "drawing {at}");
    }
}

/// **Two lines of a curve share the join**: each point of it is drawn once.
#[test]
fn lines_that_go_on_share_their_join() {
    let line = |x0: f32, y0: f32, x1: f32, y1: f32, width: f32| Command::Line {
        x0,
        y0,
        x1,
        y1,
        color: [255; 4],
        width,
    };
    let across = line(0.0, 0.0, 10.0, 0.0, 2.0);
    let down = line(10.0, 0.0, 10.0, 5.0, 2.0);
    let shared = join(Some(&across), Some(&down));
    assert_eq!((shared.x, shared.y), (1.0, 1.0));
    let alone = [
        line(11.0, 0.0, 10.0, 5.0, 2.0),
        line(10.0, 0.0, 10.0, 5.0, 3.0),
        line(10.0, 0.0, 10.0, 0.0, 2.0),
    ];
    for other in alone {
        let none = join(Some(&across), Some(&other));
        assert_eq!((none.x, none.y), (0.0, 0.0), "{other:?}");
    }
    let last = join(Some(&across), None);
    assert_eq!((last.x, last.y), (0.0, 0.0));
}

/// A layouter with one font, of the ones this repository carries.
fn plain_layouter() -> Layouter {
    let font = "/../../vendor/makepad-widgets/resources/IBMPlexSans-Text.ttf";
    let font = format!("{}{font}", env!("CARGO_MANIFEST_DIR"));
    let mut layouter = Layouter::new(Settings::default());
    layouter.define_font(
        "Plain".into(),
        FontDefinition {
            data: std::fs::read(font).expect("the font is here").into(),
            index: 0,
            ascender_fudge_in_ems: 0.0,
            descender_fudge_in_ems: 0.0,
        },
    );
    let font_ids = vec!["Plain".into()];
    layouter.define_font_family("Sans".into(), FontFamilyDefinition { font_ids });
    layouter
}

#[test]
fn a_line_never_starts_with_the_space_of_the_one_before() {
    let text = "The search is one query in Rust. FluentSQL writes it as each database reads it.";
    let mut layouter = plain_layouter();
    let boxes = (0..480).flat_map(|step| {
        let width = 60.0 + step as f32 * 0.7;
        [0.0, 0.5, 1.0].map(|align| (width, align))
    });
    for (width, align) in boxes {
        let laid = layouter.get_or_layout(BorrowedLayoutParams {
            text,
            spans: &[Span {
                style: Style {
                    font_family_id: "Sans".into(),
                    font_size_in_pts: 9.0,
                    color: None,
                },
                len: text.len(),
            }],
            options: LayoutOptions {
                max_width_in_lpxs: Some(width),
                wrap: true,
                align,
                ..LayoutOptions::default()
            },
        });
        let whole: String = laid.rows.iter().map(|row| row.text.to_string()).collect();
        assert_eq!(whole, text, "no letter is lost at {width}");
        for row in &laid.rows {
            let line = row.text.to_string();
            let end = row.origin_in_lpxs.x + row.width_in_lpxs;
            assert!(!line.starts_with(' '), "{line:?} at {width}");
            assert!(end <= width + 0.01, "{line:?} ends at {end} of {width}");
        }
    }
}
