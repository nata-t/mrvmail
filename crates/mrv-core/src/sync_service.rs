//! One `AccountSupervisor` per mail account (02-architecture): started at
//! launch, followed as accounts come and go, asked for folder refreshes.
use mrv_mailbox::MailboxService;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use mrv_accounts::{AccountService, DeleteModel, ImapLogin};
use mrv_imap::{AccountImapSettings, ImapPool, PoolLimits};
use mrv_net::TcpDialer;
use mrv_store::{SettingScope, Store, get_setting};
use mrv_sync::{
    AccountConnector, AccountSupervisor, FolderRules, ImapBackend, RefreshReport, SupervisorConfig,
    SupervisorDeps, SupervisorHandle,
};
use mrv_types::{AccountId, AccountKind, AccountStatus};
use tokio::task::JoinHandle;

use crate::{CoreError, CoreEvent, EventBus};

/// Google's hosts, which get the larger connection limit.
const GMAIL_HOSTS: [&str; 2] = ["imap.gmail.com", "imap.googlemail.com"];

pub struct SyncService {
    pub(crate) store: Arc<Store>,
    accounts: AccountService,
    pub(crate) events: EventBus,
    /// Synced mail reports through it, so open views follow (Phase 4.6.6).
    mailbox: MailboxService,
    pub(crate) supervisors: Mutex<HashMap<AccountId, SupervisorHandle>>,
    /// Follows `AccountsChanged`, starting and stopping supervisors.
    watcher: Mutex<Option<JoinHandle<()>>>,
    /// The network monitor and its event forwarder (10.3.3).
    pub(crate) connectivity: Mutex<Option<crate::connectivity::ConnectivityWatch>>,
    /// The sleep source and its forwarder (10.3.4).
    pub(crate) sleep: Mutex<Option<crate::sleep::SleepWatch>>,
}

impl SyncService {
    pub(crate) fn new(
        store: Arc<Store>,
        accounts: AccountService,
        events: EventBus,
        mailbox: MailboxService,
    ) -> Self {
        Self {
            store,
            accounts,
            events,
            mailbox,
            supervisors: Mutex::default(),
            watcher: Mutex::default(),
            connectivity: Mutex::default(),
            sleep: Mutex::default(),
        }
    }

    // ANCHOR: start_all
    /// Starts a supervisor for every mail account and keeps the set in
    /// step with the account list from then on. The app calls this once at
    /// launch (it replaces the Phase 7 startup login check).
    ///
    /// # Errors
    ///
    /// [`CoreError::Accounts`] when the account list can't be read.
    pub async fn start_all(self: &Arc<Self>) -> Result<(), CoreError> {
        self.sync_supervisors().await?;
        let service = Arc::clone(self);
        let mut events = self.events.subscribe();
        let watcher = tokio::spawn(async move {
            while let Ok(event) = events.recv().await {
                if event != CoreEvent::AccountsChanged {
                    continue;
                }
                if let Err(error) = service.sync_supervisors().await {
                    tracing::warn!(%error, "couldn't follow the account change");
                }
            }
        });
        if let Some(old) = self.lock_watcher().replace(watcher) {
            old.abort();
        }
        Ok(())
    }
    // ANCHOR_END: start_all

    /// Refreshes an account's folders now, starting its supervisor if needed.
    ///
    /// # Errors
    ///
    /// [`CoreError::Accounts`] when the account can't sign in,
    /// [`CoreError::Sync`] when the refresh fails.
    pub async fn refresh_folders(&self, account: AccountId) -> Result<RefreshReport, CoreError> {
        if !self.lock().contains_key(&account) {
            let handle = self.start(account).await?;
            self.lock().insert(account, handle);
        }
        let requester = self.lock().get(&account).map(SupervisorHandle::requester);
        let Some(requester) = requester else {
            return Err(mrv_accounts::AccountsError::UnknownAccount(account).into());
        };
        Ok(requester.refresh_folders().await?)
    }

    /// The account's last reported status, or `None` when no supervisor runs.
    #[must_use]
    pub fn status(&self, account: AccountId) -> Option<AccountStatus> {
        self.lock().get(&account).map(|h| h.status().status)
    }

