use mail_parser::MessageParser;

use super::header_view;

fn view(headers: &str, show_all: bool) -> mrv_types::HeaderView {
    let raw = format!("{headers}\r\n\r\nbody\r\n");
    let message = MessageParser::new().parse(raw.as_bytes()).unwrap();
    header_view(&message, 1_000, show_all)
}

fn addrs(list: &[mrv_types::EmailAddress]) -> Vec<&str> {
    list.iter().map(|a| a.address.as_str()).collect()
}

const EXPANDED: &str = "Subject: Plans\r\nFrom: Ana Lee <ana@x.example>\r\nTo: me@x.example, \"Bo\" <bo@x.example>\r\n\
     Cc: cy@x.example\r\nBcc: di@x.example\r\nNewsgroups: comp.mail, alt.test\r\n\
     Followup-To: comp.mail\r\nReferences: <a@x> <b@x>\r\nContent-Base: https://x.example/\r\n\
     List-Id: Team <team.x.example>\r\nUser-Agent: Mailer 1\r\nMessage-ID: <m@x>";

#[test]
fn the_expanded_addresses() {
    let v = view(EXPANDED, false);
    assert_eq!(v.subject.as_deref(), Some("Plans"));
    assert_eq!(v.from[0].name.as_deref(), Some("Ana Lee"));
    assert_eq!(addrs(&v.to), ["me@x.example", "bo@x.example"]);
    assert_eq!(addrs(&v.cc), ["cy@x.example"]);
    assert_eq!(addrs(&v.bcc), ["di@x.example"]);
}

#[test]
fn the_expanded_other_fields() {
    let v = view(EXPANDED, false);
    assert_eq!(v.newsgroups, ["comp.mail", "alt.test"]);
    assert_eq!(v.followup_to, ["comp.mail"]);
    assert_eq!(v.references, ["a@x", "b@x"]);
    assert_eq!(v.content_base.as_deref(), Some("https://x.example/"));
    assert_eq!(v.list_id.as_deref(), Some("Team <team.x.example>"));
    assert_eq!(v.date, 1_000);
    // Hidden unless all headers are shown.
    assert_eq!(
        (v.all_headers, v.user_agent, v.message_id),
        (false, None, None)
    );
}

#[test]
fn all_headers_adds_the_hidden_fields() {
    let v = view(
        "From: a@x.example\r\nSender: list@x.example\r\nIn-Reply-To: <p@x>\r\nMessage-ID: <m@x>\r\n\
         User-Agent: Mailer 1\r\nOrganization: Example Org",
        true,
    );
    assert!(v.all_headers);
    assert_eq!(addrs(&v.sender), ["list@x.example"]);
    assert_eq!(v.in_reply_to, ["p@x"]);
    assert_eq!(v.message_id.as_deref(), Some("m@x"));
    assert_eq!(v.user_agent.as_deref(), Some("Mailer 1"));
    assert_eq!(v.organization.as_deref(), Some("Example Org"));
}

#[test]
fn sender_in_from_is_dropped() {
    let v = view(
        "From: Ana <ANA@x.example>, b@x.example\r\nSender: ana@x.example",
        true,
    );
    assert_eq!(v.sender, []);
}

#[test]
fn reply_to_equal_to_from_or_to_is_dropped() {
    let same_as_from = view(
        "From: a@x.example\r\nTo: list@x.example\r\nReply-To: A <a@x.example>",
        false,
    );
    assert_eq!(same_as_from.reply_to, []);
    let same_as_to = view(
        "From: a@x.example\r\nTo: list@x.example\r\nReply-To: list@x.example",
        false,
    );
    assert_eq!(same_as_to.reply_to, []);
    let different = view(
        "From: a@x.example\r\nTo: list@x.example\r\nReply-To: b@x.example",
        false,
    );
    assert_eq!(addrs(&different.reply_to), ["b@x.example"]);
    // Without a To, Thunderbird doesn't compare, so Reply-To stays.
    let no_to = view("From: a@x.example\r\nReply-To: a@x.example", false);
    assert_eq!(addrs(&no_to.reply_to), ["a@x.example"]);
}
