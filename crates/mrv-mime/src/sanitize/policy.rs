use std::collections::{HashMap, HashSet};

use ammonia::{Builder, UrlRelative};

/// Tags mail commonly uses for layout and text. Absent on purpose:
/// `script`, `iframe`, `frame`, `object`, `embed`, `form` and its controls,
/// `base`, `meta`, `link` and `svg`.
const TAGS: &[&str] = &[
    "a",
    "abbr",
    "address",
    "audio",
    "b",
    "bdi",
    "bdo",
    "big",
    "blockquote",
    "br",
    "caption",
    "center",
    "cite",
    "code",
    "col",
    "colgroup",
    "dd",
    "del",
    "details",
    "dfn",
    "div",
    "dl",
    "dt",
    "em",
    "figcaption",
    "figure",
    "font",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "hr",
    "i",
    "img",
    "ins",
    "kbd",
    "li",
    "mark",
    "ol",
    "p",
    "picture",
    "pre",
    "q",
    "s",
    "samp",
    "small",
    "source",
    "span",
    "strike",
    "strong",
    "style",
    "sub",
    "summary",
    "sup",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "tr",
    "tt",
    "u",
    "ul",
    "var",
    "video",
    "wbr",
];

/// Whether the policy keeps `tag`.
#[must_use]
pub fn is_allowed_tag(tag: &str) -> bool {
    TAGS.contains(&tag)
}

/// Attributes allowed on every tag: presentation only.
const GENERIC_ATTRIBUTES: &[&str] = &[
    "style",
    "class",
    "dir",
    "lang",
    "title",
    "align",
    "valign",
    "width",
    "height",
    "bgcolor",
    "color",
    "border",
    "cellpadding",
    "cellspacing",
    "face",
    "size",
];

/// Attributes allowed on one tag. URL-valued ones (`href`, `src`,
/// `srcset`, `background`, `poster`) pass through `url_rewrite` too.
const TAG_ATTRIBUTES: &[(&str, &[&str])] = &[
    ("a", &["href", "name"]),
    ("img", &["src", "srcset", "alt"]),
    ("source", &["src", "srcset", "type", "media"]),
    ("video", &["src", "poster", "controls"]),
    ("audio", &["src", "controls"]),
    ("table", &["background", "summary"]),
    ("td", &["background", "colspan", "rowspan", "nowrap"]),
    (
        "th",
        &["background", "colspan", "rowspan", "nowrap", "scope"],
    ),
    ("col", &["span"]),
    ("colgroup", &["span"]),
    ("ol", &["start", "type", "reversed"]),
    ("li", &["value"]),
    ("blockquote", &["cite", "type"]),
];

/// Schemes a URL attribute may keep. `data:` is narrowed to images, and
/// `cid:` is rewritten to an `mrv` part URL, by `url_rewrite`, which also
/// drops any `mrv:` URL the message wrote itself.
const URL_SCHEMES: &[&str] = &["http", "https", "mailto", "cid", "data", "mrv"];

// ANCHOR: email_policy
/// The allow-list for HTML mail: layout and text tags, presentation
/// attributes, http/https/mailto/cid/data URLs. `<style>` is kept with its
/// content (filtered by `filter_css`); `<script>` content is dropped. Links
/// open in a new browsing context with no opener and no referrer.
#[must_use]
pub fn email_policy() -> Builder<'static> {
    let mut builder = Builder::default();
    let tag_attributes: HashMap<&str, HashSet<&str>> = TAG_ATTRIBUTES
        .iter()
        .map(|(tag, attributes)| (*tag, attributes.iter().copied().collect()))
        .collect();
    builder
        .tags(TAGS.iter().copied().collect())
        .clean_content_tags(["script", "title", "noscript", "template"].into())
        .generic_attributes(GENERIC_ATTRIBUTES.iter().copied().collect())
        .tag_attributes(tag_attributes)
        .url_schemes(URL_SCHEMES.iter().copied().collect())
        .url_relative(UrlRelative::Deny)
        .link_rel(Some("noopener noreferrer"))
        .set_tag_attribute_value("a", "target", "_blank")
        .strip_comments(true);
    builder
}
// ANCHOR_END: email_policy

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
