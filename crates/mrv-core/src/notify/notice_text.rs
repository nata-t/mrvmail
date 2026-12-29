//! The words of a new-mail notification (10.4.4): `_getAlertTitle` and
//! `_getAlertBody` of `MailNotificationManager.sys.mjs`.
use mrv_types::{AccountId, MessageId};
use serde::Serialize;
use unicode_segmentation::UnicodeSegmentation;

/// What the notice says about the newest message of a batch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeMessage {
    pub id: MessageId,
    /// The display name, or the address when there is none.
    pub sender: String,
    pub subject: String,
    pub preview: String,
}

/// One account's new mail, ready to be put into words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeSource {
    pub account: AccountId,
    pub account_name: String,
    pub count: usize,
    pub newest: NoticeMessage,
}

/// `notifications.show_sender`, `show_subject`, `show_preview` and
/// `preview_length` (`mail.biff.alert.*`: on, on, on, 40).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoticeOptions {
    pub show_sender: bool,
    pub show_subject: bool,
    pub show_preview: bool,
    pub preview_length: usize,
}

impl Default for NoticeOptions {
    fn default() -> Self {
        Self {
            show_sender: true,
            show_subject: true,
            show_preview: true,
            preview_length: 40,
        }
    }
}

// ANCHOR: new_mail_notice
/// A desktop notification for new mail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct NewMailNotice {
    pub account: AccountId,
    pub title: String,
    pub body: String,
    /// Set when the notice is about one message: a click opens it, and
    /// Phase 11.8.6 adds Mark as read and Delete.
    pub message: Option<MessageId>,
    /// `notifications.play_sound`: the app adds `sound-name` (10.4.6).
    pub play_sound: bool,
}
// ANCHOR_END: new_mail_notice

// ANCHOR: build_notice
/// "Work: 1 new message", then "subject from sender" and the preview cut
/// at a word boundary.
#[must_use]
pub fn build_notice(source: &NoticeSource, opts: &NoticeOptions) -> NewMailNotice {
    let noun = if source.count == 1 {
        "message"
    } else {
        "messages"
    };
    let title = format!("{}: {} new {noun}", source.account_name, source.count);
    let newest = &source.newest;
    let heading = match (opts.show_subject, opts.show_sender) {
        (true, true) => format!("{} from {}", newest.subject, newest.sender),
        (true, false) => newest.subject.clone(),
        (false, true) => newest.sender.clone(),
        (false, false) => String::new(),
    };
    let preview = if opts.show_preview {
        cut_preview(&newest.preview, opts.preview_length)
    } else {
        String::new()
    };
    let body = [heading, preview]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");
    NewMailNotice {
        account: source.account,
        title,
        body,
        message: (source.count == 1).then_some(newest.id),
        play_sound: false,
    }
}
// ANCHOR_END: build_notice

// ANCHOR: cut_preview
/// The preview up to the first word that starts after `limit` characters,
/// trimmed, with "…"; whole when no word starts that late.
#[must_use]
pub fn cut_preview(preview: &str, limit: usize) -> String {
    let mut chars = 0;
    for (byte, segment) in preview.split_word_bound_indices() {
        let is_word = segment.chars().any(char::is_alphanumeric);
        if is_word && chars > limit {
            return format!("{}…", preview[..byte].trim_end());
        }
        chars += segment.chars().count();
    }
    preview.to_owned()
}
// ANCHOR_END: cut_preview

#[cfg(test)]
#[path = "notice_text_tests.rs"]
mod tests;
