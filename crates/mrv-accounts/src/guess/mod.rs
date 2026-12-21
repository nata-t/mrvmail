//! Guessing server settings by probing likely hosts and ports, when no
//! config is published (`mail/components/accountcreation/modules/GuessConfig.sys.mjs`).
//! IMAP and SMTP only: POP3 joins in Phase 20.

mod auth_methods;
mod error;
mod host_try;
mod probe;

pub use auth_methods::{advertised_auth_methods, choose_best_auth_method};
pub use error::ProbeError;
pub use host_try::HostTry;
pub use probe::{EHLO_NAME, has_starttls, probe};
