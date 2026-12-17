//! Whether a message may load remote content (Thunderbird's
//! `nsMsgContentPolicy`). Phase 5.5 decides per message; until then every
//! message is blocked.

mod normalize;
mod policy;
mod service;

pub use normalize::{
    InvalidDomain, is_public_suffix, normalize_sender_address, normalize_sender_domain,
    sender_patterns,
};
pub use policy::{POLICY_ALLOW, POLICY_BLOCK, RemoteMeta, decide, records_block};
pub use service::{TRUSTED_DOMAINS, address_of, set_message_policy};

/// What the frame's CSP lets a message load from the network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteDecision {
    /// Nothing remote, except from these trusted hosts
    /// (`privacy.remote_content.trusted_domains`).
    Blocked { trusted_hosts: Vec<String> },
    /// Everything: the user allowed it for this message, sender or domain.
    Allowed,
}

impl Default for RemoteDecision {
    fn default() -> Self {
        Self::Blocked {
            trusted_hosts: Vec::new(),
        }
    }
}
