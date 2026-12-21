//! An HTTP client for small GET requests (`FetchHTTP.sys.mjs`).

mod client;
mod error;

pub use client::{BasicAuth, FetchOptions, HttpBody, HttpClient};
pub use error::HttpError;
