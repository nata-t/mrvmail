//! The server side of SASL PLAIN, LOGIN and CRAM-MD5, for the fake servers
//! (`mailnews/test/fakeserver/Auth.sys.mjs`: `AuthPLAIN`, `AuthLOGIN`,
//! `AuthCRAM`).

use std::fmt::Write;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use md5::Md5;

/// Why a client's SASL line couldn't be read.
#[derive(Debug, PartialEq, Eq)]
pub enum SaslDecodeError {
    /// Not base64.
    Base64,
    /// PLAIN needs `authzid NUL authcid NUL password` ("Expected three parts").
    PlainParts,
    /// PLAIN's authorize-id must be empty or the user name.
    PlainAuthzid,
    /// CRAM-MD5 needs `user SP digest` ("Expected one space").
    CramParts,
}

/// A user name and password from a PLAIN line.
#[derive(Debug, PartialEq, Eq)]
pub struct PlainCredentials {
    pub username: String,
    pub password: String,
}

/// A user name and hex digest from a CRAM-MD5 line.
#[derive(Debug, PartialEq, Eq)]
pub struct CramResponse {
    pub username: String,
    pub digest: String,
}

// ANCHOR: decode_credential
/// Base64-decodes a line; UTF-8 when it is, else each byte as one char
/// (`decodeCredential`).
///
/// # Errors
///
/// [`SaslDecodeError::Base64`] when the line isn't base64.
pub fn decode_credential(line: &str) -> Result<String, SaslDecodeError> {
    let bytes = STANDARD
        .decode(line.trim())
        .map_err(|_| SaslDecodeError::Base64)?;
    Ok(String::from_utf8(bytes)
        .unwrap_or_else(|error| error.as_bytes().iter().map(|&b| char::from(b)).collect()))
}
// ANCHOR_END: decode_credential

/// Reads a PLAIN line (RFC 4616, `AuthPLAIN.decodeLine`).
///
/// # Errors
///
/// When the line isn't base64 or doesn't hold three parts with a matching
/// or empty authorize-id.
pub fn decode_plain(line: &str) -> Result<PlainCredentials, SaslDecodeError> {
    let text = decode_credential(line)?;
    let parts: Vec<&str> = text.split('\0').collect();
    let [authzid, username, password] = parts.as_slice() else {
        return Err(SaslDecodeError::PlainParts);
    };
    if !authzid.is_empty() && authzid != username {
        return Err(SaslDecodeError::PlainAuthzid);
    }
    Ok(PlainCredentials {
        username: (*username).to_owned(),
        password: (*password).to_owned(),
    })
}

/// Reads one LOGIN line: the user name or the password (`AuthLOGIN`).
///
/// # Errors
///
/// [`SaslDecodeError::Base64`] when the line isn't base64.
pub fn decode_login(line: &str) -> Result<String, SaslDecodeError> {
    decode_credential(line)
}

/// A fresh base64 challenge `<timestamp@domain>` (`AuthCRAM.createChallenge`).
#[must_use]
pub fn cram_challenge(domain: &str) -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis());
    STANDARD.encode(format!("<{millis}@{domain}>"))
}

/// Reads a CRAM-MD5 line (`AuthCRAM.decodeLine`).
///
/// # Errors
///
/// When the line isn't base64 or isn't `user SP digest`.
pub fn decode_cram(line: &str) -> Result<CramResponse, SaslDecodeError> {
    let text = decode_credential(line)?;
    let parts: Vec<&str> = text.split(' ').collect();
    let [username, digest] = parts.as_slice() else {
        return Err(SaslDecodeError::CramParts);
    };
    Ok(CramResponse {
        username: (*username).to_owned(),
        digest: (*digest).to_owned(),
    })
}

// ANCHOR: cram_md5_digest
/// The lowercase hex HMAC-MD5 of the decoded challenge, keyed with the
/// UTF-8 password (`AuthCRAM.encodeCRAMMD5`, RFC 2195).
///
/// # Errors
///
/// [`SaslDecodeError::Base64`] when the challenge isn't base64.
pub fn cram_md5_digest(challenge: &str, password: &str) -> Result<String, SaslDecodeError> {
    let text = STANDARD
        .decode(challenge)
        .map_err(|_| SaslDecodeError::Base64)?;
    // HMAC takes keys of any length, so this can't fail.
    let Ok(mut mac) = Hmac::<Md5>::new_from_slice(password.as_bytes()) else {
        return Err(SaslDecodeError::Base64);
    };
    mac.update(&text);
    let digest = mac.finalize().into_bytes();
    let mut hex = String::with_capacity(32);
    for byte in digest {
        // Writing to a String can't fail.
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(hex)
}
// ANCHOR_END: cram_md5_digest

#[cfg(test)]
#[path = "sasl_decode_tests.rs"]
mod tests;
