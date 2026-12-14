use jiff::civil::{Date, date};

use super::*;

/// US Eastern time, with its DST rules, without needing a tz database.
fn eastern() -> TimeZone {
    TimeZone::posix("EST5EDT,M3.2.0,M11.1.0").unwrap()
}

/// Unix seconds of a local date and time in US Eastern.
fn at(day: Date, h: i8, min: i8) -> i64 {
    day.at(h, min, 0, 0)
        .to_zoned_datetime(eastern())
        .unwrap()
        .timestamp()
        .as_second()
}

fn group(ts: i64, now: i64) -> DateGroup {
    date_group(ts, now, &eastern())
}

#[test]
fn every_band_with_its_boundaries() {
    let now = at(date(2026, 6, 20), 10, 0);
    let cases = [
        (now + 31 * 60, DateGroup::Future),
        (now + 29 * 60, DateGroup::Today),
        (at(date(2026, 6, 20), 0, 0), DateGroup::Today),
        (at(date(2026, 6, 20), 0, 0) - 1, DateGroup::Yesterday),
        (at(date(2026, 6, 19), 0, 0), DateGroup::Yesterday),
        (at(date(2026, 6, 19), 0, 0) - 1, DateGroup::LastSevenDays),
        (at(date(2026, 6, 14), 0, 0), DateGroup::LastSevenDays),
        (at(date(2026, 6, 14), 0, 0) - 1, DateGroup::LastFourteenDays),
        (at(date(2026, 6, 7), 0, 0), DateGroup::LastFourteenDays),
        (at(date(2026, 6, 7), 0, 0) - 1, DateGroup::Year(2026)),
        (at(date(2019, 12, 31), 23, 59), DateGroup::Year(2019)),
    ];
    for (ts, expected) in cases {
        assert_eq!(group(ts, now), expected, "ts {ts}");
    }
}

#[test]
fn a_dst_change_day_keeps_calendar_days() {
    // Clocks went forward on Sunday 8 March 2026, so that day had 23 hours.
    let now = at(date(2026, 3, 9), 10, 0);
    assert_eq!(
        group(at(date(2026, 3, 8), 0, 30), now),
        DateGroup::Yesterday
    );
    // 24 hours before Monday's midnight is still Sunday in a naive count;
    // on the calendar it is late Saturday.
    let naive_yesterday = at(date(2026, 3, 9), 0, 0) - 24 * 3600;
    assert_eq!(group(naive_yesterday, now), DateGroup::LastSevenDays);
}

#[test]
fn the_year_is_the_local_year() {
    // 04:30 UTC on 1 January is still 31 December in New York.
    let ts = date(2025, 1, 1)
        .at(4, 30, 0, 0)
        .to_zoned_datetime(TimeZone::UTC)
        .unwrap()
        .timestamp()
        .as_second();
    assert_eq!(
        group(ts, at(date(2026, 6, 20), 10, 0)),
        DateGroup::Year(2024)
    );
}

#[test]
fn keys_are_what_the_ui_expects() {
    assert_eq!(DateGroup::Today.key(), "today");
    assert_eq!(DateGroup::LastFourteenDays.key(), "last-14-days");
    assert_eq!(DateGroup::Year(2019).key(), "2019");
}
