//! Live views: the message list's queries, after Thunderbird's Panorama
//! `LiveView` (`TB/mailnews/db/panorama/src/LiveView.cpp`), decision 0018.

mod filter;
mod order_query;

pub use filter::{MessageMeta, ViewFilter};
pub use order_query::key_query;
