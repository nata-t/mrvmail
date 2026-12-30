//! Live views: the message list's queries, after Thunderbird's Panorama
//! `LiveView` (`TB/mailnews/db/panorama/src/LiveView.cpp`), decision 0018.

mod changes;
mod date_group;
mod fast_open;
mod filter;
mod keys;
mod order_query;
mod position;
mod registry;
mod view;
mod window;

pub(crate) use window::{MESSAGE_COLUMNS, message_row};

pub use changes::{COALESCE, ViewAwareEvents, ViewChanges};
pub use date_group::{DateGroup, date_group};
pub use fast_open::PREFIX_ROWS;
pub use filter::{MessageMeta, ViewFilter};
pub use keys::{Expansion, RowKey};
pub use order_query::key_query;
pub use registry::{LiveViews, MAX_OPEN_VIEWS};
pub use view::LiveView;
