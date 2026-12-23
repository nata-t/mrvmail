//! A fake `OAuth2` authorization server for tests, ported from Thunderbird's
//! `OAuth2TestUtils.sys.mjs`: `/authorize` approves (or denies) at once and
//! redirects back, `/token` checks PKCE and hands out tokens, and a shared
//! [`TokenRegistry`] lets the fake mail servers check access tokens.
mod authorize;
mod http;
mod registry;
mod server;
mod state;
mod token;

pub use registry::TokenRegistry;
pub use server::FakeOAuth;
pub use state::{Decision, FakeOAuthOptions};

#[cfg(test)]
#[path = "fake_oauth_tests.rs"]
mod tests;
