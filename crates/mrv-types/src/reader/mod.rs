mod attachments;
mod message_detail;
mod remote_content;
mod thread_detail;

pub use attachments::{OpenAttachmentOutcome, SavedAttachments};
pub use message_detail::{
    AttachmentView, BodyAvailability, BodyInfo, BodyKind, EmailAddress, HeaderView, MessageDetail,
    MessageInfo, PartOutline, RemoteSummary,
};
pub use remote_content::{RemotePermissionView, RemoteScope};
pub use thread_detail::ThreadDetail;
