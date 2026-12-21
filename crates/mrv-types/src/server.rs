//! Account and server kinds shared by `mrv-store`, `mrv-net`, `mrv-accounts`
//! and the protocol clients. Each enum is stored as text in SQLite, so each has
//! one spelling used both in the database and over IPC.

use serde::{Deserialize, Serialize};

/// Declares an enum whose variants map one to one to fixed strings, with
/// `as_str` and `parse` for the database column that holds it.
macro_rules! text_enum {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
        pub enum $name {
            $($(#[$vmeta])* #[serde(rename = $text)] $variant),+
        }

        impl $name {
            /// The text stored in the database and sent over IPC.
            #[must_use]
            pub fn as_db_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text),+
                }
            }

            /// The variant for a stored text, or `None` if the text is unknown.
            #[must_use]
            pub fn from_db_str(text: &str) -> Option<Self> {
                match text {
                    $($text => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

text_enum! {
    /// What kind of account a row is (`accounts.kind`).
    AccountKind {
        /// "Local Folders": mail that lives only on this machine.
        Local => "local",
        Imap => "imap",
        Pop3 => "pop3",
        Ews => "ews",
        Graph => "graph",
        Nntp => "nntp",
        Feeds => "feeds",
    }
}

text_enum! {
    /// The protocol a server speaks (`servers.protocol`). POP3 joins in Phase 20.
    Protocol {
        Imap => "imap",
        Smtp => "smtp",
    }
}

text_enum! {
    /// Which side of an account a server is (`servers.role`).
    ServerRole {
        /// Where mail is read from (IMAP; POP3 from Phase 20).
        Incoming => "incoming",
        /// Where mail is sent through (SMTP).
        Outgoing => "outgoing",
    }
}

text_enum! {
    /// How the connection is encrypted (`servers.security`), Thunderbird's
    /// `socketType`.
    Security {
        /// TLS from the first byte (IMAPS 993, SMTPS 465).
        Tls => "tls",
        /// Plain first, then upgraded with `STARTTLS`.
        StartTls => "starttls",
        /// Never encrypted.
        None => "none",
    }
}

text_enum! {
    /// How the user signs in (`servers.auth`), Thunderbird's `auth` values
    /// without GSSAPI, NTLM and client certificates.
    AuthMethod {
        /// A password sent as SASL PLAIN or LOGIN, or IMAP `LOGIN`.
        Password => "password",
        /// A password proven by CRAM-MD5, never sent.
        CramMd5 => "cram-md5",
        /// A token from browser sign-in (Phase 7).
        OAuth2 => "oauth2",
        /// No sign-in (an outgoing server that trusts the network).
        None => "none",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_round_trip() {
        for kind in [AccountKind::Local, AccountKind::Imap, AccountKind::Feeds] {
            assert_eq!(AccountKind::from_db_str(kind.as_db_str()), Some(kind));
        }
        for security in [Security::Tls, Security::StartTls, Security::None] {
            assert_eq!(Security::from_db_str(security.as_db_str()), Some(security));
        }
        assert_eq!(
            AuthMethod::from_db_str("cram-md5"),
            Some(AuthMethod::CramMd5)
        );
        assert_eq!(Protocol::from_db_str("pop3"), None);
    }

    #[test]
    fn serde_uses_the_stored_text() {
        assert_eq!(
            serde_json::to_string(&Security::StartTls).unwrap(),
            "\"starttls\""
        );
        assert_eq!(
            serde_json::to_string(&AuthMethod::OAuth2).unwrap(),
            "\"oauth2\""
        );
    }
}
