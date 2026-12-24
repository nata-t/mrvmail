use super::Rectifier;

/// The rectifier's output when the bytes arrive in these chunks.
fn fed(chunks: &[&[u8]]) -> String {
    let mut rectifier = Rectifier::default();
    let (mut unread, mut out) = (Vec::new(), Vec::new());
    for chunk in chunks {
        unread.extend_from_slice(chunk);
        while let Some((used, unit)) = rectifier.take_unit(&unread) {
            unread.drain(..used);
            out.extend(unit);
        }
    }
    String::from_utf8(out).unwrap()
}

#[test]
fn good_lines_pass_unchanged_even_split_anywhere() {
    let text = "* 3 EXISTS\r\nM1 OK done\r\n";
    assert_eq!(fed(&[b"* 3 EXI", b"STS\r", b"\nM1 OK done\r\n"]), text);
}

#[test]
fn a_status_without_text_gets_some() {
    assert_eq!(
        fed(&[b"M2 OK\r\n", b"* NO\r\n"]),
        "M2 OK done\r\n* NO done\r\n"
    );
}

// nsImapServerResponseParser.cpp: pre-5.08 Zimbra.
#[test]
fn zimbra_gets_its_space_back() {
    let line = fed(&[b"* 1 FETCH (UID 5MODSEQ (7) FLAGS (\\Seen))\r\n"]);
    assert_eq!(line, "* 1 FETCH (UID 5 MODSEQ (7) FLAGS (\\Seen))\r\n");
    let good = "* 1 FETCH (UID 5 MODSEQ (7))\r\n";
    assert_eq!(fed(&[good.as_bytes()]), good);
}

#[test]
fn xlist_reads_as_list_and_a_bare_id_as_nil() {
    let xlist = fed(&[b"* XLIST (\\HasNoChildren \\AllMail) \"/\" \"[Gmail]/All Mail\"\r\n"]);
    assert_eq!(
        xlist,
        "* LIST (\\HasNoChildren \\AllMail) \"/\" \"[Gmail]/All Mail\"\r\n"
    );
    assert_eq!(
        fed(&[b"* ID\r\n", b"* ID \r\n"]),
        "* ID NIL\r\n* ID NIL\r\n"
    );
}

#[test]
fn literal_data_is_never_rewritten() {
    let body = "M9 OK\r\n* XLIST x\r\n";
    let input = format!("* 1 FETCH (BODY[] {{{}}}\r\n{body})\r\n", body.len());
    assert_eq!(fed(&[input.as_bytes()]), input);
    // Split across reads, with the literal cut in the middle.
    let (head, tail) = input.split_at(30);
    assert_eq!(fed(&[head.as_bytes(), tail.as_bytes()]), input);
}
