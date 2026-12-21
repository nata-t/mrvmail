//! An HTTP client for small GET requests (`FetchHTTP.sys.mjs`).

mod builder;
mod client;
mod error;
mod redirect;

pub use builder::HttpClientBuilder;
pub use client::{BasicAuth, DEFAULT_TIMEOUT, FetchOptions, HttpBody, HttpClient};
pub use error::HttpError;
pub use redirect::{MAX_REDIRECTS, can_forward_credentials};
