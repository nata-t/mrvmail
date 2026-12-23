//! XOAUTH2 and OAUTHBEARER on the fake mail servers, checked against
//! `fake_oauth`'s token registry (`IMAP_OAUTH2_extension` and
//! `SMTP_OAUTH2_handler`'s `authXOAUTH2Start`, `authXOAUTH2Cred`; OAUTHBEARER
//! from RFC 7628).
use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::fake_oauth::TokenRegistry;

/// Lets a fake mail server accept `OAuth2` logins.
#[derive(Clone, Debug)]
pub struct OAuthLogins {
    /// Valid access tokens, shared with a `FakeOAuth`.
    pub registry: TokenRegistry,
    /// The scope a token needs for this server (`test_mail` in Thunderbird).
    pub scope: String,
}

/// The two token formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OAuthMechanism {
    XOAuth2,
    OAuthBearer,
}

impl OAuthMechanism {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "XOAUTH2" => Some(Self::XOAuth2),
            "OAUTHBEARER" => Some(Self::OAuthBearer),
            _ => None,
        }
    }
}

/// The user and token in a base64 client response, if it is well formed.
pub(crate) fn decode(mechanism: OAuthMechanism, line: &str) -> Option<(String, String)> {
    let text = String::from_utf8(STANDARD.decode(line.trim()).ok()?).ok()?;
    let (user, pairs) = match mechanism {
        OAuthMechanism::XOAuth2 => (None, text.as_str()),
        OAuthMechanism::OAuthBearer => {
            let rest = text.strip_prefix("n,a=")?;
            let (user, pairs) = rest.split_once(",\x01")?;
            (Some(user.replace("=2C", ",").replace("=3D", "=")), pairs)
        }
    };
    let field = |key: &str| {
        pairs
            .split('\x01')
            .find_map(|pair| pair.strip_prefix(key).map(str::to_owned))
    };
    let user = user.or_else(|| field("user="))?;
    let token = field("auth=Bearer ")?;
    Some((user, token))
}

/// Whether `user` and `token` may log in.
pub(crate) fn accepts(
    logins: &OAuthLogins,
    expected_user: &str,
    (user, token): (&str, &str),
) -> bool {
    user == expected_user && logins.registry.validate_token(token, &logins.scope)
}

/// The base64 JSON error report sent before the final refusal
/// (RFC 7628 §3.2.2; Gmail sends the same shape for XOAUTH2).
pub(crate) fn error_challenge(mechanism: OAuthMechanism, scope: &str) -> String {
    let status = match mechanism {
        OAuthMechanism::XOAuth2 => "401",
        OAuthMechanism::OAuthBearer => "invalid_token",
    };
    let json = serde_json::json!({"status": status, "schemes": "bearer", "scope": scope});
    STANDARD.encode(json.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b64(text: &str) -> String {
        STANDARD.encode(text)
    }

    #[test]
    fn both_formats_decode() {
        let xoauth2 = b64("user=ann@x.test\x01auth=Bearer t1\x01\x01");
        assert_eq!(
            decode(OAuthMechanism::XOAuth2, &xoauth2),
            Some(("ann@x.test".into(), "t1".into()))
        );
        let bearer = b64("n,a=a=2Cb,\x01host=h\x01port=1\x01auth=Bearer t2\x01\x01");
        assert_eq!(
            decode(OAuthMechanism::OAuthBearer, &bearer),
            Some(("a,b".into(), "t2".into()))
        );
        assert_eq!(decode(OAuthMechanism::XOAuth2, "%%"), None);
        assert_eq!(decode(OAuthMechanism::OAuthBearer, &xoauth2), None);
    }

    #[test]
    fn tokens_are_checked_against_the_registry() {
        let logins = OAuthLogins {
            registry: TokenRegistry::default(),
            scope: "test_mail".into(),
        };
        logins.registry.grant("good", "test_mail");
        assert!(accepts(&logins, "ann", ("ann", "good")));
        assert!(!accepts(&logins, "ann", ("bob", "good")));
        assert!(!accepts(&logins, "ann", ("ann", "bad")));
    }
}
