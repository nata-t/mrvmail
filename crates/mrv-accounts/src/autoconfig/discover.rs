use std::time::Duration;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use mrv_net::MxResolver;
use mrv_types::CancelToken;

use super::options::IspOptions;
use super::sources::{for_mx, from_isp, from_ispdb};
use super::{Autoconfig, AutoconfigError, first_successful, sanitize};
use crate::model::AccountConfig;

/// How often a running discovery checks its [`CancelToken`].
const CANCEL_POLL: Duration = Duration::from_millis(20);

// ANCHOR: discover
/// Finds published settings for `email` (`parallelAutoDiscovery`): the
/// provider, the ISPDB and the MX host's provider are asked at once, and the
/// first of them in that order that finds a config wins; the others are
/// dropped. `None` when every lookup fails or `cancel` is set.
///
/// # Errors
///
/// [`AutoconfigError::InvalidAddress`] when `email` isn't an address; lookup
/// failures are not errors, they just leave nothing found.
pub async fn discover<R: MxResolver>(
    cx: &Autoconfig<R>,
    email: &str,
    cancel: &CancelToken,
) -> Result<Option<AccountConfig>, AutoconfigError> {
    let domain = address_domain(email)?;
    if cancel.is_cancelled() {
        return Ok(None);
    }
    // TODO(phase-21.4.1): Exchange autodiscover, run beside these lookups and
    // outside their priority order.
    let isp = IspOptions {
        https_only: cx.options.isp_https_only,
        use_well_known: true,
    };
    let lookups: Vec<BoxFuture<'_, _>> = vec![
        from_isp(cx, &domain, email, isp).boxed(),
        from_ispdb(cx, &domain).boxed(),
        for_mx(cx, &domain, email).boxed(),
    ];
    tokio::select! {
        biased;
        () = cancelled(cancel) => Ok(None),
        result = first_successful(lookups) => Ok(found(result)),
    }
}
// ANCHOR_END: discover

fn found(result: Result<(usize, AccountConfig), Vec<AutoconfigError>>) -> Option<AccountConfig> {
    match result {
        Ok((_, config)) => Some(config),
        Err(errors) => {
            for error in &errors {
                tracing::debug!(%error, "autoconfig lookup failed");
            }
            None
        }
    }
}

/// The sanitized domain of an address with exactly one `@`.
fn address_domain(email: &str) -> Result<String, AutoconfigError> {
    let invalid = || AutoconfigError::InvalidAddress(email.to_owned());
    let mut parts = email.trim().split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(invalid());
    };
    if local.is_empty() {
        return Err(invalid());
    }
    sanitize::hostname(domain).map_err(|_| invalid())
}

/// Resolves once `token` is cancelled. `CancelToken` is a plain flag, so it
/// is checked every [`CANCEL_POLL`].
pub(crate) async fn cancelled(token: &CancelToken) {
    while !token.is_cancelled() {
        tokio::time::sleep(CANCEL_POLL).await;
    }
}

#[cfg(test)]
#[path = "discover_tests.rs"]
mod tests;
