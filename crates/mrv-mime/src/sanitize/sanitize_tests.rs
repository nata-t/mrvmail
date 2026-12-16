use super::*;

#[test]
fn style_elements_are_filtered() {
    let out = sanitize_html(
        "<style>@import url(https://x.example/a.css); .a { position: fixed; color: red; background: url(https://t.example/p.gif) }</style><p class=a>t</p>",
        &SanitizeContext::default(),
    );
    assert_eq!(
        out.html,
        "<style> .a { color: red; background: url(https://t.example/p.gif) }</style><p class=\"a\">t</p>"
    );
    assert_eq!(out.remote.count, 1);
}

#[test]
fn a_style_tag_inside_an_attribute_is_only_text() {
    let html = r#"<p title="<style>">x</p><style>.b { position: fixed }</style><p>y; z</p>"#;
    let out = sanitize_html(html, &SanitizeContext::default()).html;
    // The serializer escapes it; the scanner would skip it even if not.
    assert!(out.contains(r#"<p title="&lt;style&gt;">x</p>"#), "{out}");
    assert!(out.contains("<style>.b {}</style>"), "{out}");
    assert!(out.contains("<p>y; z</p>"), "{out}");
}
