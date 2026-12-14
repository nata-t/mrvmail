use mrv_types::MessageFlags;

use super::ParsedHeaders;

// ANCHOR: status_flags
/// The flags a message carries in its headers, as Thunderbird writes them
/// into mbox files:
///
/// - `X-Mozilla-Status`: exactly 4 hex digits, the low 16 flag bits.
/// - Without it, Berkeley mbox `Status:`: `R` or `O` means read, and `N` or
///   `U` means unread (unread wins when both appear).
/// - `X-Mozilla-Status2`: exactly 8 hex digits, the high flag bits.
///
/// Runtime-only bits (Elided, New, Offline) are dropped. Thunderbird's
/// `ParseRawMailHeaders` tests the wrong header for the 8-digit case, so it
/// never reads `X-Mozilla-Status2`; we do, as its older mbox parser did.
/// `HasRe` comes from the subject, not from here.
#[must_use]
pub fn status_flags(headers: &ParsedHeaders) -> MessageFlags {
    let mut bits = 0;
    if let Some(low) = headers
        .mozilla_status
        .as_deref()
        .and_then(|v| hex_of_len(v, 4))
    {
        bits |= low;
    } else if let Some(status) = &headers.status {
        if status.contains(['R', 'r', 'O']) {
            bits |= MessageFlags::READ.bits();
        }
        if status.contains(['N', 'n', 'U', 'u']) {
            bits &= !MessageFlags::READ.bits();
        }
    }
    if let Some(high) = headers
        .mozilla_status2
        .as_deref()
        .and_then(|v| hex_of_len(v, 8))
    {
        bits |= high;
    }
    MessageFlags::from_bits_truncate(bits) - MessageFlags::RUNTIME_ONLY
}
// ANCHOR_END: status_flags

/// The tag keys in `X-Mozilla-Keys`, in order, without repeats.
#[must_use]
pub fn tag_keys(headers: &ParsedHeaders) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    for key in headers
        .keywords
        .iter()
        .flat_map(|k| k.split_ascii_whitespace())
    {
        if !keys.iter().any(|known| known == key) {
            keys.push(key.to_owned());
        }
    }
    keys
}

/// The value of exactly `len` hex digits, as Thunderbird's `MsgIsHex` checks.
fn hex_of_len(value: &str, len: usize) -> Option<u32> {
    let value = value.trim();
    let all_hex = value.len() == len && value.bytes().all(|b| b.is_ascii_hexdigit());
    all_hex
        .then(|| u32::from_str_radix(value, 16).ok())
        .flatten()
}

#[cfg(test)]
#[path = "mozilla_status_tests.rs"]
mod tests;
