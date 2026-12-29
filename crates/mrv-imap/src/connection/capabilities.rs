//! What a server announces in `CAPABILITY` or a `[CAPABILITY …]` code
//! (`nsImapCore.h` `eIMAPCapabilityFlag`, by name rather than TB's bits).
bitflags::bitflags! {
    /// The extensions mrvmail looks for. Thunderbird has no bits for QRESYNC,
    /// CHILDREN, BINARY, LITERAL-, SASL-IR, LIST-STATUS or IMAP4rev2.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct CapabilityFlags: u32 {
        const IMAP4REV1 = 1;
        const IMAP4REV2 = 1 << 1;
        const STARTTLS = 1 << 2;
        const LOGINDISABLED = 1 << 3;
        const SASL_IR = 1 << 4;
        const ID = 1 << 5;
        const NAMESPACE = 1 << 6;
        const ENABLE = 1 << 7;
        const CONDSTORE = 1 << 8;
        const QRESYNC = 1 << 9;
        const IDLE = 1 << 10;
        const MOVE = 1 << 11;
        const UIDPLUS = 1 << 12;
        const LIST_EXTENDED = 1 << 13;
        const LIST_STATUS = 1 << 14;
        const SPECIAL_USE = 1 << 15;
        const XLIST = 1 << 16;
        const GMAIL = 1 << 17;
        const COMPRESS_DEFLATE = 1 << 18;
        const UTF8_ACCEPT = 1 << 19;
        const LITERAL_PLUS = 1 << 20;
        const LITERAL_MINUS = 1 << 21;
        const BINARY = 1 << 22;
        const CHILDREN = 1 << 23;
        const QUOTA = 1 << 24;
        const ACL = 1 << 25;
        const NOTIFY = 1 << 26;
    }
}

const NAMES: &[(&str, CapabilityFlags)] = &[
    ("IMAP4REV1", CapabilityFlags::IMAP4REV1),
    ("IMAP4REV2", CapabilityFlags::IMAP4REV2),
    ("STARTTLS", CapabilityFlags::STARTTLS),
    ("LOGINDISABLED", CapabilityFlags::LOGINDISABLED),
    ("SASL-IR", CapabilityFlags::SASL_IR),
    ("ID", CapabilityFlags::ID),
    ("NAMESPACE", CapabilityFlags::NAMESPACE),
    ("ENABLE", CapabilityFlags::ENABLE),
    ("CONDSTORE", CapabilityFlags::CONDSTORE),
    ("QRESYNC", CapabilityFlags::QRESYNC),
    ("IDLE", CapabilityFlags::IDLE),
    ("NOTIFY", CapabilityFlags::NOTIFY),
    ("MOVE", CapabilityFlags::MOVE),
    ("UIDPLUS", CapabilityFlags::UIDPLUS),
    ("LIST-EXTENDED", CapabilityFlags::LIST_EXTENDED),
    ("LIST-STATUS", CapabilityFlags::LIST_STATUS),
    ("SPECIAL-USE", CapabilityFlags::SPECIAL_USE),
    ("XLIST", CapabilityFlags::XLIST),
    ("X-GM-EXT-1", CapabilityFlags::GMAIL),
    ("COMPRESS=DEFLATE", CapabilityFlags::COMPRESS_DEFLATE),
    // nsImapServerResponseParser: UTF8=ONLY implies UTF8=ACCEPT.
    ("UTF8=ACCEPT", CapabilityFlags::UTF8_ACCEPT),
    ("UTF8=ONLY", CapabilityFlags::UTF8_ACCEPT),
    ("LITERAL+", CapabilityFlags::LITERAL_PLUS),
    ("LITERAL-", CapabilityFlags::LITERAL_MINUS),
    ("BINARY", CapabilityFlags::BINARY),
    ("CHILDREN", CapabilityFlags::CHILDREN),
    ("QUOTA", CapabilityFlags::QUOTA),
    ("ACL", CapabilityFlags::ACL),
];

/// A server's capabilities: the known extensions as flags, and the SASL
/// mechanisms from its `AUTH=` entries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Capabilities {
    flags: CapabilityFlags,
    auth: Vec<String>,
}

impl Capabilities {
    // ANCHOR: from_names
    /// From capability names as sent; unknown ones are ignored.
    pub fn from_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Self {
        let mut capabilities = Self::default();
        for name in names {
            let upper = name.to_ascii_uppercase();
            if let Some(mechanism) = upper.strip_prefix("AUTH=") {
                capabilities.auth.push(mechanism.to_owned());
                continue;
            }
            if let Some((_, flag)) = NAMES.iter().find(|(known, _)| *known == upper) {
                capabilities.flags |= *flag;
            }
        }
        capabilities
    }
    // ANCHOR_END: from_names

    #[must_use]
    pub fn has(&self, flag: CapabilityFlags) -> bool {
        self.flags.contains(flag)
    }

    #[must_use]
    pub fn flags(&self) -> CapabilityFlags {
        self.flags
    }

    /// The `AUTH=` mechanisms, uppercase, in the server's order.
    #[must_use]
    pub fn auth_mechanisms(&self) -> &[String] {
        &self.auth
    }

    #[must_use]
    pub fn offers_auth(&self, mechanism: &str) -> bool {
        self.auth.iter().any(|m| m.eq_ignore_ascii_case(mechanism))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_become_flags_and_mechanisms() {
        let capabilities = Capabilities::from_names([
            "IMAP4rev1",
            "idle",
            "AUTH=PLAIN",
            "auth=xoauth2",
            "COMPRESS=DEFLATE",
            "X-GM-EXT-1",
            "SORT",
        ]);
        let expected = CapabilityFlags::IMAP4REV1
            | CapabilityFlags::IDLE
            | CapabilityFlags::COMPRESS_DEFLATE
            | CapabilityFlags::GMAIL;
        assert_eq!(capabilities.flags(), expected);
        assert_eq!(capabilities.auth_mechanisms(), ["PLAIN", "XOAUTH2"]);
        assert!(capabilities.offers_auth("xoauth2"));
        assert!(!capabilities.has(CapabilityFlags::STARTTLS));
    }

    #[test]
    fn utf8_only_counts_as_utf8_accept() {
        let capabilities = Capabilities::from_names(["UTF8=ONLY"]);
        assert!(capabilities.has(CapabilityFlags::UTF8_ACCEPT));
    }
}
