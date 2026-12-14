//! Thunderbird's `db/messages.sql` in our schema, shared by `live_view.rs`.

use std::sync::Arc;

use mrv_mailbox::{MailboxEvents, MailboxService};
use mrv_store::{Store, ensure_tag, tag_message};
use mrv_types::{FolderId, MessageId};

pub const A: FolderId = FolderId(1);
pub const B: FolderId = FolderId(2);
pub const C: FolderId = FolderId(3);

/// (id, folder, date in Unix seconds, sender, subject, flags, tags).
const MESSAGES: [(i64, i64, i64, &str, &str, u32, &str); 10] = [
    (
        1,
        1,
        1_548_979_200,
        "Tara White",
        "Fundamental empowering pricing structure",
        0,
        "",
    ),
    (
        2,
        1,
        1_568_419_200,
        "Lydia Rau",
        "Networked even-keeled forecast",
        0,
        "$label1",
    ),
    (
        3,
        1,
        1_572_652_800,
        "Frederick Rolfson",
        "Streamlined bandwidth-monitored help-desk",
        5,
        "$label1 $label2",
    ),
    (
        4,
        1,
        1_572_784_496,
        "Eliseo Bauch",
        "Proactive intermediate collaboration",
        4,
        "",
    ),
    (
        5,
        3,
        1_681_084_800,
        "Hope Bosco",
        "Universal 5th generation conglomeration",
        1,
        "",
    ),
    (
        6,
        3,
        1_683_936_000,
        "Kip Mann",
        "Self-enabling clear-thinking archive",
        1,
        "",
    ),
    (
        7,
        3,
        1_687_737_600,
        "Abe Koepp",
        "Enterprise-wide mission-critical middleware",
        0,
        "",
    ),
    (
        8,
        3,
        1_691_301_720,
        "Edgár Stokes",
        "Balanced static project déjà vu",
        0,
        "$label1",
    ),
    (
        9,
        3,
        1_691_971_200,
        "Neal Jast",
        "Virtual solution-oriented knowledge user",
        0,
        "",
    ),
    (
        10,
        3,
        1_694_649_600,
        "Christian Murray",
        "Distributed mobile access",
        5,
        "",
    ),
];

pub async fn seeded(
    events: Arc<dyn MailboxEvents>,
) -> (tempfile::TempDir, MailboxService, Arc<Store>) {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("db.sqlite"), "test").unwrap());
    store
        .writer()
        .write(|tx| {
            tx.execute_batch(
                "INSERT INTO accounts (kind, display_name, created_at) VALUES ('local', 'L', 0);
                 INSERT INTO folders (account_id, name) VALUES (1, 'folderA'), (1, 'folderB'), (1, 'folderC');",
            )?;
            for (id, folder, date, sender, subject, flags, tags) in MESSAGES {
                insert(tx, (id, folder, date), (sender, subject), flags)?;
                for tag in tags.split_whitespace() {
                    tag_message(tx, MessageId(id), ensure_tag(tx, tag)?)?;
                }
            }
            Ok(())
        })
        .await
        .unwrap();
    let mailbox = MailboxService::new(Arc::clone(&store), events);
    (dir, mailbox, store)
}

fn insert(
    tx: &rusqlite::Connection,
    (id, folder, date): (i64, i64, i64),
    (sender, subject): (&str, &str),
    flags: u32,
) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO threads (id, account_id, last_date) VALUES (?1, 1, ?2)",
        (id, date),
    )?;
    tx.execute(
        "INSERT INTO messages (id, account_id, thread_id, date, received_at, sender, sender_name, subject, subject_key, flags)
         VALUES (?1, 1, ?1, ?2, 0, ?3, ?3, ?4, ?4, ?5)",
        (id, date, sender, subject, flags),
    )?;
    tx.execute(
        "INSERT INTO message_locations (message_id, folder_id) VALUES (?1, ?2)",
        (id, folder),
    )?;
    Ok(())
}

/// Adds a message dated now (id 11 onward) to `folder`.
pub async fn add_message(
    store: &Store,
    sender: &'static str,
    subject: &'static str,
    folder: FolderId,
) -> MessageId {
    store
        .writer()
        .write(move |tx| {
            let id: i64 = tx.query_row("SELECT max(id) + 1 FROM messages", [], |r| r.get(0))?;
            insert(tx, (id, folder.0, 1_900_000_000), (sender, subject), 0)?;
            Ok(MessageId(id))
        })
        .await
        .unwrap()
}

/// `flags & mask` of each message, in the given order.
pub async fn flags_of(store: &Store, order: Vec<i64>, mask: u32) -> Vec<u32> {
    store
        .readers()
        .read(move |c| {
            let mut out = Vec::new();
            for id in order {
                let flags: u32 =
                    c.query_row("SELECT flags FROM messages WHERE id = ?1", [id], |r| {
                        r.get(0)
                    })?;
                out.push(flags & mask);
            }
            Ok(out)
        })
        .await
        .unwrap()
}
