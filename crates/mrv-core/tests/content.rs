//! `mrv://` content from a real core: bodies with their CSP, parts, 404s,
//! and the height reporter's hash matching what the document carries.
#![allow(clippy::unwrap_used)]

use base64::Engine;
use mrv_core::{ContentResponse, ContentRoute, Core, FRAME_HEIGHT_REPORTER, reporter_hash};
use mrv_mailbox::{
    FolderSpec, IngestBatch, LocationInput, NoEvents, PrepareContext, RawMessage, prepare_all,
};
use mrv_testkit::TempDataDir;
use mrv_types::FolderFlags;
use sha2::{Digest, Sha256};

const TB_DATA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../mrv-testkit/fixtures/tb-data"
);

/// A core with the named `tb-data` messages imported, IDs from 1.
async fn core_with(names: &[&str]) -> (TempDataDir, Core) {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    let mailbox = core.mailbox();
    let account = mailbox.ensure_local_account().await.unwrap();
    let spec = FolderSpec {
        parent: None,
        name: "Inbox".into(),
        flags: FolderFlags::INBOX,
        sort_order: Some(0),
    };
    let inbox = mailbox.ensure_folder(account, spec).await.unwrap();
    let raws: Vec<RawMessage> = names
        .iter()
        .map(|n| RawMessage::from(std::fs::read(format!("{TB_DATA}/{n}")).unwrap()))
        .collect();
    let mut batch = IngestBatch::new(account);
    for prepared in prepare_all(&raws, mailbox.blobs(), &PrepareContext::default()) {
        batch.push(prepared.unwrap(), LocationInput::local(inbox));
    }
    batch.commit(mailbox.writer(), &NoEvents).await.unwrap();
    (dir, core)
}

async fn get(core: &Core, path: &str) -> ContentResponse {
    let (path, query) = path
        .split_once('?')
        .map_or((path, None), |(p, q)| (p, Some(q)));
    core.content()
        .serve(ContentRoute::parse(path, query))
        .await
        .unwrap()
}

fn header<'a>(response: &'a ContentResponse, name: &str) -> &'a str {
    response
        .headers
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map_or("", |(_, v)| v)
}

/// 5.3.4's check: the CSP's hash is the hash of the script the document runs.
#[tokio::test]
async fn csp_hash_matches_the_reporter_in_the_document() {
    let expected =
        base64::engine::general_purpose::STANDARD.encode(Sha256::digest(FRAME_HEIGHT_REPORTER));
    assert_eq!(reporter_hash(), expected);
    let (_dir, core) = core_with(&["01-plaintext.eml"]).await;
    let body = get(&core, "/message/1/body?theme=light").await;
    let html = String::from_utf8(body.body).unwrap();
    let script = html
        .split("<script>")
        .nth(1)
        .unwrap()
        .split("</script>")
        .next()
        .unwrap();
    let served = base64::engine::general_purpose::STANDARD.encode(Sha256::digest(script));
    assert!(
        header(
            &get(&core, "/message/1/body").await,
            "Content-Security-Policy"
        )
        .contains(&format!("'sha256-{served}'"))
    );
    assert_eq!(served, expected);
}

#[tokio::test]
async fn html_body_with_a_cid_image() {
    let (_dir, core) = core_with(&["05-HTML+embedded-image.eml"]).await;
    let body = get(&core, "/message/1/body?theme=dark").await;
    assert_eq!(
        (body.status, body.content_type.as_str()),
        (200, "text/html; charset=utf-8")
    );
    let html = String::from_utf8(body.body.clone()).unwrap();
    assert!(
        html.contains(r#"src="mrv://localhost/message/1/part/2""#),
        "{html}"
    );
    assert!(html.contains("color-scheme: dark"));
    let csp = header(&body, "Content-Security-Policy");
    assert!(
        csp.starts_with("default-src 'none'; script-src 'sha256-")
            && csp.contains("img-src mrv: data:;"),
        "{csp}"
    );
    assert_eq!(header(&body, "X-Content-Type-Options"), "nosniff");

    let image = get(&core, "/message/1/part/2").await;
    assert_eq!(
        (image.status, image.content_type.as_str()),
        (200, "image/png")
    );
    assert!(image.body.starts_with(b"\x89PNG"));
    assert_eq!(
        header(&image, "Content-Security-Policy"),
        "default-src 'none'; sandbox"
    );
}

#[tokio::test]
async fn plain_body_and_missing_things() {
    let (_dir, core) = core_with(&["01-plaintext.eml"]).await;
    let html = String::from_utf8(get(&core, "/message/1/body").await.body).unwrap();
    assert!(html.contains("<div class=\"mrv-plain\">") && html.contains("color-scheme: light"));
    for path in [
        "/message/2/body",
        "/message/1/part/9",
        "/nope",
        "/attachment/1",
    ] {
        assert_eq!(get(&core, path).await.status, 404, "{path}");
    }
}
