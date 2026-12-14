use super::date::{parse_date, received_date};
use super::decode::decode_value;
use super::message_ids::parse_identification_fields;
use super::raw::{RawField, split_fields};
use super::{ParsedHeaders, Priority};

/// Raw values gathered in one pass; decoding waits for the charset.
#[derive(Default)]
struct Collected {
    out: ParsedHeaders,
    sender: Option<Vec<u8>>,
    from_seen: bool,
    to: Vec<Vec<u8>>,
    cc: Vec<Vec<u8>>,
    bcc: Vec<Vec<u8>>,
    subject: Option<Vec<u8>>,
    reply_to: Option<Vec<u8>>,
    newsgroups: Option<String>,
}

// ANCHOR: parse_headers
/// Reads the fields the database stores from a message's header block,
/// following Thunderbird's `ParseRawMailHeaders` (`TB/mailnews/base/src/
/// MailHeaderParsing.cpp`). It never fails: missing or broken fields are
/// `None`.
#[must_use]
pub fn parse_headers(raw: &[u8]) -> ParsedHeaders {
    let mut c = Collected::default();
    for field in split_fields(raw) {
        collect(&mut c, &field);
    }
    finish(c)
}
// ANCHOR_END: parse_headers

fn collect(c: &mut Collected, field: &RawField<'_>) {
    let name = field.name.to_ascii_lowercase();
    let value = &field.value;
    let text = || String::from_utf8_lossy(value).into_owned();
    match name.as_slice() {
        b"from" => (c.sender, c.from_seen) = (Some(value.clone()), true),
        b"sender" if !c.from_seen => c.sender = Some(value.clone()),
        b"to" => c.to.push(value.clone()),
        b"cc" => c.cc.push(value.clone()),
        b"bcc" => c.bcc.push(value.clone()),
        b"subject" => c.subject = Some(value.clone()),
        b"reply-to" => c.reply_to = Some(value.clone()),
        b"newsgroups" => c.newsgroups = Some(text()),
        b"content-type" => content_type(&mut c.out, &text()),
        b"date" => c.out.date = parse_date(&text()),
        b"received" if c.out.received_date.is_none() => {
            c.out.received_date = received_date(&text());
        }
        b"message-id" => c.out.message_id = parse_identification_fields(&text()).into_iter().next(),
        b"references" => c.out.references = parse_identification_fields(&text()),
        b"in-reply-to" if c.out.references.is_empty() => {
            c.out.references = parse_identification_fields(&text())
                .into_iter()
                .take(1)
                .collect();
        }
        b"priority" | b"x-priority" => c.out.priority = Some(Priority::from_header(&text())),
        b"x-account-key" => c.out.account_key = Some(text()),
        b"x-mozilla-keys" => c.out.keywords = Some(text()),
        b"x-mozilla-status" => c.out.mozilla_status = Some(text()),
        b"x-mozilla-status2" => c.out.mozilla_status2 = Some(text()),
        b"status" => c.out.status = Some(text()),
        _ => {}
    }
}

/// `type/subtype; charset=…`: records the charset and the attachment hint.
fn content_type(out: &mut ParsedHeaders, value: &str) {
    let mut parts = value.split(';');
    let mime_type = parts.next().unwrap_or_default().trim();
    out.has_attachment_hint |= mime_type.eq_ignore_ascii_case("multipart/mixed");
    for param in parts {
        let Some((key, val)) = param.split_once('=') else {
            continue;
        };
        if key.trim().eq_ignore_ascii_case("charset") {
            let val = val.trim().trim_matches('"').trim();
            out.charset = (!val.is_empty()).then(|| val.to_owned());
        }
    }
}

fn finish(c: Collected) -> ParsedHeaders {
    let mut out = c.out;
    let charset = out.charset.clone();
    let decode = |raw: &[u8]| decode_value(raw, charset.as_deref());
    let join = |values: &[Vec<u8>]| (!values.is_empty()).then(|| decode(&values.join(&b","[..])));
    out.sender = c.sender.as_deref().map(decode);
    out.subject = c.subject.as_deref().map(decode);
    out.reply_to = c.reply_to.as_deref().map(decode);
    out.cc_list = join(&c.cc);
    out.bcc_list = join(&c.bcc);
    out.recipients = join(&c.to).or_else(|| out.cc_list.clone()).or_else(|| {
        let groups = c.newsgroups?;
        groups.split(',').next().map(|g| g.trim().to_owned())
    });
    if let Some(own) = &out.message_id {
        out.references.retain(|r| r != own);
    }
    out
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
