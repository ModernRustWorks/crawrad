use crate::tab_bar::tab_from_x;

#[test]
fn tab_from_x_splits_width_into_equal_tabs() {
    assert_eq!(tab_from_x(0.0, 390.0, 3), Some(0));
    assert_eq!(tab_from_x(129.0, 390.0, 3), Some(0));
    assert_eq!(tab_from_x(130.0, 390.0, 3), Some(1));
    assert_eq!(tab_from_x(260.0, 390.0, 3), Some(2));
    assert_eq!(tab_from_x(389.9, 390.0, 3), Some(2));
    assert_eq!(tab_from_x(-1.0, 390.0, 3), None);
    assert_eq!(tab_from_x(390.0, 390.0, 3), None);
    assert_eq!(tab_from_x(10.0, 390.0, 0), None);
    assert_eq!(tab_from_x(10.0, 0.0, 3), None);
}
