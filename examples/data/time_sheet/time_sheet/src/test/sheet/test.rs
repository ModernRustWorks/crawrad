use super::*;

#[test]
fn a_week_goes_from_monday_to_sunday() {
    let week = Week::of("2026-12-29").expect("a day");
    assert_eq!(week.day(0), "2026-12-28");
    assert_eq!(week.day(7), "2027-01-04");
    assert_eq!(Week::of("2027-01-03"), Some(week));
    assert_eq!(Week::of("2027-01-04"), Some(week.plus(1)));
    assert_eq!(Week::of("2024-02-29").expect("a leap day").day(3), "2024-02-29");
    assert_eq!(Week::of("2026-13-01"), None);
    assert_eq!(Week::of("soon"), None);
}

#[test]
fn a_title_says_nothing_twice() {
    let title = |day| Week::of(day).expect("a day").title();
    assert_eq!(title("2026-12-16"), "14 - 20 Dec 2026");
    assert_eq!(title("2026-12-01"), "30 Nov - 6 Dec 2026");
    assert_eq!(title("2026-12-29"), "28 Dec 2026 - 3 Jan 2027");
}

#[test]
fn a_new_entry_starts_today_or_on_the_monday() {
    let week = Week::of("2026-12-29").expect("a day");
    assert_eq!(week.day_for_new("2026-12-29"), "2026-12-29");
    assert_eq!(week.plus(-1).day_for_new("2026-12-29"), "2026-12-21");
}

#[test]
fn the_time_worked_is_read_in_the_ways_people_write_it() {
    for (text, minutes) in [
        ("1:30", 90),
        ("1.5", 90),
        ("1,5", 90),
        ("2", 120),
        ("2 h", 120),
        ("45m", 45),
        ("0:05", 5),
        ("24:00", DAY),
    ] {
        assert_eq!(minutes_typed(text), Some(minutes), "{text}");
    }
    for text in ["", "0", "1:75", "25", "24:01", "-1", "soon", "9999999999999999999m"] {
        assert_eq!(minutes_typed(text), None, "{text}");
    }
    assert_eq!(time(65), "1:05");
}

#[test]
fn the_clock_shows_seconds_and_keeps_minutes() {
    assert_eq!(clock(3909), "1:05:09");
    assert_eq!(minutes_worked(3), 1);
    assert_eq!(minutes_worked(3909), 65);
    assert_eq!(minutes_worked(u64::MAX / 2), DAY);
}

#[test]
fn the_start_is_a_time_of_the_day() {
    assert_eq!(hour_typed("9").as_deref(), Some("09:00"));
    assert_eq!(hour_typed("930").as_deref(), Some("09:30"));
    assert_eq!(hour_typed("17:05").as_deref(), Some("17:05"));
    for text in ["24:00", "9:60", "noon", "", "é30"] {
        assert_eq!(hour_typed(text), None, "{text}");
    }
}

#[test]
fn a_colour_is_six_digits() {
    assert_eq!(colour("#0F766E"), Some([0x0F, 0x76, 0x6E]));
    assert_eq!(colour("0F766E"), None);
    assert_eq!(colour("#12"), None);
}

#[test]
fn the_export_keeps_commas_and_runs_no_formula() {
    assert_eq!(csv_line(&["a", "b, c", "say \"hi\""]), "a,\"b, c\",\"say \"\"hi\"\"\"\r\n");
    assert_eq!(csv_line(&["=1+1"]), "'=1+1\r\n");
}
