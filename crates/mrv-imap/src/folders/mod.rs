mod list;
mod mutf7;
mod namespace;
mod remote_mailbox;
mod tree;
mod zimbra;

pub use list::ListPlan;
pub use mutf7::{decode as decode_mailbox_name, encode as encode_mailbox_name};
pub use namespace::{Namespace, NamespaceKind, NamespaceList};
pub use remote_mailbox::RemoteMailbox;
pub use tree::build_folder_tree;
pub use zimbra::list_subscribed_is_broken;
