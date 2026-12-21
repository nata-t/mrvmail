//! Reading IMAP command lines.

/// `tag COMMAND rest`, with the command uppercased.
pub(super) fn split_command(line: &str) -> Option<(&str, String, &str)> {
    let (tag, after) = line.split_once(' ')?;
    let (command, rest) = after.split_once(' ').unwrap_or((after, ""));
    (!tag.is_empty() && !command.is_empty()).then(|| (tag, command.to_uppercase(), rest))
}

/// IMAP arguments: atoms and quoted strings with `\"` and `\\` escapes.
pub(super) fn imap_args(rest: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut chars = rest.chars();
    while let Some(first) = chars.next() {
        match first {
            ' ' => {}
            '"' => args.push(quoted(&mut chars)),
            _ => {
                let tail: String = chars.by_ref().take_while(|&c| c != ' ').collect();
                args.push(format!("{first}{tail}"));
            }
        }
    }
    args
}

/// The rest of a quoted string whose opening quote was read.
fn quoted(chars: &mut impl Iterator<Item = char>) -> String {
    let mut arg = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => break,
            '\\' => arg.extend(chars.next()),
            _ => arg.push(c),
        }
    }
    arg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_split_into_tag_name_and_rest() {
        assert_eq!(
            split_command("a1 login user pass"),
            Some(("a1", "LOGIN".into(), "user pass"))
        );
        assert_eq!(split_command("a2 noop"), Some(("a2", "NOOP".into(), "")));
        assert_eq!(split_command("lonely"), None);
    }

    #[test]
    fn arguments_may_be_quoted() {
        assert_eq!(
            imap_args(r#"alice "pa ss\"word""#),
            vec!["alice".to_owned(), r#"pa ss"word"#.to_owned()]
        );
    }
}
