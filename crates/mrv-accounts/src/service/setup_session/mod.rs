//! Adding an account step by step, as Thunderbird's Account Hub does
//! (`views/email.mjs`): look the settings up, let the user edit them, prove
//! them with a password, trust a certificate if needed, then save. Each
//! step reports a `SetupStage` through `AccountEvents::setup_progress`.

mod address;
mod finish;
mod lookup;
mod oauth;
mod oauth_stages;
mod session;
mod verify;

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use mrv_net::{Dialer, MxResolver};
use mrv_types::{CancelToken, SetupId, SetupStage};
use tokio::sync::watch;

use self::address::is_address;
use self::lookup::LookupJob;
use self::session::Session;
use super::AccountService;
use crate::{AccountConfig, AccountsError, Autoconfig, GuessOptions, PlaceholderValues};

/// What a setup reaches the network with: the autoconfig lookups, the
/// dialer for guessing and logins (`TcpDialer` in the app, a `MapDialer`
/// in tests), and the guessing options.
pub struct SetupEnv<D, R> {
    pub autoconfig: Autoconfig<R>,
    pub dialer: D,
    pub guess: GuessOptions,
}

// ANCHOR: account_setup
/// The account setups in progress. Shared as an `Arc`: a lookup runs as
/// its own task, so the UI can cancel it or watch its stages.
pub struct AccountSetup<D, R> {
    accounts: AccountService,
    env: SetupEnv<D, R>,
    sessions: Mutex<HashMap<SetupId, Session>>,
    next_id: AtomicI64,
}
// ANCHOR_END: account_setup

impl<D, R> AccountSetup<D, R>
where
    D: Dialer + 'static,
    R: MxResolver + 'static,
{
    #[must_use]
    pub fn new(accounts: AccountService, env: SetupEnv<D, R>) -> Arc<Self> {
        Arc::new(Self {
            accounts,
            env,
            sessions: Mutex::new(HashMap::new()),
            next_id: AtomicI64::new(1),
        })
    }

    // ANCHOR: start_setup
    /// Starts a setup for `email` and returns at once; the lookup runs in
    /// the background: `LookingUp`, then `discover`, then `guess_config`
    /// (with a `Guessing` stage per try) when nothing is published, then
    /// `Found` or `NotFound`.
    ///
    /// # Errors
    ///
    /// [`AccountsError::InvalidAddress`] or [`AccountsError::EmptyName`].
    pub fn start_setup(
        self: &Arc<Self>,
        email: &str,
        real_name: &str,
    ) -> Result<SetupId, AccountsError> {
        let values = PlaceholderValues {
            real_name: real_name.trim().to_owned(),
            email: email.trim().to_owned(),
        };
        check_values(&values)?;
        let id = SetupId(self.next_id.fetch_add(1, Ordering::Relaxed));
        let (done, lookup_done) = watch::channel(false);
        let cancel = CancelToken::new();
        self.lock()
            .insert(id, Session::new(cancel.clone(), lookup_done));
        let job = LookupJob {
            id,
            values,
            partial: None,
            cancel,
            done,
        };
        tokio::spawn(Arc::clone(self).run_lookup(job));
        Ok(id)
    }
    // ANCHOR_END: start_setup

    /// Stops a setup and forgets it; a running lookup ends quietly.
    ///
    /// # Errors
    ///
    /// [`AccountsError::UnknownSetup`].
    pub fn cancel_setup(&self, id: SetupId) -> Result<(), AccountsError> {
        let session = self
            .lock()
            .remove(&id)
            .ok_or(AccountsError::UnknownSetup(id))?;
        session.cancel.cancel();
        if let Some(run) = session.oauth {
            run.cancel.cancel();
        }
        Ok(())
    }

    /// The config found, guessed or last edited, if any.
    ///
    /// # Errors
    ///
    /// [`AccountsError::UnknownSetup`].
    pub fn config(&self, id: SetupId) -> Result<Option<AccountConfig>, AccountsError> {
        self.with_session(id, |session| session.config.clone())
    }

    /// Waits until the lookup ended, then returns [`Self::config`].
    ///
    /// # Errors
    ///
    /// [`AccountsError::UnknownSetup`], also when cancelled meanwhile.
    pub async fn wait_for_lookup(
        &self,
        id: SetupId,
    ) -> Result<Option<AccountConfig>, AccountsError> {
        let mut done = self.with_session(id, |session| session.lookup_done.clone())?;
        let _ = done.wait_for(|done| *done).await;
        self.config(id)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<SetupId, Session>> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn with_session<T>(
        &self,
        id: SetupId,
        change: impl FnOnce(&mut Session) -> T,
    ) -> Result<T, AccountsError> {
        let mut sessions = self.lock();
        let session = sessions
            .get_mut(&id)
            .ok_or(AccountsError::UnknownSetup(id))?;
        Ok(change(session))
    }

    fn emit(&self, id: SetupId, stage: SetupStage) {
        self.accounts.events.setup_progress(id, stage);
    }
}

/// An address with one `@`, no spaces, and a domain of non-empty labels,
/// and a name. A trailing dot (`gmail.com.`) is refused, as the browser's
/// `type="email"` check refuses it in Thunderbird's Account Hub: the lookup
/// would still find the servers, but the login name would carry the dot.
pub(super) fn check_values(values: &PlaceholderValues) -> Result<(), AccountsError> {
    if !is_address(&values.email) {
        return Err(AccountsError::InvalidAddress(values.email.clone()));
    }
    if values.real_name.is_empty() {
        return Err(AccountsError::EmptyName);
    }
    Ok(())
}
