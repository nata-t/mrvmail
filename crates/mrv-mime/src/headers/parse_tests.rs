use super::*;

fn parse(text: &str) -> ParsedHeaders {
    parse_headers(text.as_bytes())
}

#[test]
fn from_wins_over_sender_in_either_order() {
    let before = parse("Sender: s@x\r\nFrom: f@x\r\n\r\n");
    let after = parse("From: f@x\r\nSender: s@x\r\n\r\n");
    assert_eq!(before.sender.as_deref(), Some("f@x"));
    assert_eq!(after.sender.as_deref(), Some("f@x"));
    assert_eq!(parse("Sender: s@x\r\n").sender.as_deref(), Some("s@x"));
}

#[test]
fn repeated_to_cc_and_bcc_are_joined_with_commas() {
    let h = parse("To: a@x\r\nCc: c@x\r\nTo: b@x\r\nBcc: d@x\r\nBcc: e@x\r\n");
    assert_eq!(h.recipients.as_deref(), Some("a@x,b@x"));
    assert_eq!(h.cc_list.as_deref(), Some("c@x"));
    assert_eq!(h.bcc_list.as_deref(), Some("d@x,e@x"));
}

#[test]
fn recipients_fall_back_to_cc_then_the_first_newsgroup() {
    assert_eq!(parse("Cc: c@x\r\n").recipients.as_deref(), Some("c@x"));
    let news = parse("Newsgroups: comp.mail.misc, alt.test\r\n");
    assert_eq!(news.recipients.as_deref(), Some("comp.mail.misc"));
    assert_eq!(parse("Subject: x\r\n").recipients, None);
}

#[test]
fn message_id_is_the_first_id_of_the_last_header() {
    let h = parse("Message-ID: <old@x>\r\nMessage-ID: <new@x> <extra@x>\r\n");
    assert_eq!(h.message_id.as_deref(), Some("new@x"));
}

#[test]
fn references_win_over_in_reply_to() {
    let both = parse("In-Reply-To: <p@x>\r\nReferences: <r@x> <p@x>\r\n");
    assert_eq!(both.references, ["r@x", "p@x"]);
    let only = parse("In-Reply-To: <p@x> <q@x>\r\n");
    assert_eq!(only.references, ["p@x"]);
    let after = parse("References: <r@x>\r\nIn-Reply-To: <p@x>\r\n");
    assert_eq!(after.references, ["r@x"]);
}

#[test]
fn a_reference_to_the_message_itself_is_dropped() {
    let h = parse("Message-ID: <me@x>\r\nReferences: <a@x> <me@x>\r\n");
    assert_eq!(h.references, ["a@x"]);
}

#[test]
fn priority_and_x_priority_mean_the_same() {
    assert_eq!(
        parse("X-Priority: 1 (Highest)\r\n").priority,
        Some(Priority::Highest)
    );
    assert_eq!(parse("Priority: urgent\r\n").priority, Some(Priority::High));
    assert_eq!(parse("Subject: x\r\n").priority, None);
}

#[test]
fn the_date_falls_back_to_the_first_received_then_import_time() {
    let dated = parse("Date: Sat, 1 Jan 2000 00:00:00 +0000\r\n");
    assert_eq!(dated.date_or(5), 946_684_800);
    let received = parse(
        "Received: by a; Sun, 2 Jan 2000 00:00:00 +0000\r\n\
         Received: by b; Sat, 1 Jan 2000 00:00:00 +0000\r\nDate: garbage\r\n",
    );
    assert_eq!(received.date, None);
    assert_eq!(received.date_or(5), 946_771_200);
    assert_eq!(parse("Subject: x\r\n").date_or(5), 5);
}

#[test]
fn content_type_gives_the_charset_and_the_attachment_hint() {
    let h = parse("Content-Type: multipart/mixed; boundary=\"b\"; charset=\"ISO-8859-2\"\r\n");
    assert_eq!(h.charset.as_deref(), Some("ISO-8859-2"));
    assert!(h.has_attachment_hint);
    let plain = parse("Content-Type: text/plain\r\n");
    assert_eq!(plain.charset, None);
    assert!(!plain.has_attachment_hint);
}

#[test]
fn thunderbird_status_headers_are_kept_raw() {
    let h = parse(
        "X-Mozilla-Status: 0001\r\nX-Mozilla-Status2: 00000000\r\n\
         X-Mozilla-Keys: $label1 work\r\nStatus: RO\r\nX-Account-Key: account3\r\n",
    );
    assert_eq!(h.mozilla_status.as_deref(), Some("0001"));
    assert_eq!(h.mozilla_status2.as_deref(), Some("00000000"));
    assert_eq!(h.keywords.as_deref(), Some("$label1 work"));
    assert_eq!(h.status.as_deref(), Some("RO"));
    assert_eq!(h.account_key.as_deref(), Some("account3"));
}

#[test]
fn header_names_ignore_case_and_the_body_is_not_read() {
    let h = parse("SUBJECT: Hi\r\nfrom: f@x\r\n\r\nSubject: body text\r\n");
    assert_eq!(h.subject.as_deref(), Some("Hi"));
    assert_eq!(h.sender.as_deref(), Some("f@x"));
}
