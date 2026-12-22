use std::sync::Arc;

use mrv_accounts::{
    AccountService, AccountSetup, Autoconfig, AutoconfigOptions, GuessOptions, SetupEnv,
};
use mrv_net::{HttpClient, LazyMxResolver, TcpDialer};

use crate::{Core, CoreError};

/// The Add Account setups, reaching the real network: TCP for guessing and
/// logins, the system's DNS for MX lookups (read on the first lookup, so an
/// unreadable resolver configuration never stops the app from opening), and
/// the HTTP client for autoconfig files.
pub type AppAccountSetup = AccountSetup<TcpDialer, LazyMxResolver>;

// ANCHOR: open_account_setup
/// Builds the setup service on `accounts` with the production network
/// pieces and the default autoconfig and guessing options (decision 0022,
/// `mailnews.auto_config.guess.*`).
///
/// # Errors
///
/// [`CoreError::NetworkSetup`] when the HTTP client can't be set up. The
/// system's DNS settings are read only when the first MX lookup runs.
pub(crate) fn open_account_setup(
    accounts: AccountService,
) -> Result<Arc<AppAccountSetup>, CoreError> {
    let http = HttpClient::new().map_err(|e| CoreError::NetworkSetup(e.to_string()))?;
    let dns = LazyMxResolver::system();
    // TODO(phase-6.7.1): read the app-scope `autoconfig.*` keys instead of the defaults.
    let env = SetupEnv {
        autoconfig: Autoconfig::new(http, dns, AutoconfigOptions::default()),
        dialer: TcpDialer,
        guess: GuessOptions::default(),
    };
    Ok(AccountSetup::new(accounts, env))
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
