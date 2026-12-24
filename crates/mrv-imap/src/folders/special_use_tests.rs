use mrv_testkit::fake_imap::FakeImap;
use mrv_testkit::fake_imap::extensions::{ListExtended, SpecialUse};
use mrv_types::{FolderFlags, RemoteFolder};

use crate::folders::discovery_tests::discovered;

fn flags_of(folders: &[RemoteFolder], path: &str) -> FolderFlags {
    folders
        .iter()
        .find(|f| f.remote_path == path)
        .unwrap_or_else(|| panic!("no {path}"))
        .flags
}

// Ported from test_folderNamesImap.js: each folder gets its role from its
// attribute and keeps its server name.
#[tokio::test]
async fn special_use_attributes_give_each_folder_its_role() {
    let options = FakeImap::default()
        .extension(ListExtended::default())
        .extension(SpecialUse);
    {
        let mut account = options.daemon.lock().unwrap();
        let roles = [
            ("Trash", "\\Trash"),
            ("Sent", "\\Sent"),
            ("Drafts", "\\Drafts"),
            ("Spam", "\\Junk"),
            ("Archives", "\\Archive"),
            ("All Mail", "\\All"),
        ];
        for (name, attribute) in roles {
            let mailbox = account.create_mailbox(name).unwrap();
            mailbox.add_attribute(attribute);
            mailbox.subscribed = true;
        }
    }
    let folders = discovered(options).await;
    let expected = [
        ("INBOX", FolderFlags::INBOX),
        ("Trash", FolderFlags::TRASH),
        ("Sent", FolderFlags::SENT_MAIL),
        ("Drafts", FolderFlags::DRAFTS),
        ("Spam", FolderFlags::JUNK),
        ("Archives", FolderFlags::ARCHIVE),
        ("All Mail", FolderFlags::ARCHIVE | FolderFlags::ALL_MAIL),
    ];
    for (path, role) in expected {
        let flags = flags_of(&folders, path);
        assert_eq!(
            flags & FolderFlags::SPECIAL_USE.union(FolderFlags::ALL_MAIL),
            role,
            "{path}"
        );
        assert!(
            flags.contains(FolderFlags::MAIL | FolderFlags::IMAP_BOX | FolderFlags::IMAP_PERSONAL)
        );
    }
}
