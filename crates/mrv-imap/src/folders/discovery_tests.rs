//! Signing in to a fake server and discovering its folders, for the folder
//! tests.
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::FakeServer;
use mrv_testkit::fake_imap::FakeImap;
use mrv_types::{AuthMethod, RemoteFolder, Security};

use super::{ListPlan, NamespaceList, build_folder_tree};
use crate::{AccountImapSettings, Credential, Endpoint, ImapConnection, Login};

/// A signed-in, set-up connection and the plan its listing needs. Keep the
/// server: dropping it stops it.
pub(crate) async fn session(options: FakeImap) -> (FakeServer, ImapConnection, ListPlan) {
    let server = options.start().await.unwrap();
    let dialer = MapDialer::new().route("localhost", 143, server.addr());
    let endpoint = Endpoint::new("localhost", 143, Security::None);
    let mut conn = ImapConnection::connect(&dialer, &endpoint, TlsPolicy::Verify)
        .await
        .unwrap();
    let login = Login {
        username: "user",
        auth: AuthMethod::Password,
        credential: Credential::Password("password"),
    };
    conn.authenticate(&login).await.unwrap();
    let info = conn
        .after_authenticated(&AccountImapSettings::default())
        .await
        .unwrap();
    let namespaces = match info.namespaces {
        Some(namespaces) => namespaces,
        None => NamespaceList::single_personal(conn.hierarchy_delimiter().await.unwrap()),
    };
    (
        server,
        conn,
        ListPlan {
            namespaces,
            server_id: info.server_id,
        },
    )
}

/// The folders of a fake server, as a refresh builds them.
pub(crate) async fn discovered(options: FakeImap) -> Vec<RemoteFolder> {
    let (_server, mut conn, plan) = session(options).await;
    let mailboxes = conn.list_mailboxes(&plan).await.unwrap();
    build_folder_tree(mailboxes, &plan.namespaces)
}
