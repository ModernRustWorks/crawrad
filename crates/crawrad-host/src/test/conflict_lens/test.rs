//! The conflict lenses (#153): where the rows go and what each title does.

use super::*;

const TWO: &str = "fn a() {}\n\
<<<<<<< HEAD\n\
mine\n\
=======\n\
theirs\n\
>>>>>>> other\n\
middle\n\
<<<<<<< HEAD\n\
second mine\n\
=======\n\
second theirs\n\
>>>>>>> other\n";

#[test]
fn a_row_goes_over_each_clash() {
    let rows = rows(TWO);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(
        rows[0].0, 1,
        "over the first <<<<<<< (line 2, zero-based 1)"
    );
    assert_eq!(rows[1].0, 7);
    assert_eq!(rows[0].1, TITLES.join(" | "));
}

#[test]
fn each_title_takes_its_side_of_that_clash_only() {
    let current = resolve(TWO, 1, 0).expect("a clash starts there");
    assert!(
        current.starts_with("fn a() {}\nmine\nmiddle\n<<<<<<< HEAD"),
        "{current}"
    );

    let incoming = resolve(TWO, 1, 1).expect("clash");
    assert!(
        incoming.starts_with("fn a() {}\ntheirs\nmiddle\n"),
        "{incoming}"
    );

    let both = resolve(TWO, 7, 2).expect("the second clash");
    assert!(
        both.ends_with("middle\nsecond mine\nsecond theirs\n"),
        "{both}"
    );
    assert!(
        both.contains("<<<<<<< HEAD\nmine"),
        "the first clash is untouched"
    );
}

#[test]
fn a_row_that_is_not_a_clash_is_left_to_the_language_server() {
    assert_eq!(resolve(TWO, 0, 0), None, "line 0 is a server row");
    assert_eq!(resolve(TWO, 1, 3), None, "there is no fourth title");
    assert_eq!(resolve("fn a() {}\n", 0, 0), None);
    assert_eq!(rows("fn a() {}\n"), Vec::new());
}
