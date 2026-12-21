use zeroize::Zeroizing;

// ANCHOR: secret
/// A password or token. Its memory is wiped when dropped, and it never prints:
/// `Debug` shows `Secret(***)` and there is no `Display` or `Serialize`, so it
/// can't end up in a log line, an error message or an IPC payload by accident.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(Zeroizing<String>);
// ANCHOR_END: secret

impl Secret {
    #[must_use]
    pub fn new(value: String) -> Self {
        Self(Zeroizing::new(value))
    }

    /// The secret itself, for the one place that sends it: a login.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(***)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_never_shows_the_value() {
        let secret = Secret::new("hunter2".into());
        assert_eq!(format!("{secret:?}"), "Secret(***)");
        assert_eq!(format!("{:?}", Some(&secret)), "Some(Secret(***))");
        assert_eq!(secret.expose(), "hunter2");
    }
}
