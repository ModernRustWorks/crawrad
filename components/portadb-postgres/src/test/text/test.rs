use super::{interval, numeric, uuid};

/// A number as the server sends it.
fn sent(weight: i16, sign: u16, scale: u16, groups: &[u16]) -> Vec<u8> {
    let count = u16::try_from(groups.len()).expect("few groups");
    [count, weight.cast_unsigned(), sign, scale]
        .iter()
        .chain(groups)
        .flat_map(|word| word.to_be_bytes())
        .collect()
}

#[test]
fn an_exact_number_keeps_every_digit() {
    for (weight, sign, scale, groups, text) in [
        (0, 0, 2, &[1234, 5000][..], "1234.50"),
        (1, 0x4000, 2, &[12, 3456, 700], "-123456.07"),
        (-1, 0, 4, &[5], "0.0005"),
        (-2, 0, 6, &[1200], "0.000012"),
        (2, 0, 0, &[7], "700000000"),
        (0, 0, 0, &[], "0"),
        (0, 0, 2, &[], "0.00"),
        (0, 0xC000, 0, &[], "NaN"),
    ] {
        assert_eq!(
            numeric(&sent(weight, sign, scale, groups)).as_deref(),
            Some(text)
        );
    }
    assert_eq!(numeric(&[0, 1]), None);
    assert_eq!(numeric(&sent(0, 0, 0, &[1])[..8]), None);
}

#[test]
fn a_uuid_has_its_dashes() {
    let bytes: Vec<u8> = (0..16).map(|n| n * 17).collect();
    assert_eq!(
        uuid(&bytes).as_deref(),
        Some("00112233-4455-6677-8899-aabbccddeeff")
    );
    assert_eq!(uuid(&bytes[1..]), None);
}

#[test]
fn an_interval_reads_as_the_database_writes_it() {
    let sent = |micros: i64, days: i32, months: i32| {
        [
            &micros.to_be_bytes()[..],
            &days.to_be_bytes(),
            &months.to_be_bytes(),
        ]
        .concat()
    };
    for (bytes, text) in [
        (sent(14_706_000_000, 3, 14), "1 year 2 mons 3 days 04:05:06"),
        (sent(-1_500_000, 0, 0), "-00:00:01.5"),
        (sent(0, 1, 0), "1 day"),
        (sent(0, 0, 0), "00:00:00"),
    ] {
        assert_eq!(interval(&bytes).as_deref(), Some(text));
    }
}
