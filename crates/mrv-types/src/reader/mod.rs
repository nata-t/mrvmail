mod attachments;
mod message_detail;
mod remote_content;

pub use attachments::{OpenAttachmentOutcome, SavedAttachments};
pub use message_detail::{
    AttachmentView, BodyInfo, BodyKind, EmailAddress, HeaderView, MessageDetail, PartOutline,
    RemoteSummary,
};
pub use remote_content::{RemotePermissionView, RemoteScope};
