use std::future::Future;

use hickory_resolver::TokioResolver;
use hickory_resolver::net::NetError;
use hickory_resolver::proto::rr::RData;

/// One MX record: lower preferences are tried first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MxRecord {
    pub preference: u16,
    /// Lowercase, without the trailing dot; empty for a "null MX" (`.`).
    pub host: String,
}

/// Why an MX lookup failed.
#[derive(Debug, thiserror::Error)]
pub enum DnsError {
    /// The system's resolver settings couldn't be read.
    #[error("couldn't set up DNS: {0}")]
    Setup(#[source] NetError),

    #[error("couldn't look up {domain}")]
    Lookup {
        domain: String,
        #[source]
        source: NetError,
    },

    /// The domain has no MX record that names a host.
    #[error("{domain} has no MX host")]
    NoMxHost { domain: String },
}

// ANCHOR: mx_resolver
/// Looks up MX records. The real one asks DNS; tests use a fake.
pub trait MxResolver: Send + Sync {
    /// The domain's MX records, in no particular order; empty if it has none.
    fn mx(&self, domain: &str) -> impl Future<Output = Result<Vec<MxRecord>, DnsError>> + Send;
}
// ANCHOR_END: mx_resolver

/// [`MxResolver`] on `hickory-resolver`, with the system's settings
/// (`/etc/resolv.conf` on Linux).
#[derive(Clone)]
pub struct HickoryMxResolver {
    resolver: TokioResolver,
}

impl HickoryMxResolver {
    /// A resolver with the system's name servers.
    ///
    /// # Errors
    ///
    /// [`DnsError::Setup`] when the system configuration can't be read.
    pub fn from_system() -> Result<Self, DnsError> {
        let resolver = TokioResolver::builder_tokio()
            .map_err(DnsError::Setup)?
            .build()
            .map_err(DnsError::Setup)?;
        Ok(Self { resolver })
    }
}

impl MxResolver for HickoryMxResolver {
    async fn mx(&self, domain: &str) -> Result<Vec<MxRecord>, DnsError> {
        // A final dot makes the name absolute, so no search domain is tried.
        let name = format!("{}.", domain.trim_end_matches('.'));
        match self.resolver.mx_lookup(name).await {
            Ok(lookup) => Ok(lookup
                .answers()
                .iter()
                .filter_map(|record| match &record.data {
                    RData::MX(mx) => Some(MxRecord {
                        preference: mx.preference,
                        host: mx.exchange.to_ascii().trim_end_matches('.').to_lowercase(),
                    }),
                    _ => None,
                })
                .collect()),
            Err(error) if error.is_no_records_found() => Ok(Vec::new()),
            Err(source) => Err(DnsError::Lookup {
                domain: domain.to_owned(),
                source,
            }),
        }
    }
}

// ANCHOR: best_mx_host
/// The MX host with the lowest preference; the first one listed wins a tie
/// (`getMX`, whose sort meant to do this).
///
/// # Errors
///
/// The lookup's error, or [`DnsError::NoMxHost`] when no record names a host.
pub async fn best_mx_host(resolver: &impl MxResolver, domain: &str) -> Result<String, DnsError> {
    let records = resolver.mx(domain).await?;
    records
        .into_iter()
        .filter(|record| !record.host.is_empty())
        .min_by_key(|record| record.preference)
        .map(|record| record.host)
        .ok_or_else(|| DnsError::NoMxHost {
            domain: domain.to_owned(),
        })
}
// ANCHOR_END: best_mx_host

#[cfg(test)]
#[path = "mx_tests.rs"]
mod tests;
