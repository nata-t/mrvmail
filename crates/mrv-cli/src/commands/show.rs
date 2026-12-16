use std::fmt::Write;

use mrv_core::{Core, CoreConfig};
use mrv_types::{BodyKind, EmailAddress, MessageDetail, MessageId};

// ANCHOR: show
/// `mrv show <id> [--tree]`: a message's header fields, body choice and
/// attachments; with `--tree`, its numbered MIME parts.
pub async fn run(config: CoreConfig, id: i64, tree: bool) -> anyhow::Result<()> {
    let core = Core::open(config)?;
    let detail = core.mailbox().message_detail(MessageId(id)).await;
    core.shutdown()?;
    let detail = detail?;
    print!("{}", summary(&detail));
    if tree {
        print!("{}", part_tree(&detail));
    }
    Ok(())
}
// ANCHOR_END: show

fn summary(detail: &MessageDetail) -> String {
    let h = &detail.header;
    let body = match (detail.body.kind, &detail.body.part_id) {
        (BodyKind::Html, Some(part)) => format!("html, part {}", shown(part)),
        (BodyKind::Plain, Some(part)) => format!("plain text, part {}", shown(part)),
        _ => "none".to_owned(),
    };
    let mut text = String::new();
    let rows = [
        ("subject", h.subject.clone().unwrap_or_default()),
        ("from", list(&h.from)),
        ("to", list(&h.to)),
        ("cc", list(&h.cc)),
        ("body", body),
    ];
    for (label, value) in rows.iter().filter(|(_, v)| !v.is_empty()) {
        let _ = writeln!(text, "{label:<12}{value}");
    }
    for a in detail.attachments.iter().filter(|a| !a.is_inline) {
        let size = a.size.map_or_default(|s| format!(", {s} bytes"));
        let _ = writeln!(
            text,
            "{:<12}{} ({}{size}), part {}",
            "attachment", a.file_name, a.content_type, a.part_id
        );
    }
    text
}

/// One line per part: its number, indented by depth, then its type.
fn part_tree(detail: &MessageDetail) -> String {
    let mut text = String::from("parts\n");
    for part in &detail.part_outline {
        let indent = "  ".repeat(part.depth as usize + 1);
        let name = part
            .file_name
            .as_deref()
            .map_or_default(|n| format!(" \"{n}\""));
        let _ = writeln!(
            text,
            "{indent}{} {}{name} ({} bytes)",
            shown(&part.part_id),
            part.content_type,
            part.size
        );
    }
    text
}

/// The outermost message's empty number, shown so it can be seen.
fn shown(part_id: &str) -> &str {
    if part_id.is_empty() {
        "(root)"
    } else {
        part_id
    }
}

fn list(addresses: &[EmailAddress]) -> String {
    let one = |a: &EmailAddress| match &a.name {
        Some(name) => format!("{name} <{}>", a.address),
        None => a.address.clone(),
    };
    addresses.iter().map(one).collect::<Vec<_>>().join(", ")
}
