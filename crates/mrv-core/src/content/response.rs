/// An `mrv://` response, free of any HTTP library: the app maps it onto
/// its webview's response type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentResponse {
    pub status: u16,
    pub content_type: String,
    /// Extra headers, such as `Content-Security-Policy`.
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

/// Headers on every response: no sniffing, no referrer, no caching
/// (bodies change when remote content is allowed).
pub const BASE_HEADERS: [(&str, &str); 3] = [
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "no-referrer"),
    ("Cache-Control", "no-store"),
];

/// A part served on its own may be anything, HTML included, so it is
/// sandboxed and can load nothing if something navigates to it.
pub const PART_CSP: &str = "default-src 'none'; sandbox";

impl ContentResponse {
    #[must_use]
    pub fn not_found() -> Self {
        Self::new(404, "text/plain; charset=utf-8", b"not found".to_vec())
    }

    /// A response with [`BASE_HEADERS`].
    #[must_use]
    pub fn new(status: u16, content_type: &str, body: Vec<u8>) -> Self {
        Self {
            status,
            content_type: content_type.to_owned(),
            headers: BASE_HEADERS
                .iter()
                .map(|(k, v)| (*k, (*v).to_owned()))
                .collect(),
            body,
        }
    }

    /// Adds or replaces a header.
    #[must_use]
    pub fn with_header(mut self, name: &'static str, value: String) -> Self {
        self.headers.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        self.headers.push((name, value));
        self
    }
}
