//! Stand-ins for the network, for tests that must never leave the machine:
//! [`MockSite`] for web servers, [`FakeMxResolver`] for DNS and
//! [`MapDialer`] for mail server connections, [`ScriptedConnectivity`] for
//! the network going up and down.

mod fake_mx;
mod map_dialer;
mod mock_site;
mod scripted_connectivity;
mod scripted_sleep;

pub use fake_mx::FakeMxResolver;
pub use map_dialer::MapDialer;
pub use mock_site::MockSite;
pub use scripted_connectivity::ScriptedConnectivity;
pub use scripted_sleep::ScriptedSleep;
