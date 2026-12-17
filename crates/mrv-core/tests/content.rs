//! `mrv://` content from a real core: bodies with their CSP, parts, 404s,
//! and the height reporter's hash matching what the document carries.
#![allow(clippy::unwrap_used)]

#[path = "support/core_with.rs"]
mod support;

use base64::Engine;
use mrv_core::{
    ContentResponse, ContentRoute, Core, FRAME_HEIGHT_REPORTER, PART_CSP, content_disposition,
    reporter_hash,
};
use mrv_testkit::TempDataDir;
use sha2::{Digest, Sha256};
use support::tb_message;

/// A core with the named `tb-data` messages imported, IDs from 1.
async fn core_with(names: &[&str]) -> (TempDataDir, Core) {
    support::core_with(names.iter().map(|n| tb_message(n)).collect()).await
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

#[tokio::test]
async fn attachments_are_served_as_downloads() {
    let (_dir, core) = core_with(&["10-plaintext+(HTML+embedded-image)+attachment.eml"]).await;
    let detail = core.message_detail(mrv_types::MessageId(1)).await.unwrap();
    let listed = detail.attachments.iter().find(|a| !a.is_inline).unwrap();
    let response = get(&core, &format!("/attachment/{}", listed.id)).await;
    assert_eq!(response.status, 200);
    assert_eq!(response.content_type, "image/png");
    assert!(response.body.starts_with(b"\x89PNG"));
    assert_eq!(
        header(&response, "Content-Disposition"),
        "attachment; filename*=UTF-8''attach2.png"
    );
    assert_eq!(header(&response, "Content-Security-Policy"), PART_CSP);
    assert_eq!(get(&core, "/attachment/999").await.status, 404);
}

#[test]
fn file_names_cannot_break_the_header() {
    assert_eq!(
        content_disposition("a \"b\";\r\nX: y é.txt"),
        "attachment; filename*=UTF-8''a%20%22b%22%3B%0D%0AX%3A%20y%20%C3%A9.txt"
    );
}
