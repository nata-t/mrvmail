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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_scopes_have_stable_db_keys() {
        assert_eq!(SettingScope::App.as_db_key(), "app");
        assert_eq!(SettingScope::Account(AccountId(7)).as_db_key(), "account:7");
    }
}
