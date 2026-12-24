//! Signing in with Google or Microsoft during setup: the browser flow, then
//! both logins with the new access token. The tokens wait in the session
//! until `finish_setup` saves the account (`views/email.mjs` OAuth path).
use std::sync::Arc;

use mrv_net::{Dialer, MxResolver};
use mrv_types::{CancelToken, OAuthProvider, SetupId, SetupStage};

use super::AccountSetup;
use super::oauth_stages::{failed_stage, provider_of};
use super::session::OAuthRun;
use crate::oauth::{FlowRequest, OAuthError, TokenSet};
use crate::service::OAuthContext;
use crate::{AccountConfig, AccountsError, ConfigVerifier, Secret};

/// The tokens a setup's sign-in gave, saved with the account.
#[derive(Clone, Debug)]
pub(crate) struct SetupTokens {
    pub issuer: String,
    pub username: String,
    pub tokens: TokenSet,
}

impl<D, R> AccountSetup<D, R>
where
    D: Dialer + 'static,
    R: MxResolver + 'static,
{
    /// The provider button to show for the setup's config, or `None`: not an
    /// `OAuth2` config, or this build has no client for its provider.
    ///
    /// # Errors
    /// [`AccountsError::UnknownSetup`].
    pub fn oauth_provider(&self, id: SetupId) -> Result<Option<OAuthProvider>, AccountsError> {
        let config = self.with_session(id, |session| session.config.clone())?;
        let Some((context, config)) = self.accounts.oauth.as_ref().zip(config) else {
            return Ok(None);
        };
        let request = oauth_request(context, &config).ok();
        Ok(request.and_then(|(_, issuer)| provider_of(issuer)))
    }

    // ANCHOR: setup_oauth_start
    /// Opens the provider's sign-in page and returns; `WaitingForBrowser`,
    /// then `Verifying` and `Verified` or `Failed`, or `OAuthFailed`. A
    /// sign-in already waiting is cancelled first ("Open the browser again").
    /// `edited` replaces the config, as in `verify_setup`.
    ///
    /// # Errors
    /// `IncompleteConfig`, `OAuth(NotConfigured)` or `UnknownSetup`.
    pub async fn setup_oauth_start(
        self: &Arc<Self>,
        id: SetupId,
        edited: Option<AccountConfig>,
    ) -> Result<(), AccountsError> {
        self.setup_oauth_cancel(id).await?;
        let config = self.oauth_config(id, edited)?;
        let context = self
            .accounts
            .oauth
            .clone()
            .ok_or(OAuthError::NotConfigured { issuer: "oauth" })?;
        let (request, issuer) = oauth_request(&context, &config)?;
        let provider = provider_of(issuer).ok_or(OAuthError::NotConfigured { issuer })?;
        let cancel = CancelToken::new();
        let job = OAuthJob {
            id,
            config,
            request,
            issuer,
            cancel: cancel.clone(),
        };
        let reopen_after_ms = u32::try_from(crate::oauth::COOLDOWN.as_millis()).unwrap_or(u32::MAX);
        // Announced first: a sign-in that fails at once must not be
        // overtaken by its own "waiting" stage.
        self.emit(
            id,
            SetupStage::WaitingForBrowser {
                provider,
                reopen_after_ms,
            },
        );
        let task = tokio::spawn(Arc::clone(self).run_oauth(job, context));
        self.with_session(id, |session| {
            session.oauth = Some(OAuthRun { cancel, task });
        })?;
        Ok(())
    }
    // ANCHOR_END: setup_oauth_start

    /// The config to sign in with: `edited` when given, and complete.
    fn oauth_config(
        &self,
        id: SetupId,
        edited: Option<AccountConfig>,
    ) -> Result<AccountConfig, AccountsError> {
        let config = self.with_session(id, |session| {
            if let Some(edited) = edited {
                session.config = Some(edited);
            }
            session.verified = None;
            session.config.clone()
        })?;
        config
            .filter(AccountConfig::is_complete)
            .ok_or(AccountsError::IncompleteConfig)
    }

    /// Stops a waiting sign-in and waits until its port is closed.
    ///
    /// # Errors
    /// [`AccountsError::UnknownSetup`].
    pub async fn setup_oauth_cancel(&self, id: SetupId) -> Result<(), AccountsError> {
        let run = self.with_session(id, |session| session.oauth.take())?;
        if let Some(run) = run {
            run.cancel.cancel();
            let _ = run.task.await;
        }
        Ok(())
    }

    async fn run_oauth(self: Arc<Self>, job: OAuthJob, context: Arc<OAuthContext>) {
        let Some(browser) = context.browser.clone() else {
            return self.emit(job.id, failed_stage(&OAuthError::Browser("none".into())));
        };
        match context
            .flow
            .run(&job.request, browser.as_ref(), &job.cancel)
            .await
        {
            Ok(tokens) => {
                let _ = self.verify_with_tokens(job, tokens).await;
            }
            Err(OAuthError::Cancelled) => {}
            Err(error) => {
                tracing::info!(%error, "browser sign-in failed");
                self.emit(job.id, failed_stage(&error));
            }
        }
    }

    /// Both logins with the new access token, then keeps the tokens.
    async fn verify_with_tokens(
        &self,
        job: OAuthJob,
        tokens: TokenSet,
    ) -> Result<(), AccountsError> {
        self.emit(job.id, SetupStage::Verifying);
        let pins = self.with_session(job.id, |session| session.pins)?;
        let verifier = ConfigVerifier::new(&self.env.dialer, pins);
        match verifier.verify(job.config, &tokens.access_token).await {
            Ok(proven) => {
                let username = proven.incoming.username.clone();
                let saved = SetupTokens {
                    issuer: job.issuer.to_owned(),
                    username,
                    tokens,
                };
                self.with_session(job.id, |session| {
                    session.config = Some(proven.clone());
                    session.verified = Some((proven, Secret::new(String::new())));
                    session.oauth_tokens = Some(saved);
                })?;
                self.emit(job.id, SetupStage::Verified);
                Ok(())
            }
            Err(failure) => Err(self.failed(job.id, failure)),
        }
    }
}

struct OAuthJob {
    id: SetupId,
    config: AccountConfig,
    request: FlowRequest,
    issuer: &'static str,
    cancel: CancelToken,
}

/// The sign-in request for the config's incoming server, which must use
/// `OAuth2`.
fn oauth_request(
    context: &OAuthContext,
    config: &AccountConfig,
) -> Result<(FlowRequest, &'static str), OAuthError> {
    if config.incoming.auth != mrv_types::AuthMethod::OAuth2 {
        return Err(OAuthError::NotConfigured { issuer: "none" });
    }
    context.request_for(&config.incoming.host, &config.incoming.username)
}
