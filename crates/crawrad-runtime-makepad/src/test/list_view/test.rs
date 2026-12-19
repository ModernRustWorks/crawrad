#[test]
fn list_view_action_cast() {
    use super::*;
    let a = CrawradListViewAction::Selected(42);
    if let CrawradListViewAction::Selected(idx) = a {
        assert_eq!(idx, 42);
    } else {
        panic!("expected Selected(42)");
    }

    let d = CrawradListViewAction::DoubleClicked(10);
    if let CrawradListViewAction::DoubleClicked(idx) = d {
        assert_eq!(idx, 10);
    } else {
        panic!("expected DoubleClicked(10)");
    }
}

#[test]
fn list_view_item_trait() {
    use super::*;
    let item = ListViewItem {
        text: "Alpha".to_string(),
        sub_items: vec!["100 KB".to_string()],
    };
    assert_eq!(item.text(), "Alpha");
    assert_eq!(item.sub_items(), &["100 KB".to_string()]);

    let tuple = ("Beta".to_string(), vec!["200 KB".to_string()]);
    assert_eq!(tuple.text(), "Beta");
    assert_eq!(tuple.sub_items(), &["200 KB".to_string()]);
}

#[test]
fn a_double_click_is_found_behind_the_click_of_the_same_batch() {
    use super::*;
    let batch = || {
        [
            CrawradListViewAction::Selected(3),
            CrawradListViewAction::DoubleClicked(3),
            CrawradListViewAction::ColumnClicked(1),
        ]
        .into_iter()
    };
    let double = |a| match a {
        CrawradListViewAction::DoubleClicked(i) => Some(i),
        _ => None,
    };
    let column = |a| match a {
        CrawradListViewAction::ColumnClicked(i) => Some(i),
        _ => None,
    };
    assert_eq!(first_of(batch(), double), Some(3));
    assert_eq!(first_of(batch(), column), Some(1));
    assert_eq!(first_of(batch().take(1), double), None);
}

/// A ListView with no columns still draws its items.
///
/// Every cell of the row template starts `visible: false`, waiting for a
/// column to turn it on, and the loops that fill and style those cells ran
/// `0..columns.len()`. With no columns that body never executed, so a
/// ListView handed two items drew a box with a working scrollbar and nothing
/// in it -- measured in `examples/components/state-properties-makepad`, where
/// `list_view1` has items and declares no columns at all.
///
/// `drawn_columns` is the fix and the contract: never fewer than one cell, so
/// the item's own caption always has somewhere to land, and never more than
/// the eight the template provides.
#[test]
fn a_list_view_without_columns_still_draws_one_cell() {
    let drawn = crate::list_view::drawn_columns;

    assert_eq!(
        drawn(0),
        1,
        "no columns must still draw one cell, or the items are invisible"
    );
    assert_eq!(drawn(1), 1);
    assert_eq!(drawn(3), 3, "a configured count is used as it stands");
    assert_eq!(
        drawn(12),
        8,
        "the row template provides eight cells and no more"
    );
}
