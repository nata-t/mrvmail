use std::collections::HashSet;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use mrv_accounts::{AccountService, ClientIds, KeyringStore, OAuthContext};
use mrv_jobs::JobRunner;
use mrv_mailbox::{AttachmentCache, MailboxService};
use mrv_net::HttpClient;
use mrv_store::Store;
use mrv_types::{CORE_VERSION, MessageId};
use tokio::sync::OnceCell;

use crate::account_setup::{AppAccountSetup, open_account_setup};
use crate::config::create_private_dir;
use crate::{CoreConfig, CoreError, CoreEvent, CoreInfo, EventBus, SettingsService, SyncService};

/// Bodies on demand, fetching through the supervisors' servers and caching
/// single parts next to opened attachments.
fn body_service(
    config: &CoreConfig,
    store: &Arc<Store>,
    sync: &Arc<SyncService>,
    events: &EventBus,
) -> Arc<mrv_sync::BodyService> {
    Arc::new(mrv_sync::BodyService::new(
        Arc::clone(store),
        Arc::clone(sync) as Arc<dyn mrv_sync::BackendSource>,
        Arc::new(events.clone()),
        mrv_sync::PartCache::new(&config.data_dir),
    ))
}

/// The database file inside the data folder.
pub const DATABASE_FILE: &str = "mrvmail.sqlite";

const EVENT_CAPACITY: usize = 256;

/// The running core: the one entry point for everything mail.
pub struct Core {
    config: CoreConfig,
    pub(crate) store: Arc<Store>,
    pub(crate) events: EventBus,
    settings: SettingsService,
    accounts: AccountService,
    pub(crate) account_setup: Arc<AppAccountSetup>,
    pub(crate) mailbox: MailboxService,
    /// Started on first use (see `jobs.rs`).
    pub(crate) jobs: OnceCell<JobRunner>,
    /// Whether this run already looked for messages needing a snippet.
    pub(crate) backfill_checked: AtomicBool,
    /// Messages whose remote content the user chose to "Show once": this
    /// run only, never saved (OPEN-QUESTIONS, 2026-12-14).
    pub(crate) shown_once: Mutex<HashSet<MessageId>>,
    /// Where opened attachments are written (`attachments-cache/`).
    pub(crate) attachment_cache: AttachmentCache,
    /// One supervisor per mail account (8.6.5); started by `start_sync`.
    sync: Arc<SyncService>,
    /// Bodies on demand (9.7), through the supervisors' servers.
    bodies: Arc<mrv_sync::BodyService>,
    /// Whether a person is using the app, as the UI reports it (9.8).
    pub(crate) activity: Arc<mrv_sync::UserActivity>,
}

/// The data folder, created private, and the database in it, migrated.
fn open_store(config: &CoreConfig) -> Result<Arc<Store>, CoreError> {
    create_private_dir(&config.data_dir)?;
    let path = config.data_dir.join(DATABASE_FILE);
    Ok(Arc::new(Store::open(&path, CORE_VERSION)?))
}

impl Core {
    // ANCHOR: core_open
    /// Creates the data folder if needed, opens and migrates the database,
    /// then announces [`CoreEvent::Started`].
    ///
    /// # Errors
    ///
    /// [`CoreError::DataDir`] if the folder can't be created, or
    /// [`CoreError::Store`] if the database can't be opened or migrated.
    pub fn open(config: CoreConfig) -> Result<Self, CoreError> {
        let store = open_store(&config)?;
        let events = EventBus::new(EVENT_CAPACITY);
        let settings = SettingsService::new(Arc::clone(&store), events.clone());
        let accounts = AccountService::new(
            Arc::clone(&store),
            Arc::new(KeyringStore::new()),
            Arc::new(events.clone()),
        )
        .with_oauth(oauth_context(&config)?);
        let account_setup = open_account_setup(accounts.clone(), &store)?;
        let mailbox = MailboxService::new(Arc::clone(&store), Arc::new(events.clone()));
        let attachment_cache = open_attachment_cache(&config);
        let sync = Arc::new(SyncService::new(
            Arc::clone(&store),
            accounts.clone(),
            events.clone(),
            mailbox.clone(),
        ));
        let bodies = body_service(&config, &store, &sync, &events);
        tracing::info!(data_dir = %config.data_dir.display(), "core started");
        events.emit(CoreEvent::Started);
        Ok(Self {
            config,
            store,
            events,
            settings,
            accounts,
            account_setup,
            mailbox,
            jobs: OnceCell::new(),
            backfill_checked: AtomicBool::new(false),
            shown_once: Mutex::new(HashSet::new()),
            attachment_cache,
            sync,
            bodies,
            activity: Arc::new(mrv_sync::UserActivity::default()),
        })
    }
    // ANCHOR_END: core_open

