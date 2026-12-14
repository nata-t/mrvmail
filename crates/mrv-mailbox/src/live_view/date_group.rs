// Ported from Thunderbird's GroupedByDateFunction::OnFunctionCall
// (mailnews/db/panorama/src/DatabaseUtils.cpp), MPL-2.0.

use jiff::tz::TimeZone;
use jiff::{Span, Timestamp, ZonedDateTime};

/// A date heading in a list grouped by date, newest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DateGroup {
    /// Older than two weeks: the message's year.
    Year(i16),
    LastFourteenDays,
    LastSevenDays,
    Yesterday,
    Today,
    /// More than 30 minutes ahead of now (a sender's clock is wrong).
    Future,
}

impl DateGroup {
    /// The key a `GroupHeaderRow` carries; the UI turns it into words.
    #[must_use]
    pub fn key(self) -> String {
        match self {
            Self::Future => "future".into(),
            Self::Today => "today".into(),
            Self::Yesterday => "yesterday".into(),
            Self::LastSevenDays => "last-7-days".into(),
            Self::LastFourteenDays => "last-14-days".into(),
            Self::Year(year) => year.to_string(),
        }
    }
}

/// Messages this far ahead still count as today, for small clock skews.
const FUTURE_GRACE_SECONDS: i64 = 30 * 60;

// ANCHOR: date_group
/// Which heading a message dated `ts` falls under at `now` (both Unix
/// seconds), in time zone `tz`. Boundaries are local midnights, counted on
/// the calendar, so a 23- or 25-hour day around a daylight-saving change
/// doesn't move a message into the wrong group. Each boundary is inclusive
/// (`>=`), as in Thunderbird's C++; its JavaScript adapter uses `>`.
#[must_use]
pub fn date_group(ts: i64, now: i64, tz: &TimeZone) -> DateGroup {
    if ts > now.saturating_add(FUTURE_GRACE_SECONDS) {
        return DateGroup::Future;
    }
    let Ok(now) = Timestamp::from_second(now) else {
        return year_of(ts, tz);
    };
    let today = now.to_zoned_datetime(tz.clone());
    let midnight = |days_ago: i64| days_before(&today, days_ago);
    let bands = [
        (0, DateGroup::Today),
        (1, DateGroup::Yesterday),
        (6, DateGroup::LastSevenDays),
        (13, DateGroup::LastFourteenDays),
    ];
    for (days_ago, group) in bands {
        if midnight(days_ago).is_some_and(|start| ts >= start) {
            return group;
        }
    }
    year_of(ts, tz)
}
// ANCHOR_END: date_group

/// Unix seconds of local midnight `days` calendar days before `today`.
fn days_before(today: &ZonedDateTime, days: i64) -> Option<i64> {
    let day = today.checked_sub(Span::new().days(days)).ok()?;
    Some(day.start_of_day().ok()?.timestamp().as_second())
}

fn year_of(ts: i64, tz: &TimeZone) -> DateGroup {
    let year = Timestamp::from_second(ts).map_or(1970, |t| t.to_zoned_datetime(tz.clone()).year());
    DateGroup::Year(year)
}

#[cfg(test)]
#[path = "date_group_tests.rs"]
mod tests;
