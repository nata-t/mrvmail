use crate::CoreError;

/// Longest key accepted, in bytes.
const MAX_KEY_BYTES: usize = 128;

/// A checked setting key: dot-separated lowercase segments such as
/// `ui.tabs` or `mail.reply_on_top` (`^[a-z][a-z0-9_]*(\.[a-z0-9_]+)*$`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SettingKey(String);

impl SettingKey {
    /// Checks `raw` and wraps it.
    ///
    /// # Errors
    ///
    /// [`CoreError::InvalidSettingKey`] if it is empty, longer than 128 bytes
    /// or not in the pattern above.
    pub fn parse(raw: &str) -> Result<Self, CoreError> {
        if raw.len() <= MAX_KEY_BYTES && is_valid_key(raw) {
            Ok(Self(raw.to_owned()))
        } else {
            Err(CoreError::InvalidSettingKey(raw.to_owned()))
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn is_valid_key(raw: &str) -> bool {
    let mut segments = raw.split('.');
    let starts_with_letter = raw.starts_with(|c: char| c.is_ascii_lowercase());
    starts_with_letter && segments.all(is_valid_segment)
}

fn is_valid_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_dotted_lowercase_keys() {
        for key in ["ui", "ui.tabs", "mail.reply_on_top", "a1.b_2.3c"] {
            assert_eq!(SettingKey::parse(key).unwrap().as_str(), key);
        }
    }

    #[test]
    fn rejects_keys_outside_the_pattern() {
        let bad = [
            "", "Ui.tabs", "1ui", "_ui", "ui.", ".ui", "ui..tabs", "ui.Tabs", "ui-tabs", "ui tabs",
        ];
        for key in bad {
            assert!(
                SettingKey::parse(key).is_err(),
                "{key:?} should be rejected"
            );
        }
    }

    #[test]
    fn rejects_keys_over_128_bytes() {
        let longest = "a".repeat(MAX_KEY_BYTES);
        assert!(SettingKey::parse(&longest).is_ok());
        assert!(SettingKey::parse(&format!("{longest}a")).is_err());
    }
}
