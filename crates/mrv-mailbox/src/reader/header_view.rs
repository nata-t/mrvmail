use mail_parser::{AddressList, Headers, Message, TextList};
use mrv_types::{EmailAddress, HeaderView};

// ANCHOR: header_view
/// The header fields of `message` for the reader, with Thunderbird's two
/// clean-ups (`msgHdrView.js`): Sender is dropped when its mailbox is in
/// From, and Reply-To is dropped when it equals From or To. `date` is the
/// stored date in milliseconds, so the reader and the list agree. The
/// less common fields are filled only when `show_all` is set.
#[must_use]
pub fn header_view(message: &Message<'_>, date: i64, show_all: bool) -> HeaderView {
    let root = message.root();
    let headers = root.headers();
    let from = addresses(root.from());
    let to = addresses(root.to());
    let mut view = HeaderView {
        subject: root.subject().map(str::to_owned),
        reply_to: without_echo(addresses(root.reply_to()), &from, &to),
        cc: addresses(root.cc()),
        bcc: addresses(root.bcc()),
        newsgroups: comma_list(text(&headers, "Newsgroups")),
        followup_to: comma_list(text(&headers, "Followup-To")),
        references: ids(root.references()),
        content_base: text(&headers, "Content-Base"),
        tags: Vec::new(),
        list_id: text(&headers, "List-Id"),
        date,
        all_headers: show_all,
        from,
        to,
        ..HeaderView::default()
    };
    if show_all {
        view.sender = without_from(addresses(root.sender()), &view.from);
        view.in_reply_to = ids(root.in_reply_to());
        view.message_id = root.message_id().map(str::to_owned);
        view.user_agent = text(&headers, "User-Agent");
        view.organization = text(&headers, "Organization");
    }
    view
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

/// The lowercase mailboxes of a list, to compare as Thunderbird does with
/// `extractHeaderAddressMailboxes`.
fn mailboxes(list: &[EmailAddress]) -> Vec<String> {
    list.iter()
        .map(|a| a.address.to_ascii_lowercase())
        .collect()
}

/// Reply-To that only repeats From or To adds nothing.
fn without_echo(
    reply_to: Vec<EmailAddress>,
    from: &[EmailAddress],
    to: &[EmailAddress],
) -> Vec<EmailAddress> {
    let mine = mailboxes(&reply_to);
    let echoes = !mine.is_empty()
        && !from.is_empty()
        && !to.is_empty()
        && (mine == mailboxes(from) || mine == mailboxes(to));
    if echoes { Vec::new() } else { reply_to }
}

/// Sender whose mailbox is one of From's adds nothing.
fn without_from(sender: Vec<EmailAddress>, from: &[EmailAddress]) -> Vec<EmailAddress> {
    let from = mailboxes(from);
    let echoes = sender
        .first()
        .is_some_and(|s| from.contains(&s.address.to_ascii_lowercase()));
    if echoes { Vec::new() } else { sender }
}

/// A field as text: its decoded text, a text list joined, or (for fields
/// parsed as something else, such as `List-Id`) its raw value with
/// whitespace collapsed.
fn text(headers: &Headers<'_>, name: &str) -> Option<String> {
    let header = headers.get(name)?;
    let value = headers.value(name);
    let text = value
        .as_ref()
        .and_then(|v| v.as_text().map(str::to_owned))
        .or_else(|| {
            value
                .as_ref()?
                .as_text_list()
                .map(|l| l.iter().collect::<Vec<_>>().join(", "))
        })
        .unwrap_or_else(|| String::from_utf8_lossy(header.raw_value()).into_owned());
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(text).filter(|t| !t.is_empty())
}

fn comma_list(text: Option<String>) -> Vec<String> {
    text.map_or_default(|t| {
        t.split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect()
    })
}

fn ids(list: Option<TextList<'_>>) -> Vec<String> {
    list.map_or_default(|list| list.iter().map(str::to_owned).collect())
}

#[cfg(test)]
#[path = "header_view_tests.rs"]
mod tests;
