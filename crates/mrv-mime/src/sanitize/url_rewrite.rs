use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Mutex;

use super::RemoteResources;
use super::css_filter::filter_css_with;
use super::policy::is_allowed_tag;
use crate::{PartId, PartNode};

/// Content-ID → the URL that serves that part, for `cid:` references.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CidMap(HashMap<String, String>);

impl CidMap {
    /// Every part of `tree` that has a Content-ID, served at `url_for(part)`.
    #[must_use]
    pub fn from_tree(tree: &PartNode, url_for: &dyn Fn(&PartId) -> String) -> Self {
        let mut map = HashMap::new();
        collect(tree, url_for, &mut map);
        Self(map)
    }

    #[must_use]
    pub fn get(&self, content_id: &str) -> Option<&str> {
        self.0.get(content_id).map(String::as_str)
    }
}

fn collect(
    node: &PartNode,
    url_for: &dyn Fn(&PartId) -> String,
    map: &mut HashMap<String, String>,
) {
    if let Some(cid) = &node.content_id {
        map.entry(cid.clone()).or_insert_with(|| url_for(&node.id));
    }
    for child in &node.children {
        collect(child, url_for, map);
    }
}

/// Rewrites the URLs of one message as `ammonia` hands them over, and
/// counts the remote ones.
#[derive(Debug, Default)]
pub struct UrlRewriter {
    cids: CidMap,
    remote: Mutex<RemoteResources>,
}

impl UrlRewriter {
    #[must_use]
    pub fn new(cids: CidMap) -> Self {
        Self {
            cids,
            remote: Mutex::default(),
        }
    }

    // ANCHOR: url_rewrite
    /// The `ammonia` attribute filter: `None` drops the attribute.
    /// - `href` keeps http, https and mailto only;
    /// - `src`, `srcset`, `background` and `poster` map `cid:` to the part's
    ///   URL (an unknown cid becomes empty), keep and count http(s), and keep
    ///   `data:` only for images;
    /// - `style` goes through `filter_css` with the same URL rules.
    pub fn attribute<'u>(
        &self,
        element: &str,
        attribute: &str,
        value: &'u str,
    ) -> Option<Cow<'u, str>> {
        // `ammonia` asks about elements it then removes; their URLs must
        // not be counted.
        if !is_allowed_tag(element) {
            return None;
        }
        match attribute {
            "href" => link(value).then_some(Cow::Borrowed(value)),
            "src" | "background" | "poster" => self.resource(element, value).map(Cow::Owned),
            "srcset" => self.srcset(element, value).map(Cow::Owned),
            "style" => Some(Cow::Owned(filter_css_with(value, &mut |url| {
                self.css_url(url)
            }))),
            "cite" => None,
            _ => Some(Cow::Borrowed(value)),
        }
    }
    // ANCHOR_END: url_rewrite

    /// The rule for a `url(…)` in CSS: `None` keeps it, `Some` replaces it.
    pub fn css_url(&self, url: &str) -> Option<String> {
        match self.resource("css", url) {
            Some(rewritten) if rewritten == url => None,
            Some(rewritten) => Some(rewritten),
            None => Some(String::new()),
        }
    }

    /// The remote resources counted so far.
    #[must_use]
    pub fn remote(&self) -> RemoteResources {
        self.remote.lock().map_or_default(|r| r.clone())
    }

    fn resource(&self, element: &str, url: &str) -> Option<String> {
        let url = url.trim();
        let lower = url.to_ascii_lowercase();
        if let Some(cid) = lower.get(..4).filter(|p| *p == "cid:").and(url.get(4..)) {
            return Some(
                self.cids
                    .get(&percent_decoded(cid))
                    .unwrap_or_default()
                    .to_owned(),
            );
        }
        if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("//")
        {
            if let Ok(mut remote) = self.remote.lock() {
                remote.record(url);
            }
            // `//host` would be dropped as relative; it means the page's scheme.
            return Some(if lower.starts_with("//") {
                format!("https:{url}")
            } else {
                url.to_owned()
            });
        }
        let image = matches!(element, "img" | "source" | "css") && lower.starts_with("data:image/");
        let font = element == "css" && lower.starts_with("data:font/");
        (image || font).then(|| url.to_owned())
    }

    /// Each `url descriptor` candidate is rewritten; refused ones are left out.
    fn srcset(&self, element: &str, value: &str) -> Option<String> {
        let kept: Vec<String> = value
            .split(',')
            .filter_map(|candidate| {
                let mut words = candidate.split_whitespace();
                let url = self
                    .resource(element, words.next()?)
                    .filter(|u| !u.is_empty())?;
                Some(
                    std::iter::once(url)
                        .chain(words.map(str::to_owned))
                        .collect::<Vec<_>>()
                        .join(" "),
                )
            })
            .collect();
        (!kept.is_empty()).then(|| kept.join(", "))
    }
}

/// Links may go to the web or to a new message, nowhere else
/// (`ShouldBlockUnexposedProtocol` in `nsMsgContentPolicy.cpp`).
fn link(value: &str) -> bool {
    let lower = value.trim().to_ascii_lowercase();
    ["http://", "https://", "mailto:"]
        .iter()
        .any(|s| lower.starts_with(s))
}

/// `cid:` URLs may percent-encode the Content-ID (RFC 2392).
fn percent_decoded(cid: &str) -> String {
    crate::parts::percent_decode(cid)
}

#[cfg(test)]
#[path = "url_rewrite_tests.rs"]
mod tests;
