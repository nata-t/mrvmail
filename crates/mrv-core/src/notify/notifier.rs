//! The new-mail notifier (10.4.5): each `MessagesIngested` goes through the
//! rules, the newest notified dates are saved, bursts within 2 s join, and
//! each notice is emitted as `CoreEvent::NewMail` for the app to show.
use std::sync::Arc;

use mrv_store::{SettingScope, Store, StoreError, list_settings};
use mrv_types::MessageId;
use rusqlite::Connection;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;
use tokio::time::Instant;

use super::new_mail_load::{load_input, load_source, save_newest};
use super::{NoticeBursts, NoticeOptions, NoticeSource, build_notice, notifiable_messages};
use crate::{CoreEvent, EventBus};

/// Starts the notifier; it ends when the event bus closes.
#[must_use]
pub(crate) fn spawn_notifier(store: Arc<Store>, events: EventBus) -> JoinHandle<()> {
    tokio::spawn(run(store, events))
}

// ANCHOR: notifier_loop
async fn run(store: Arc<Store>, events: EventBus) {
    let mut heard = events.subscribe();
    let mut bursts = NoticeBursts::default();
    loop {
        let due = bursts.next_due();
        tokio::select! {
            event = heard.recv() => {
                if !on_event(&store, event, &mut bursts).await {
                    return;
                }
            }
            () = tokio::time::sleep_until(due.unwrap_or_else(Instant::now)), if due.is_some() => {
                for source in bursts.due(Instant::now()) {
                    emit(&store, &events, &source).await;
                }
            }
        }
    }
}
// ANCHOR_END: notifier_loop

/// Adds what an ingest makes worth announcing; `false` once the bus closed.
async fn on_event(
    store: &Arc<Store>,
    event: Result<CoreEvent, RecvError>,
    bursts: &mut NoticeBursts,
) -> bool {
    match event {
        Ok(CoreEvent::MessagesIngested { ids }) => match announce(store, ids).await {
            Ok(sources) => sources
                .into_iter()
                .for_each(|s| bursts.add(s, Instant::now())),
            Err(error) => tracing::warn!(%error, "couldn't decide what new mail to announce"),
        },
        Ok(_) | Err(RecvError::Lagged(_)) => {}
        Err(RecvError::Closed) => return false,
    }
    true
}

/// The rules over `ids`; the dates of what will be announced are saved.
async fn announce(
    store: &Arc<Store>,
    ids: Vec<MessageId>,
) -> Result<Vec<NoticeSource>, StoreError> {
    let batches = store
        .readers()
        .read(move |conn| Ok(notifiable_messages(&load_input(conn, &ids)?)))
        .await?;
    if batches.is_empty() {
        return Ok(Vec::new());
    }
    store
        .writer()
        .write(move |tx| {
            save_newest(tx, &batches)?;
            batches.iter().map(|batch| load_source(tx, batch)).collect()
        })
        .await
}

async fn emit(store: &Arc<Store>, events: &EventBus, source: &NoticeSource) {
    let options = store.readers().read(alert_options).await;
    let Ok(alert) = options else {
        return;
    };
    if alert.show {
        let mut notice = build_notice(source, &alert.text);
        notice.play_sound = alert.sound;
        events.emit(CoreEvent::NewMail { notice });
    }
}

/// `notifications.*` in scope `app` (`mail.biff.show_alert`,
/// `mail.biff.alert.*`, `mail.biff.play_sound`).
struct AlertOptions {
    show: bool,
    sound: bool,
    text: NoticeOptions,
}

fn alert_options(conn: &Connection) -> Result<AlertOptions, StoreError> {
    let stored = list_settings(conn, &SettingScope::App)?;
    let flag = |key: &str| {
        let value = stored.iter().find(|(k, _)| k == key).map(|(_, v)| v.trim());
        value != Some("false")
    };
    let length = stored
        .iter()
        .find(|(k, _)| k == "notifications.preview_length")
        .and_then(|(_, v)| v.trim().parse().ok())
        .unwrap_or(40);
    Ok(AlertOptions {
        show: flag("notifications.show_alert"),
        sound: flag("notifications.play_sound"),
        text: NoticeOptions {
            show_sender: flag("notifications.show_sender"),
            show_subject: flag("notifications.show_subject"),
            show_preview: flag("notifications.show_preview"),
            preview_length: length,
        },
    })
}
