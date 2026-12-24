use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_imap::extensions::{Advertise, Xlist};
use mrv_types::FolderFlags;

use crate::folders::discovery_tests::discovered;

/// An XLIST-only Gmail: `X-GM-EXT-1` and XLIST, no SPECIAL-USE, INBOX
/// listed as `Posteingang`.
fn old_gmail() -> FakeImap {
    let options = FakeImap::default()
        .extension(Advertise::names(&["X-GM-EXT-1"]))
        .extension(Xlist {
            inbox_name: "Posteingang".into(),
        });
    {
        let mut account = options.daemon.lock().unwrap();
        account
            .create_mailbox("[Gmail]")
            .unwrap()
            .add_attribute("\\Noselect");
        for (name, attribute) in [
            ("[Gmail]/All Mail", "\\AllMail"),
            ("[Gmail]/Sent Mail", "\\Sent"),
            ("[Gmail]/Spam", "\\Spam"),
            ("[Gmail]/Trash", "\\Trash"),
        ] {
            account
                .create_mailbox(name)
                .unwrap()
                .add_attribute(attribute);
        }
    }
    options
}

// nsImapIncomingServer.cpp: the localized INBOX keeps `INBOX` for SELECT.
#[tokio::test]
async fn gmail_inbox_keeps_its_select_name() {
    let folders = discovered(old_gmail()).await;
    let paths: Vec<&str> = folders.iter().map(|f| f.remote_path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "INBOX",
            "[Gmail]",
            "[Gmail]/All Mail",
            "[Gmail]/Sent Mail",
            "[Gmail]/Spam",
            "[Gmail]/Trash"
        ]
    );
    let role = |path: &str| {
        folders
            .iter()
            .find(|f| f.remote_path == path)
            .unwrap()
            .flags
    };
    assert!(role("INBOX").contains(FolderFlags::INBOX));
    assert!(role("[Gmail]/All Mail").contains(FolderFlags::ALL_MAIL | FolderFlags::ARCHIVE));
    assert!(role("[Gmail]/Sent Mail").contains(FolderFlags::SENT_MAIL));
    assert!(role("[Gmail]/Spam").contains(FolderFlags::JUNK));
    assert!(role("[Gmail]/Trash").contains(FolderFlags::TRASH));
    assert!(role("[Gmail]").contains(FolderFlags::IMAP_NOSELECT));
}
