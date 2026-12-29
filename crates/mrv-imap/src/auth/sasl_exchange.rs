//! One mechanism's attempt: the IMAP `LOGIN` command, or an AUTHENTICATE
//! exchange driven by `mrv_net`'s `SaslClient`.
use std::borrow::Cow;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use imap_next::client::Event;
use imap_next::imap_types::auth::{AuthMechanism, AuthenticateData};
use imap_next::imap_types::command::{Command, CommandBody};
use imap_next::imap_types::core::Atom;
use imap_next::imap_types::response::{
    Code, CommandContinuationRequest, Status, StatusBody, StatusKind,
};
use imap_next::imap_types::secret::Secret;
use mrv_net::{SaslClient, SaslMechanism};

use crate::connection::{COMMAND_TIMEOUT, CapabilityFlags};
use crate::{ImapConnection, ImapError};

impl ImapConnection {
    /// `true` when the server accepted this mechanism.
    pub(crate) async fn try_mechanism(
        &mut self,
        mechanism: SaslMechanism,
        username: &str,
        secret: &str,
    ) -> Result<bool, ImapError> {
        if mechanism == SaslMechanism::ImapLogin {
            let login = CommandBody::login(username.to_owned(), secret.to_owned())
                .map_err(|_| ImapError::protocol("the user name can't be sent with LOGIN"))?;
            let completed = self.execute(login).await?;
            unavailable(&completed.status)?;
            return Ok(completed.status.kind == StatusKind::Ok);
        }
        let host = self.host.clone();
        let mut client = SaslClient::new(mechanism, username, secret).with_server(&host, self.port);
        self.sasl(mechanism, &mut client).await
    }

    async fn sasl(
        &mut self,
        mechanism: SaslMechanism,
        client: &mut SaslClient<'_>,
    ) -> Result<bool, ImapError> {
        let mut answered = self.start_authenticate(mechanism, client)?;
        loop {
            let event = self.wire.next().await?;
            self.note_capabilities(&event);
            match event {
                Event::AuthenticateContinuationRequestReceived {
                    continuation_request,
                    ..
                } => {
                    let reply = match client.respond(&challenge_text(&continuation_request)) {
                        Ok(token) => AuthenticateData::Continue(secret_bytes(&token)?),
                        Err(_) => AuthenticateData::Cancel,
                    };
                    answered += 1;
                    let sent = self.wire.client_mut().set_authenticate_data(reply);
                    sent.map_err(|_| ImapError::protocol("SASL out of step"))?;
                }
                // test_imapCramMD5NoChallenge.js: an OK before the client
                // proved anything is not a login.
                Event::AuthenticateStatusReceived { status, .. } => {
                    return accepted(&status, answered);
                }
                Event::StatusReceived {
                    status: Status::Bye(_),
                } => return Err(ImapError::Bye),
                _ => {}
            }
        }
    }

    /// Queues `AUTHENTICATE`, with the first response when the server has
    /// SASL-IR (RFC 4959); returns how many responses went with it.
    fn start_authenticate(
        &mut self,
        mechanism: SaslMechanism,
        client: &mut SaslClient<'_>,
    ) -> Result<u32, ImapError> {
        let name =
            Atom::try_from(mechanism.name()).map_err(|_| ImapError::protocol("bad mechanism"))?;
        let initial = if self.capabilities.has(CapabilityFlags::SASL_IR) {
            client.initial_response()
        } else {
            None
        };
        if initial.is_some() {
            client.mark_initial_sent();
        }
        let body = CommandBody::Authenticate {
            mechanism: AuthMechanism::from(name),
            initial_response: initial
                .as_deref()
                .map(|text| secret_bytes(text))
                .transpose()?,
        };
        let tag = self.next_tag();
        self.wire.set_limit(COMMAND_TIMEOUT);
        self.wire
            .client_mut()
            .enqueue_command(Command { tag, body });
        Ok(u32::from(initial.is_some()))
    }
}

/// The challenge as base64 text, the form `SaslClient` reads.
fn challenge_text(request: &CommandContinuationRequest<'_>) -> String {
    match request {
        CommandContinuationRequest::Base64(bytes) => STANDARD.encode(bytes),
        CommandContinuationRequest::Basic(basic) => basic.text().to_string(),
    }
}

/// `SaslClient`'s base64 token as the bytes the codec encodes again.
fn secret_bytes(token: &str) -> Result<Secret<Cow<'static, [u8]>>, ImapError> {
    let bytes = STANDARD
        .decode(token)
        .map_err(|_| ImapError::protocol("bad SASL token"))?;
    Ok(Secret::new(Cow::Owned(bytes)))
}

fn accepted(status: &Status<'_>, answered: u32) -> Result<bool, ImapError> {
    match status {
        Status::Bye(_) => Err(ImapError::Bye),
        Status::Tagged(tagged) => {
            unavailable(&tagged.body)?;
            Ok(tagged.body.kind == StatusKind::Ok && answered > 0)
        }
        Status::Untagged(_) => Ok(false),
    }
}

/// A refusal that says `[UNAVAILABLE]` is an error of its own: the server,
/// not the password (RFC 5530 §3).
fn unavailable(body: &StatusBody<'_>) -> Result<(), ImapError> {
    let refused = body.kind != StatusKind::Ok;
    let code = match &body.code {
        Some(Code::Other(other)) => other.inner(),
        _ => b"",
    };
    if refused && code.eq_ignore_ascii_case(b"UNAVAILABLE") {
        return Err(ImapError::Unavailable {
            text: body.text.to_string(),
        });
    }
    Ok(())
}