    /// Stops every supervisor and the account watcher.
    pub fn stop_all(&self) {
        if let Some(watcher) = self.lock_watcher().take() {
            watcher.abort();
        }
        self.lock().clear();
        drop(
            self.connectivity
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take(),
        );
        drop(
            self.sleep
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take(),
        );
    }

    /// Starts supervisors for new mail accounts and drops those of removed
    /// ones.
    async fn sync_supervisors(&self) -> Result<(), CoreError> {
        let accounts = self.accounts.list_accounts().await?;
        let wanted: Vec<AccountId> = accounts
            .iter()
            .filter(|a| a.kind != AccountKind::Local)
            .map(|a| a.id)
            .collect();
        self.lock().retain(|id, _| wanted.contains(id));
        for account in wanted {
            if !self.lock().contains_key(&account) {
                self.start_or_report(account).await;
            }
        }
        Ok(())
    }

    /// Starts one supervisor; an account that can't even be set up (no
    /// password saved, no grant) is reported as needing a sign-in.
    async fn start_or_report(&self, account: AccountId) {
        match self.start(account).await {
            Ok(handle) => {
                self.lock().insert(account, handle);
            }
            Err(error) => {
                tracing::warn!(account = account.0, %error, "couldn't start the account's sync");
                self.events.emit(CoreEvent::AccountStatusChanged {
                    account,
                    status: AccountStatus::NeedsAuth,
                    error: Some(error.to_string()),
                });
            }
        }
    }

    // ANCHOR: start_supervisor
    /// Builds the account's connector, pool and backend from what is stored,
    /// then spawns its supervisor.
    pub(crate) async fn start(&self, account: AccountId) -> Result<SupervisorHandle, CoreError> {
        let login = self.accounts.imap_login(account).await?;
        let imap_settings = self.imap_settings(account).await?;
        let rules = FolderRules {
            // TODO(phase-8.8.6): the identity's chosen Drafts, Sent and
            // Archive folders become role choices here.
            choices: mrv_imap::RoleChoices::default(),
            moves_to_trash: login.settings.delete_model == DeleteModel::MoveToTrash,
        };
        let limits = pool_limits(&login);
        let connector = AccountConnector::new(login, TcpDialer, imap_settings);
        let facts = connector.facts();
        let token_manager = connector.token_manager();
        let backend = ImapBackend::new(ImapPool::new(connector, limits), facts, rules);
        let deps = SupervisorDeps {
            account,
            backend: Arc::new(backend),
            store: Arc::clone(&self.store),
            events: Arc::new(crate::sync_events::SyncEventSink {
                bus: self.events.clone(),
                mailbox: self.mailbox.clone(),
            }),
            token_manager,
            connectivity: self.connectivity_receiver(),
        };
        Ok(AccountSupervisor::spawn(deps, SupervisorConfig::default()))
    }
    // ANCHOR_END: start_supervisor

    /// `imap.use_compress` and `imap.use_condstore`, both on unless set.
    async fn imap_settings(&self, account: AccountId) -> Result<AccountImapSettings, CoreError> {
        let flags = self
            .store
            .readers()
            .read(move |conn| {
                let scope = SettingScope::Account(account);
                let on = |key: &str| -> Result<bool, mrv_store::StoreError> {
                    Ok(get_setting(conn, &scope, key)?.as_deref() != Some("false"))
                };
                Ok((on("imap.use_compress")?, on("imap.use_condstore")?))
            })
            .await?;
        Ok(AccountImapSettings {
            use_compress: flags.0,
            use_condstore: flags.1,
        })
    }

    pub(crate) fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<AccountId, SupervisorHandle>> {
        self.supervisors
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_watcher(&self) -> std::sync::MutexGuard<'_, Option<JoinHandle<()>>> {
        self.watcher.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// `imap.max_connections`, with Gmail's larger default.
fn pool_limits(login: &ImapLogin) -> PoolLimits {
    let host = login.server.host.to_ascii_lowercase();
    let gmail = GMAIL_HOSTS.contains(&host.as_str());
    PoolLimits::from_setting(Some(i64::from(login.settings.max_connections)), gmail)
}
