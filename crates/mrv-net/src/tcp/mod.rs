//! Socket options for mail connections.
mod keepalive;

pub use keepalive::{KEEPALIVE_IDLE, KEEPALIVE_INTERVAL, set_keepalive};
