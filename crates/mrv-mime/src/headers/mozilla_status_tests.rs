use super::*;

fn headers(status: Option<&str>, status2: Option<&str>, berkeley: Option<&str>) -> ParsedHeaders {
    ParsedHeaders {
        mozilla_status: status.map(Into::into),
        mozilla_status2: status2.map(Into::into),
        status: berkeley.map(Into::into),
        ..ParsedHeaders::default()
    }
}

#[test]
fn mozilla_status_gives_the_low_bits() {
    let flags = status_flags(&headers(Some("0005"), None, None));
    assert_eq!(flags, MessageFlags::READ | MessageFlags::MARKED);
}

#[test]
fn runtime_only_bits_are_dropped() {
    // 0x00A1 = Read | Elided | Offline.
    assert_eq!(
        status_flags(&headers(Some("00a1"), None, None)),
        MessageFlags::READ
    );
    // 0x00010000 = New, in the high word.
    assert_eq!(
        status_flags(&headers(None, Some("00010000"), None)),
        MessageFlags::empty()
    );
}

#[test]
fn mozilla_status2_gives_the_high_bits() {
    let flags = status_flags(&headers(Some("0001"), Some("10040000"), None));
    assert_eq!(
        flags,
        MessageFlags::READ | MessageFlags::ATTACHMENT | MessageFlags::IGNORED
    );
}

#[test]
fn wrong_lengths_and_non_hex_are_ignored() {
    for value in ["001", "00001", "zz01", "+001"] {
        assert_eq!(
            status_flags(&headers(Some(value), None, None)),
            MessageFlags::empty(),
            "{value}"
        );
    }
    assert_eq!(
        status_flags(&headers(None, Some("1000"), None)),
        MessageFlags::empty()
    );
}

#[test]
fn berkeley_status_is_used_without_mozilla_status() {
    assert_eq!(
        status_flags(&headers(None, None, Some("RO"))),
        MessageFlags::READ
    );
    assert_eq!(
        status_flags(&headers(None, None, Some("O"))),
        MessageFlags::READ
    );
    assert_eq!(
        status_flags(&headers(None, None, Some("U"))),
        MessageFlags::empty()
    );
    assert_eq!(
        status_flags(&headers(None, None, Some("RN"))),
        MessageFlags::empty()
    );
}

#[test]
fn mozilla_status_wins_over_berkeley_status() {
    assert_eq!(
        status_flags(&headers(Some("0000"), None, Some("RO"))),
        MessageFlags::empty()
    );
}

#[test]
fn keys_are_split_in_order_without_repeats() {
    let h = ParsedHeaders {
        keywords: Some("  $label1 work  $label1\tlater ".into()),
        ..ParsedHeaders::default()
    };
    assert_eq!(tag_keys(&h), ["$label1", "work", "later"]);
    assert_eq!(tag_keys(&ParsedHeaders::default()), Vec::<String>::new());
}
