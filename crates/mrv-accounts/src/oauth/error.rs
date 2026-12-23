/// Errors from `OAuth2` sign-in and token handling.
#[derive(Debug, thiserror::Error)]
pub enum OAuthError {
    /// mrvmail has no client ID for this issuer in this build, so its
    /// sign-in button is hidden.
    #[error("sign-in with {issuer} isn't set up in this build")]
    NotConfigured { issuer: &'static str },
}
