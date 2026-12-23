use std::io::{Error, ErrorKind};

use super::{BUSY_TRIES, once_free};

#[test]
fn a_binary_still_being_copied_is_tried_again() {
    let mut tries = 0;
    let started = once_free(|| {
        tries += 1;
        if tries < 3 {
            Err(Error::from(ErrorKind::ExecutableFileBusy))
        } else {
            Ok("running")
        }
    });
    assert_eq!(started.expect("started"), "running");
    assert_eq!(tries, 3);
}

#[test]
fn any_other_error_comes_at_once_and_a_busy_one_comes_in_the_end() {
    let mut tries = 0;
    let missing = once_free(|| -> std::io::Result<()> {
        tries += 1;
        Err(Error::from(ErrorKind::NotFound))
    });
    assert_eq!(missing.expect_err("missing").kind(), ErrorKind::NotFound);
    assert_eq!(tries, 1);

    let mut tries = 0;
    let busy = once_free(|| -> std::io::Result<()> {
        tries += 1;
        Err(Error::from(ErrorKind::ExecutableFileBusy))
    });
    assert_eq!(
        busy.expect_err("busy").kind(),
        ErrorKind::ExecutableFileBusy
    );
    assert_eq!(tries, BUSY_TRIES);
}
