//! Ported from Thunderbird's `mailnews/base/test/gtest/TestMsgMboxRead.cpp`.
//! The case data comes from `MboxTestData.cpp`, converted to
//! `fixtures/mbox_cases.json`. Every case is read with buffer sizes 1, 3 and
//! 4096, as the original reads with those `Read()` sizes.
#![allow(clippy::unwrap_used)]

use std::collections::HashMap;
use std::io::BufReader;

use mrv_import::{ImportError, MboxReader};

#[derive(serde::Deserialize)]
struct MboxCase {
    mbox: String,
    messages: Vec<String>,
}

const READ_SIZES: [usize; 3] = [1, 3, 4096];

fn cases(group: &str) -> Vec<MboxCase> {
    let text = include_str!("fixtures/mbox_cases.json");
    let mut groups: HashMap<String, Vec<MboxCase>> = serde_json::from_str(text).unwrap();
    groups.remove(group).unwrap()
}

fn extract(mbox: &[u8], read_size: usize) -> Result<Vec<Vec<u8>>, ImportError> {
    let reader = BufReader::with_capacity(read_size, mbox);
    MboxReader::new(reader).map(|m| m.map(|m| m.raw)).collect()
}

fn run(case: &MboxCase) {
    for size in READ_SIZES {
        let got = extract(case.mbox.as_bytes(), size).unwrap();
        let got: Vec<String> = got
            .into_iter()
            .map(|m| String::from_utf8(m).unwrap())
            .collect();
        assert_eq!(got, case.messages, "read size {size}, mbox {:?}", case.mbox);
    }
}

#[test]
fn basics() {
    cases("mboxValidCases").iter().for_each(run);
}

#[test]
fn odd_cases() {
    cases("mboxOddCases").iter().for_each(run);
}

#[test]
fn ambiguities() {
    cases("mboxAmbiguities").iter().for_each(run);
}

#[test]
fn long_message() {
    let mut msg =
        String::from("From: alice@invalid\r\nTo: bob@invalid\r\nSubject: big message\r\n\r\n");
    for _ in 0..512 {
        msg.push_str("012345678901234567890123456789012345678901234567890123456789\r\n");
    }
    let mbox = format!("From \r\n{msg}\r\n").repeat(10);
    run(&MboxCase {
        mbox,
        messages: vec![msg; 10],
    });
}

#[test]
fn stupidly_long_lines() {
    let stupid = "0123456789".repeat(200);
    let mut msg = format!("Subject: {stupid}\r\nTo: {stupid}\r\nFrom: {stupid}\r\n\r\n");
    for _ in 0..10 {
        msg.push_str(&stupid);
        msg.push_str("\r\n");
    }
    let mbox = format!("From {stupid}\r\n{msg}\r\n").repeat(10);
    run(&MboxCase {
        mbox,
        messages: vec![msg; 10],
    });
}

#[test]
fn missing_from_line() {
    for size in READ_SIZES {
        let result = extract(b"blah blah blah", size);
        assert!(
            matches!(result, Err(ImportError::MboxMalformed)),
            "read size {size}"
        );
    }
}

/// Not in Thunderbird's tests: offsets point at each separator, and the
/// separator's sender and date are kept.
#[test]
fn offsets_and_envelopes() {
    let first = "From ann@example.invalid Sat Jan  1 00:00:00 2000\r\nTo: x\r\n\r\nOne\r\n\r\n";
    let mbox = format!("{first}From - \r\nTo: y\r\nSubject: z\r\n\r\nTwo\r\n");
    let messages: Vec<_> = MboxReader::new(mbox.as_bytes())
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].offset, 0);
    assert_eq!(
        messages[0].envelope_sender.as_deref(),
        Some("ann@example.invalid")
    );
    assert_eq!(messages[0].envelope_date, Some(946_684_800));
    assert_eq!(messages[1].offset, first.len() as u64);
    assert_eq!(messages[1].envelope_sender, None);
    assert_eq!(
        &mbox.as_bytes()[usize::try_from(messages[1].offset).unwrap()..][..5],
        b"From "
    );
}
