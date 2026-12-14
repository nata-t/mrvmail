//! Live views: the message list's queries, after Thunderbird's Panorama
//! `LiveView` (`TB/mailnews/db/panorama/src/LiveView.cpp`), decision 0018.

mod changes;
mod date_group;
mod filter;
mod keys;
mod order_query;
mod registry;
mod view;
mod window;

pub use changes::{COALESCE, ViewAwareEvents, ViewChanges};
pub use date_group::{DateGroup, date_group};
pub use filter::{MessageMeta, ViewFilter};
pub use keys::{Expansion, RowKey};
pub use order_query::key_query;
pub use registry::{LiveViews, MAX_OPEN_VIEWS};
pub use view::LiveView;
