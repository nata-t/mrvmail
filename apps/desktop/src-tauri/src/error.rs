use mrv_accounts::{AccountsError, OAuthError};
use mrv_core::CoreError;
use mrv_mailbox::MailboxError;
use serde::Serialize;

/// What kind of failure a command hit, so the UI can react without parsing
/// the message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
pub enum CommandErrorKind {
    /// The arguments were wrong: a bad setting key or scope, a value too large.
    InvalidInput,
    /// Something failed inside the core, such as a database error.
    Internal,
}

/// What a failed command returns to the UI. The core-client exposes it as the
/// `CoreError` union.
#[derive(Debug, Serialize, specta::Type)]
pub struct CommandError {
    pub kind: CommandErrorKind,
    pub message: String,
}

impl From<CoreError> for CommandError {
    fn from(error: CoreError) -> Self {
        let kind = match &error {
            CoreError::InvalidSettingScope(_)
            | CoreError::InvalidSettingKey(_)
            | CoreError::SettingTooLarge { .. }
            | CoreError::UnknownAttachment(_)
            | CoreError::EmptyAttachment(_)
            | CoreError::Mailbox(
                MailboxError::InvalidView(_)
                | MailboxError::UnknownView(_)
                | MailboxError::UnknownMessage(_)
                | MailboxError::UnknownThread(_)
                | MailboxError::NoRemoteSender(_),
            ) => CommandErrorKind::InvalidInput,
            CoreError::Accounts(error) => accounts_kind(error),
            CoreError::Mailbox(
                MailboxError::Store(_) | MailboxError::BlobsNotSaved(_) | MailboxError::Task(_),
            )
            | CoreError::Store(_)
            | CoreError::DataDir { .. }
            | CoreError::AttachmentFile { .. }
            | CoreError::Logging(_)
            | CoreError::NetworkSetup(_)
            | CoreError::Sync(_)
            | CoreError::Payload(_) => CommandErrorKind::Internal,
        };
        log_failure(&error, kind);
        Self {
            kind,
            message: error.to_string(),
        }
    }
}

/// A refused sign-in (a wrong password, an untrusted certificate, the
/// wrong connection security) is a normal step of adding an account: the
/// setup's `Failed` stage shows it, so it is logged at info, not warn.
fn log_failure(error: &CoreError, kind: CommandErrorKind) {
    if is_refused_sign_in(error) {
        tracing::info!(%error, "sign-in check failed");
    } else {
        tracing::warn!(%error, ?kind, "command failed");
    }
}

fn is_refused_sign_in(error: &CoreError) -> bool {
    matches!(error, CoreError::Accounts(AccountsError::Verify(_)))
}

fn accounts_kind(error: &AccountsError) -> CommandErrorKind {
    match error {
        AccountsError::InvalidAddress(_)
        | AccountsError::EmptyName
        | AccountsError::IncompleteConfig
        | AccountsError::AlreadyExists
        | AccountsError::UnknownSetup(_)
        | AccountsError::NotVerified
        | AccountsError::UntrustableCertificate
        // The setup's `Failed` stage carries what the UI needs.
        | AccountsError::Verify(_)
        | AccountsError::UnknownServer(_)
        | AccountsError::NoServer(..)
        | AccountsError::UnknownAccount(_)
        | AccountsError::UnknownIdentity(_)
        | AccountsError::LocalFoldersStay
        | AccountsError::NoPassword(_)
        | AccountsError::InvalidSetting(_)
        | AccountsError::NameTooLong(_) => CommandErrorKind::InvalidInput,
        AccountsError::Store(_) | AccountsError::Credentials(_) => CommandErrorKind::Internal,
        AccountsError::OAuth(error) => oauth_kind(error),
    }
}

/// A missing grant or a refusal is the user's to fix (sign in again); a
/// broken keychain, database or socket isn't.
fn oauth_kind(error: &OAuthError) -> CommandErrorKind {
    match error {
        OAuthError::Keychain(_) | OAuthError::Store(_) | OAuthError::Listen(_) => {
            CommandErrorKind::Internal
        }
        _ => CommandErrorKind::InvalidInput,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_arguments_are_invalid_input() {
        let error = CommandError::from(CoreError::InvalidSettingKey("UI".into()));
        assert_eq!(error.kind, CommandErrorKind::InvalidInput);
        assert_eq!(error.message, "`UI` is not a valid setting key");
    }

    #[test]
    fn a_closed_view_is_invalid_input() {
        let error = CommandError::from(CoreError::from(MailboxError::UnknownView(7)));
        assert_eq!(error.kind, CommandErrorKind::InvalidInput);
        assert_eq!(error.message, "no open view 7");
    }

    #[test]
    fn an_existing_account_is_invalid_input() {
        let error = CommandError::from(CoreError::Accounts(AccountsError::AlreadyExists));
        assert_eq!(error.kind, CommandErrorKind::InvalidInput);
        assert_eq!(error.message, "this account already exists");
    }

    #[test]
    fn a_refused_sign_in_is_not_a_warning() {
        let failure = mrv_accounts::VerifyFailure {
            role: mrv_types::ServerRole::Outgoing,
            error: mrv_accounts::VerifyError::NotTls,
        };
        let refused = CoreError::Accounts(AccountsError::Verify(failure));
        assert!(is_refused_sign_in(&refused));
        assert!(!is_refused_sign_in(&CoreError::Accounts(
            AccountsError::AlreadyExists
        )));
    }

    #[test]
    fn core_failures_are_internal() {
        let error = CommandError::from(CoreError::Logging("no disk".into()));
        let json = serde_json::to_value(&error).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "kind": "Internal", "message": "could not start logging: no disk" })
        );
    }
}
