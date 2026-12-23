//! Refreshing ahead of expiry, so a sync never waits on the token endpoint.
//! Thunderbird refreshes only on demand; this is new.
use std::sync::Arc;
use std::time::Duration;

use mrv_types::CancelToken;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep_until};

use super::{OAuthError, TokenManager};
use crate::autoconfig::cancelled;

/// How long before expiry the token is renewed.
pub const REFRESH_AHEAD: Duration = Duration::from_mins(5);
/// Never sooner than this, so a token that lives under five minutes doesn't
/// make the loop spin; also the wait after a failed refresh.
pub const MIN_GAP: Duration = Duration::from_secs(30);
/// How often to look again when no token is cached yet.
const IDLE_CHECK: Duration = Duration::from_mins(1);

// ANCHOR: spawn_refresher
/// Keeps `manager`'s token fresh until `cancel` fires (the account was
/// removed or the app is closing).
pub fn spawn_refresher(manager: Arc<TokenManager>, cancel: CancelToken) -> JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            let wake = next_refresh(manager.expires_at().await);
            let until = wake.unwrap_or_else(|| Instant::now() + IDLE_CHECK);
            if !wait(&cancel, until).await {
                return;
            }
            let failed = wake.is_some() && !refresh(&manager).await;
            if failed && !wait(&cancel, Instant::now() + MIN_GAP).await {
                return;
            }
        }
    })
}

/// Sleeps until `until`; `false` when cancelled first.
async fn wait(cancel: &CancelToken, until: Instant) -> bool {
    tokio::select! {
        () = cancelled(cancel) => false,
        () = sleep_until(until) => true,
    }
}
// ANCHOR_END: spawn_refresher

/// When to refresh a token expiring at `expires_at`; `None` when there is
/// nothing to renew.
fn next_refresh(expires_at: Option<Instant>) -> Option<Instant> {
    let expires_at = expires_at?;
    let ahead = expires_at.checked_sub(REFRESH_AHEAD).unwrap_or(expires_at);
    Some(ahead.max(Instant::now() + MIN_GAP))
}

/// Whether the refresh worked; failures are logged and retried later.
async fn refresh(manager: &TokenManager) -> bool {
    match manager.refresh().await {
        Ok(()) => true,
        Err(OAuthError::InvalidGrant | OAuthError::NoGrant) => {
            tracing::info!(issuer = %manager.key().issuer, "the grant is gone; waiting for a new sign-in");
            false
        }
        Err(error) => {
            tracing::warn!(issuer = %manager.key().issuer, %error, "refreshing ahead failed");
            false
        }
    }
}

#[cfg(test)]
#[path = "refresher_tests.rs"]
mod tests;
