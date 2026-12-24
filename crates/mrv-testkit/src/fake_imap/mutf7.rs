//! Modified UTF-7 for mailbox names (RFC 3501 §5.1.3), the fake's own copy
//! (`ImapMailbox.displayName`), kept apart from the client's so a bug in one
//! can't hide the same bug in the other.
use base64::Engine;
use base64::alphabet::Alphabet;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};

/// The standard alphabet with `,` in place of `/`, no padding.
fn engine() -> Option<GeneralPurpose> {
    let alphabet =
        Alphabet::new("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+,").ok()?;
    let config = GeneralPurposeConfig::new()
        .with_encode_padding(false)
        .with_decode_padding_mode(DecodePaddingMode::RequireNone);
    Some(GeneralPurpose::new(&alphabet, config))
}

fn is_direct(c: char) -> bool {
    ('\u{20}'..='\u{7e}').contains(&c) && c != '&'
}

/// `Entwürfe` → `Entw&APw-rfe`, `&` → `&-`.
#[must_use]
pub fn encode(name: &str) -> String {
    let Some(engine) = engine() else {
        return name.to_owned();
    };
    let mut out = String::new();
    let mut pending: Vec<u16> = Vec::new();
    for c in name.chars() {
        if !is_direct(c) && c != '&' {
            let mut units = [0; 2];
            pending.extend_from_slice(c.encode_utf16(&mut units));
            continue;
        }
        flush(&engine, &mut pending, &mut out);
        if c == '&' {
            out.push_str("&-");
        } else {
            out.push(c);
        }
    }
    flush(&engine, &mut pending, &mut out);
    out
}

fn flush(engine: &GeneralPurpose, pending: &mut Vec<u16>, out: &mut String) {
    if pending.is_empty() {
        return;
    }
    let bytes: Vec<u8> = pending.iter().flat_map(|unit| unit.to_be_bytes()).collect();
    out.push('&');
    out.push_str(&engine.encode(bytes));
    out.push('-');
    pending.clear();
}

/// The reverse of [`encode`]; `None` for a malformed `&…-` run.
#[must_use]
pub fn decode(wire: &str) -> Option<String> {
    let engine = engine()?;
    let mut out = String::new();
    let mut rest = wire;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let end = after.find('-')?;
        out.push_str(&decode_run(&engine, &after[..end])?);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Some(out)
}

fn decode_run(engine: &GeneralPurpose, run: &str) -> Option<String> {
    if run.is_empty() {
        return Some("&".to_owned());
    }
    let bytes = engine.decode(run).ok()?;
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_be_bytes(*pair))
        .collect();
    String::from_utf16(&units).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip_through_modified_utf7() {
        // RFC 3501 §5.1.3's example, and test_imapMailboxNameRoundTrip.js's kind of names.
        let cases = [
            ("~peter/mail/台北/日本語", "~peter/mail/&U,BTFw-/&ZeVnLIqe-"),
            ("Entwürfe", "Entw&APw-rfe"),
            ("Tom & Jerry", "Tom &- Jerry"),
            ("INBOX", "INBOX"),
        ];
        for (name, wire) in cases {
            assert_eq!(encode(name), wire);
            assert_eq!(decode(wire).as_deref(), Some(name));
        }
        assert_eq!(decode("broken&AAA"), None);
    }
}
