//! A core over a fresh data folder, with messages imported into an Inbox.

use mrv_core::Core;
use mrv_mailbox::{
    FolderSpec, IngestBatch, LocationInput, NoEvents, PrepareContext, RawMessage, prepare_all,
};
use mrv_testkit::TempDataDir;
use mrv_types::FolderFlags;

/// Thunderbird's `mailnews/test/data/` messages.
pub const TB_DATA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../mrv-testkit/fixtures/tb-data"
);

/// The `tb-data` message called `name`.
#[allow(dead_code, reason = "not every test file reads tb-data")]
pub fn tb_message(name: &str) -> RawMessage {
    RawMessage::from(std::fs::read(format!("{TB_DATA}/{name}")).unwrap())
}

/// A core with `messages` imported, IDs from 1.
pub async fn core_with(messages: Vec<RawMessage>) -> (TempDataDir, Core) {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    let mailbox = core.mailbox();
    let account = mailbox.ensure_local_account().await.unwrap();
    let spec = FolderSpec {
        parent: None,
        name: "Inbox".into(),
        flags: FolderFlags::INBOX,
        sort_order: Some(0),
    };
    let inbox = mailbox.ensure_folder(account, spec).await.unwrap();
    let mut batch = IngestBatch::new(account);
    for prepared in prepare_all(&messages, mailbox.blobs(), &PrepareContext::default()) {
        batch.push(prepared.unwrap(), LocationInput::local(inbox));
    }
    batch.commit(mailbox.writer(), &NoEvents).await.unwrap();
    (dir, core)
}
