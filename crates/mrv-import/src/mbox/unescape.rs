// ANCHOR: unescape
/// mboxrd quoting: a body line `>From `, `>>From `, … loses one `>`, so a
/// line that really began `From ` (written as `>From `) reads back as it was.
/// Any other line comes back unchanged.
#[must_use]
pub fn unescape_line(line: &[u8]) -> &[u8] {
    let quotes = line.iter().take_while(|&&b| b == b'>').count();
    if quotes > 0 && line[quotes..].starts_with(b"From ") {
        &line[1..]
    } else {
        line
    }
}
// ANCHOR_END: unescape

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_one_quote_before_from() {
        assert_eq!(unescape_line(b">From x\r\n"), b"From x\r\n");
        assert_eq!(unescape_line(b">>>From \r\n"), b">>From \r\n");
    }

    #[test]
    fn leaves_other_lines_alone() {
        for line in [
            &b">Also\r\n"[..],
            b"> From \r\n",
            b">>>>",
            b"From \r\n",
            b" From x",
        ] {
            assert_eq!(unescape_line(line), line);
        }
    }
}
