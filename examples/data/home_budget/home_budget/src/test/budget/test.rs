use super::*;

#[test]
fn a_month_goes_across_the_year() {
    let december = Month::of("2026-12-28").expect("a day");
    assert_eq!(december.title(), "December 2026");
    assert_eq!(december.plus(1).first_day(), "2027-01-01");
    assert_eq!(december.plus(-12).title(), "December 2025");
    assert_eq!(Month::of("2026-13-01"), None);
    assert_eq!(Month::of("soon"), None);
}

#[test]
fn a_new_entry_starts_today_or_on_the_first_day() {
    let december = Month::of("2026-12-28").expect("a day");
    assert_eq!(december.day_for_new("2026-12-28"), "2026-12-28");
    assert_eq!(december.plus(-1).day_for_new("2026-12-28"), "2026-11-01");
}

#[test]
fn money_is_read_and_written_to_the_cent() {
    assert_eq!(cents("12.5"), 1250);
    assert_eq!(cents("0.29"), 29);
    assert_eq!(cents(""), 0);
    assert_eq!(money(123_456_789), "1,234,567.89");
    assert_eq!(money(-5), "-0.05");
    assert_eq!(money(100_000), "1,000.00");
}

#[test]
fn an_amount_is_typed_with_a_comma_or_a_point() {
    for (typed, kept) in [
        ("12,5", "12.5"),
        ("12.50", "12.50"),
        ("1.234,56", "1234.56"),
        ("1,234.56", "1234.56"),
        ("1,234", "1234"),
        ("40", "40"),
        ("12,", "12."),
    ] {
        assert_eq!(amount_typed(typed), kept, "{typed}");
    }
}
