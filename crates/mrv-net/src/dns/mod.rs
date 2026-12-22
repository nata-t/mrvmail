//! DNS: MX lookups behind a trait, and registrable domains from the public
//! suffix list (`DNS.sys.mjs`, `Services.eTLD`).

mod base_domain;
mod lazy;
mod mx;

pub use base_domain::{next_subdomain, registrable_domain};
pub use lazy::LazyMxResolver;
pub use mx::{DnsError, HickoryMxResolver, MxRecord, MxResolver, best_mx_host};
