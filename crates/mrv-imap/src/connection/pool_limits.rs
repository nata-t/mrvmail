//! How many connections a server gets and how long a free one lives
//! (`nsImapIncomingServer::GetMaximumConnectionsNumber`, `ConnectionTimeOut`).
use std::time::Duration;

/// Thunderbird's default for every server.
const DEFAULT_MAX: usize = 5;
/// Gmail (`X-GM-EXT-1`): below Google's limit of about 15 per account,
/// shared with the user's other clients (an answered user decision).
const GMAIL_MAX: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolLimits {
    pub max_connections: usize,
    /// A free connection unused this long is closed (`ConnectionTimeOut`,
    /// 29 minutes, under the 30 the RFC lets a server wait).
    pub idle_drop: Duration,
    /// A free connection unused this long gets a `NOOP` before reuse, to
    /// find one the server or a NAT box dropped (an mrvmail addition).
    pub check_after: Duration,
}

impl PoolLimits {
    /// From `imap.max_connections`: unset or 0 is the default, a negative
    /// value is 1, as `GetMaximumConnectionsNumber` reads
    /// `max_cached_connections`.
    #[must_use]
    pub fn from_setting(max_connections: Option<i64>, gmail: bool) -> Self {
        let default = if gmail { GMAIL_MAX } else { DEFAULT_MAX };
        let max_connections = match max_connections {
            None | Some(0) => default,
            Some(n) if n < 0 => 1,
            Some(n) => usize::try_from(n).unwrap_or(default),
        };
        Self {
            max_connections,
            ..Self::default()
        }
    }
}

impl Default for PoolLimits {
    fn default() -> Self {
        Self {
            max_connections: DEFAULT_MAX,
            idle_drop: Duration::from_mins(29),
            check_after: Duration::from_mins(5),
        }
    }
}

#[cfg(test)]
#[path = "pool_limits_tests.rs"]
mod tests;
