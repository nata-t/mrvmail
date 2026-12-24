//! Byte fixtures for the quirks run, each a list of chunks as they arrive
//! from the socket (a split chunk boundary is the quirk).
pub struct Fixture {
    pub name: &'static str,
    pub chunks: Vec<Vec<u8>>,
}

fn fixture(name: &'static str, chunks: &[&[u8]]) -> Fixture {
    Fixture { name, chunks: chunks.iter().map(|c| c.to_vec()).collect() }
}

pub fn all() -> Vec<Fixture> {
    let long = format!("* OK {}\r\n", "x".repeat(100 * 1024 - 7));
    let mut fixtures = vec![
        // nsImapServerResponseParser.cpp: a CRLF split across two reads.
        fixture("crlf split", &[b"* 3 EXISTS\r", b"\n* 1 RECENT\r\n"]),
        // A literal split across reads, in the middle of its 10 bytes.
        fixture("literal split", &[b"* 1 FETCH (UID 7 BODY[] {10}\r\n01234", b"56789)\r\n"]),
        // Pre-5.08 Zimbra: no space between the UID and MODSEQ items.
        fixture("zimbra uid+modseq", &[b"* 1 FETCH (UID 5MODSEQ (7) FLAGS (\\Seen))\r\n"]),
        // test_imapIDNoParenGroup.js: ID with no argument; RFC 2971 says NIL.
        fixture("id nil", &[b"* ID NIL\r\n"]),
        fixture("id no argument", &[b"* ID\r\n"]),
        // test_imapHugeFetchIndex.js: unsolicited FETCH with huge numbers.
        fixture("huge fetch index", &[b"* 16777217 FETCH (UID 1 FLAGS ())\r\n* 1073741823 FETCH (UID 1 FLAGS ())\r\n"]),
        // VANISHED (EARLIER) and a [HIGHESTMODSEQ] code, RFC 7162.
        fixture("vanished earlier", &[b"* VANISHED (EARLIER) 41,43:116,118\r\n* OK [HIGHESTMODSEQ 715194045007] Highest\r\n"]),
        // A LIST-EXTENDED reply with CHILDINFO extended data (RFC 5258 §4).
        fixture("list childinfo", &[b"* LIST (\\Subscribed \\HasChildren) \"/\" \"Foo\" (\"CHILDINFO\" (\"SUBSCRIBED\"))\r\n"]),
        // XLIST (Gmail before SPECIAL-USE) and modified UTF-7 names.
        fixture("xlist", &[b"* XLIST (\\HasNoChildren \\AllMail) \"/\" \"[Gmail]/All Mail\"\r\n"]),
        fixture("list utf7", &[b"* LIST (\\HasNoChildren) \".\" \"Entw&APw-rfe\"\r\n"]),
        // UIDPLUS codes, RFC 4315.
        fixture("appenduid", &[b"* OK [APPENDUID 38505 3955] done\r\n"]),
        fixture("copyuid", &[b"* OK [COPYUID 38505 304,319:320 3956:3958] done\r\n"]),
        // A NAMESPACE reply with a comma in a prefix (test_imapNamespaceComma.js).
        fixture("namespace comma", &[b"* NAMESPACE ((\"\" \"/\")) ((\"Other,Users/\" \"/\")) NIL\r\n"]),
        // BINARY: a literal8 in a FETCH reply (RFC 3516).
        // Does the parser carry on after a line it can't parse?
        fixture("recovery after malformed", &[b"* 1 FETCH (UID 5MODSEQ (7))\r\n* 2 EXISTS\r\n"]),
        fixture("literal8", &[b"* 1 FETCH (UID 2 BINARY[1] ~{4}\r\nab\x00c)\r\n"]),
    ];
    fixtures.push(Fixture { name: "100 kB line", chunks: long.into_bytes().chunks(16 * 1024).map(<[u8]>::to_vec).collect() });
    fixtures
}
