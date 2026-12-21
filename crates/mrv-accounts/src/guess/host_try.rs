use mrv_types::{Protocol, Security};

// ANCHOR: host_try
/// One host, port and encryption to probe (`HostTry`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostTry {
    pub protocol: Protocol,
    pub host: String,
    pub port: u16,
    pub security: Security,
}
// ANCHOR_END: host_try

impl HostTry {
    /// A try without a host yet; the try order fills it in.
    #[must_use]
    pub fn new(protocol: Protocol, security: Security, port: u16) -> Self {
        Self {
            protocol,
            host: String::new(),
            port,
            security,
        }
    }

    /// The same try on `host`.
    #[must_use]
    pub fn on(mut self, host: &str) -> Self {
        host.clone_into(&mut self.host);
        self
    }
}
