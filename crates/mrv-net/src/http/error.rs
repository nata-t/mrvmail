use url::Url;

/// Why a fetch failed (Thunderbird's `ServerException`, with the cases told
/// apart instead of folded into one numeric code).
#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    /// The HTTP client couldn't be set up (no TLS roots, bad settings).
    #[error("couldn't set up the HTTP client: {0}")]
    Setup(#[source] reqwest::Error),

    /// The server couldn't be reached, or the connection broke
    /// (Thunderbird's code -2).
    #[error("couldn't contact {url}")]
    Network {
        url: Url,
        #[source]
        source: reqwest::Error,
    },

    /// No complete answer within the timeout.
    #[error("{url} didn't answer in time")]
    Timeout { url: Url },

    /// The server answered with a status outside 200–299.
    #[error("{url} answered {status}")]
    Status { status: u16, url: Url },

    /// An authenticated request was redirected to an https URL on another
    /// site, which the credentials weren't sent to. The caller may ask the
    /// user and fetch `url` itself (`ServerException.redirectURL`).
    #[error("{url} asks for the credentials; it's on another site")]
    RedirectNeedsConsent { url: Url },

    /// An authenticated https request ended at a plain http URL, so the
    /// answer can't be trusted.
    #[error("{url} isn't encrypted")]
    Downgraded { url: Url },

    /// More than [`MAX_REDIRECTS`](super::MAX_REDIRECTS) redirects in a row.
    #[error("too many redirects, the last to {url}")]
    TooManyRedirects { url: Url },
}
