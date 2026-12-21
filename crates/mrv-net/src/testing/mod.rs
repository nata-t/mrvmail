//! Stand-ins for the network, for tests that must never leave the machine:
//! [`MockSite`] for web servers and [`FakeMxResolver`] for DNS.

mod fake_mx;
mod mock_site;

pub use fake_mx::FakeMxResolver;
pub use mock_site::MockSite;
