//! Making HTML mail safe to show: an allow-list of tags and attributes,
//! filtered CSS, and rewritten URLs that count every remote resource.

mod policy;

pub use policy::email_policy;
