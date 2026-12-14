/// Turns a raw header value into text.
// TODO(phase-4.3.2): RFC 2047 words, the charset fallbacks and NFC.
#[must_use]
pub fn decode_value(raw: &[u8], _charset: Option<&str>) -> String {
    String::from_utf8_lossy(raw).into_owned()
}
