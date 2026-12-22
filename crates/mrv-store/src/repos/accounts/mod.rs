mod accounts_repo;
mod identities_repo;
mod servers_repo;
mod text_column;

pub use accounts_repo::{
    AccountRow, NewAccount, delete_account, find_local_account, insert_account, list_accounts,
};
pub use identities_repo::{IdentityRow, NewIdentity, insert_identity, list_identities};
/// Moved to `mrv-types` in Phase 6; re-exported so callers keep one import.
pub use mrv_types::AccountKind;
pub use servers_repo::{
    NewServer, ServerAddress, ServerRow, find_servers_at, get_server, insert_server, list_servers,
    set_credential_ref,
};

#[cfg(test)]
mod accounts_tests;
