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
}
