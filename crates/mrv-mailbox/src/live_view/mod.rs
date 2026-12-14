//! Live views: the message list's queries, after Thunderbird's Panorama
//! `LiveView` (`TB/mailnews/db/panorama/src/LiveView.cpp`), decision 0018.

mod filter;

pub use filter::{MessageMeta, ViewFilter};
