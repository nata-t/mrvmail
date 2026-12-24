//! Splitting a raw command line into arguments: atoms, quoted strings
//! (unescaped) and parenthesized lists (kept whole, without the parens).
pub(crate) fn arguments(line: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut chars = line.trim_end().chars().peekable();
    while let Some(&c) = chars.peek() {
        match c {
            ' ' => drop(chars.next()),
            '"' => {
                chars.next();
                let mut arg = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => arg.extend(chars.next()),
                        _ => arg.push(c),
                    }
                }
                args.push(arg);
            }
            '(' => {
                chars.next();
                args.push(chars.by_ref().take_while(|&c| c != ')').collect());
            }
            _ => {
                let mut arg = String::new();
                while let Some(&c) = chars.peek().filter(|&&c| c != ' ') {
                    arg.push(c);
                    chars.next();
                }
                args.push(arg);
            }
        }
    }
    args
}

#[cfg(test)]
mod tests {
    use super::arguments;

    #[test]
    fn atoms_strings_and_lists() {
        let args = arguments(
            "M5 LIST (SUBSCRIBED) \"\" \"a \\\"b\\\"*\" RETURN (SUBSCRIBED SPECIAL-USE)\r\n",
        );
        assert_eq!(
            args,
            [
                "M5",
                "LIST",
                "SUBSCRIBED",
                "",
                "a \"b\"*",
                "RETURN",
                "SUBSCRIBED SPECIAL-USE"
            ]
        );
    }
}
