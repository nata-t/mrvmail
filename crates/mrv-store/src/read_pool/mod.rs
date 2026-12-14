//! Read-only connections for queries, used alongside the writer actor
//! (decision 0015).

mod collation;
mod pool;

pub use collation::{compare_locale, register_locale_collation};
pub use pool::{READERS, ReadPool};

#[cfg(test)]
#[path = "read_pool_tests.rs"]
mod tests;
