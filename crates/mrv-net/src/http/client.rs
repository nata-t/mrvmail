use std::fmt;
use std::time::Duration;

use reqwest::header::CONTENT_TYPE;
use reqwest::redirect::Policy;
use url::Url;
use zeroize::Zeroizing;

use super::HttpError;

/// Thunderbird's default (`fetchHTTP`: `args.timeout || 5000`).
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

// ANCHOR: fetch_options
/// How to make one request (`fetchHTTP`'s `args`).
#[derive(Debug, Clone)]
pub struct FetchOptions {
    /// The whole request, body included, must finish within this.
    pub timeout: Duration,
    /// Sent as `Authorization: Basic …` when set.
    pub basic_auth: Option<BasicAuth>,
    pub headers: Vec<(String, String)>,
    /// Appended to the URL's query (`urlArgs`).
    pub query: Vec<(String, String)>,
}
// ANCHOR_END: fetch_options

impl Default for FetchOptions {
    fn default() -> Self {
        Self {
            timeout: DEFAULT_TIMEOUT,
            basic_auth: None,
            headers: Vec::new(),
            query: Vec::new(),
        }
    }
}

/// A username and password for HTTP Basic authentication. The password is
/// wiped on drop and never printed.
#[derive(Clone)]
pub struct BasicAuth {
    pub username: String,
    pub password: Zeroizing<String>,
}

impl fmt::Debug for BasicAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BasicAuth({}, ***)", self.username)
    }
}

/// A successful response: where it finally came from, its type and its text.
#[derive(Debug, Clone)]
pub struct HttpBody {
    pub url: Url,
    pub content_type: Option<String>,
    pub text: String,
}

/// A shared HTTP client: rustls with the system's roots, no cookies, no
/// automatic redirects. Clones share one connection pool.
#[derive(Debug, Clone)]
pub struct HttpClient {
    inner: reqwest::Client,
}

impl HttpClient {
    /// A client that trusts the system's certificate roots.
    ///
    /// # Errors
    ///
    /// [`HttpError::Setup`] when the TLS settings can't be built.
    pub fn new() -> Result<Self, HttpError> {
        let inner = reqwest::Client::builder()
            .user_agent(concat!("mrvmail/", env!("CARGO_PKG_VERSION")))
            .redirect(Policy::none())
            .build()
            .map_err(HttpError::Setup)?;
        Ok(Self { inner })
    }

    // ANCHOR: fetch
    /// GETs `url` and returns its text (`fetchHTTP`).
    ///
    /// # Errors
    ///
    /// [`HttpError::Network`], [`HttpError::Timeout`] or, for a status
    /// outside 200–299, [`HttpError::Status`].
    pub async fn fetch(&self, url: &Url, options: &FetchOptions) -> Result<HttpBody, HttpError> {
        let mut url = url.clone();
        append_query(&mut url, &options.query);
        tracing::debug!(%url, "fetching");
        let response = self.send(&url, options).await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(HttpError::Status { status, url });
        }
        read_body(url, response).await
    }
    // ANCHOR_END: fetch

    async fn send(
        &self,
        url: &Url,
        options: &FetchOptions,
    ) -> Result<reqwest::Response, HttpError> {
        let mut request = self.inner.get(url.clone()).timeout(options.timeout);
        for (name, value) in &options.headers {
            request = request.header(name, value);
        }
        if let Some(auth) = usable_auth(options) {
            request = request.basic_auth(&auth.username, Some(auth.password.as_str()));
        }
        request.send().await.map_err(|error| failed(url, error))
    }
}

/// Thunderbird only authenticates when both the username and the password
/// are set.
fn usable_auth(options: &FetchOptions) -> Option<&BasicAuth> {
    options
        .basic_auth
        .as_ref()
        .filter(|auth| !auth.username.is_empty() && !auth.password.is_empty())
}

fn append_query(url: &mut Url, query: &[(String, String)]) {
    if query.is_empty() {
        return;
    }
    let mut pairs = url.query_pairs_mut();
    for (name, value) in query {
        pairs.append_pair(name, value);
    }
}

async fn read_body(url: Url, response: reqwest::Response) -> Result<HttpBody, HttpError> {
    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let text = response.text().await.map_err(|error| failed(&url, error))?;
    Ok(HttpBody {
        url,
        content_type,
        text,
    })
}

fn failed(url: &Url, source: reqwest::Error) -> HttpError {
    if source.is_timeout() {
        HttpError::Timeout { url: url.clone() }
    } else {
        HttpError::Network {
            url: url.clone(),
            source,
        }
    }
}

#[cfg(test)]
#[path = "client_tests.rs"]
mod tests;
