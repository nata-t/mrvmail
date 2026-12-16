use mail_parser::{AddressList, Message};
use mrv_types::{EmailAddress, HeaderView};

// ANCHOR: header_view
/// The header fields of `message` for the reader. `date` is the stored date
/// (the Date header or its fallback) in milliseconds, so the reader and the
/// list agree.
#[must_use]
pub fn header_view(message: &Message<'_>, date: i64) -> HeaderView {
    let root = message.root();
    HeaderView {
        subject: root.subject().map(str::to_owned),
        from: addresses(root.from()),
        to: addresses(root.to()),
        cc: addresses(root.cc()),
        bcc: addresses(root.bcc()),
        reply_to: addresses(root.reply_to()),
        date,
    }
}
// ANCHOR_END: header_view

/// Every mailbox of an address header, group members included.
#[must_use]
pub fn addresses(list: Option<AddressList<'_>>) -> Vec<EmailAddress> {
    let Some(list) = list else {
        return Vec::new();
    };
    list.mailboxes()
        .filter_map(|mailbox| {
            Some(EmailAddress {
                name: mailbox.name().map(str::to_owned).filter(|n| !n.is_empty()),
                address: mailbox.address()?.to_owned(),
            })
        })
        .collect()
}
