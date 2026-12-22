//! The client side of SASL for IMAP and SMTP logins: the PLAIN, LOGIN and
//! CRAM-MD5 tokens (`mailnews/base/src/MailAuthenticator.sys.mjs`) and the
//! order mechanisms are tried in (`SmtpClient.sys.mjs`, `nsImapProtocol.cpp`).
//! Tokens are base64 text wiped from memory when dropped; nothing here logs.

mod client;
mod cram_md5;
mod login;
mod mechanism;
mod plain;

pub use client::{SaslClient, SaslError};
pub use cram_md5::cram_md5_token;
pub use login::login_token;
pub use mechanism::{SaslMechanism, mechanisms_for};
pub use plain::plain_token;
