/// Errors from `OAuth2` sign-in and token handling.
#[derive(Debug, thiserror::Error)]
pub enum OAuthError {
    /// mrvmail has no client ID for this issuer in this build, so its
    /// sign-in button is hidden.
    #[error("sign-in with {issuer} isn't set up in this build")]
    NotConfigured { issuer: &'static str },

    /// No local port could be opened for the browser to come back to.
    #[error("couldn't listen for the browser's answer")]
    Listen(#[source] std::io::Error),

    /// The browser didn't come back in time.
    #[error("the sign-in took too long")]
    TimedOut,

    /// The browser came back with a malformed request.
    #[error("the browser's answer was malformed")]
    BadRedirect,
}
