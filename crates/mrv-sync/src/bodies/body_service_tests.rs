//! Bodies on demand against the fake server: whole, partial with the
//! attachment list, already stored, and without a server.
use std::sync::Arc;

use mrv_store::{BodyState, SettingScope, attachments_of, set_setting};
use mrv_testkit::fake_imap::model::FakeMessage;
use mrv_testkit::fake_imap::{FakeImap, Profile};
use mrv_types::{AccountId, MessageId};

use super::*;
use crate::folder_sync::sync_rig::Rig;
use crate::{BackendSource, MailBackend, NoSyncEvents, SyncError, SyncEvents};

const SMALL: &str = "From: a@example.org\r\nSubject: Small\r\nMessage-ID: <s@example.org>\r\n\r\nShort body here.\r\n";

fn large() -> String {
    let mut raw = String::from(
        "From: b@example.org\r\nSubject: Large\r\nMessage-ID: <l@example.org>\r\n\
         Content-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nSee the big file.\r\n\
         --b\r\nContent-Type: application/octet-stream; name=\"big.bin\"\r\n\
         Content-Disposition: attachment; filename=\"big.bin\"\r\nContent-Transfer-Encoding: base64\r\n\r\n",
    );
    for _ in 0..200 {
        raw.push_str("QUJDREVGR0hJSktMTU5PUFFSU1RVVldYWVphYmNkZWZnaGlqa2xtbm9wcXJzdHV2d3h5ejAxMjM0NTY3ODk=\r\n");
    }
    raw.push_str("--b--\r\n");
    raw
}

struct OneBackend(Arc<dyn MailBackend>);

impl BackendSource for OneBackend {
    fn backend(&self, _account: AccountId) -> Option<Arc<dyn MailBackend>> {
        Some(Arc::clone(&self.0))
    }
}

struct NoServer;

impl BackendSource for NoServer {
    fn backend(&self, _account: AccountId) -> Option<Arc<dyn MailBackend>> {
        None
    }
}

/// A synced folder with a small and a large message, and a 1 KiB limit.
async fn rig() -> Rig {
    let options = FakeImap::profile(Profile::ModernDovecot);
    {
        let mut daemon = options.daemon.lock().unwrap();
        let inbox = daemon.mailbox_mut("INBOX").unwrap();
        inbox.add_message(FakeMessage::new(SMALL));
        inbox.add_message(FakeMessage::new(large()));
    }
    let rig = Rig::synced(options, 0).await;
    let account = rig.folder.account;
    rig.store
        .writer()
        .write(move |tx| set_setting(tx, &SettingScope::Account(account), FULL_FETCH_MAX_KB, "1"))
        .await
        .unwrap();
    rig
}

async fn message_id(rig: &Rig, uid: u32) -> MessageId {
    let folder = rig.folder.id;
    rig.store
        .readers()
        .read(move |c| {
            Ok(MessageId(c.query_row(
                "SELECT message_id FROM message_locations WHERE folder_id = ?1 AND remote_uid = ?2",
                [folder.0, i64::from(uid)],
                |r| r.get(0),
            )?))
        })
        .await
        .unwrap()
}

/// `(body_state, blob_hash, snippet, has_attachments)`.
async fn stored(rig: &Rig, id: MessageId) -> (i64, Option<String>, Option<String>, bool) {
    rig.store
        .readers()
        .read(move |c| {
            Ok(c.query_row(
                "SELECT body_state, blob_hash, snippet, has_attachments FROM messages WHERE id = ?1",
                [id.0],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )?)
        })
        .await
        .unwrap()
}

fn service(rig: &Rig, backends: Arc<dyn BackendSource>) -> BodyService {
    let events: Arc<dyn SyncEvents> = Arc::new(NoSyncEvents);
    let parts = PartCache::new(rig.data_dir.path());
    BodyService::new(Arc::clone(&rig.store), backends, events, parts)
}

