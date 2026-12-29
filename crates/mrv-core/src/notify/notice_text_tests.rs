//! Titles, header lines and preview cuts.
use mrv_types::{AccountId, MessageId};

use super::*;

fn source(count: usize, preview: &str) -> NoticeSource {
    NoticeSource {
        account: AccountId(1),
        account_name: "Work".into(),
        count,
        newest: NoticeMessage {
            id: MessageId(7),
            sender: "Ada Lovelace".into(),
            subject: "Notes on the engine".into(),
            preview: preview.into(),
        },
    }
}

#[test]
fn one_message_names_it_and_carries_its_id() {
    let notice = build_notice(&source(1, "Short."), &NoticeOptions::default());
    assert_eq!(notice.title, "Work: 1 new message");
    assert_eq!(
        notice.body,
        "Notes on the engine from Ada Lovelace\n\nShort."
    );
    assert_eq!(notice.message, Some(MessageId(7)));
}

#[test]
fn several_messages_are_counted_and_carry_no_id() {
    let notice = build_notice(&source(3, "x"), &NoticeOptions::default());
    assert_eq!(notice.title, "Work: 3 new messages");
    assert_eq!(notice.message, None);
}

#[test]
fn the_options_choose_the_header_line_and_the_preview() {
    let quiet = NoticeOptions {
        show_sender: false,
        show_preview: false,
        ..NoticeOptions::default()
    };
    assert_eq!(
        build_notice(&source(1, "x"), &quiet).body,
        "Notes on the engine"
    );
    let sender_only = NoticeOptions {
        show_subject: false,
        show_sender: true,
        ..quiet
    };
    assert_eq!(
        build_notice(&source(1, "x"), &sender_only).body,
        "Ada Lovelace"
    );
}

#[test]
fn a_preview_is_cut_at_the_first_word_past_the_limit() {
    let text = "The analytical engine weaves algebraic patterns just as the loom weaves";
    assert_eq!(
        cut_preview(text, 40),
        "The analytical engine weaves algebraic patterns…"
    );
    assert_eq!(cut_preview("Short enough.", 40), "Short enough.");
}

#[test]
fn a_cjk_preview_is_cut_between_characters() {
    let text = "解析機関は代数的な模様を織る。ジャカード織機が花や葉を織るように、解析機関は数式を織りなす。";
    let cut = cut_preview(text, 10);
    assert!(cut.ends_with('…'));
    assert!(cut.chars().count() <= 13, "{cut}");
    assert!(text.starts_with(cut.trim_end_matches('…')));
}
