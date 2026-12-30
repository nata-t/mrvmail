//! B10 (10.6.5): new mail is visible at most 3 s after it reaches the
//! server. An account supervisor idles in alice's INBOX on the local Dovecot
//! (`just dovecot-up`) with the Inbox open as a live view; a second
//! connection APPENDs a message, and the time until the view is rebuilt
//! with it (`MessagesChanged`) is taken, [`LATENCY_RUNS`] times.
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context;
use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::core::Literal;
use imap_next::imap_types::extensions::binary::LiteralOrLiteral8;
use imap_next::imap_types::mailbox::Mailbox;
use mrv_imap::{Connector, ImapConnection};
use mrv_mailbox::MailboxService;
use mrv_sync::{AccountSupervisor, MailBackend, SupervisorConfig, SupervisorDeps, SyncEvents};
use mrv_types::{ConnectionState, ViewHandle, ViewOptions, ViewSpec};
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, watch};

use super::latency_sink::{SupervisorSink, ViewsHeard};
use crate::SyncRig;
use crate::folder_refresh::dovecot_connector;

/// How many messages are appended and timed.
pub const LATENCY_RUNS: usize = 20;
/// B10's budget, at the 95th percentile.
pub const LATENCY_BUDGET_MS: f64 = 3_000.0;
/// The longest one run may take before the bench gives up.
const RUN_LIMIT: Duration = Duration::from_secs(15);
/// The first sync of INBOX (B8 corpus: 50k headers in about 11 s).
const FIRST_SYNC_LIMIT: Duration = Duration::from_secs(180);
/// No view change for this long: the first sync is in and IDLE has begun.
const QUIET: Duration = Duration::from_secs(4);

/// B10's timings over every run, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LatencyTiming {
    pub runs: usize,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub max_ms: f64,
}

/// The `p`th percentile (nearest rank) of sorted `values`.
#[must_use]
pub fn percentile(sorted: &[f64], p: usize) -> f64 {
    let rank = (p * sorted.len())
        .div_ceil(100)
        .clamp(1, sorted.len().max(1));
    sorted.get(rank - 1).copied().unwrap_or(0.0)
}

/// The Inbox open as a live view while a supervisor keeps it current.
struct Listening {
    rig: SyncRig,
    mailbox: MailboxService,
    view: ViewHandle,
    heard: mpsc::UnboundedReceiver<(Instant, Vec<ViewHandle>)>,
    connection: watch::Receiver<Option<ConnectionState>>,
    _supervisor: mrv_sync::SupervisorHandle,
}

async fn listen() -> anyhow::Result<Listening> {
    let connector = dovecot_connector().await?;
    let facts = connector.facts.clone();
    let rig = SyncRig::new(connector, facts).await?;
    let (sender, heard) = mpsc::unbounded_channel();
    let mailbox = MailboxService::new(Arc::clone(&rig.store), Arc::new(ViewsHeard(sender)));
    let spec = ViewSpec::Folders(vec![rig.folder.id]);
    let view = mailbox
        .views()
        .open_view(spec, ViewOptions::default())
        .await?;
    let (state, connection) = watch::channel(None);
    let sink = SupervisorSink {
        mailbox: mailbox.clone(),
        connection: state,
    };
    let deps = SupervisorDeps {
        account: rig.folder.account,
        backend: Arc::clone(&rig.backend) as Arc<dyn MailBackend>,
        store: Arc::clone(&rig.store),
        events: Arc::new(sink) as Arc<dyn SyncEvents>,
        token_manager: None,
        connectivity: None,
    };
    let supervisor = AccountSupervisor::spawn(deps, SupervisorConfig::default());
    Ok(Listening {
        rig,
        mailbox,
        view,
        heard,
        connection,
        _supervisor: supervisor,
    })
}

/// Waits for the first sync to end in IDLE on INBOX.
async fn until_idle(
    connection: &mut watch::Receiver<Option<ConnectionState>>,
) -> anyhow::Result<()> {
    let idle = connection.wait_for(|state| *state == Some(ConnectionState::Idle));
    tokio::time::timeout(FIRST_SYNC_LIMIT, idle)
        .await
        .context("the supervisor never reached IDLE")?
        .context("the supervisor stopped")?;
    Ok(())
}

