use super::{Commit, FORMAT, ago, elapsed_since, parse};

/// One record, written the way `git log -z --format=FORMAT` writes it.
fn record(hash: &str, author: &str, when: u64, subject: &str) -> String {
    format!("{hash}\u{1f}{author}\u{1f}{when}\u{1f}{subject}\0")
}

#[test]
fn the_format_asks_for_the_four_fields_the_parser_reads() {
    // The format and the parser are one decision: a field added to one and
    // not the other is a column of empty rows nobody can explain.
    assert_eq!(FORMAT.matches("%x1f").count(), 3);
    for field in ["%H", "%an", "%at", "%s"] {
        assert!(FORMAT.contains(field), "{FORMAT} has no {field}");
    }
}

#[test]
fn a_commit_is_read_whole_and_the_short_hash_is_the_first_seven() {
    let text = record(
        "8f6ea4bb1a0c5d2e3f40516273849506a7b8c9d0",
        "Isaque Pinheiro",
        1_765_000_000,
        "chore(note): the two public crates are ready to publish",
    );
    let read = parse(&text);
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].hash, "8f6ea4bb1a0c5d2e3f40516273849506a7b8c9d0");
    assert_eq!(read[0].short(), "8f6ea4b");
    assert_eq!(read[0].author, "Isaque Pinheiro");
    assert_eq!(read[0].when, 1_765_000_000);
    assert_eq!(
        read[0].subject,
        "chore(note): the two public crates are ready to publish"
    );
}

#[test]
fn the_commits_arrive_in_the_order_git_wrote_them() {
    let text = format!(
        "{}{}{}",
        record("aaaaaaa1", "A", 30, "newest"),
        record("bbbbbbb2", "B", 20, "middle"),
        record("ccccccc3", "C", 10, "oldest"),
    );
    let read = parse(&text);
    let subjects: Vec<&str> = read.iter().map(|c| c.subject.as_str()).collect();
    assert_eq!(subjects, ["newest", "middle", "oldest"]);
}

#[test]
fn a_name_with_the_separators_everyone_would_have_chosen_still_reads_whole() {
    // This is the whole reason the separator is a control byte. A name with
    // a comma, a pipe and a tab in it is a name, not a corrupt record.
    let text = record(
        "deadbee",
        "Pinheiro, Isaque | Tecsis\tInfo",
        1_000,
        "a | b, c\tand d",
    );
    let read = parse(&text);
    assert_eq!(read[0].author, "Pinheiro, Isaque | Tecsis\tInfo");
    assert_eq!(read[0].subject, "a | b, c\tand d");
}

#[test]
fn a_subject_is_kept_exactly_including_the_spaces_at_its_edges() {
    // `trim` on the subject would quietly rewrite the person's message. Only
    // the hash and the time are trimmed, and both are tokens with no spaces
    // in them by construction.
    let read = parse(&record("abc1234", "Nobody", 5, "  spaced  "));
    assert_eq!(read[0].subject, "  spaced  ");
}

#[test]
fn an_unborn_repository_writes_nothing_and_the_answer_is_an_empty_list() {
    assert!(parse("").is_empty());
    assert!(parse("\0").is_empty());
    assert!(parse("\n").is_empty());
}

#[test]
fn a_record_that_does_not_fit_is_dropped_and_the_rest_is_still_read() {
    // Dropped, never guessed at: the one thing a history list must not do is
    // put the wrong person's name beside a commit.
    let text = format!(
        "{}{}{}",
        record("aaaaaaa1", "A", 10, "kept"),
        // Three fields, so there is no subject to read.
        "bbbbbbb2\u{1f}B\u{1f}20\0",
        // A time that is not a number.
        "ccccccc3\u{1f}C\u{1f}tuesday\u{1f}nope\0",
    );
    let read = parse(&text);
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].subject, "kept");
}

#[test]
fn a_hash_shorter_than_seven_is_not_sliced_past_its_end() {
    let commit = Commit {
        hash: "abc".to_string(),
        author: "A".to_string(),
        when: 0,
        subject: "s".to_string(),
    };
    assert_eq!(commit.short(), "abc");
}

#[test]
fn the_phrase_for_an_age_says_the_unit_a_person_would_say() {
    assert_eq!(ago(0), "just now");
    assert_eq!(ago(59), "just now");
    assert_eq!(ago(60), "1 minute ago");
    assert_eq!(ago(119), "1 minute ago");
    assert_eq!(ago(120), "2 minutes ago");
    assert_eq!(ago(60 * 60), "1 hour ago");
    assert_eq!(ago(5 * 60 * 60), "5 hours ago");
    assert_eq!(ago(24 * 60 * 60), "1 day ago");
    assert_eq!(ago(3 * 24 * 60 * 60), "3 days ago");
    assert_eq!(ago(7 * 24 * 60 * 60), "1 week ago");
    assert_eq!(ago(21 * 24 * 60 * 60), "3 weeks ago");
    assert_eq!(ago(30 * 24 * 60 * 60), "1 month ago");
    assert_eq!(ago(200 * 24 * 60 * 60), "6 months ago");
    assert_eq!(ago(365 * 24 * 60 * 60), "1 year ago");
    assert_eq!(ago(3 * 365 * 24 * 60 * 60), "3 years ago");
}

#[test]
fn a_commit_dated_in_the_future_reads_as_just_now_and_not_as_fifty_years_ago() {
    // A machine with a wrong clock writes one, and so does a rebase carrying
    // an author date in from somewhere else. Subtracting the other way round
    // wraps an unsigned age into a century.
    assert_eq!(elapsed_since(2_000, 1_000), 0);
    assert_eq!(ago(elapsed_since(2_000, 1_000)), "just now");
}
