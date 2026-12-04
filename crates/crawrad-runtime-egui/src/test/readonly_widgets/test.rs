//! Headless egui measurements for `readonly_checkbox` and `readonly_track_bar`
//! against `egui::Checkbox` and `egui::Slider`.

use super::*;

fn raw_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(400.0, 300.0),
        )),
        events,
        ..Default::default()
    }
}

fn render_shapes(draw: impl FnMut(&mut egui::Ui)) -> Vec<egui::epaint::ClippedShape> {
    let ctx = egui::Context::default();
    let mut draw = draw;
    let mut out = ctx.run_ui(raw_input(vec![]), |ui| {
        draw(ui);
    });
    out.textures_delta.clear();
    out.shapes
}

#[test]
fn readonly_checkbox_matches_egui_checkbox_shapes_exactly() {
    for enabled in [true, false] {
        for (checked, indeterminate, text) in [
            (false, false, "Option"),
            (true, false, "Option"),
            (false, true, "Indeterminate"),
            (true, false, ""),
        ] {
            let mut live = checked;
            let expected = render_shapes(|ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    ui.add(egui::Checkbox::new(&mut live, text).indeterminate(indeterminate));
                });
            });
            let actual = render_shapes(|ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    readonly_checkbox(ui, checked, indeterminate, text);
                });
            });
            assert_eq!(
                format!("{actual:?}"),
                format!("{expected:?}"),
                "readonly_checkbox differed from egui::Checkbox for enabled={enabled}, checked={checked}, indeterminate={indeterminate}, text={text:?}"
            );
        }
    }
}

#[test]
fn readonly_checkbox_does_not_flash_check_mark_on_click() {
    let ctx = egui::Context::default();
    let mut rect = egui::Rect::NOTHING;
    let mut out = ctx.run_ui(raw_input(vec![]), |ui| {
        rect = readonly_checkbox(ui, false, false, "ReadOnly").rect;
    });
    out.textures_delta.clear();
    let click_at = rect.center();
    let mut out_press = ctx.run_ui(
        raw_input(vec![
            egui::Event::PointerMoved(click_at),
            egui::Event::PointerButton {
                pos: click_at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ]),
        |ui| {
            readonly_checkbox(ui, false, false, "ReadOnly");
        },
    );
    out_press.textures_delta.clear();
    let mut clicked_resp = None;
    let mut out_release = ctx.run_ui(
        raw_input(vec![egui::Event::PointerButton {
            pos: click_at,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }]),
        |ui| {
            clicked_resp = Some(readonly_checkbox(ui, false, false, "ReadOnly"));
        },
    );
    out_release.textures_delta.clear();
    let resp = clicked_resp.expect("response");
    assert!(resp.clicked(), "pointer click reached the checkbox");
    assert!(!resp.changed(), "readonly checkbox must never mark changed");
    // No checkmark PathShape/LineSegment is painted on the click frame.
    let shapes_debug = format!("{:?}", out_release.shapes);
    assert!(
        !shapes_debug.contains("Path(PathShape"),
        "unchecked readonly checkbox flashed a checkmark on the click frame: {shapes_debug}"
    );
}

fn visible_shapes(shapes: Vec<egui::epaint::ClippedShape>) -> Vec<egui::epaint::ClippedShape> {
    shapes
        .into_iter()
        .filter(|cs| match &cs.shape {
            egui::Shape::Text(ts) => ts.galley.num_vertices > 0,
            _ => true,
        })
        .collect()
}

#[test]
fn readonly_track_bar_matches_egui_slider_shapes_exactly() {
    let rect_h = egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(220.0, 28.0));
    let rect_v = egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(48.0, 180.0));
    for enabled in [true, false] {
        for (vertical, r) in [(false, rect_h), (true, rect_v)] {
            let (lo, hi) = (0_i64, 100_i64);
            let mut live = 42_i64;
            let expected = visible_shapes(render_shapes(|ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    let slider = if vertical {
                        egui::Slider::new(&mut live, hi..=lo).vertical()
                    } else {
                        egui::Slider::new(&mut live, lo..=hi)
                    };
                    ui.put(r, slider);
                });
            }));
            let actual = visible_shapes(render_shapes(|ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    readonly_track_bar(ui, r, 42, lo, hi, vertical);
                });
            }));
            assert_eq!(
                format!("{actual:?}"),
                format!("{expected:?}"),
                "readonly_track_bar differed from egui::Slider for enabled={enabled}, vertical={vertical}"
            );
        }
    }
}

#[test]
fn readonly_track_bar_refuses_drag_and_value_click() {
    let ctx = egui::Context::default();
    let r = egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(220.0, 28.0));
    let mut full_rect = egui::Rect::NOTHING;
    let mut out = ctx.run_ui(raw_input(vec![]), |ui| {
        full_rect = readonly_track_bar(ui, r, 42, 0, 100, false).rect;
    });
    out.textures_delta.clear();

    // Click the right side where the value box sits and type "99".
    let value_click = egui::pos2(full_rect.max.x - 10.0, full_rect.center().y);
    let mut out1 = ctx.run_ui(
        raw_input(vec![
            egui::Event::PointerMoved(value_click),
            egui::Event::PointerButton {
                pos: value_click,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ]),
        |ui| {
            let resp = readonly_track_bar(ui, r, 42, 0, 100, false);
            assert!(!resp.changed());
        },
    );
    out1.textures_delta.clear();
    let mut out2 = ctx.run_ui(
        raw_input(vec![
            egui::Event::PointerButton {
                pos: value_click,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Text("99".to_string()),
        ]),
        |ui| {
            let resp = readonly_track_bar(ui, r, 42, 0, 100, false);
            assert!(!resp.changed());
        },
    );
    out2.textures_delta.clear();
    // Next frame must still display "42", never "99".
    let mut out3 = ctx.run_ui(raw_input(vec![]), |ui| {
        readonly_track_bar(ui, r, 42, 0, 100, false);
    });
    out3.textures_delta.clear();
    let debug = format!("{:?}", out3.shapes);
    assert!(debug.contains("\"42\""), "expected 42 in shapes: {debug}");
    assert!(
        !debug.contains("\"99\""),
        "readonly track bar accepted typed digits into value box: {debug}"
    );

    // Drag across the slider rail: handle must not move and `changed()` stays false.
    let baseline = visible_shapes(render_shapes(|ui| {
        readonly_track_bar(ui, r, 42, 0, 100, false);
    }));
    let drag_start = egui::pos2(r.min.x + 40.0, r.center().y);
    let drag_end = egui::pos2(r.min.x + 95.0, r.center().y);
    let mut out_d1 = ctx.run_ui(
        raw_input(vec![
            egui::Event::PointerMoved(drag_start),
            egui::Event::PointerButton {
                pos: drag_start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ]),
        |ui| {
            assert!(!readonly_track_bar(ui, r, 42, 0, 100, false).changed());
        },
    );
    out_d1.textures_delta.clear();
    let mut out_d2 = ctx.run_ui(
        raw_input(vec![
            egui::Event::PointerMoved(drag_end),
            egui::Event::PointerButton {
                pos: drag_end,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ]),
        |ui| {
            assert!(!readonly_track_bar(ui, r, 42, 0, 100, false).changed());
        },
    );
    out_d2.textures_delta.clear();
    let after_drag = visible_shapes(render_shapes(|ui| {
        readonly_track_bar(ui, r, 42, 0, 100, false);
    }));
    assert_eq!(format!("{after_drag:?}"), format!("{baseline:?}"));
}
