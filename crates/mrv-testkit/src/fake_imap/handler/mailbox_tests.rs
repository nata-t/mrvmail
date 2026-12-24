use crate::fake_imap::model::{FakeMailbox, FakeMessage};
use crate::fake_imap::{FakeImap, SharedDaemon};
use crate::fake_server::test_client::TestClient;

/// A logged-in client on a server whose account has `Work`, `Work/Old` and
/// two INBOX messages, one of them read.
async fn logged_in() -> (crate::FakeServer, TestClient, SharedDaemon) {
    let options = FakeImap::default();
    let daemon = options.daemon.clone();
    {
        let mut account = daemon.lock().unwrap();
        account.create_mailbox("Work").unwrap();
        account.create_mailbox("Work/Old").unwrap();
        let inbox = account.mailbox_mut("INBOX").unwrap();
        inbox.add_message(FakeMessage::new("Subject: a\r\n\r\n").with_flags(&["\\Seen"]));
        inbox.add_message(FakeMessage::new("Subject: b\r\n\r\n"));
    }
    let server = options.start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    client.line().await;
    client.ask("0 LOGIN user password", "0 ").await;
    (server, client, daemon)
}

#[tokio::test]
async fn select_reports_the_mailbox_state() {
    let (_server, mut client, daemon) = logged_in().await;
    let uid_validity = daemon
        .lock()
        .unwrap()
        .mailbox("INBOX")
        .unwrap()
        .uid_validity;
    assert_eq!(
        client.ask("1 SELECT inbox", "1 ").await,
        [
            "* FLAGS (\\Seen \\Answered \\Flagged \\Deleted \\Draft)",
            "* 2 EXISTS",
            "* 0 RECENT",
            "* OK [UNSEEN 2]",
            "* OK [PERMANENTFLAGS (\\Seen \\Answered \\Flagged \\Deleted \\Draft \\*)]",
            "* OK [UIDNEXT 3]",
            &format!("* OK [UIDVALIDITY {uid_validity}]"),
            "1 OK [READ-WRITE] SELECT completed",
        ]
    );
    let examine = client.ask("2 EXAMINE Work", "2 ").await;
    assert_eq!(
        examine.last().unwrap(),
        "2 OK [READ-ONLY] EXAMINE completed"
    );
}

#[tokio::test]
async fn a_failed_select_leaves_nothing_selected() {
    let (_server, mut client, _daemon) = logged_in().await;
    client.ask("1 SELECT INBOX", "1 ").await;
    assert_eq!(
        client.ask("2 SELECT Nope", "2 ").await,
        ["2 NO no such mailbox"]
    );
    let reply = client.ask("3 CHECK", "3 ").await;
    assert_eq!(reply, ["3 BAD illegal command for current state 1"]);
}

#[tokio::test]
async fn create_rename_and_delete_change_the_account() {
    let (_server, mut client, daemon) = logged_in().await;
    assert_eq!(
        client.ask("1 CREATE \"Entw&APw-rfe\"", "1 ").await,
        ["1 OK CREATE completed"]
    );
    assert!(daemon.lock().unwrap().mailbox("Entwürfe").is_some());
    let missing = client.ask("2 CREATE Projects/2027", "2 ").await;
    assert_eq!(missing, ["2 NO Parent mailbox doesn't exist"]);
    assert_eq!(
        client.ask("3 RENAME Work Jobs", "3 ").await,
        ["3 OK RENAME completed"]
    );
    assert!(daemon.lock().unwrap().mailbox("Jobs/Old").is_some());
    assert_eq!(
        client.ask("4 DELETE Jobs/Old", "4 ").await,
        ["4 OK DELETE completed"]
    );
    assert_eq!(
        client.ask("5 DELETE INBOX", "5 ").await,
        ["5 NO INBOX can't be deleted"]
    );
}

#[tokio::test]
async fn list_matches_wildcards_and_encodes_names() {
    let (_server, mut client, daemon) = logged_in().await;
    daemon.lock().unwrap().create_mailbox("Entwürfe").unwrap();
    assert_eq!(
        client.ask("1 LIST \"\" \"\"", "1 ").await,
        ["* LIST (\\Noselect) \"/\" \"\"", "1 OK LIST completed"]
    );
    assert_eq!(
        client.ask("2 LIST \"\" %", "2 ").await,
        [
            "* LIST () \"/\" \"Entw&APw-rfe\"",
            "* LIST () \"/\" \"INBOX\"",
            "* LIST () \"/\" \"Work\"",
            "2 OK LIST completed",
        ]
    );
    let children = client.ask("3 LIST Work/ *", "3 ").await;
    assert_eq!(
        children,
        ["* LIST () \"/\" \"Work/Old\"", "3 OK LIST completed"]
    );
    assert_eq!(client.ask("4 LIST \"\" *", "4 ").await.len(), 5);
}

#[tokio::test]
async fn lsub_lists_subscribed_names_even_without_a_mailbox() {
    let (_server, mut client, daemon) = logged_in().await;
    let mut ghost = FakeMailbox::new("Gone", 9);
    ghost.add_attribute("\\NonExistent");
    ghost.subscribed = true;
    daemon.lock().unwrap().insert(ghost);
    assert_eq!(
        client.ask("1 SUBSCRIBE Work", "1 ").await,
        ["1 OK SUBSCRIBE completed"]
    );
    assert_eq!(
        client.ask("2 SUBSCRIBE Nope", "2 ").await,
        ["2 NO error in subscribing"]
    );
    assert_eq!(
        client.ask("3 LSUB \"\" *", "3 ").await,
        [
            "* LSUB () \"/\" \"Gone\"",
            "* LSUB () \"/\" \"Work\"",
            "3 OK LSUB completed"
        ]
    );
    client.ask("4 UNSUBSCRIBE Work", "4 ").await;
    assert_eq!(
        client.ask("5 LIST \"\" Gone", "5 ").await,
        ["5 OK LIST completed"]
    );
}

#[tokio::test]
async fn status_counts_messages_but_not_on_noselect() {
    let (_server, mut client, daemon) = logged_in().await;
    assert_eq!(
        client
            .ask("1 STATUS INBOX (MESSAGES UNSEEN UIDNEXT)", "1 ")
            .await,
        [
            "* STATUS \"INBOX\" (MESSAGES 2 UNSEEN 1 UIDNEXT 3)",
            "1 OK STATUS completed"
        ]
    );
    daemon.lock().unwrap().delete_mailbox("Work").unwrap();
    let noselect = client.ask("2 STATUS Work (MESSAGES)", "2 ").await;
    assert_eq!(noselect, ["2 NO STATUS not allowed on Noselect folder"]);
}
