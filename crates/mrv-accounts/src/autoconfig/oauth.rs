/// The `OAuth2` provider registered for a mail host, if any
/// (`OAuth2Providers.getHostnameDetails`). A config may offer `OAuth2` only
/// for hosts we have an OAuth app for; otherwise its next method is used.
#[must_use]
pub fn oauth_provider_for_host(_host: &str) -> Option<&'static str> {
    // TODO(phase-7.2.1): look the host up in the OAuth provider table.
    None
}
