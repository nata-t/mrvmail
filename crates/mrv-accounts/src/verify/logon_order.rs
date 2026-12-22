use crate::{AccountConfig, ConfigSource};

// ANCHOR: logon_order
/// The logins to try after a failure, in Thunderbird's order
/// (`ConfigVerifier.tryNextLogon`): the configured username, then the full
/// address (or the other way round when the username already is the
/// address), then both again with each next sign-in method.
pub(super) struct LogonOrder {
    email: String,
    /// The username to go back to (`usernameSaved`).
    saved_username: Option<String>,
    /// Both usernames were tried with the current method.
    tried_both: bool,
}

impl LogonOrder {
    /// The order for `config`. A guessed config starts with the address as
    /// the username and keeps the local part to try next, as
    /// `AccountConfig.guessConfigFromEmail` does.
    pub(super) fn new(config: &AccountConfig) -> Self {
        let email = config.identity.email.clone();
        let local_part = email.split('@').next().unwrap_or_default();
        let guessed = config.source == ConfigSource::Guess && config.incoming.username == email;
        let saved_username = (guessed && !local_part.is_empty() && local_part != email)
            .then(|| local_part.to_owned());
        Self {
            email,
            saved_username,
            tried_both: false,
        }
    }

    /// Changes `config` to the next login to try after the last one
    /// failed; `false` once every variation was tried.
    pub(super) fn next(&mut self, config: &mut AccountConfig) -> bool {
        if !self.tried_both && config.incoming.username != self.email {
            self.tried_both = true;
            self.saved_username = Some(config.incoming.username.clone());
            set_usernames(config, &self.email);
            return true;
        }
        if let Some(saved) = self.saved_username.take() {
            set_usernames(config, &saved);
            // A saved name from the guess hasn't been tried with this method
            // yet; one restored after the address branch already failed.
            if !self.tried_both {
                self.tried_both = true;
                return true;
            }
        }
        if config.incoming.auth_alternatives.is_empty() {
            return false;
        }
        next_auth_method(config);
        self.tried_both = false;
        true
    }
}
// ANCHOR_END: logon_order

fn set_usernames(config: &mut AccountConfig, username: &str) {
    username.clone_into(&mut config.incoming.username);
    username.clone_into(&mut config.outgoing.username);
}

/// Moves incoming to its next method; outgoing follows when it used the
/// same broken one and also offers the new one.
fn next_auth_method(config: &mut AccountConfig) {
    let broken = config.incoming.auth;
    let next = config.incoming.auth_alternatives.remove(0);
    config.incoming.auth = next;
    let outgoing = &mut config.outgoing;
    if outgoing.auth == broken && outgoing.auth_alternatives.contains(&next) {
        outgoing.auth = next;
        outgoing.auth_alternatives.retain(|method| *method != next);
    }
}

/// One login as Thunderbird's test writes it: `username:method`.
#[cfg(test)]
pub(super) fn attempt(username: &str, auth: mrv_types::AuthMethod) -> String {
    format!("{username}:{}", auth.as_db_str())
}

#[cfg(test)]
mod tests {
    use mrv_types::AuthMethod;

    use super::*;
    use crate::verify::config_verifier::tests::config;

    /// Every login `LogonOrder` lets through, the first included
    /// (`driveFailingLogons`).
    fn drive_failing_logons(mut config: AccountConfig) -> Vec<String> {
        let mut order = LogonOrder::new(&config);
        let mut attempts = vec![attempt(&config.incoming.username, config.incoming.auth)];
        for _ in 0..20 {
            if !order.next(&mut config) {
                return attempts;
            }
            attempts.push(attempt(&config.incoming.username, config.incoming.auth));
        }
        panic!("the order never gave up");
    }

    // The order of test_configVerifier.js, without servers; the ports
    // against the fakes are in config_verifier_tests.rs.
    #[test]
    fn a_guessed_config_starts_with_the_address() {
        let config = config(ConfigSource::Guess, "user@example.invalid");
        assert_eq!(
            drive_failing_logons(config),
            [
                "user@example.invalid:cram-md5",
                "user:cram-md5",
                "user:password",
                "user@example.invalid:password",
            ]
        );
    }

    #[test]
    fn a_local_part_config_falls_back_to_the_address() {
        let config = config(ConfigSource::User, "user");
        assert_eq!(
            drive_failing_logons(config),
            [
                "user:cram-md5",
                "user@example.invalid:cram-md5",
                "user:password",
                "user@example.invalid:password",
            ]
        );
    }

    #[test]
    fn outgoing_follows_the_broken_method() {
        let mut config = config(ConfigSource::User, "user");
        let mut order = LogonOrder::new(&config);
        while config.incoming.auth == AuthMethod::CramMd5 {
            assert!(order.next(&mut config));
        }
        assert_eq!(config.outgoing.auth, AuthMethod::Password);
        assert_eq!(config.outgoing.auth_alternatives, []);
    }
}
