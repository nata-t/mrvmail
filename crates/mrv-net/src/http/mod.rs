//! An HTTP client for small GET requests (`FetchHTTP.sys.mjs`) and `OAuth2`
//! token POSTs.

mod builder;
mod client;
mod error;
mod post;
mod redirect;

pub use builder::HttpClientBuilder;
pub use client::{BasicAuth, DEFAULT_TIMEOUT, FetchOptions, HttpBody, HttpClient};
pub use error::HttpError;
pub use post::FormResponse;
pub use redirect::{MAX_REDIRECTS, can_forward_credentials};
