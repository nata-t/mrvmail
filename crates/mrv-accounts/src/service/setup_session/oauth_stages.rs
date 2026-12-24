//! How a browser sign-in shows in the setup: the provider's button and
//! the inline error after a failure.
use mrv_types::{OAuthFailure, OAuthProvider, SetupStage};

use crate::oauth::{ClientKey, OAuthError, issuer_by_id};

pub(super) fn provider_of(issuer: &str) -> Option<OAuthProvider> {
    match issuer_by_id(issuer)?.client {
        ClientKey::Google => Some(OAuthProvider::Google),
        ClientKey::Microsoft => Some(OAuthProvider::Microsoft),
    }
}

/// What the UI hears about a failed browser sign-in.
pub(super) fn failed_stage(error: &OAuthError) -> SetupStage {
    let failure = match error {
        OAuthError::Denied => OAuthFailure::Denied,
        OAuthError::TimedOut => OAuthFailure::TimedOut,
        OAuthError::Browser(_) => OAuthFailure::NoBrowser,
        OAuthError::AlreadyRunning | OAuthError::CoolingDown { .. } => OAuthFailure::TooSoon,
        OAuthError::Http(_) => OAuthFailure::Network,
        OAuthError::Server { error, description } => OAuthFailure::Refused {
            message: description.clone().unwrap_or_else(|| error.clone()),
        },
        other => OAuthFailure::Refused {
            message: other.to_string(),
        },
    };
    SetupStage::OAuthFailed { failure }
}
