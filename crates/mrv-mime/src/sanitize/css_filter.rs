use super::RemoteResources;

/// Properties that run code or load bindings in some engine.
const BANNED_PROPERTIES: [&str; 2] = ["behavior", "-moz-binding"];

/// What to do with a URL found in CSS: `None` keeps it, `Some` replaces it
/// (an empty string blocks it).
pub type UrlCallback<'a> = dyn FnMut(&str) -> Option<String> + 'a;

// ANCHOR: filter_css
/// Filters a stylesheet or a `style` attribute: drops `@import`, script
/// hooks (`expression(`, `behavior`, `-moz-binding`), escaped property names,
/// and `position: fixed` or `sticky`, which could lay a fake dialog over
/// the app. Records every remote `url(…)`.
#[must_use]
pub fn filter_css(css: &str, remote: &mut RemoteResources) -> String {
    filter_css_with(css, &mut |url| {
        remote.record(url);
        None
    })
}
// ANCHOR_END: filter_css

/// [`filter_css`], handing each `url(…)` to `on_url`.
pub fn filter_css_with(css: &str, on_url: &mut UrlCallback<'_>) -> String {
    let css = strip_comments(css);
    let mut out = String::with_capacity(css.len());
    let mut depth = 0usize;
    for (segment, end) in segments(&css) {
        let kept = match end {
            Some('{') => {
                depth += 1;
                push_prelude(&mut out, segment)
            }
            Some(';') if depth == 0 && segment.trim_start().starts_with('@') => {
                push_statement(&mut out, segment)
            }
            _ => push_declaration(&mut out, segment, on_url),
        };
        // A dropped piece takes its `;` with it; braces always stay.
        if let Some(c) = end.filter(|c| kept || *c != ';') {
            out.push(c);
        }
        if end == Some('}') {
            depth = depth.saturating_sub(1);
        }
    }
    out
}

/// A selector or at-rule prelude, kept as written.
fn push_prelude(out: &mut String, segment: &str) -> bool {
    out.push_str(segment);
    true
}

/// An at-rule statement at the top level: `@import` is dropped; `@charset`
/// and the like are kept.
fn push_statement(out: &mut String, segment: &str) -> bool {
    let keep = !segment
        .trim_start()
        .to_ascii_lowercase()
        .starts_with("@import");
    if keep {
        out.push_str(segment);
    }
    keep
}

fn push_declaration(out: &mut String, segment: &str, on_url: &mut UrlCallback<'_>) -> bool {
    if segment.trim().is_empty() {
        out.push_str(segment);
        return true;
    }
    let Some((property, value)) = segment.split_once(':') else {
        return false;
    };
    let name = property.trim().to_ascii_lowercase();
    if !allowed(&name, value) {
        return false;
    }
    out.push_str(property);
    out.push(':');
    out.push_str(&rewrite_urls(value, on_url));
    true
}

fn allowed(name: &str, value: &str) -> bool {
    let compact: String = value
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase();
    let position = compact.trim_end_matches("!important");
    let blocked = name.contains('\\')
        || name.starts_with('@')
        || BANNED_PROPERTIES.contains(&name)
        || compact.contains("expression(")
        || (name == "position" && matches!(position, "fixed" | "sticky"));
    !blocked
}

/// Replaces the target of each `url(…)` the callback wants replaced.
fn rewrite_urls(value: &str, on_url: &mut UrlCallback<'_>) -> String {
    let lower = value.to_ascii_lowercase();
    let mut out = String::with_capacity(value.len());
    let mut rest = 0;
    while let Some(at) = lower.get(rest..).and_then(|t| t.find("url(")) {
        let open = rest + at + 4;
        let Some(close) = value
            .get(open..)
            .and_then(|t| t.find(')'))
            .map(|c| open + c)
        else {
            break;
        };
        let inner = value.get(open..close).unwrap_or_default();
        let url = inner.trim().trim_matches(['"', '\'']);
        out.push_str(value.get(rest..open).unwrap_or_default());
        match on_url(url) {
            Some(replacement) => {
                out.push('"');
                out.push_str(&replacement.replace(['"', '\\'], ""));
                out.push('"');
            }
            None => out.push_str(inner),
        }
        rest = close;
    }
    out.push_str(value.get(rest..).unwrap_or_default());
    out
}

/// Removes `/* … */`; an unclosed comment runs to the end, as in CSS.
fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = rest[start + 2..]
            .find("*/")
            .map_or("", |end| &rest[start + 2 + end + 2..]);
    }
    out.push_str(rest);
    out
}

/// Splits on `{`, `}` and `;` outside strings and parentheses. Each piece
/// comes with the delimiter that ended it (`None` for the last).
fn segments(css: &str) -> Vec<(&str, Option<char>)> {
    let mut out = Vec::new();
    let (mut start, mut parens, mut quote) = (0, 0usize, None);
    for (i, c) in css.char_indices() {
        match (quote, c) {
            // CSS ends an unclosed string at the line break.
            (Some(q), _) if c == q || c == '\n' => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '(') => parens += 1,
            (None, ')') => parens = parens.saturating_sub(1),
            (None, '{' | '}' | ';') if parens == 0 => {
                out.push((&css[start..i], Some(c)));
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push((&css[start..], None));
    out
}

#[cfg(test)]
#[path = "css_filter_tests.rs"]
mod tests;
