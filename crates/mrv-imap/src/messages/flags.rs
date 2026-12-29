//! IMAP flags to our bits and back (`nsImapCore.h`,
//! `nsImapMailFolder::NotifyMessageFlags`). System flags map to the bits
//! Thunderbird uses; `$Forwarded` and `$MDNSent` are the two keywords with
//! bits of their own; every other keyword is a tag key.
use imap_next::imap_types::core::Atom;
use imap_next::imap_types::flag::{Flag, FlagFetch};
use mrv_types::MessageFlags;

const FORWARDED: &str = "$forwarded";
const MDN_SENT: &str = "$mdnsent";

// ANCHOR: flags_from_imap
/// The flags of one `FETCH (FLAGS …)`: `\Seen` → Read, `\Answered` →
/// Replied, `\Flagged` → Marked, `\Deleted` → `IMAPDeleted`, `$Forwarded` →
/// Forwarded, `$MDNSent` → `MDNReportSent`. `\Draft`, `\Recent` and unknown
/// system flags carry no bit. Keywords are compared without case
/// (RFC 9051 §2.3.2) and returned as sent.
#[must_use]
pub fn flags_from_imap(flags: &[FlagFetch<'_>]) -> (MessageFlags, Vec<String>) {
    let mut bits = MessageFlags::empty();
    let mut keywords = Vec::new();
    for flag in flags {
        let FlagFetch::Flag(flag) = flag else {
            continue;
        };
        match flag {
            Flag::Seen => bits |= MessageFlags::READ,
            Flag::Answered => bits |= MessageFlags::REPLIED,
            Flag::Flagged => bits |= MessageFlags::MARKED,
            Flag::Deleted => bits |= MessageFlags::IMAP_DELETED,
            Flag::Keyword(atom) => match keyword_bit(atom.as_ref()) {
                Some(bit) => bits |= bit,
                None => keywords.push(atom.to_string()),
            },
            Flag::Draft | Flag::Extension(_) => {}
        }
    }
    (bits, keywords)
}
// ANCHOR_END: flags_from_imap

/// The IMAP flags for our bits and tag keys, for `STORE` (Phase 11). A tag
/// key that isn't a valid atom is left out.
#[must_use]
pub fn flags_to_imap(bits: MessageFlags, keywords: &[String]) -> Vec<Flag<'static>> {
    let mut flags = Vec::new();
    let system = [
        (MessageFlags::READ, Flag::Seen),
        (MessageFlags::REPLIED, Flag::Answered),
        (MessageFlags::MARKED, Flag::Flagged),
        (MessageFlags::IMAP_DELETED, Flag::Deleted),
    ];
    for (bit, flag) in system {
        if bits.contains(bit) {
            flags.push(flag);
        }
    }
    if bits.contains(MessageFlags::FORWARDED) {
        flags.push(Flag::Keyword(Atom::unvalidated("$Forwarded")));
    }
    if bits.contains(MessageFlags::MDN_REPORT_SENT) {
        flags.push(Flag::Keyword(Atom::unvalidated("$MDNSent")));
    }
    for keyword in keywords {
        if let Ok(atom) = Atom::try_from(keyword.clone()) {
            flags.push(Flag::Keyword(atom));
        }
    }
    flags
}

fn keyword_bit(keyword: &str) -> Option<MessageFlags> {
    let lower = keyword.to_ascii_lowercase();
    match lower.as_str() {
        FORWARDED => Some(MessageFlags::FORWARDED),
        MDN_SENT => Some(MessageFlags::MDN_REPORT_SENT),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fetch(flags: &[&str]) -> Vec<FlagFetch<'static>> {
        flags
            .iter()
            .map(|flag| match *flag {
                "\\Seen" => FlagFetch::Flag(Flag::Seen),
                "\\Answered" => FlagFetch::Flag(Flag::Answered),
                "\\Flagged" => FlagFetch::Flag(Flag::Flagged),
                "\\Deleted" => FlagFetch::Flag(Flag::Deleted),
                "\\Draft" => FlagFetch::Flag(Flag::Draft),
                "\\Recent" => FlagFetch::Recent,
                other => FlagFetch::Flag(Flag::Keyword(Atom::unvalidated(other.to_owned()))),
            })
            .collect()
    }

    // nsImapCore.h, NotifyMessageFlags: each IMAP flag to its bit.
    #[test]
    fn system_flags_and_the_two_keywords_become_bits() {
        let flags = fetch(&[
            "\\Seen",
            "\\Answered",
            "\\Flagged",
            "\\Deleted",
            "\\Draft",
            "\\Recent",
            "$FORWARDED",
            "$MDNSent",
        ]);
        let (bits, keywords) = flags_from_imap(&flags);
        let expected = MessageFlags::READ
            | MessageFlags::REPLIED
            | MessageFlags::MARKED
            | MessageFlags::IMAP_DELETED
            | MessageFlags::FORWARDED
            | MessageFlags::MDN_REPORT_SENT;
        assert_eq!(bits, expected);
        assert_eq!(keywords, Vec::<String>::new());
    }

    // test_imapFlagChange.js: `randomtag` lands in the keywords.
    #[test]
    fn other_keywords_become_tag_keys_as_sent() {
        let (bits, keywords) = flags_from_imap(&fetch(&["randomtag", "NonJunk", "$label1"]));
        assert_eq!(bits, MessageFlags::empty());
        assert_eq!(keywords, vec!["randomtag", "NonJunk", "$label1"]);
    }

    #[test]
    fn to_imap_round_trips_and_skips_bad_atoms() {
        let bits = MessageFlags::READ | MessageFlags::FORWARDED | MessageFlags::HAS_RE;
        let flags = flags_to_imap(bits, &["work".into(), "bad key".into()]);
        let text: Vec<_> = flags.iter().map(ToString::to_string).collect();
        assert_eq!(text, vec!["\\Seen", "$Forwarded", "work"]);
        let fetched: Vec<_> = flags.into_iter().map(FlagFetch::Flag).collect();
        let (back, keywords) = flags_from_imap(&fetched);
        assert_eq!(back, MessageFlags::READ | MessageFlags::FORWARDED);
        assert_eq!(keywords, vec!["work"]);
    }
}
