use super::email_policy;

fn clean(html: &str) -> String {
    email_policy().clean(html).to_string()
}

#[test]
fn newsletter_layout_survives() {
    let html = r##"<center><table width="600" cellpadding="0" bgcolor="#ffffff" align="center">
<tr><td style="padding:8px" valign="top" colspan="2"><font face="Arial" color="red" size="2">Hello</font></td></tr>
</table></center>
<style>.x { color: red }</style>
<p class="lead" dir="rtl" lang="he">שלום</p>"##;
    insta::assert_snapshot!(clean(html));
}

#[test]
fn dangerous_tags_go_with_their_content() {
    let html = r#"<p>a</p><script>alert(1)</script><iframe src="https://x.example"></iframe>
<object data="x"></object><embed src="x"><form action="https://x.example"><input name="q"></form>
<base href="https://evil.example/"><meta http-equiv="refresh" content="0;url=https://x.example">
<title>t</title><svg><script>alert(2)</script></svg><p>b</p>"#;
    insta::assert_snapshot!(clean(html));
}

#[test]
fn links_open_outside_with_no_referrer() {
    let html = r#"<a href="https://example.com/x" onclick="steal()" target="_self">x</a>
<a href="javascript:alert(1)">js</a><a href="mailto:ana@example.com">mail</a>
<a href="ftp://example.com/file">ftp</a><a href="/relative">rel</a>"#;
    insta::assert_snapshot!(clean(html));
}

#[test]
fn event_handlers_and_unknown_attributes_are_dropped() {
    let html = r#"<img src="https://x.example/a.png" onerror="alert(1)" data-x="1" alt="A">
<div onmouseover="x()" id="main" style="color:red">t</div>"#;
    insta::assert_snapshot!(clean(html));
}
