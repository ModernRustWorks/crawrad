use super::*;

/// The tables are made once, and a category renamed takes its entries along.
#[test]
fn a_renamed_category_keeps_its_entries() {
    let file = std::env::temp_dir().join(format!("home_budget_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&file);
    let url = format!("sqlite:{}", file.display());
    prepare(&url).expect("the first time");
    prepare(&url).expect("and again");

    let entries = PortaDbBridge::open_table(&url, "entries").expect("entries");
    entries.insert().expect("a new one");
    for (field, value) in [
        ("day", "2026-12-28"),
        ("description", "Bread"),
        ("kind", "Expense"),
        ("category", "Food"),
        ("amount", "4.5"),
    ] {
        entries.field_or_create(field).set(value.to_string());
    }
    entries.post().expect("saved");

    let categories = PortaDbBridge::open_table(&url, "categories").expect("categories");
    categories.edit().expect("the first one, Food");
    categories
        .field_or_create("name")
        .set("Groceries".to_string());
    categories.post().expect("renamed");

    let entries = PortaDbBridge::open_table(&url, "entries").expect("entries");
    let rows = entries.collection().window(0, 10);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["category"], "Groceries");
    let _ = std::fs::remove_file(&file);
}
