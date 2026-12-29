//! New-mail notifications (Phase 10.4): which messages, and the text.
mod new_mail_rules;

pub use new_mail_rules::{
    JUNK_SCORE, NotifyBatch, NotifyFolder, NotifyInput, NotifyMessage, notifiable_messages,
};
