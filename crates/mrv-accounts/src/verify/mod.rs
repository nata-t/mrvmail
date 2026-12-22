//! Proving a config with a real login: IMAP `LOGIN` / `AUTHENTICATE` and
//! SMTP `AUTH`, then trying other usernames and sign-in methods as
//! Thunderbird does (`mail/components/accountcreation/modules/ConfigVerifier.sys.mjs`).

mod error;
mod imap_login;
mod imap_session;
mod wire;

use std::time::Duration;

pub use error::VerifyError;
pub use imap_login::verify_imap;

/// How long one login may take, connection included.
pub const LOGIN_TIMEOUT: Duration = Duration::from_secs(30);
