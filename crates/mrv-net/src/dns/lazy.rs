use tokio::sync::OnceCell;

use super::mx::{DnsError, HickoryMxResolver, MxRecord, MxResolver};

// ANCHOR: lazy_mx_resolver
/// An [`MxResolver`] built on its first lookup, so a missing or unreadable
/// system DNS configuration never stops the app from starting. A failed
/// build fails only that lookup (discovery then skips the MX source, as
/// `fetchConfigForMX` does when `DNS.mx` throws) and is tried again on the
/// next one.
pub struct LazyMxResolver<R: MxResolver = HickoryMxResolver> {
    build: fn() -> Result<R, DnsError>,
    resolver: OnceCell<R>,
}

impl LazyMxResolver {
    /// A resolver with the system's name servers, read when first needed.
    #[must_use]
    pub fn system() -> Self {
        Self::new(HickoryMxResolver::from_system)
    }
}

impl<R: MxResolver> LazyMxResolver<R> {
    /// A resolver that calls `build` on its first lookup.
    #[must_use]
    pub fn new(build: fn() -> Result<R, DnsError>) -> Self {
        Self {
            build,
            resolver: OnceCell::new(),
        }
    }

    async fn resolver(&self) -> Result<&R, DnsError> {
        self.resolver
            .get_or_try_init(|| async { (self.build)() })
            .await
            .inspect_err(|error| tracing::warn!(%error, "DNS isn't set up; skipping the MX lookup"))
    }
}
// ANCHOR_END: lazy_mx_resolver

impl<R: MxResolver> MxResolver for LazyMxResolver<R> {
    async fn mx(&self, domain: &str) -> Result<Vec<MxRecord>, DnsError> {
        self.resolver().await?.mx(domain).await
    }
}

#[cfg(test)]
#[path = "lazy_tests.rs"]
mod tests;
