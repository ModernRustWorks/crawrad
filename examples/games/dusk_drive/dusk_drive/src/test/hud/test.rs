use super::*;

#[test]
fn thousands_have_a_space_between_them() {
    assert_eq!(thousands(0), "0");
    assert_eq!(thousands(950), "950");
    assert_eq!(thousands(12_050), "12 050");
    assert_eq!(thousands(1_234_567), "1 234 567");
}
