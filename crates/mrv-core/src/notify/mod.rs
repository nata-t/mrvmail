//! New-mail notifications (Phase 10.4): which messages, and the text.
mod new_mail_load;
mod new_mail_rules;
mod notice_burst;
mod notice_text;
mod notifier;
mod unread_badge;

pub use new_mail_rules::{
    JUNK_SCORE, NotifyBatch, NotifyFolder, NotifyInput, NotifyMessage, notifiable_messages,
};
pub use notice_burst::{BURST, NoticeBursts};
pub use notice_text::{
    NewMailNotice, NoticeMessage, NoticeOptions, NoticeSource, build_notice, cut_preview,
};
pub(crate) use notifier::run_notifier;
