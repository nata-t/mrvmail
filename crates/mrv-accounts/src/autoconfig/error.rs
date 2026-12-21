/// Why a config couldn't be read or found.
#[derive(Debug, thiserror::Error)]
pub enum AutoconfigError {
    /// The text isn't well-formed XML.
    #[error("the config isn't valid XML: {0}")]
    Xml(String),

    /// No `<clientConfig><emailProvider>` (`no-email-provider-error`).
    #[error("the config has no email provider")]
    NoEmailProvider,

    /// Not a host name, IP address or placeholder pattern
    /// (`hostname-syntax-error`).
    #[error("not a host name: {0:?}")]
    InvalidHostname(String),

    /// Not a number from 1 to 65535.
    #[error("not a port: {0:?}")]
    InvalidPort(String),

    /// The provider lists no usable `<domain>`.
    #[error("the config names no domain")]
    NoDomain,

    /// An incoming server we can't use (POP3 until Phase 20, Exchange until
    /// Phase 21), or an outgoing server that isn't SMTP.
    #[error("unsupported server type {0:?}")]
    UnsupportedProtocol(String),

    /// None of the server's `<socketType>` values is `plain`, `SSL` or
    /// `STARTTLS`.
    #[error("the server has no supported socket type")]
    NoSocketType,

    /// An `<authentication>` value we don't support.
    #[error("unsupported authentication {0:?}")]
    UnsupportedAuth(String),

    /// No `<authentication>` at all ("need proper `<authentication>` in XML").
    #[error("the server has no authentication method")]
    NoAuthMethod,

    /// `OAuth2` is offered, but we have no OAuth app for this host
    /// ("Lacking `OAuth2` config for …").
    #[error("no OAuth2 provider is known for {host}")]
    NoOAuthProvider { host: String },

    /// No usable `<incomingServer>`.
    #[error("the config has no usable incoming server")]
    NoIncomingServer,

    /// No usable `<outgoingServer>`.
    #[error("the config has no usable outgoing server")]
    NoOutgoingServer,
}
