//! Port of Thunderbird's `mailnews/mime/test/unit/test_trailingBlankLines.js`:
//! a long run of empty lines at the end of a plain-text body collapses to one
//! break, while empty lines inside the text stay. Each scenario runs fixed and
//! flowed, as there. The "pref off" scenario isn't ported: we always trim.
#![allow(clippy::unwrap_used)]

use mrv_mime::{fixed_lines, plain_to_html, unflow};

fn render(body: &str, flowed: bool) -> String {
    let paragraphs = if flowed {
        unflow(body, false)
    } else {
        fixed_lines(body)
    };
    plain_to_html(&paragraphs)
}

/// Line breaks at the very end of the rendered body.
fn trailing_breaks(html: &str) -> usize {
    let mut rest = html
        .trim_end_matches("</div>")
        .trim_end_matches("</blockquote>");
    let mut count = 0;
    while let Some(shorter) = rest.strip_suffix("<br>") {
        count += 1;
        rest = shorter;
    }
    count
}

/// Line breaks between two pieces of text.
fn breaks_between(html: &str, before: &str, after: &str) -> usize {
    let start = html.find(before).unwrap() + before.len();
    let end = start + html[start..].find(after).unwrap();
    html[start..end].matches("<br>").count()
}

fn padded(text: &str) -> String {
    format!("{text}{}", "\r\n".repeat(100))
}

#[test]
fn trailing_run_collapses() {
    for flowed in [false, true] {
        let html = render(&padded("Net pay is ready.\r\n"), flowed);
        assert!(html.contains("Net pay is ready."));
        assert_eq!(trailing_breaks(&html), 1, "flowed: {flowed}");
    }
}

#[test]
fn mid_line_body_gains_a_break() {
    for flowed in [false, true] {
        let html = render("No newline at the end of this body.", flowed);
        assert_eq!(trailing_breaks(&html), 1, "flowed: {flowed}");
    }
}

#[test]
fn interior_blank_lines_kept() {
    for flowed in [false, true] {
        let html = render(&padded("First line.\r\n\r\n\r\nSecond line.\r\n"), flowed);
        assert_eq!(breaks_between(&html, "First line.", "Second line."), 3);
        assert_eq!(trailing_breaks(&html), 1, "flowed: {flowed}");
    }
}

#[test]
fn trailing_blanks_after_quote_close_the_quote() {
    let html = render(&padded("> Quoted line.\r\n"), false);
    assert!(html.contains("</blockquote>"));
    assert!(trailing_breaks(&html) <= 2);
}

/// The body of the unobtrusive-signature message: interior gaps survive.
#[test]
fn signed_body_keeps_interior_gaps() {
    let body =
        padded("First line.\r\n\r\nSecond line.\r\n\r\nThird line.\r\n\r\n\r\nFourth line.\r\n");
    for flowed in [false, true] {
        let html = render(&body, flowed);
        assert_eq!(breaks_between(&html, "Third line.", "Fourth line."), 3);
        assert_eq!(trailing_breaks(&html), 1);
    }
}
