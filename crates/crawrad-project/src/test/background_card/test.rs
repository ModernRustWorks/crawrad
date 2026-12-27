use super::*;

/// **The end of a work is told once**: a publish that ended must not draw itself over the
/// Run that came after it.
#[test]
fn a_card_that_ended_is_told_once() {
    let mut mine = BackgroundCard::default();
    assert!(mine.news().is_none());
    let card = mine.begin("Publishing", "notes", "cargo build");
    write_card(&card, |c| c.stage("Building", "notes"));
    for _ in 0..2 {
        assert!(mine.news().is_some_and(|now| now.is_running()));
    }
    mine.end(false, "no room on the disk");
    let last = mine.news().expect("how it ended");
    assert!(
        last.finished()
            .is_some_and(|end| !end.success && end.errors == 1)
    );
    assert!(last.log_text().contains("no room on the disk"));
    assert!(mine.news().is_none());
    // One the person stopped did not fail
    let card = mine.begin("Publishing", "notes", "cargo build");
    assert!(!card.stopped());
    mine.stop();
    assert!(card.stopped());
    mine.end(false, STOPPED);
    let last = mine.news().and_then(|now| now.finished().cloned());
    assert!(last.is_some_and(|end| end.cancelled && end.errors == 0));
    // Nothing is left to end
    mine.end(true, "late");
    assert!(mine.news().is_none());
}
