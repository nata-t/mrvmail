use std::sync::Arc;

use ammonia::UrlRelative;

use super::*;
use crate::sanitize::email_policy;

/// Cleans `html` with the policy and a rewriter that maps `logo@x` to part 2.
fn clean(html: &str) -> (String, RemoteResources) {
    let mut map = HashMap::new();
    map.insert(
        "logo@x".to_owned(),
        "mrv://localhost/message/7/part/2".to_owned(),
    );
    let rewriter = Arc::new(UrlRewriter::new(CidMap(map)));
    let filter = Arc::clone(&rewriter);
    // With the rewriter attached, relative URLs reach it and it decides.
    let out = email_policy()
        .url_relative(UrlRelative::PassThrough)
        .attribute_filter(move |element, attribute, value| {
            filter.attribute(element, attribute, value)
        })
        .clean(html)
        .to_string();
    (out, rewriter.remote())
}

#[test]
fn cid_images_point_at_their_part() {
    let (out, remote) =
        clean(r#"<img src="cid:logo@x"><img src="CID:logo%40x"><img src="cid:missing@x">"#);
    assert_eq!(
        out,
        r#"<img src="mrv://localhost/message/7/part/2"><img src="mrv://localhost/message/7/part/2"><img src="">"#
    );
    assert_eq!(remote.count, 0);
}

#[test]
fn remote_resources_are_kept_and_counted() {
    let html = r#"<img src="https://t.example/p.gif"><table background="http://bg.example/b.png"><tr><td>x</td></tr></table>
<img srcset="https://a.example/1x.png 1x, cid:logo@x 2x"><video poster="//v.example/p.jpg"></video>
<p style="background:url(https://css.example/i.png)">t</p>"#;
    let (out, remote) = clean(html);
    assert_eq!(remote.count, 5, "{out} {remote:?}");
    let hosts: Vec<_> = remote.hosts.iter().map(String::as_str).collect();
    assert_eq!(
        hosts,
        [
            "a.example",
            "bg.example",
            "css.example",
            "t.example",
            "v.example"
        ]
    );
    assert!(
        out.contains(
            r#"srcset="https://a.example/1x.png 1x, mrv://localhost/message/7/part/2 2x""#
        ),
        "{out}"
    );
    assert!(out.contains(r#"poster="https://v.example/p.jpg""#), "{out}");
}

#[test]
fn links_keep_only_web_and_mail() {
    let (out, _) = clean(
        r#"<a href="https://x.example">w</a><a href="mailto:a@x.example">m</a><a href="cid:logo@x">c</a><a href="data:text/html,x">d</a><a href="mrv://localhost/attachment/1">r</a>"#,
    );
    assert_eq!(out.matches("href=").count(), 2, "{out}");
}

#[test]
fn data_urls_only_for_images() {
    let (out, _) = clean(
        r#"<img src="data:image/png;base64,AAAA"><video src="data:video/mp4;base64,AA"></video><img src="data:text/html;base64,PHNjcmlwdD4=">"#,
    );
    assert_eq!(
        out,
        r#"<img src="data:image/png;base64,AAAA"><video></video><img>"#
    );
}

#[test]
fn messages_cannot_write_mrv_urls_themselves() {
    let (out, _) = clean(
        r#"<img src="mrv://localhost/attachment/3"><p style="background:url(mrv://localhost/attachment/3)">t</p>"#,
    );
    assert!(!out.contains("attachment/3"), "{out}");
}

#[test]
fn relative_urls_are_dropped_and_bad_srcsets_go_whole() {
    let (out, remote) = clean(
        r#"<img src="/x.png"><img src="x.png"><a href="page.html">r</a><img srcset="https://a.example/1x.png 1x, javascript:x 2x">"#,
    );
    assert_eq!(out.matches("<img>").count(), 3, "{out}");
    assert!(!out.contains("href") && !out.contains("src"), "{out}");
    assert_eq!(remote.count, 0);
}
