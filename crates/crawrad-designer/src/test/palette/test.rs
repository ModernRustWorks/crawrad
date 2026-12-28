use super::*;
use crawrad_registry::PlatformFamily;

fn find_item<'a>(rows: &'a [Row], class: &str) -> &'a Row {
    rows.iter()
        .find(|r| matches!(r, Row::Item { class: c, .. } if *c == class))
        .unwrap_or_else(|| panic!("expected `{class}` in palette rows"))
}

#[test]
fn mobile_blocks_desktop_only_components_with_reasons() {
    let reg = Registry::builtin();
    let list = rows(&reg, "makepad", "", &[PlatformFamily::Mobile]);

    for (class, expected_reason) in [
        ("MainMenu", "a phone app has no menu bar"),
        (
            "StatusBar",
            "a phone has no status bar for the app; use a Label",
        ),
        ("Splitter", "a phone screen is not split by dragging"),
        ("PopupMenu", "there is no right click on a phone"),
        ("OpenDialog", "a phone app has no native file dialog"),
        ("SaveDialog", "a phone app has no native file dialog"),
        ("FolderDialog", "a phone app has no native folder dialog"),
    ] {
        let row = find_item(&list, class);
        assert_eq!(row.class(), None, "{class} must not arm on Mobile");
        match row {
            Row::Item { blocked, .. } => {
                assert_eq!(*blocked, Some(expected_reason));
            }
            _ => unreachable!(),
        }
        let hint = row.hint().expect("blocked row has tooltip");
        assert!(hint.contains(expected_reason), "hint: {hint}");
    }

    let button = find_item(&list, "Button");
    assert_eq!(button.class(), Some("Button"));
    assert_eq!(button.hint(), None);
}

#[test]
fn desktop_allows_all_builtin_components() {
    let reg = Registry::builtin();
    let list = rows(&reg, "makepad", "", &[PlatformFamily::Desktop]);
    for class in [
        "MainMenu",
        "StatusBar",
        "Splitter",
        "PopupMenu",
        "OpenDialog",
        "SaveDialog",
        "FolderDialog",
        "ColorDialog",
        "Button",
    ] {
        let row = find_item(&list, class);
        assert_eq!(row.class(), Some(class));
    }
}

#[test]
fn a_desktop_and_mobile_project_locks_what_the_phone_lacks() {
    // Owner, 16/12/2026: what does not run on every platform of the project
    // is locked with its reason, never badged.
    let reg = Registry::builtin();
    let list = rows(
        &reg,
        "makepad",
        "",
        &[PlatformFamily::Desktop, PlatformFamily::Mobile],
    );

    let main_menu = find_item(&list, "MainMenu");
    assert_eq!(main_menu.class(), None, "MainMenu must not arm");
    assert!(matches!(
        main_menu,
        Row::Item {
            blocked: Some("a phone app has no menu bar"),
            ..
        }
    ));
    assert!(matches!(
        find_item(&list, "Button"),
        Row::Item { blocked: None, .. }
    ));

    let json = to_json_with_rects(&list, "", &[]);
    let rows_json = json["rows"].as_array().expect("rows array");
    let mm_json = rows_json
        .iter()
        .find(|r| r["class"] == "MainMenu")
        .expect("MainMenu in json");
    assert_eq!(mm_json["disabled"], "a phone app has no menu bar");
}

#[test]
fn web_blocks_dialogs_and_reports_reason_in_json() {
    let reg = Registry::builtin();
    let list = rows(&reg, "makepad", "", &[PlatformFamily::Web]);

    for class in ["OpenDialog", "SaveDialog"] {
        let row = find_item(&list, class);
        assert_eq!(row.class(), None);
        assert!(matches!(
            row,
            Row::Item {
                blocked: Some("a web page has no native file dialog"),
                ..
            }
        ));
    }

    let json = to_json_with_rects(&list, "", &[]);
    let rows_json = json["rows"].as_array().expect("rows array");
    let od_json = rows_json
        .iter()
        .find(|r| r["class"] == "OpenDialog")
        .expect("OpenDialog in json");
    assert_eq!(od_json["disabled"], "a web page has no native file dialog");
    assert_eq!(od_json["only"], serde_json::Value::Null);
}

#[test]
fn a_toolbox_of_other_things_has_its_group_and_its_filter() {
    let pieces = [("Shape", "Box"), ("Label", "Text")];
    let rows = crate::palette::rows_of("Scene", &pieces, "");
    assert_eq!(rows[0].text(), "Scene");
    assert_eq!(rows[1].class(), Some("Shape"));
    assert_eq!(rows[2].text(), "Text");
    let found = crate::palette::rows_of("Scene", &pieces, " tex");
    assert_eq!(found.len(), 2);
    let none = crate::palette::rows_of("Scene", &pieces, "button");
    assert_eq!(none, [crate::palette::Row::Empty]);
}
