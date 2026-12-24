mod mutf7;
mod namespace;

pub use mutf7::{decode as decode_mailbox_name, encode as encode_mailbox_name};
pub use namespace::{Namespace, NamespaceKind, NamespaceList};
