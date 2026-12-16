//! Making HTML mail safe to show: an allow-list of tags and attributes,
//! filtered CSS, and rewritten URLs that count every remote resource.

mod css_filter;
mod policy;
mod remote;
mod url_rewrite;

pub use css_filter::filter_css;
pub use policy::email_policy;
pub use remote::{RemoteResources, remote_host};
pub use url_rewrite::{CidMap, UrlRewriter};
