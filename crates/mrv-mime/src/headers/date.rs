use mail_parser::DateTime;

/// Unix seconds from an RFC 5322 date, or `None` if it can't be read.
#[must_use]
pub fn parse_date(value: &str) -> Option<i64> {
    let date = DateTime::parse_rfc822(value.trim())?;
    date.is_valid().then(|| date.to_timestamp())
}

/// The date in a `Received` header: whatever follows its last `;`, as in
/// Thunderbird's `TimestampFromReceived`.
#[must_use]
pub fn received_date(value: &str) -> Option<i64> {
    let (_, date) = value.rsplit_once(';')?;
    parse_date(date)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_rfc_5322_dates_with_zones() {
        assert_eq!(
            parse_date("Thu, 13 Feb 1969 23:32:54 -0330"),
            Some(-27_723_426)
        );
        assert_eq!(
            parse_date("Sat, 1 Jan 2000 00:00:00 +0000"),
            Some(946_684_800)
        );
    }

    #[test]
    fn bad_dates_are_none() {
        assert_eq!(parse_date("yesterday-ish"), None);
        assert_eq!(parse_date(""), None);
    }

    #[test]
    fn received_uses_the_text_after_the_last_semicolon() {
        let value = "from mx (mx [10.0.0.1]) by host; id x; Sat, 1 Jan 2000 00:00:00 +0000";
        assert_eq!(received_date(value), Some(946_684_800));
        assert_eq!(received_date("from mx by host"), None);
    }
}
