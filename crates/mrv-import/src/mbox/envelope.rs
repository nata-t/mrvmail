/// What the `From ` separator line says: `From sender date`. Both parts are
/// optional; plenty of writers put `From -` or just `From `.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Envelope {
    pub sender: Option<String>,
    /// Unix seconds, read as UTC.
    pub date: Option<i64>,
}

/// Reads a `From ` line, as Thunderbird's `ParseFromLine` does: the sender
/// runs to the first space, and the rest is an asctime date
/// (`Thu Jan  1 00:00:00 2000`), maybe followed by a zone, which is ignored.
#[must_use]
pub fn parse_envelope(line: &[u8]) -> Envelope {
    let text = String::from_utf8_lossy(line);
    let rest = text.strip_prefix("From ").unwrap_or(&text).trim();
    let (sender, date) = rest.split_once(' ').unwrap_or((rest, ""));
    let sender =
        (!sender.is_empty() && sender != "-" && sender.len() <= 254).then(|| sender.to_owned());
    Envelope {
        sender,
        date: parse_asctime(date),
    }
}

fn parse_asctime(text: &str) -> Option<i64> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let parts: Vec<&str> = text.split_ascii_whitespace().collect();
    let [_weekday, month, day, time, year, ..] = parts[..] else {
        return None;
    };
    let month = 1 + MONTHS.iter().position(|m| month.eq_ignore_ascii_case(m))?;
    let mut hms = time.split(':').map(str::parse::<i64>);
    let (h, m, s) = (hms.next()?.ok()?, hms.next()?.ok()?, hms.next()?.ok()?);
    let days = days_from_civil(
        year.parse().ok()?,
        i64::try_from(month).ok()?,
        day.parse().ok()?,
    );
    Some(days * 86_400 + h * 3_600 + m * 60 + s)
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's
/// `days_from_civil`).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sender_and_date() {
        let e = parse_envelope(b"From ann@example.invalid Sat Jan  1 00:00:00 2000\r\n");
        assert_eq!(e.sender.as_deref(), Some("ann@example.invalid"));
        assert_eq!(e.date, Some(946_684_800));
    }

    #[test]
    fn thunderbirds_dash_and_a_bare_separator_have_no_sender() {
        let e = parse_envelope(b"From - Mon Dec 14 10:30:00 2026\r\n");
        assert_eq!(e.sender, None);
        assert_eq!(e.date, Some(1_797_244_200));
        assert_eq!(parse_envelope(b"From \r\n"), Envelope::default());
    }

    #[test]
    fn a_bad_date_is_none() {
        assert_eq!(parse_envelope(b"From a@b not a date\n").date, None);
    }
}
