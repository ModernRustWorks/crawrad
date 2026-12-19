use crate::flow_view::clamp_pan;

#[test]
fn clamp_pan_keeps_origin_inside_bounds() {
    assert_eq!(
        clamp_pan(0.0, 0.0, (900.0, 400.0), (600.0, 400.0)),
        (0.0, 0.0)
    );
}

#[test]
fn clamp_pan_prevents_leaving_viewport_completely() {
    let (px, py) = clamp_pan(5000.0, -5000.0, (900.0, 400.0), (600.0, 400.0));
    assert_eq!(px, 820.0);
    assert_eq!(py, -320.0);
}
