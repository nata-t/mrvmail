use std::fmt;
use std::str::FromStr;

/// The blake3 hash of a raw message, which names its blob file. Shown and
/// stored (`messages.blob_hash`) as 64 lowercase hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlobHash(pub [u8; 32]);

/// Text that isn't 64 hex digits.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("not a blob hash: {0:?}")]
pub struct BadBlobHash(pub String);

impl fmt::Display for BlobHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl FromStr for BlobHash {
    type Err = BadBlobHash;

    /// Accepts upper or lower case; [`Display`](fmt::Display) always writes lower.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bad = || BadBlobHash(text.to_owned());
        let digits = text.as_bytes();
        if digits.len() != 64 {
            return Err(bad());
        }
        let mut bytes = [0u8; 32];
        for (i, byte) in bytes.iter_mut().enumerate() {
            let high = hex_digit(digits[2 * i]).ok_or_else(bad)?;
            let low = hex_digit(digits[2 * i + 1]).ok_or_else(bad)?;
            *byte = high << 4 | low;
        }
        Ok(Self(bytes))
    }
}

/// One hex digit's value. Stricter than `u8::from_str_radix`, which also
/// accepts a leading `+`.
fn hex_digit(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEX: &str = "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262";

    #[test]
    fn displays_as_lowercase_hex() {
        let mut bytes = [0u8; 32];
        bytes[0] = 0xab;
        bytes[31] = 0x01;
        let text = BlobHash(bytes).to_string();
        assert_eq!(text.len(), 64);
        assert!(text.starts_with("ab00"));
        assert!(text.ends_with("0001"));
    }

    #[test]
    fn parses_what_it_displays() {
        let hash: BlobHash = HEX.parse().unwrap();
        assert_eq!(hash.to_string(), HEX);
        let upper: BlobHash = HEX.to_uppercase().parse().unwrap();
        assert_eq!(upper, hash);
    }

    #[test]
    fn rejects_wrong_length_and_non_hex() {
        assert!("abc".parse::<BlobHash>().is_err());
        assert!(HEX[..63].parse::<BlobHash>().is_err());
        assert!(format!("{}g", &HEX[..63]).parse::<BlobHash>().is_err());
        assert!(format!("{}é", &HEX[..62]).parse::<BlobHash>().is_err());
        assert!(format!("{}+1", &HEX[..62]).parse::<BlobHash>().is_err());
    }
}
