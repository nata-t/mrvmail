//! The client side of SASL for IMAP and SMTP logins: the PLAIN, LOGIN,
//! CRAM-MD5, XOAUTH2 and OAUTHBEARER tokens (`mailnews/base/src/MailAuthenticator.sys.mjs`) and the
//! order mechanisms are tried in (`SmtpClient.sys.mjs`, `nsImapProtocol.cpp`).
//! Tokens are base64 text wiped from memory when dropped; nothing here logs.

mod client;
mod cram_md5;
mod login;
mod mechanism;
mod oauthbearer;
mod plain;
mod xoauth2;

pub use client::{SaslClient, SaslError};
pub use cram_md5::cram_md5_token;
pub use login::login_token;
pub use mechanism::{SaslMechanism, mechanisms_for};
pub use oauthbearer::{
    OAuthErrorStatus, oauthbearer_error_ack, oauthbearer_initial, parse_error_challenge,
};
pub use plain::plain_token;
pub use xoauth2::xoauth2_initial;
