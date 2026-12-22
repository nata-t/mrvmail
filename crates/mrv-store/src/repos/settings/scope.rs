use mrv_types::{AccountId, IdentityId};

/// Who a setting belongs to, stored in the `settings.scope` column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingScope {
    /// App-wide preferences and UI state.
    App,
    /// One account's settings.
    Account(AccountId),
    /// One identity's settings, such as where its sent copies go.
    Identity(IdentityId),
}

impl SettingScope {
    /// The text stored in the `scope` column: `app`, `account:<id>` or
    /// `identity:<id>`.
    #[must_use]
    pub fn as_db_key(&self) -> String {
        match self {
            Self::App => "app".to_owned(),
            Self::Account(id) => format!("account:{}", id.0),
            Self::Identity(id) => format!("identity:{}", id.0),
        }
    }

    /// Reads the text [`as_db_key`](Self::as_db_key) writes. `None` for
    /// anything else, including a scope with a missing or non-numeric id.
    #[must_use]
    pub fn from_db_key(text: &str) -> Option<Self> {
        if text == "app" {
            return Some(Self::App);
        }
        if let Some(id) = text.strip_prefix("account:") {
            return Some(Self::Account(AccountId(id.parse().ok()?)));
        }
        let id = text.strip_prefix("identity:")?.parse().ok()?;
        Some(Self::Identity(IdentityId(id)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_scopes_have_stable_db_keys() {
        assert_eq!(SettingScope::App.as_db_key(), "app");
        assert_eq!(SettingScope::Account(AccountId(7)).as_db_key(), "account:7");
        assert_eq!(
            SettingScope::Identity(IdentityId(3)).as_db_key(),
            "identity:3"
        );
    }

    #[test]
    fn settings_scopes_parse_their_own_db_keys() {
        for scope in [
            SettingScope::App,
            SettingScope::Account(AccountId(42)),
            SettingScope::Identity(IdentityId(5)),
        ] {
            assert_eq!(SettingScope::from_db_key(&scope.as_db_key()), Some(scope));
        }
        for bad in [
            "",
            "App",
            "account:",
            "account:x",
            "account:1:2",
            "identity:",
            "identity:x",
            "Identity:1",
        ] {
            assert_eq!(SettingScope::from_db_key(bad), None, "{bad:?}");
        }
    }
}
