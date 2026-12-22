use super::*;

#[test]
fn the_language_chosen_last_is_the_one_a_new_screen_starts_in() {
    set_current("pt-BR");
    assert_eq!(current().as_deref(), Some("pt-BR"));
    set_current("es");
    assert_eq!(current().as_deref(), Some("es"));
    set_current("");
    assert_eq!(current(), None);
}
