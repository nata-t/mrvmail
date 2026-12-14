mod info;
mod reader;

pub use info::flags_from_file_name;
pub use reader::{MaildirMessage, maildir_files, read_maildir_message};
