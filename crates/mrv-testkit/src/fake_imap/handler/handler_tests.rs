use crate::fake_imap::FakeImap;
use crate::fake_server::test_client::TestClient;

async fn connected() -> (crate::FakeServer, TestClient) {
    let server = FakeImap::default().start().await.unwrap();
    let mut client = TestClient::plain(&server).await;
    assert_eq!(client.line().await, "* OK IMAP4rev1 Fakeserver started up");
    (server, client)
}

#[tokio::test]
async fn a_synchronizing_literal_gets_a_continuation() {
    let (_server, mut client) = connected().await;
    assert_eq!(
        client.ask("1 LOGIN {4}", "+").await,
        ["+ Ready for literal data"]
    );
    assert_eq!(
        client.ask("user password", "1 ").await,
        ["1 OK authenticated"]
    );
}

#[tokio::test]
async fn a_non_synchronizing_literal_is_read_at_once() {
    let (_server, mut client) = connected().await;
    client.send("1 LOGIN {4+}").await;
    client.send("user {8+}").await;
    // No `+` in between: LITERAL+ data follows the line right away.
    assert_eq!(client.ask("password", "1 ").await, ["1 OK authenticated"]);
}

#[tokio::test]
async fn commands_outside_their_state_are_refused() {
    let (server, mut client) = connected().await;
    let reply = client.ask("1 SELECT INBOX", "1 ").await;
    assert_eq!(reply, ["1 BAD illegal command for current state 0"]);
    assert_eq!(server.commands(), ["SELECT"]);
}

#[tokio::test]
async fn an_unparsable_line_gets_bad_with_its_tag() {
    let (server, mut client) = connected().await;
    assert_eq!(
        client.ask("7 FROBNICATE now", "7 ").await,
        ["7 BAD parse error"]
    );
    assert_eq!(server.commands(), ["FROBNICATE"]);
}
