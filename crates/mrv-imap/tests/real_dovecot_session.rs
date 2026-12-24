//! A whole session setup against the local Dovecot (`just dovecot-up`):
//! TLS with its self-signed certificate pinned, login, then NAMESPACE,
//! COMPRESS, ENABLE and ID, and a command over the compressed stream. Runs
//! only in the `integration` nextest profile.
#![allow(clippy::unwrap_used)]

use imap_next::imap_types::command::CommandBody;
use mrv_imap::{
    AccountImapSettings, Credential, Endpoint, ImapConnection, ImapError, ListPlan, Login,
    build_folder_tree,
};
use mrv_net::{TcpDialer, TlsError, TlsPolicy};
use mrv_types::FolderFlags;
use mrv_types::{AuthMethod, Security};

/// The throwaway password in `tools/docker/dovecot/users`.
const PASSWORD: &str = "alice-local-test-password";

fn endpoint() -> Endpoint {
    Endpoint::new("127.0.0.1", 10993, Security::Tls)
}

/// Pins the certificate the way a user trusts it: from the refusal.
async fn pinned() -> TlsPolicy {
    let refused = ImapConnection::connect(&TcpDialer, &endpoint(), TlsPolicy::Verify)
        .await
        .err()
        .unwrap();
    let ImapError::Tls(TlsError::Cert(problem)) = refused else {
        panic!("expected a refused certificate: {refused:?}")
    };
    TlsPolicy::Pinned {
        sha256: problem.sha256,
    }
}

#[tokio::test]
async fn real_dovecot_session_setup_with_compress() {
    let tls = pinned().await;
    let mut connection = ImapConnection::connect(&TcpDialer, &endpoint(), tls)
        .await
        .unwrap();
    let login = Login {
        username: "alice@mrv.test",
        auth: AuthMethod::Password,
        credential: Credential::Password(PASSWORD),
    };
    connection.authenticate(&login).await.unwrap();
    let info = connection
        .after_authenticated(&AccountImapSettings::default())
        .await
        .unwrap();
    assert!(info.compressed);
    let namespaces = info.namespaces.clone().unwrap();
    assert!(
        info.enabled
            .iter()
            .any(|name| name.eq_ignore_ascii_case("QRESYNC")),
        "{:?}",
        info.enabled
    );
    assert!(info.server_id.clone().unwrap().contains("Dovecot"));
    let plan = ListPlan {
        namespaces,
        server_id: info.server_id,
    };
    let mailboxes = connection.list_mailboxes(&plan).await.unwrap();
    let folders = build_folder_tree(mailboxes, &plan.namespaces);
    let inbox = folders.iter().find(|f| f.remote_path == "INBOX").unwrap();
    assert!(inbox.flags.contains(FolderFlags::INBOX));
    let list = CommandBody::list("", "*").unwrap();
    let completed = connection.execute_ok(list).await.unwrap();
    assert_ne!(completed.data.len(), 0);
    connection.execute_ok(CommandBody::Noop).await.unwrap();
}