    /// Version, data folder, schema version and database size.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if the database can't be read.
    pub async fn info(&self) -> Result<CoreInfo, CoreError> {
        Ok(CoreInfo {
            version: CORE_VERSION.to_owned(),
            data_dir: self.config.data_dir.display().to_string(),
            schema_version: self.store.schema_version().await?,
            db_size_bytes: self.store.file_size_bytes()?,
        })
    }

    /// The event bus; subscribe to hear about changes.
    #[must_use]
    pub fn events(&self) -> &EventBus {
        &self.events
    }

    /// Settings and UI state, stored as JSON.
    #[must_use]
    pub fn settings(&self) -> &SettingsService {
        &self.settings
    }

    /// Accounts, their identities and servers.
    #[must_use]
    pub fn accounts(&self) -> &AccountService {
        &self.accounts
    }

    /// Mail in the local store: import, and from 4.6 live views.
    #[must_use]
    pub fn mailbox(&self) -> &MailboxService {
        &self.mailbox
    }

    /// The account supervisors: folder refreshes and account status.
    /// Bodies on demand: the reader and the prefetch job go through here.
    #[must_use]
    pub fn bodies(&self) -> &Arc<mrv_sync::BodyService> {
        &self.bodies
    }

    /// The UI's word on the user: idle after a quiet spell, active on the
    /// first click or key. The prefetch job downloads only while idle.
    pub fn set_user_idle(&self, idle: bool) {
        self.activity.set_idle(idle);
    }

    /// The new-mail notifier (10.4.5): new mail that the rules let through
    /// becomes `CoreEvent::NewMail`. The caller spawns it on its runtime, as
    /// with [`Core::follow_sync_for_prefetch`]; it ends when the core closes.
    pub fn run_notifier(&self) -> impl Future<Output = ()> + Send + 'static {
        crate::notify::run_notifier(Arc::clone(&self.store), self.events.clone())
    }

    pub fn sync(&self) -> &Arc<SyncService> {
        &self.sync
    }

    /// Lets SQLite refresh its query planner statistics. Call it when the app
    /// is about to exit, as Panorama does on shutdown.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if the pragma fails.
    pub async fn optimize(&self) -> Result<(), CoreError> {
        Ok(self.store.optimize().await?)
    }

    /// Closes the database once queued writes have landed. The writer runs
    /// `PRAGMA optimize` as it stops.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if the writer thread had failed.
    pub fn shutdown(self) -> Result<(), CoreError> {
        tracing::info!("core shutting down");
        let Self {
            store,
            settings,
            accounts,
            account_setup,
            mailbox,
            jobs,
            sync,
            ..
        } = self;
        // Stops the supervisors and the workers; a job they were running
        // resumes after the next start.
        sync.stop_all();
        drop((sync, jobs, settings, accounts, account_setup, mailbox));
        match Arc::try_unwrap(store) {
            Ok(store) => Ok(store.close()?),
            // Only the services share the store. A job still finishing holds
            // the mailbox, and the last owner's drop stops the writer.
            Err(_shared) => Ok(()),
        }
    }
}

/// The cache of opened attachments, with the stale ones from earlier runs
/// removed.
fn open_attachment_cache(config: &CoreConfig) -> AttachmentCache {
    let cache = AttachmentCache::new(&config.data_dir);
    match cache.prune(std::time::SystemTime::now()) {
        Ok(0) => {}
        Ok(removed) => tracing::info!(removed, "pruned old cached attachments"),
        Err(error) => tracing::warn!(%error, "couldn't prune cached attachments"),
    }
    cache
}

/// mrvmail's `OAuth2` registrations (decision 0023) and the HTTP client for
/// token requests.
fn oauth_context(config: &CoreConfig) -> Result<OAuthContext, CoreError> {
    let http = HttpClient::new().map_err(|e| CoreError::NetworkSetup(e.to_string()))?;
    let context = OAuthContext::new(ClientIds::load(), http);
    Ok(match &config.browser {
        Some(browser) => context.with_browser(Arc::clone(&browser.0)),
        None => context,
    })
}
