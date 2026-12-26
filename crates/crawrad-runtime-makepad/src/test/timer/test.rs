//! What tells that a tick changed something.

use super::State;

fn of(parts: &[&dyn std::fmt::Debug]) -> u64 {
    let mut state = State::default();
    parts.iter().for_each(|part| state.add(*part));
    state.finish()
}

#[test]
fn the_same_state_has_the_same_number_and_another_has_not() {
    assert_eq!(of(&[&"12:00", &true]), of(&[&"12:00", &true]));
    assert_ne!(of(&[&"12:00", &true]), of(&[&"12:01", &true]));
    assert_ne!(of(&[&1, &23]), of(&[&12, &3]), "where a part ends counts");
}
