use std::sync::Arc;

use mrv_accounts::{
    AccountService, AccountSetup, Autoconfig, AutoconfigOptions, GuessOptions, SetupEnv,
    setup_options,
};
use mrv_net::{HttpClient, LazyMxResolver, TcpDialer};
use mrv_store::{Store, open_database};

use crate::{Core, CoreError};

/// The Add Account setups, reaching the real network: TCP for guessing and
/// logins, the system's DNS for MX lookups (read on the first lookup, so an
/// unreadable resolver configuration never stops the app from opening), and
/// the HTTP client for autoconfig files.
pub type AppAccountSetup = AccountSetup<TcpDialer, LazyMxResolver>;

// ANCHOR: open_account_setup
/// Builds the setup service on `accounts` with the production network
/// pieces and the options in the app-scope `autoconfig.*` settings
/// (decision 0022, `mailnews.auto_config.*`), read once here: a change
/// applies from the next start.
///
/// # Errors
///
/// [`CoreError::NetworkSetup`] when the HTTP client can't be set up. The
/// system's DNS settings are read only when the first MX lookup runs.
pub(crate) fn open_account_setup(
    accounts: AccountService,
    store: &Store,
) -> Result<Arc<AppAccountSetup>, CoreError> {
    let http = HttpClient::new().map_err(|e| CoreError::NetworkSetup(e.to_string()))?;
    let dns = LazyMxResolver::system();
    let (options, guess) = read_options(store);
    let env = SetupEnv {
        autoconfig: Autoconfig::new(http, dns, options),
        dialer: TcpDialer,
        guess,
    };
    Ok(AccountSetup::new(accounts, env))
}

/// The `autoconfig.*` options, read on a short-lived connection since the
/// core opens without a runtime; the defaults if they can't be read.
fn read_options(store: &Store) -> (AutoconfigOptions, GuessOptions) {
    open_database(store.path())
        .and_then(|conn| setup_options(&conn))
        .unwrap_or_else(|error| {
            tracing::warn!(%error, "couldn't read the autoconfig settings; using the defaults");
            (AutoconfigOptions::default(), GuessOptions::default())
        })
}
// ANCHOR_END: open_account_setup

impl Core {
    /// Adding an account step by step: lookup, verification, certificate
    /// trust and saving. Progress arrives as
    /// [`CoreEvent::AccountSetupProgress`](crate::CoreEvent::AccountSetupProgress).
    #[must_use]
    pub fn account_setup(&self) -> &Arc<AppAccountSetup> {
        &self.account_setup
    }
}
