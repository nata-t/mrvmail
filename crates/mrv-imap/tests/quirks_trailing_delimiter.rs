//! A server that lists names with the delimiter on the end
//! (`nsImapIncomingServer::PossibleImapMailbox` strips it): the folder tree
//! must show `Projects`, not `Projects/`, and select it by its real name.
#![allow(clippy::unwrap_used)]

mod quirks_support;

use imap_next::imap_types::command::CommandBody;
use mrv_imap::build_folder_tree;
use mrv_testkit::fake_imap::{FakeImap, Fault};

use quirks_support::session;

#[tokio::test]
async fn trailing_delimiters_are_dropped_from_names_and_paths() {
    let options = FakeImap::default();
    {
        let mut daemon = options.daemon.lock().unwrap();
        daemon.create_mailbox("Projects").unwrap();
        daemon.create_mailbox("Projects/2027").unwrap();
    }
    let faults = options.faults.clone();
    let (_server, mut conn, plan) = session(options).await;
    faults.arm(Fault::TrailingDelimiter);
    let mailboxes = conn.list_mailboxes(&plan).await.unwrap();
    let names: Vec<&str> = mailboxes.iter().map(|m| m.raw_name.as_str()).collect();
    assert_eq!(names, ["INBOX", "Projects", "Projects/2027"]);
    let folders = build_folder_tree(mailboxes, &plan.namespaces);
    let projects = folders.iter().find(|f| f.name == "Projects").unwrap();
    assert_eq!(projects.remote_path, "Projects");
    let child = folders.iter().find(|f| f.name == "2027").unwrap();
    assert_eq!(child.parent_path.as_deref(), Some("Projects"));
    faults.clear();
    conn.execute_ok(CommandBody::select("Projects/2027").unwrap())
        .await
        .unwrap();
    assert_eq!(conn.selected(), Some("Projects/2027"));
}
