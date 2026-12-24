//! Opening a connection: dial, TLS or STARTTLS, the greeting and the
//! capabilities (`nsImapProtocol::EstablishServerConnection`, `Capability`).
use imap_next::client::Event;
use imap_next::imap_types::command::CommandBody;
use imap_next::imap_types::response::{Code, Data, GreetingKind};
use mrv_net::{Dialer, TlsPolicy};
use mrv_types::Security;

use super::capabilities::{Capabilities, CapabilityFlags};
use super::driver::Wire;
use super::endpoint::Endpoint;
use super::timeouts;
use super::transport::Transport;
use crate::ImapError;

/// One IMAP connection, from the greeting on.
pub struct ImapConnection {
    pub(crate) wire: Wire,
    pub(crate) tags: u32,
    pub(crate) capabilities: Capabilities,
    pub(crate) capability_updates: u32,
    preauth: bool,
    pub(crate) host: String,
    pub(crate) port: u16,
    pub(crate) selected: Option<String>,
    /// `ENABLE UTF8=ACCEPT` succeeded: mailbox names are plain UTF-8.
    pub(crate) utf8_accept: bool,
}

impl ImapConnection {
    // ANCHOR: connect
    /// Connects to `endpoint`, reads the greeting and the capabilities and,
    /// for STARTTLS, upgrades and asks for them again (RFC 9051 §6.2.1).
    ///
    /// # Errors
    ///
    /// [`ImapError::StartTlsUnavailable`] when STARTTLS is required but not
    /// offered or refused: the client never goes on in plain text.
    /// [`ImapError::Bye`] for a `BYE` greeting, [`ImapError::Tls`] for a
    /// refused certificate, [`ImapError::Network`] when the server is gone.
    pub async fn connect(
        dialer: &impl Dialer,
        endpoint: &Endpoint,
        tls: TlsPolicy,
    ) -> Result<Self, ImapError> {
        let opening = Self::open(dialer, endpoint, tls);
        let transport = tokio::time::timeout(timeouts::CONNECT, opening)
            .await
            .map_err(|_| ImapError::Timeout)??;
        let mut connection = Self {
            wire: Wire::new(transport),
            tags: 0,
            capabilities: Capabilities::default(),
            capability_updates: 0,
            preauth: false,
            host: endpoint.host.clone(),
            port: endpoint.port,
            selected: None,
            utf8_accept: false,
        };
        connection.read_greeting().await?;
        if endpoint.security == Security::StartTls {
            connection.start_tls(tls).await?;
        }
        Ok(connection)
    }
    // ANCHOR_END: connect

    /// The dialed stream, with TLS already on for IMAPS.
    async fn open(
        dialer: &impl Dialer,
        endpoint: &Endpoint,
        tls: TlsPolicy,
    ) -> Result<Transport, ImapError> {
        let stream = dialer.dial(&endpoint.host, endpoint.port).await?;
        match endpoint.security {
            Security::Tls => Transport::tls(stream, &endpoint.host, tls).await,
            Security::StartTls | Security::None => Ok(Transport::Plain(stream)),
        }
    }

    /// The server greeted with `PREAUTH`: already signed in.
    #[must_use]
    pub fn is_preauthenticated(&self) -> bool {
        self.preauth
    }

    #[must_use]
    pub fn is_tls(&self) -> bool {
        self.wire.is_tls()
    }

    /// The mailbox a SELECT or EXAMINE opened, as sent (INBOX uppercase).
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// `false` once the connection was dropped after a timeout, a reply
    /// out of step or a lost socket: it can't be used again.
    #[must_use]
    pub fn is_usable(&self) -> bool {
        self.wire.is_open()
    }

    /// COMPRESS=DEFLATE is on.
    #[must_use]
    pub fn is_compressed(&self) -> bool {
        self.wire.is_compressed()
    }

    /// The capabilities the server last announced.
    #[must_use]
    pub fn capabilities(&self) -> &Capabilities {
        &self.capabilities
    }

    /// `* OK`, `* PREAUTH` or `* BYE`, maybe with `[CAPABILITY …]`.
    async fn read_greeting(&mut self) -> Result<(), ImapError> {
        let greeting = loop {
            if let Event::GreetingReceived { greeting } = self.wire.next().await? {
                break greeting;
            }
        };
        match greeting.kind {
            GreetingKind::Bye => return Err(ImapError::Bye),
            GreetingKind::PreAuth => self.preauth = true,
            GreetingKind::Ok => {}
        }
        match greeting.code {
            Some(Code::Capability(list)) => self.capabilities = from_list(list.as_ref()),
            _ => self.refresh_capabilities().await?,
        }
        Ok(())
    }

    /// `CAPABILITY`. Everything else the server sends with it is dropped:
    /// before the login nothing but the capabilities counts
    /// (`test_imapPreAuthUntaggedIgnored.js`).
    pub(crate) async fn refresh_capabilities(&mut self) -> Result<(), ImapError> {
        let completed = self.execute_ok(CommandBody::Capability).await?;
        let announced = completed.data.iter().find_map(|data| match data {
            Data::Capability(list) => Some(from_list(list.as_ref())),
            _ => None,
        });
        self.capabilities =
            announced.ok_or_else(|| ImapError::protocol("CAPABILITY without capabilities"))?;
        Ok(())
    }

    /// STARTTLS, then the capabilities again: they may change once TLS is
    /// on, and the ones read in plain text can't be trusted.
    async fn start_tls(&mut self, policy: TlsPolicy) -> Result<(), ImapError> {
        if !self.capabilities.has(CapabilityFlags::STARTTLS) {
            return Err(ImapError::StartTlsUnavailable);
        }
        match self.execute_ok(CommandBody::StartTLS).await {
            Ok(_) => {}
            Err(ImapError::No { .. } | ImapError::Bad { .. }) => {
                return Err(ImapError::StartTlsUnavailable);
            }
            Err(error) => return Err(error),
        }
        let host = self.host.clone();
        self.wire.start_tls(&host, policy).await?;
        self.refresh_capabilities().await
    }
}

/// [`Capabilities`] from the codec's capability list.
pub(crate) fn from_list(list: &[imap_next::imap_types::response::Capability<'_>]) -> Capabilities {
    let names: Vec<String> = list.iter().map(ToString::to_string).collect();
    Capabilities::from_names(names.iter().map(String::as_str))
}

#[cfg(test)]
#[path = "connect_tests.rs"]
mod tests;
