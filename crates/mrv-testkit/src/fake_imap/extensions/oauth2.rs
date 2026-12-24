//! XOAUTH2 and OAUTHBEARER logins (`IMAP_OAUTH2_extension`; OAUTHBEARER from
//! RFC 7628), checked against a `FakeOAuth` token registry.
use std::io;

use imap_codec::imap_types::command::{Command, CommandBody};

use super::ImapExtension;
use crate::OAuthLogins;
use crate::fake_imap::handler::AuthRequest;
use crate::fake_imap::{Flow, SessionCtx};

/// Accepts `OAuth2` tokens. List `XOAUTH2` or `OAUTHBEARER` in
/// `FakeImap::mechanisms` too, so they're advertised.
pub struct OAuth2 {
    logins: OAuthLogins,
}

impl OAuth2 {
    #[must_use]
    pub fn new(logins: OAuthLogins) -> Self {
        Self { logins }
    }
}

#[async_trait::async_trait]
impl ImapExtension for OAuth2 {
    fn capabilities(&self) -> Vec<String> {
        vec!["SASL-IR".to_owned()]
    }

    async fn handle(
        &self,
        command: &Command<'static>,
        ctx: &mut SessionCtx,
    ) -> io::Result<Option<Flow>> {
        let CommandBody::Authenticate {
            mechanism,
            initial_response,
        } = &command.body
        else {
            return Ok(None);
        };
        let mechanism = mechanism.as_ref().to_uppercase();
        if mechanism != "XOAUTH2" && mechanism != "OAUTHBEARER" {
            return Ok(None);
        }
        let tag = command.tag.as_ref();
        let request = AuthRequest {
            tag,
            mechanism: &mechanism,
            initial: initial_response.as_ref(),
        };
        ctx.authenticate(request, Some(&self.logins)).await?;
        Ok(Some(Flow::Continue))
    }
}
