use super::*;

fn message(subject: &str) -> FakeMessage {
    FakeMessage::new(format!("Subject: {subject}\r\n\r\nbody\r\n"))
}

fn names(daemon: &FakeDaemon) -> Vec<&str> {
    daemon.mailboxes.keys().map(String::as_str).collect()
}

#[test]
fn a_new_daemon_has_only_inbox_in_a_personal_namespace() {
    let daemon = FakeDaemon::default();
    assert_eq!(names(&daemon), ["INBOX"]);
    assert_eq!(
        daemon.namespaces,
        [FakeNamespace::new("", '/', NamespaceKind::Personal)]
    );
}

#[test]
fn inbox_is_case_insensitive_also_as_a_path_prefix() {
    let daemon = FakeDaemon::new('.');
    assert_eq!(daemon.canonical("inbox"), "INBOX");
    assert_eq!(daemon.canonical("Inbox.Sub"), "INBOX.Sub");
    assert_eq!(daemon.canonical("Inboxes"), "Inboxes");
    assert!(daemon.mailbox("iNbOx").is_some());
}

#[test]
fn create_needs_the_parent_and_strips_a_trailing_delimiter() {
    let mut daemon = FakeDaemon::default();
    assert_eq!(
        daemon.create_mailbox("Projects/2027").unwrap_err(),
        ModelError::ParentMissing
    );
    daemon.create_mailbox("Projects/").unwrap();
    daemon.create_mailbox("Projects/2027").unwrap();
    daemon.create_mailbox("Entwürfe").unwrap();
    assert_eq!(
        names(&daemon),
        ["Entwürfe", "INBOX", "Projects", "Projects/2027"]
    );
    assert_eq!(
        daemon.create_mailbox("Projects").unwrap_err(),
        ModelError::AlreadyExists
    );
    assert_eq!(
        daemon.create_mailbox("inbox").unwrap_err(),
        ModelError::AlreadyExists
    );
}

#[test]
fn each_mailbox_gets_its_own_uid_validity() {
    let mut daemon = FakeDaemon::default();
    let first = daemon.create_mailbox("A").unwrap().uid_validity;
    let second = daemon.create_mailbox("B").unwrap().uid_validity;
    assert_ne!(first, second);
    assert_ne!(daemon.mailbox("INBOX").unwrap().uid_validity, first);
}

#[test]
fn create_refuses_children_under_noinferiors() {
    let mut daemon = FakeDaemon::default();
    daemon
        .create_mailbox("Leaf")
        .unwrap()
        .add_attribute("\\Noinferiors");
    assert_eq!(
        daemon.create_mailbox("Leaf/Child").unwrap_err(),
        ModelError::NoInferiors
    );
}

#[test]
fn a_nonexistent_name_is_hidden_and_keeps_its_subscription_when_created() {
    let mut daemon = FakeDaemon::default();
    let mut ghost = FakeMailbox::new("Gone", 99);
    ghost.add_attribute("\\NonExistent");
    ghost.subscribed = true;
    daemon.insert(ghost);
    assert!(daemon.mailbox("Gone").is_none());
    let created = daemon.create_mailbox("Gone").unwrap();
    assert!(created.subscribed);
    assert!(created.is_selectable());
}

#[test]
fn delete_removes_a_leaf_and_empties_a_parent_into_noselect() {
    let mut daemon = FakeDaemon::default();
    daemon
        .create_mailbox("Work")
        .unwrap()
        .add_message(message("one"));
    daemon.create_mailbox("Work/Old").unwrap();
    daemon.delete_mailbox("Work").unwrap();
    let work = daemon.mailbox("Work").unwrap();
    assert_eq!(work.messages, []);
    assert!(!work.is_selectable());
    assert_eq!(
        daemon.delete_mailbox("Work").unwrap_err(),
        ModelError::HasChildren
    );
    daemon.delete_mailbox("Work/Old").unwrap();
    assert!(daemon.mailbox("Work/Old").is_none());
    assert_eq!(
        daemon.delete_mailbox("INBOX").unwrap_err(),
        ModelError::InboxNotDeletable
    );
    assert_eq!(
        daemon.delete_mailbox("Nope").unwrap_err(),
        ModelError::NoSuchMailbox
    );
}

