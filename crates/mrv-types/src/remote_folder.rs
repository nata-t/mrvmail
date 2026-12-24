use crate::FolderFlags;

/// A folder as a mail server reports it: what folder sync compares with the
/// local `folders` table (8.6). Paths are the server's own names, used in
/// commands; `name` is the last level, decoded for people.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteFolder {
    pub remote_path: String,
    pub name: String,
    pub parent_path: Option<String>,
    pub delimiter: Option<char>,
    pub flags: FolderFlags,
    pub subscribed: bool,
}
