//! Which commands each connection state accepts (`IMAP_RFC3501_handler`
//! `_enabledCommands`, RFC 3501 §3).
use imap_codec::imap_types::command::CommandBody;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum State {
    NotAuthenticated,
    Authenticated,
    Selected { mailbox: String, read_only: bool },
}

const ANY_STATE: &[&str] = &["CAPABILITY", "NOOP", "LOGOUT", "ID", "ENABLE"];
const NOT_AUTHENTICATED: &[&str] = &["STARTTLS", "AUTHENTICATE", "LOGIN"];
const AUTHENTICATED: &[&str] = &[
    "SELECT",
    "EXAMINE",
    "CREATE",
    "DELETE",
    "RENAME",
    "SUBSCRIBE",
    "UNSUBSCRIBE",
    "LIST",
    "LSUB",
    "STATUS",
    "APPEND",
    "NAMESPACE",
    "IDLE",
    "COMPRESS",
];
const SELECTED: &[&str] = &[
    "CHECK", "CLOSE", "UNSELECT", "EXPUNGE", "SEARCH", "FETCH", "STORE", "COPY", "MOVE",
];

impl State {
    /// `true` when `body` may run now. Extensions add their commands to
    /// these lists by name.
    pub(crate) fn allows(&self, body: &CommandBody<'_>) -> bool {
        let name = body.name();
        let in_list = |list: &[&str]| list.contains(&name);
        match self {
            Self::NotAuthenticated => in_list(ANY_STATE) || in_list(NOT_AUTHENTICATED),
            Self::Authenticated => in_list(ANY_STATE) || in_list(AUTHENTICATED),
            Self::Selected { .. } => {
                in_list(ANY_STATE) || in_list(AUTHENTICATED) || in_list(SELECTED)
            }
        }
    }

    /// RFC 3501 §6.1.1: the number Thunderbird's fake puts in its BAD text.
    pub(crate) fn number(&self) -> u8 {
        match self {
            Self::NotAuthenticated => 0,
            Self::Authenticated => 1,
            Self::Selected { .. } => 2,
        }
    }
}