#[test]
fn rename_moves_children_and_changes_uid_validity() {
    let mut daemon = FakeDaemon::default();
    let before = daemon.create_mailbox("Work").unwrap().uid_validity;
    daemon.create_mailbox("Work/Old").unwrap();
    daemon.create_mailbox("Archive").unwrap();
    daemon.rename_mailbox("Work", "Archive/Work").unwrap();
    assert_eq!(
        names(&daemon),
        ["Archive", "Archive/Work", "Archive/Work/Old", "INBOX"]
    );
    assert_ne!(daemon.mailbox("Archive/Work").unwrap().uid_validity, before);
    assert_eq!(
        daemon.rename_mailbox("Archive", "INBOX").unwrap_err(),
        ModelError::AlreadyExists
    );
    assert_eq!(
        daemon.rename_mailbox("Nope", "X").unwrap_err(),
        ModelError::NoSuchMailbox
    );
    assert_eq!(
        daemon.rename_mailbox("Archive", "No/Parent").unwrap_err(),
        ModelError::ParentMissing
    );
}

#[test]
fn renaming_inbox_moves_its_messages_and_leaves_it_empty() {
    let mut daemon = FakeDaemon::default();
    let inbox = daemon.mailbox_mut("INBOX").unwrap();
    inbox.add_message(message("one"));
    inbox.add_message(message("two"));
    daemon.rename_mailbox("INBOX", "Old Inbox").unwrap();
    assert_eq!(daemon.mailbox("INBOX").unwrap().messages, []);
    let old = daemon.mailbox("Old Inbox").unwrap();
    assert_eq!(old.messages.len(), 2);
    assert_eq!(old.uid_next, 3);
}

#[test]
fn messages_get_rising_uids_and_modseqs() {
    let mut mailbox = FakeMailbox::new("INBOX", 1);
    assert_eq!(mailbox.add_message(message("one")), 1);
    assert_eq!(mailbox.add_message(message("two")), 2);
    assert_eq!(mailbox.uid_next, 3);
    assert!(mailbox.messages[0].modseq < mailbox.messages[1].modseq);
    assert_eq!(mailbox.highest_modseq, mailbox.messages[1].modseq);
}

#[test]
fn expunge_reports_sequence_numbers_as_each_message_goes() {
    let mut mailbox = FakeMailbox::new("INBOX", 1);
    for n in 1..=4 {
        mailbox.add_message(message(&n.to_string()));
    }
    mailbox.messages[1].set_flag("\\Deleted");
    mailbox.messages[2].set_flag("\\deleted");
    let modseq = mailbox.highest_modseq;
    // RFC 3501 §7.4.1: deleting messages 2 and 3 of 4 reports 2, then 2 again.
    assert_eq!(mailbox.expunge(), [2, 2]);
    assert_eq!(
        mailbox.messages.iter().map(|m| m.uid).collect::<Vec<_>>(),
        [1, 4]
    );
    assert!(mailbox.highest_modseq > modseq);
    assert_eq!(mailbox.seq_of_uid(4), Some(2));
    assert_eq!(mailbox.expunge(), Vec::<u32>::new());
}

#[test]
fn unseen_counts_and_flags_ignore_case() {
    let mut mailbox = FakeMailbox::new("INBOX", 1);
    mailbox.add_message(message("read").with_flags(&["\\Seen"]));
    mailbox.add_message(message("new"));
    assert_eq!(mailbox.unseen_count(), 1);
    assert_eq!(mailbox.first_unseen(), Some(2));
    let read = &mut mailbox.messages[0];
    assert!(read.has_flag("\\SEEN"));
    assert!(!read.set_flag("\\seen"));
    assert!(read.clear_flag("\\Seen"));
    assert_eq!(mailbox.first_unseen(), Some(1));
}
