//! Gmail before SPECIAL-USE: XLIST names INBOX in the user's language and
//! marks it `\Inbox`; SELECT still needs `INBOX`
//! (`nsImapServerResponseParser::mailbox`, the Gmail comment in
//! `nsImapIncomingServer.cpp`).
#![allow(clippy::unwrap_used)]

mod quirks_support;

use imap_next::imap_types::command::CommandBody;
use mrv_imap::build_folder_tree;
use mrv_testkit::fake_imap::extensions::{Gmail, Xlist};
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::FolderFlags;

use quirks_support::session;

/// The Gmail profile with its INBOX shown as `Posteingang`.
fn german_gmail() -> FakeImap {
    let mut options = FakeImap::profile(Profile::Gmail);
    options
        .extensions
        .retain(|e| !e.capabilities().contains(&"XLIST".to_owned()));
    options = options.extension(Xlist {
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

#[tokio::test]
async fn a_localized_gmail_inbox_keeps_its_select_name_and_roles() {
    let options = german_gmail();
    let _ = Gmail;
    let (_server, mut conn, plan) = session(options).await;
    let mailboxes = conn.list_mailboxes(&plan).await.unwrap();
    let inbox = mailboxes.iter().find(|m| m.raw_name == "INBOX").unwrap();
    assert!(inbox.has("\\Inbox"));
    let folders = build_folder_tree(mailboxes, &plan.namespaces);
    let role = |path: &str| {
        folders
            .iter()
            .find(|f| f.remote_path == path)
            .unwrap()
            .flags
    };
    assert!(role("INBOX").contains(FolderFlags::INBOX));
    assert!(role("[Gmail]/All Mail").contains(FolderFlags::ALL_MAIL | FolderFlags::ARCHIVE));
    assert!(role("[Gmail]/Spam").contains(FolderFlags::JUNK));
    assert!(role("[Gmail]").contains(FolderFlags::IMAP_NOSELECT));
    conn.execute_ok(CommandBody::select("INBOX").unwrap())
        .await
        .unwrap();
    assert_eq!(conn.selected(), Some("INBOX"));
}
