//! Making HTML mail safe to show: an allow-list of tags and attributes,
//! filtered CSS, and rewritten URLs that count every remote resource.

mod css_filter;
mod policy;
mod remote;
mod url_rewrite;

use std::sync::Arc;

use ammonia::UrlRelative;

pub use css_filter::filter_css;
use css_filter::filter_css_with;
pub use policy::email_policy;
pub use remote::{RemoteResources, remote_host};
pub use url_rewrite::{CidMap, UrlRewriter};

/// What `sanitize_html` needs to know about the message.
#[derive(Debug, Clone, Default)]
pub struct SanitizeContext {
    /// Where each `cid:` reference points.
    pub cids: CidMap,
}

/// HTML that is safe to put in the message frame, and the remote resources
/// it refers to (blocked by the frame's CSP until the user allows them).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SanitizedHtml {
    pub html: String,
    pub remote: RemoteResources,
}

// ANCHOR: sanitize_html
/// Cleans an HTML body: `email_policy`'s allow-list, then every URL through
/// [`UrlRewriter`] (relative URLs reach it too, and it drops them) and every
/// stylesheet, attribute or `<style>` element, through `filter_css`.
#[must_use]
pub fn sanitize_html(html: &str, ctx: &SanitizeContext) -> SanitizedHtml {
    let rewriter = Arc::new(UrlRewriter::new(ctx.cids.clone()));
    let filter = Arc::clone(&rewriter);
    let cleaned = email_policy()
        .url_relative(UrlRelative::PassThrough)
        .attribute_filter(move |element, attribute, value| {
            filter.attribute(element, attribute, value)
        })
        .clean(html)
        .to_string();
    let html = filter_style_elements(&cleaned, &rewriter);
    SanitizedHtml {
        html,
        remote: rewriter.remote(),
    }
}
// ANCHOR_END: sanitize_html

/// Runs the text of each `<style>` element through the CSS filter.
///
/// The input is `ammonia`'s output: attribute values are always quoted
/// with `"` (and may hold a raw `<`), text outside tags never holds `<`,
/// and a `<style>` element's text never holds `</style`. So a start tag is
/// a `<` outside any quoted value, and a style element runs to the next
/// `</style>`.
fn filter_style_elements(html: &str, rewriter: &UrlRewriter) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some((tag_start, tag_end)) = next_tag(rest) {
        out.push_str(&rest[..tag_end]);
        let tag = &rest[tag_start..tag_end];
        rest = &rest[tag_end..];
        if !is_style_start(tag) {
            continue;
        }
        let close = rest.find("</style>").unwrap_or(rest.len());
        out.push_str(&filter_css_with(&rest[..close], &mut |url| {
            rewriter.css_url(url)
        }));
        rest = &rest[close..];
    }
    out.push_str(rest);
    out
}

/// The byte range of the next tag, `<` to just past its `>`.
fn next_tag(html: &str) -> Option<(usize, usize)> {
    let start = html.find('<')?;
    let mut quoted = false;
    for (i, c) in html[start..].char_indices() {
        match c {
            '"' => quoted = !quoted,
            '>' if !quoted => return Some((start, start + i + 1)),
            _ => {}
        }
    }
    None
}

fn is_style_start(tag: &str) -> bool {
    tag.strip_prefix("<style")
        .is_some_and(|rest| rest.starts_with(['>', ' ']))
}

#[cfg(test)]
#[path = "sanitize_tests.rs"]
mod tests;
