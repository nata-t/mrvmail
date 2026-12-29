//! NOTIFY (RFC 5465, Phase 10.2.5): the server reports changes in other
//! mailboxes too, as `* STATUS` lines, so they need no polling. Thunderbird
//! has no NOTIFY; this follows the RFC.
mod notify_set;

pub use notify_set::{NotifySpec, notify_set};
