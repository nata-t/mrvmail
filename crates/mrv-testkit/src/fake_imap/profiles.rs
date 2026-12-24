//! Server profiles: the extension sets real servers announce, from
//! `configurations` in `Imapd.sys.mjs`, plus a current Dovecot. A test picks
//! a profile to see how the client behaves against that kind of server.
use std::sync::Arc;

use super::FakeImap;
use super::extensions::{
    Children, Compress, CondStore, Enable, Gmail, Id, Idle, ImapExtension, ListExtended, Move,
    Namespace, QResync, SpecialUse, UidPlus, Xlist,
};

/// Which real server the fake imitates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    /// `Cyrus`: NAMESPACE, CRAM-MD5, LIST-EXTENDED.
    Cyrus,
    /// `UW`: NAMESPACE, CRAM-MD5.
    Uw,
    /// `Dovecot` as Thunderbird's fake knows it: CRAM-MD5, LIST-EXTENDED.
    Dovecot,
    /// `Zimbra`: ID (naming an old Zimbra), NAMESPACE, CRAM-MD5, LIST-EXTENDED.
    Zimbra,
    /// `Exchange`: NAMESPACE, CRAM-MD5.
    Exchange,
    /// `GMail`: XLIST and X-GM-EXT-1, ID, NAMESPACE, CHILDREN, UIDPLUS.
    Gmail,
    /// A Dovecot 2.4 as `just dovecot-up` runs it: CONDSTORE, QRESYNC,
    /// SPECIAL-USE, LIST-EXTENDED with LIST-STATUS, MOVE, UIDPLUS, COMPRESS,
    /// ID, ENABLE, IDLE.
    ModernDovecot,
}

/// The ID a Zimbra of the broken `LIST (SUBSCRIBED)` range answers with
/// (`test_listSubscribed.js`).
pub const ZIMBRA_ID: &str =
    r#"("NAME" "Zimbra" "VERSION" "7.2.2_GA_2790" "RELEASE" "20120815-GA")"#;

/// The ID Gmail answers with.
pub const GMAIL_ID: &str = r#"("name" "GImap" "vendor" "Google, Inc.")"#;

impl Profile {
    // ANCHOR: profile_extensions
    /// The extensions this server kind mixes in, in the order they apply.
    /// UIDPLUS comes after MOVE, as `configurations` notes, so MOVE finds it.
    #[must_use]
    pub fn extensions(self) -> Vec<Arc<dyn ImapExtension>> {
        match self {
            Self::Cyrus => vec![Arc::new(Namespace), Arc::new(ListExtended::default())],
            Self::Uw | Self::Exchange => vec![Arc::new(Namespace)],
            Self::Dovecot => vec![Arc::new(ListExtended::default())],
            Self::Zimbra => vec![
                Arc::new(Id::new(ZIMBRA_ID)),
                Arc::new(Namespace),
                Arc::new(ListExtended::default()),
            ],
            Self::Gmail => vec![
                Arc::new(Gmail),
                Arc::new(Xlist {
                    inbox_name: "INBOX".to_owned(),
                }),
                Arc::new(Id::new(GMAIL_ID)),
                Arc::new(Namespace),
                Arc::new(Children),
                Arc::new(UidPlus),
            ],
            Self::ModernDovecot => vec![
                Arc::new(Id::new(r#"("name" "Dovecot")"#)),
                Arc::new(Enable),
                Arc::new(Namespace),
                Arc::new(CondStore),
                Arc::new(QResync),
                Arc::new(SpecialUse),
                Arc::new(ListExtended::with_status()),
                Arc::new(Children),
                Arc::new(Move),
                Arc::new(UidPlus),
                Arc::new(Compress),
                Arc::new(Idle),
            ],
        }
    }
    // ANCHOR_END: profile_extensions

    /// Every profile, for tests that run the client against each.
    pub const ALL: [Self; 7] = [
        Self::Cyrus,
        Self::Uw,
        Self::Dovecot,
        Self::Zimbra,
        Self::Exchange,
        Self::Gmail,
        Self::ModernDovecot,
    ];
}

impl FakeImap {
    /// A server of this kind: the profile's extensions on top of the
    /// defaults (every profile speaks CRAM-MD5, PLAIN and LOGIN).
    #[must_use]
    pub fn profile(profile: Profile) -> Self {
        let mut options = Self::default();
        options.extensions.extend(profile.extensions());
        options
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_server::test_client::TestClient;

    async fn capabilities(profile: Profile) -> String {
        let server = FakeImap::profile(profile).start().await.unwrap();
        let mut client = TestClient::plain(&server).await;
        client.line().await;
        client.ask("1 CAPABILITY", "1 ").await[0].clone()
    }

    #[tokio::test]
    async fn profiles_announce_their_extension_sets() {
        let cyrus = capabilities(Profile::Cyrus).await;
        assert!(
            cyrus.contains("NAMESPACE") && cyrus.contains("LIST-EXTENDED"),
            "{cyrus}"
        );
        assert!(!cyrus.contains("UIDPLUS"));
        let gmail = capabilities(Profile::Gmail).await;
        for name in [
            "XLIST",
            "X-GM-EXT-1",
            "ID",
            "NAMESPACE",
            "CHILDREN",
            "UIDPLUS",
        ] {
            assert!(gmail.contains(name), "{gmail} lacks {name}");
        }
        assert!(!gmail.contains("SPECIAL-USE"));
        let modern = capabilities(Profile::ModernDovecot).await;
        let wanted = [
            "CONDSTORE",
            "QRESYNC",
            "SPECIAL-USE",
            "LIST-EXTENDED",
            "LIST-STATUS",
            "MOVE",
            "UIDPLUS",
            "COMPRESS=DEFLATE",
            "ID",
            "ENABLE",
            "IDLE",
        ];
        for name in wanted {
            assert!(modern.contains(name), "{modern} lacks {name}");
        }
    }

    #[tokio::test]
    async fn every_profile_still_signs_in() {
        for profile in Profile::ALL {
            let server = FakeImap::profile(profile).start().await.unwrap();
            let mut client = TestClient::plain(&server).await;
            client.line().await;
            let reply = client.ask("1 LOGIN user password", "1 ").await;
            assert_eq!(reply, ["1 OK authenticated"], "{profile:?}");
        }
    }

    #[tokio::test]
    async fn the_zimbra_profile_names_a_broken_version() {
        let server = FakeImap::profile(Profile::Zimbra).start().await.unwrap();
        let mut client = TestClient::plain(&server).await;
        client.line().await;
        client.ask("1 LOGIN user password", "1 ").await;
        let id = client.ask("2 ID NIL", "2 ").await;
        assert!(
            id[0].contains("\"Zimbra\"") && id[0].contains("7.2.2"),
            "{id:?}"
        );
    }
}
