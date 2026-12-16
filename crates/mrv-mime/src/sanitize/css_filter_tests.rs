use super::*;

fn filtered(css: &str) -> (String, RemoteResources) {
    let mut remote = RemoteResources::default();
    let out = filter_css(css, &mut remote);
    (out, remote)
}

#[test]
fn keeps_ordinary_styles() {
    let css =
        ".a { color: red; font: 12px Arial } @media (max-width: 600px) { .b { width: 100% } }";
    assert_eq!(filtered(css).0, css);
}

#[test]
fn drops_imports_and_script_hooks() {
    let css = "@import url(https://evil.example/x.css); .a { behavior: url(x.htc); color: red; \
               width: expression(alert(1)); -moz-binding: url(x.xml#b) }";
    assert_eq!(filtered(css).0, " .a { color: red;}");
}

#[test]
fn comments_and_escapes_cannot_hide_a_rule() {
    let (out, _) =
        filtered(".a { width: exp/**/ression(alert(1)); posit\\ion: fixed; color: blue }");
    assert_eq!(out, ".a { color: blue }");
}

#[test]
fn fixed_and_sticky_positions_are_dropped() {
    for value in ["fixed", "FIXED !important", " sticky"] {
        let (out, _) = filtered(&format!("position:{value}; top: 0"));
        assert_eq!(out, " top: 0", "{value}");
    }
    assert_eq!(filtered("position: relative").0, "position: relative");
}

#[test]
fn style_attributes_are_filtered_too() {
    let (out, _) = filtered("color:red; position:fixed; z-index: 9999");
    assert_eq!(out, "color:red; z-index: 9999");
}

#[test]
fn remote_urls_are_counted() {
    let css = ".a { background: url('https://t.example/p.gif') } .b { background-image: url(\"//cdn.example/x.png\"), url(cid:logo@x) } \
               @font-face { src: url(data:font/woff2;base64,AAAA) }";
    let (out, remote) = filtered(css);
    assert_eq!(out, css);
    assert_eq!(remote.count, 2);
    assert!(remote.hosts.contains("t.example") && remote.hosts.contains("cdn.example"));
}

#[test]
fn the_callback_can_rewrite_urls() {
    let out = filter_css_with("background: url(cid:logo@x)", &mut |url| {
        url.starts_with("cid:")
            .then(|| "mrv://localhost/part/2".to_owned())
    });
    assert_eq!(out, "background: url(\"mrv://localhost/part/2\")");
}

#[test]
fn an_unclosed_string_ends_at_the_line_break() {
    let (out, _) = filtered(".a { content: \"open\n; position: fixed; color: red }");
    assert!(!out.contains("fixed"), "{out}");
    assert!(out.contains("color: red"), "{out}");
}
