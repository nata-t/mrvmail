//! Proving a config with a real login: IMAP `LOGIN` / `AUTHENTICATE` and
//! SMTP `AUTH`, then trying other usernames and sign-in methods as
//! Thunderbird does (`mail/components/accountcreation/modules/ConfigVerifier.sys.mjs`).

mod config_verifier;
mod error;
mod imap_login;
mod imap_session;
mod logon_order;
mod oauth_login;
mod smtp_login;
mod smtp_session;
mod wire;

use std::time::Duration;

pub use config_verifier::{ConfigVerifier, Pins, VerifyFailure};
pub use error::VerifyError;
pub use imap_login::verify_imap;
pub use oauth_login::{Credential, verify_login};
pub use smtp_login::verify_smtp;

/// How long one login may take, connection included.
pub const LOGIN_TIMEOUT: Duration = Duration::from_secs(30);

/// How long a plain or STARTTLS connection waits for the greeting before
/// deciding the server wants a TLS handshake first. Generous, since some
/// SMTP servers pause before greeting (`greet_pause`).
pub const GREETING_TIMEOUT: Duration = Duration::from_secs(15);
