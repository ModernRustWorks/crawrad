use super::layout::{Scale, on};
use super::*;

fn width(text: &str, size: f32, _bold: bool) -> f32 {
    text.chars().count() as f32 * size * 0.5
}

fn months() -> ChartData {
    ChartData::new(["Jan", "Feb", "Mar"])
        .with("Store", [42.0, 38.0, 46.0])
        .with("Online", [20.0, 20.0, 25.0])
}

fn look(kind: ChartKind) -> ChartLook {
    ChartLook {
        kind,
        ..ChartLook::default()
    }
}

fn drawn(data: &ChartData, look: &ChartLook) -> Drawing {
    draw(data, look, (600.0, 480.0), None, &width)
}

fn texts(drawing: &Drawing) -> Vec<&str> {
    drawing
        .marks
        .iter()
        .filter_map(|m| match m {
            Mark::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// The rectangles painted in `color`, chips of the legend left out: `(x, y, w, h)`.
fn bars(drawing: &Drawing, color: [u8; 4]) -> Vec<(f32, f32, f32, f32)> {
    drawing
        .marks
        .iter()
        .filter_map(|m| match m {
            Mark::Rect {
                x,
                y,
                w,
                h,
                color: c,
                ..
            } if *c == color && (*w, *h) != (10.0, 10.0) => Some((*x, *y, *w, *h)),
            _ => None,
        })
        .collect()
}

fn slices(drawing: &Drawing) -> Vec<(f32, f32)> {
    drawing
        .marks
        .iter()
        .filter_map(|m| match m {
            Mark::Slice { from, to, .. } => Some((*from, *to)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_axis_goes_by_round_steps_and_holds_every_value() {
    for (most, step, high) in [
        (108.0, 30.0, 120.0),
        (299.0, 80.0, 320.0),
        (69.0, 20.0, 80.0),
        (1.0, 0.25, 1.0),
        (120.0, 30.0, 120.0),
    ] {
        let scale = Scale::of(0.0, most);
        assert!((scale.step - step).abs() < 1e-9, "{most}: {scale:?}");
        assert!((scale.high - high).abs() < 1e-9, "{most}: {scale:?}");
        assert_eq!(scale.low, 0.0);
    }
    let both = Scale::of(-35.0, 90.0);
    assert!(both.low <= -35.0 && both.high >= 90.0);
    assert!(both.ticks().contains(&0.0));
    // Nothing, or all zeros, is still an axis
    assert_eq!(Scale::of(0.0, 0.0).ticks().len(), 5);
    assert_eq!(Scale::of(0.0, f64::INFINITY).high, 1.0);
}

#[test]
fn numbers_are_written_short_on_the_axis_and_by_the_mask_elsewhere() {
    for (value, text) in [
        (0.0, "0"),
        (950.0, "950"),
        (92_000.0, "92K"),
        (999_999.0, "1M"),
        (-1_500.0, "-1.5K"),
        (0.1 + 0.2, "0.3"),
    ] {
        assert_eq!(short(value), text);
    }
    let mut look = look(ChartKind::Pie);
    assert_eq!(look.value_text(1234.4), "1,234");
    look.value_format = "R$ #,##0.00".into();
    assert_eq!(look.value_text(1234.5), "R$ 1,234.50");
    look.value_format.clear();
    assert_eq!(look.value_text(412_000.0), "412K");
}

#[test]
fn columns_are_as_tall_as_their_values() {
    let look = look(ChartKind::Columns);
    let drawing = drawn(&months(), &look);
    let store = bars(&drawing, look.palette[0]);
    assert_eq!(store.len(), 3);
    assert!((store[0].3 / store[1].3 - 42.0 / 38.0).abs() < 0.01);
    // side by side, none over the other
    let online = bars(&drawing, look.palette[1]);
    assert!(store[0].0 + store[0].2 <= online[0].0);
    assert!((store[0].1 + store[0].3 - online[0].1 - online[0].3).abs() < 0.01);
}

#[test]
fn stacked_columns_stand_on_the_one_before() {
    let look = ChartLook {
        stacked: true,
        ..look(ChartKind::Columns)
    };
    let drawing = drawn(&months(), &look);
    let (store, online) = (
        bars(&drawing, look.palette[0]),
        bars(&drawing, look.palette[1]),
    );
    for (under, over) in store.iter().zip(&online) {
        assert_eq!(under.0, over.0);
        assert!(
            (under.1 - (over.1 + over.3) - 2.0).abs() < 0.01,
            "{under:?} {over:?}"
        );
    }
}

#[test]
fn values_below_zero_go_the_other_way() {
    let data = ChartData::new(["a", "b"]).with("s", [10.0, -5.0]);
    for kind in [ChartKind::Columns, ChartKind::Bars] {
        let look = look(kind);
        let found = bars(&drawn(&data, &look), look.palette[0]);
        let (up, down) = (found[0], found[1]);
        if kind == ChartKind::Columns {
            assert!((up.1 + up.3 - down.1).abs() < 0.01);
        } else {
            assert!((down.0 + down.2 - up.0).abs() < 0.01);
        }
    }
}

#[test]
fn a_value_that_is_missing_breaks_the_line_and_draws_no_column() {
    let mut data = ChartData::new(["a", "b", "c", "d"]).with("s", [1.0, 2.0, 3.0, 4.0]);
    data.series[0].values[1] = None;
    let look = look(ChartKind::Line);
    let segments = drawn(&data, &look)
        .marks
        .iter()
        .filter(|m| matches!(m, Mark::Line { width, .. } if *width == 2.0))
        .count();
    assert_eq!(segments, 1);
    data.series[0].values[2] = Some(f64::NAN);
    assert_eq!(data.value(0, 2), None);
    let look = self::look(ChartKind::Columns);
    assert_eq!(bars(&drawn(&data, &look), look.palette[0]).len(), 2);
}

#[test]
fn a_pie_goes_once_around_and_says_the_shares() {
    let data = ChartData::sample(ChartKind::Pie);
    let drawing = drawn(&data, &look(ChartKind::Pie));
    let slices = slices(&drawing);
    assert_eq!(slices.len(), 4);
    assert_eq!(slices[0].0, 0.0);
    assert!((slices[3].1 - std::f32::consts::TAU).abs() < 1e-4);
    let texts = texts(&drawing);
    for shown in ["42%", "32%", "17%", "9%", "Card", "412"] {
        assert!(texts.contains(&shown), "{shown}: {texts:?}");
    }
}

#[test]
fn a_pie_with_more_labels_than_colours_adds_the_rest_in_one_slice() {
    let data = ChartData::new(["a", "b", "c", "d", "e", "f", "g"])
        .with("s", [10.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0]);
    let mut look = look(ChartKind::Donut);
    look.value_format.clear();
    let drawing = drawn(&data, &look);
    assert_eq!(slices(&drawing).len(), 5);
    let texts = texts(&drawing);
    assert!(
        texts.contains(&"Other") && texts.contains(&"15"),
        "{texts:?}"
    );
    // the whole is still the whole
    assert!(
        texts.contains(&"49") && texts.contains(&"total"),
        "{texts:?}"
    );
}

#[test]
fn the_pointer_finds_the_value_it_is_over() {
    let data = months();
    for kind in [ChartKind::Columns, ChartKind::Bars] {
        let look = look(kind);
        let drawing = drawn(&data, &look);
        for series in 0..2 {
            for (index, (x, y, w, h)) in bars(&drawing, look.palette[series]).iter().enumerate() {
                let found = drawing.at(x + w / 2.0, y + h / 2.0);
                assert_eq!(found, Some(ChartSpot { series, index }), "{kind:?}");
            }
        }
        assert_eq!(drawing.at(1.0, 1.0), None);
    }
    let pie = drawn(
        &ChartData::sample(ChartKind::Donut),
        &look(ChartKind::Donut),
    );
    let Some(Mark::Slice { x, y, r, hole, .. }) =
        pie.marks.iter().find(|m| matches!(m, Mark::Slice { .. }))
    else {
        panic!("no slice");
    };
    let far = (r + hole) / 2.0;
    // just to the right of the top is the first slice, just to the left the last
    let at = |dx: f32| pie.at(x + dx, y - far).map(|s| s.index);
    assert_eq!((at(3.0), at(-3.0)), (Some(0), Some(3)));
    assert_eq!(pie.at(*x, *y), None);
}

#[test]
fn what_is_under_the_pointer_is_told_inside_the_chart() {
    let data = months();
    for kind in [
        ChartKind::Line,
        ChartKind::Area,
        ChartKind::Columns,
        ChartKind::Bars,
    ] {
        for index in 0..3 {
            let over = Some(ChartSpot { series: 0, index });
            let look = look(kind);
            let drawing = draw(&data, &look, (600.0, 480.0), over, &width);
            let tip = drawing.marks.iter().find_map(|m| match m {
                Mark::Rect {
                    x, y, w, h, color, ..
                } if *color == look.ink.tip => Some((*x, *y, *w, *h)),
                _ => None,
            });
            let (x, y, w, h) = tip.expect("the values under the pointer");
            assert!(x >= 0.0 && y >= 0.0 && x + w <= 600.0 && y + h <= 480.0);
        }
    }
    // A label that left with the filter is not asked for
    let gone = Some(ChartSpot {
        series: 0,
        index: 9,
    });
    let drawing = draw(&data, &look(ChartKind::Line), (600.0, 480.0), gone, &width);
    assert!(!drawing.marks.is_empty());
}

#[test]
fn it_shows_the_first_labels_when_asked_for_a_number_of_them() {
    let look = ChartLook {
        max_points: 2,
        ..look(ChartKind::Columns)
    };
    let drawing = drawn(&months(), &look);
    let texts = texts(&drawing);
    assert!(texts.contains(&"Feb") && !texts.contains(&"Mar"));
}

#[test]
fn many_labels_are_thinned_out_not_written_over_each_other() {
    let labels: Vec<String> = (0..365).map(|d| format!("day {d}")).collect();
    let values: Vec<f64> = (0..365).map(f64::from).collect();
    let data = ChartData::new(labels).with("s", values);
    for kind in [ChartKind::Line, ChartKind::Columns] {
        let drawing = drawn(&data, &look(kind));
        let mut end = 0.0;
        for mark in &drawing.marks {
            if let Mark::Text { text, x, size, .. } = mark
                && text.starts_with("day")
            {
                let half = width(text, *size, false) / 2.0;
                assert!(x - half >= end, "{kind:?}: {text}");
                end = x + half;
            }
        }
        assert!(end > 0.0);
    }
}

#[test]
fn nothing_to_show_and_no_room_draw_no_values() {
    for kind in ChartKind::KEYS.iter().map(|k| ChartKind::from_key(k)) {
        let look = look(kind);
        assert_eq!(drawn(&ChartData::default(), &look).marks.len(), 1);
        for (w, h) in [(0.0, 0.0), (20.0, 20.0), (60.0, 40.0), (90.0, 400.0)] {
            for mark in draw(&months(), &look, (w, h), None, &width).marks {
                if let Mark::Rect { w, h, .. } = mark {
                    assert!(w >= 0.0 && h >= 0.0 && w.is_finite() && h.is_finite());
                }
            }
        }
        let zeros = ChartData::new(["a", "b"]).with("s", [0.0, 0.0]);
        assert_eq!(slices(&drawn(&zeros, &look)).len(), 0);
    }
}

#[test]
fn the_text_over_a_colour_is_the_one_read_better() {
    let dark = [0x14, 0x14, 0x14, 255];
    let over: Vec<bool> = palette("").into_iter().map(|c| on(c) == dark).collect();
    assert_eq!(over, [false, true, true, true, false]);
}

#[test]
fn rows_with_text_that_is_no_number_leave_a_hole() {
    let data = ChartData::from_rows(2, "name", "a; b", |row, column| match (row, column) {
        (_, "name") => Some(format!("n{row}")),
        (0, "a") => Some(" 1.5 ".into()),
        (1, "a") => Some("many".into()),
        _ => None,
    });
    assert_eq!(data.labels, ["n0", "n1"]);
    assert_eq!(data.series[0].values, [Some(1.5), None]);
    assert_eq!(data.series[1].values, [None, None]);
}
