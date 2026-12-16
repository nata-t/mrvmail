//! Hostile HTML through `sanitize_html`: nothing that runs code, navigates,
//! submits or loads uncounted remote content survives. The content-policy
//! cases are the element types of Thunderbird's
//! `mail/test/browser/content-policy/browser_generalContentPolicy.js`.
#![allow(clippy::unwrap_used)]

use mrv_mime::{SanitizeContext, sanitize_html};

const URL: &str = "http://mochi.test:8888/browser/comm/mail/test/browser/content-policy/html/";

fn clean(html: &str) -> mrv_mime::SanitizedHtml {
    sanitize_html(html, &SanitizeContext::default())
}

/// What no output may contain, in any case.
const NEVER: &[&str] = &[
    "<script",
    "onerror",
    "onload",
    "onclick",
    "javascript:",
    "<iframe",
    "srcdoc",
    "<base",
    "<meta",
    "<form",
    "<input",
    "<object",
    "<embed",
    "<svg",
    "<link",
    "vbscript:",
];

fn assert_inert(html: &str) {
    let out = clean(html).html.to_ascii_lowercase();
    for bad in NEVER {
        assert!(!out.contains(bad), "{bad} survived in {out}");
    }
}

#[test]
fn sanitize_event_handlers_and_script_urls() {
    assert_inert(
        r#"<img src="x" onerror="alert(1)"><body onload="alert(2)"><a href="javascript:alert(3)">a</a>"#,
    );
    assert_inert(
        r#"<a href="JaVaScRiPt:alert(1)">a</a><a href="  javascript:alert(1)">b</a><a href="java&#x09;script:alert(1)">c</a>"#,
    );
    assert_inert(r#"<a href="vbscript:msgbox(1)">v</a><img src="javascript:alert(1)">"#);
}

#[test]
fn sanitize_svg_and_math_scripts() {
    assert_inert(
        r#"<svg><script>alert(1)</script><a xlink:href="javascript:alert(1)"><text>x</text></a></svg>"#,
    );
    assert_inert("<math><mtext><table><mglyph><style><img src=x onerror=alert(1)>");
}

#[test]
fn sanitize_navigation_base_and_forms() {
    assert_inert(
        r#"<meta http-equiv="refresh" content="0;url=https://evil.example"><base href="https://evil.example/">"#,
    );
    assert_inert(
        r#"<form action="https://evil.example"><input name="password"><button formaction="https://evil.example">go</button></form>"#,
    );
    assert_inert(
        r#"<iframe srcdoc="<script>alert(1)</script>"></iframe><object data="x.swf"></object><embed src="x.swf">"#,
    );
}

#[test]
fn sanitize_style_cannot_run_or_overlay() {
    let out = clean(r#"<div style="position:fixed;top:0;left:0;width:100%;behavior:url(x.htc);background:url(javascript:alert(1))">fake</div>"#).html;
    assert!(
        !out.contains("fixed") && !out.contains("behavior") && !out.contains("javascript"),
        "{out}"
    );
}

/// The element types of `browser_generalContentPolicy.js`.
#[test]
fn sanitize_content_policy_element_types() {
    // Image and Video: kept, counted, left for the CSP to block.
    let image = clean(&format!(r#"<img id="testelement" src="{URL}pass.png"/>"#));
    assert!(image.html.contains(&format!("{URL}pass.png")));
    assert_eq!(image.remote.count, 1);
    assert!(image.remote.hosts.contains("mochi.test"));
    let video = clean(&format!(
        r#"<video id="testelement" src="{URL}video.webm"/>"#
    ));
    assert_eq!(video.remote.count, 1);
    // Image-Data: a data: image is inline content, not remote.
    let data = clean(r#"<img id="testelement" src="data:image/png;base64,iVBORw0KGgo="/>"#);
    assert!(data.html.contains("data:image/png"));
    assert_eq!(data.remote.count, 0);
    // Iframe-Image, Iframe-datauri-Image and Iframe-srcdoc-Image: no frame
    // survives, so nothing inside one can load.
    for frame in [
        format!("<iframe id='testelement' src='{URL}remoteimage.html' />"),
        format!("<iframe src='data:text/html,<img src=\"{URL}pass.png\">'></iframe>"),
        format!(
            "<iframe id='testelement' srcdoc='<html><img src=\"{URL}pass.png\" alt=\"pichere\"/>'></iframe>"
        ),
    ] {
        let out = clean(&frame);
        assert!(
            !out.html.contains("<iframe") && !out.html.contains("pass.png"),
            "{}",
            out.html
        );
        assert_eq!(
            out.remote.count, 0,
            "{frame} -> {} {:?}",
            out.html, out.remote
        );
    }
}
