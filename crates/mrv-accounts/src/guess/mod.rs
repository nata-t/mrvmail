//! Guessing server settings by probing likely hosts and ports, when no
//! config is published (`mail/components/accountcreation/modules/GuessConfig.sys.mjs`).
//! IMAP and SMTP only: POP3 joins in Phase 20.

mod auth_methods;
mod check_finished;
mod error;
#[cfg(test)]
#[path = "fake_hosts_tests.rs"]
mod fake_hosts;
mod guess_config;
mod guesser;
mod host_detector;
mod host_try;
mod options;
mod probe;
mod try_order;

pub use auth_methods::{advertised_auth_methods, choose_best_auth_method};
pub use error::{GuessError, ProbeError};
pub use guess_config::guess_config;
pub use guesser::{Guesser, TryProgress, Which};
pub use host_detector::{Detected, Found, HostDetector, STAGGER};
pub use host_try::HostTry;
pub use options::{DEFAULT_GUESS_TIMEOUT, GuessOptions};
pub use probe::{EHLO_NAME, has_starttls, probe};
pub use try_order::{
    all_tries, default_port, host_entry, incoming_hostnames, incoming_try_order,
    outgoing_hostnames, outgoing_try_order, sort_tries_by_preference,
};
