use mrv_store::StoreError;
use mrv_types::{AccountId, IdentityId, ServerId, ServerRole, SetupId};

use crate::{CredentialError, VerifyFailure};

/// Errors from account operations.
#[derive(Debug, thiserror::Error)]
pub enum AccountsError {
    #[error(transparent)]
    Store(#[from] StoreError),

    /// An email address without exactly one `@`, or with an empty side.
    #[error("not an email address: {0:?}")]
    InvalidAddress(String),

    /// The sender name is empty (`replaceVariables` requires one).
    #[error("the name is empty")]
    EmptyName,

    /// A config to save still has a placeholder or an empty host, port or
    /// username.
    #[error("the server settings are incomplete")]
    IncompleteConfig,

    /// The system keychain couldn't store or read a secret.
    #[error(transparent)]
    Credentials(#[from] CredentialError),

    /// An account already signs in to this incoming server as this user
    /// (`checkIncomingServerAlreadyExists`).
    #[error("this account already exists")]
    AlreadyExists,

    /// No account setup has this ID: it finished, was cancelled, or never
    /// started.
    #[error("no account setup {0:?}")]
    UnknownSetup(SetupId),

    /// A login failed while verifying a setup; the setup's `Failed` stage
    /// says the same for the UI.
    #[error(transparent)]
    Verify(#[from] VerifyFailure),

    /// `finish_setup` before a successful `verify_setup`.
    #[error("the account's logins haven't been verified")]
    NotVerified,

    /// The fingerprint isn't the one the last verification was refused
    /// for, or that certificate was made for another host.
    #[error("this certificate can't be trusted")]
    UntrustableCertificate,

    /// No server has this ID.
    #[error("no server {0:?}")]
    UnknownServer(ServerId),

    /// The account doesn't exist or has no server in this role.
    #[error("account {0:?} has no {1:?} server")]
    NoServer(AccountId, ServerRole),

    /// No account has this ID.
    #[error("no account {0:?}")]
    UnknownAccount(AccountId),

    /// No identity has this ID.
    #[error("no identity {0:?}")]
    UnknownIdentity(IdentityId),

    /// Local Folders belong to the app and can't be removed
    /// (`removeAccount` is disabled for them).
    #[error("Local Folders can't be removed")]
    LocalFoldersStay,

    /// A changed server can't be checked without its saved password.
    #[error("no password is saved for server {0:?}")]
    NoPassword(ServerId),

    /// A setting value of the wrong kind or out of range.
    #[error("{0} doesn't take this value")]
    InvalidSetting(&'static str),

    /// `OAuth2`: no grant, no client registration, or a token request that
    /// failed.
    #[error(transparent)]
    OAuth(#[from] crate::OAuthError),

    /// An account name longer than the limit (in characters).
    #[error("the account name is longer than {0} characters")]
    NameTooLong(usize),
}