/// The supervisor reports `Idle` as its IDLE loop starts, before the first
/// sync has filled the view and the 2 s settle has passed: wait until the
/// view has been quiet for [`QUIET`].
async fn until_quiet(
    heard: &mut mpsc::UnboundedReceiver<(Instant, Vec<ViewHandle>)>,
) -> anyhow::Result<()> {
    let settle = async { while tokio::time::timeout(QUIET, heard.recv()).await.is_ok() {} };
    tokio::time::timeout(FIRST_SYNC_LIMIT, settle)
        .await
        .context("the first sync never finished")
}

async fn append(connection: &mut ImapConnection, run: usize) -> anyhow::Result<()> {
    let date = jiff::Timestamp::now().strftime("%a, %d %b %Y %H:%M:%S +0000");
    let text = format!(
        "From: bench@mrv.test\r\nTo: alice@mrv.test\r\nSubject: B10 run {run}\r\n\
         Date: {date}\r\nMessage-ID: <b10-{run}-{}@mrv.test>\r\n\r\nNew mail.\r\n",
        jiff::Timestamp::now().as_millisecond()
    );
    let message = Literal::try_from(text.into_bytes())?;
    let body = CommandBody::Append {
        mailbox: Mailbox::Inbox,
        flags: vec![],
        date: None,
        message: LiteralOrLiteral8::Literal(message),
    };
    connection.execute_ok(body).await?;
    Ok(())
}

// ANCHOR: time_one_arrival
/// APPENDs one message and returns the milliseconds until the open view
/// was rebuilt holding it.
async fn time_one(
    listening: &mut Listening,
    appender: &mut ImapConnection,
    run: usize,
) -> anyhow::Result<f64> {
    let Listening {
        mailbox,
        view,
        heard,
        ..
    } = listening;
    while heard.try_recv().is_ok() {}
    let before = mailbox.views().view_count(*view).await?;
    append(appender, run).await?;
    let sent_at = Instant::now();
    let wait = async {
        while let Some((at, handles)) = heard.recv().await {
            if handles.contains(view) && mailbox.views().view_count(*view).await? > before {
                return Ok(at.duration_since(sent_at).as_secs_f64() * 1000.0);
            }
        }
        anyhow::bail!("the mailbox stopped reporting")
    };
    tokio::time::timeout(RUN_LIMIT, wait)
        .await
        .context("the new message never showed")?
}
// ANCHOR_END: time_one_arrival

// ANCHOR: new_mail_latency
/// B10 on the local Dovecot: [`LATENCY_RUNS`] appends, each timed from the
/// server's OK to the rebuilt view.
///
/// # Errors
///
/// If Dovecot isn't reachable, the supervisor never idles, or a message
/// doesn't show within 15 s.
pub async fn new_mail_latency() -> anyhow::Result<LatencyTiming> {
    let mut listening = listen().await?;
    until_idle(&mut listening.connection).await?;
    until_quiet(&mut listening.heard).await?;
    let mut appender = dovecot_connector().await?.open().await?;
    let mut times = Vec::with_capacity(LATENCY_RUNS);
    for run in 1..=LATENCY_RUNS {
        times.push(time_one(&mut listening, &mut appender, run).await?);
        // Let the supervisor settle back into IDLE before the next one.
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    drop(listening.rig);
    times.sort_by(f64::total_cmp);
    Ok(LatencyTiming {
        runs: times.len(),
        p50_ms: percentile(&times, 50),
        p95_ms: percentile(&times, 95),
        max_ms: times.last().copied().unwrap_or(0.0),
    })
}
// ANCHOR_END: new_mail_latency

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_take_the_nearest_rank() {
        let twenty: Vec<f64> = (1..=20).map(f64::from).collect();
        assert_eq!(percentile(&twenty, 50), 10.0);
        assert_eq!(percentile(&twenty, 95), 19.0);
        assert_eq!(percentile(&[], 95), 0.0);
    }
}
