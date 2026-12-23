use super::*;

#[test]
fn text_key_formats_form_node_prop() {
    let node_id = "btn_1".to_string();
    assert_eq!(
        text_key("form_main", &node_id, "text"),
        "form_main.btn_1.text"
    );
}

#[test]
fn translatable_contains_expected_keys() {
    assert_eq!(
        TRANSLATABLE,
        &["text", "hint", "title", "text_hint", "filter"]
    );
}

#[test]
fn each_item_with_a_text_is_translated_on_its_own() {
    let list = Item::list_to(&[Item::new("Normal"), Item::new(""), Item::new("Add")]);
    let texts = item_texts(&list);
    assert_eq!(texts, [(0, "Normal".into()), (2, "Add".into())]);
    let key = text_key("form_main", &"cbo_1".to_string(), &item_prop("items", 2));
    assert_eq!(key, "form_main.cbo_1.items.2");
}