fn with_server(rig: &Rig) -> BodyService {
    let backend = Arc::clone(&rig.backend) as Arc<dyn MailBackend>;
    service(rig, Arc::new(OneBackend(backend)))
}

#[tokio::test]
async fn a_small_message_is_stored_whole_and_only_once() {
    let rig = rig().await;
    let id = message_id(&rig, 1).await;
    assert_eq!(stored(&rig, id).await.0, 1, "headers only after the sync");
    let bodies = with_server(&rig);
    let state = bodies
        .ensure_body(id, BodyPriority::Interactive)
        .await
        .unwrap();
    assert_eq!(state, BodyState::Full);
    let (body_state, hash, snippet, _) = stored(&rig, id).await;
    assert_eq!(body_state, 3);
    let raw = rig
        .store
        .blobs()
        .get(&hash.unwrap().parse().unwrap())
        .unwrap();
    assert_eq!(raw, SMALL.as_bytes());
    assert_eq!(snippet.as_deref(), Some("Short body here."));
    let again = bodies
        .ensure_body(id, BodyPriority::Background)
        .await
        .unwrap();
    assert_eq!(again, BodyState::Full);
    assert_eq!(bodies.interactive_in_flight(), 0);
}

#[tokio::test]
async fn a_large_message_is_stored_in_part_with_its_attachment_list() {
    let rig = rig().await;
    let id = message_id(&rig, 2).await;
    let bodies = with_server(&rig);
    let state = bodies
        .ensure_body(id, BodyPriority::Background)
        .await
        .unwrap();
    assert_eq!(state, BodyState::Partial);
    let (body_state, hash, snippet, has_attachments) = stored(&rig, id).await;
    assert_eq!(body_state, 2);
    let raw = rig
        .store
        .blobs()
        .get(&hash.unwrap().parse().unwrap())
        .unwrap();
    assert_eq!(raw.len(), 1_024, "the first KiB");
    assert_eq!(snippet.as_deref(), Some("See the big file."));
    assert!(has_attachments);
    let attachments = rig
        .store
        .readers()
        .read(move |c| attachments_of(c, id))
        .await
        .unwrap();
    assert_eq!(attachments.len(), 1);
    assert_eq!(attachments[0].fields.filename.as_deref(), Some("big.bin"));
    assert_eq!(attachments[0].fields.part_id, "2");
}

#[tokio::test]
async fn without_a_server_nothing_is_written() {
    let rig = rig().await;
    let id = message_id(&rig, 1).await;
    let bodies = service(&rig, Arc::new(NoServer));
    let error = bodies
        .ensure_body(id, BodyPriority::Interactive)
        .await
        .unwrap_err();
    assert!(matches!(error, SyncError::NoBackend(_)));
    assert_eq!(stored(&rig, id).await.0, 1);
    let missing = bodies
        .ensure_body(MessageId(999), BodyPriority::Interactive)
        .await
        .unwrap_err();
    assert!(matches!(missing, SyncError::UnknownMessage(_)));
}

// 9.7.4: a part of a partial message comes from the server once, then from
// the cache, even with no server at all.
#[tokio::test]
async fn parts_of_a_partial_message_are_fetched_once_and_cached() {
    let rig = rig().await;
    let id = message_id(&rig, 2).await;
    let bodies = with_server(&rig);
    bodies
        .ensure_body(id, BodyPriority::Background)
        .await
        .unwrap();
    let bytes = bodies.fetch_part(id, "2").await.unwrap();
    assert!(bytes.starts_with(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"));
    assert_eq!(bytes.len(), 200 * 62);
    let offline = service(&rig, Arc::new(NoServer));
    assert_eq!(offline.fetch_part(id, "2").await.unwrap(), bytes);
    assert!(matches!(
        offline.fetch_part(id, "3").await.unwrap_err(),
        SyncError::NoBackend(_)
    ));
    let cached = rig
        .data_dir
        .path()
        .join("attachments-cache")
        .join(id.0.to_string())
        .join(".parts")
        .join("2");
    assert!(cached.exists());
}
