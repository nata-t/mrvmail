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

    /// An issuer endpoint isn't a valid URL.
    #[error("the sign-in address is invalid")]
    BadEndpoint,

    /// The redirect's `state` isn't the one this sign-in sent.
    #[error("the browser's answer doesn't belong to this sign-in")]
    StateMismatch,

    /// The redirect names another issuer (RFC 9207).
    #[error("the browser's answer came from the wrong provider")]
    WrongIssuer,

    /// The user said no on the consent page.
    #[error("access was denied")]
    Denied,

    /// The provider returned an error (RFC 6749 §4.1.2.1, §5.2).
    #[error("the provider refused: {error}")]
    Server {
        error: String,
        description: Option<String>,
    },

    /// The code or refresh token was refused: revoked, expired, or already
    /// used. The user has to sign in again.
    #[error("the sign-in has expired or was revoked")]
    InvalidGrant,

    /// The token endpoint couldn't be reached.
    #[error(transparent)]
    Http(#[from] mrv_net::HttpError),

    /// A sign-in with this provider is already waiting in the browser
    /// (`gConnecting`).
    #[error("a sign-in is already open in the browser")]
    AlreadyRunning,

    /// The browser was opened moments ago (`COOLDOWN_MS`).
    #[error("wait a moment before opening the browser again")]
    CoolingDown { remaining: std::time::Duration },

    /// No browser could be started.
    #[error("couldn't open the browser: {0}")]
    Browser(String),

    /// The user cancelled the sign-in in the app.
    #[error("the sign-in was cancelled")]
    Cancelled,

    /// The keychain holding refresh tokens couldn't be used.
    #[error(transparent)]
    Keychain(#[from] crate::CredentialError),

    /// The granted scope couldn't be read or saved.
    #[error(transparent)]
    Store(#[from] mrv_store::StoreError),

    /// No refresh token is stored for this account: the user must sign in.
    #[error("this account needs to sign in")]
    NoGrant,
}
