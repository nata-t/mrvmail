//! A signed-in connection to a fake server, for the quirk tests.
#![allow(dead_code, reason = "each quirk test uses a different part")]

use mrv_imap::{
    AccountImapSettings, Credential, Endpoint, ImapConnection, ListPlan, Login, NamespaceList,
};
use mrv_net::TlsPolicy;
use mrv_net::testing::MapDialer;
use mrv_testkit::FakeServer;
use mrv_testkit::fake_imap::FakeImap;
use mrv_types::{AuthMethod, Security};

/// Connects to a started server and signs in as `user`.
pub async fn connect(server: &FakeServer) -> ImapConnection {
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
    conn
}

/// A signed-in, set-up connection and the plan its listing needs. Keep the
/// server: dropping it stops it.
pub async fn session(options: FakeImap) -> (FakeServer, ImapConnection, ListPlan) {
    let server = options.start().await.unwrap();
    let mut conn = connect(&server).await;
    let info = conn
        .after_authenticated(&AccountImapSettings::default())
        .await
        .unwrap();
    let namespaces = match info.namespaces {
        Some(namespaces) => namespaces,
        None => NamespaceList::single_personal(conn.hierarchy_delimiter().await.unwrap()),
    };
    let plan = ListPlan {
        namespaces,
        server_id: info.server_id,
    };
    (server, conn, plan)
}
