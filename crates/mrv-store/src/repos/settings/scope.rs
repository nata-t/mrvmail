use mrv_types::AccountId;

/// Who a setting belongs to, stored in the `settings.scope` column.
/// `Identity` joins when identities exist (Phase 6.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingScope {
    /// App-wide preferences and UI state.
    App,
    /// One account's settings.
    Account(AccountId),
}

impl SettingScope {
    /// The text stored in the `scope` column: `app` or `account:<id>`.
    #[must_use]
    pub fn as_db_key(&self) -> String {
        match self {
            Self::App => "app".to_owned(),
            Self::Account(id) => format!("account:{}", id.0),
        }
    }

    /// Reads the text [`as_db_key`](Self::as_db_key) writes. `None` for
    /// anything else, including `account:` with a missing or non-numeric id.
    #[must_use]
    pub fn from_db_key(text: &str) -> Option<Self> {
        if text == "app" {
            return Some(Self::App);
        }
        let id = text.strip_prefix("account:")?.parse().ok()?;
        Some(Self::Account(AccountId(id)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_scopes_have_stable_db_keys() {
        assert_eq!(SettingScope::App.as_db_key(), "app");
        assert_eq!(SettingScope::Account(AccountId(7)).as_db_key(), "account:7");
    }

    #[test]
    fn settings_scopes_parse_their_own_db_keys() {
        for scope in [SettingScope::App, SettingScope::Account(AccountId(42))] {
            assert_eq!(SettingScope::from_db_key(&scope.as_db_key()), Some(scope));
        }
        for bad in [
            "",
            "App",
            "account:",
            "account:x",
            "account:1:2",
            "identity:1",
        ] {
            assert_eq!(SettingScope::from_db_key(bad), None, "{bad:?}");
        }
    }
}
