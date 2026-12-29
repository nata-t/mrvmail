#[cfg(test)]
mod discovery_tests;
#[cfg(test)]
mod gmail_inbox_tests;
mod list;
mod mutf7;
mod namespace;
mod remote_mailbox;
mod special_names;
mod special_use;
mod status;
mod trash;
mod tree;
mod zimbra;

pub use list::ListPlan;
pub use mutf7::{decode as decode_mailbox_name, encode as encode_mailbox_name};
pub use namespace::{Namespace, NamespaceKind, NamespaceList};
pub use remote_mailbox::RemoteMailbox;
pub use special_names::{RoleChoices, assign_special_roles};
pub use special_use::folder_flags_for;
pub use status::{MailboxStatus, StatusItems, status};
pub use tree::build_folder_tree;
pub use zimbra::list_subscribed_is_broken;
