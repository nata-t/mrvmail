use std::collections::HashMap;
use std::future::Future;
use std::sync::Mutex;

use crate::dns::{DnsError, MxRecord, MxResolver};

/// An [`MxResolver`] that answers from a table and remembers what it was
/// asked (Thunderbird's tests replace `DNS.mx` the same way).
#[derive(Default)]
pub struct FakeMxResolver {
    records: HashMap<String, Vec<MxRecord>>,
    asked: Mutex<Vec<String>>,
}

impl FakeMxResolver {
    /// A resolver that knows no domain.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an MX record for `domain`.
    #[must_use]
    pub fn with(mut self, domain: &str, preference: u16, host: &str) -> Self {
        self.records
            .entry(domain.to_owned())
            .or_default()
            .push(MxRecord {
                preference,
                host: host.to_owned(),
            });
        self
    }

    /// The domains looked up so far, in order.
    #[must_use]
    pub fn asked(&self) -> Vec<String> {
        self.asked
            .lock()
            .map_or_else(|_| Vec::new(), |asked| asked.clone())
    }
}

impl MxResolver for FakeMxResolver {
    fn mx(&self, domain: &str) -> impl Future<Output = Result<Vec<MxRecord>, DnsError>> + Send {
        if let Ok(mut asked) = self.asked.lock() {
            asked.push(domain.to_owned());
        }
        let records = self.records.get(domain).cloned().unwrap_or_default();
        std::future::ready(Ok(records))
    }
}
