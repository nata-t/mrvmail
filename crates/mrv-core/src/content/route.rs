use mrv_mime::PartId;
use mrv_types::MessageId;

/// The reader's color scheme, from `?theme=`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Light,
    Dark,
}

// ANCHOR: content_route
/// What an `mrv://localhost/<path>` request asks for. The webview writes
/// these URLs; anything it can't name is `NotFound`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentRoute {
    /// `message/<id>/body?theme=light|dark`: the body as a framed document.
    MessageBody {
        id: MessageId,
        theme: Theme,
    },
    /// `message/<id>/part/<partId>`: one MIME part's bytes, such as a `cid:`
    /// image.
    MessagePart {
        id: MessageId,
        part: PartId,
    },
    /// `attachment/<id>`: an attachment row's bytes, to save or preview.
    Attachment {
        id: i64,
    },
    NotFound,
}

impl ContentRoute {
    /// Reads a request's path (with or without the leading `/`) and query.
    #[must_use]
    pub fn parse(path: &str, query: Option<&str>) -> Self {
        let path = path.strip_prefix('/').unwrap_or(path);
        let segments: Vec<&str> = path.split('/').collect();
        let id = |text: &str| text.parse::<i64>().ok().filter(|id| *id > 0);
        let route = match segments.as_slice() {
            ["message", message, "body"] => id(message).map(|id| Self::MessageBody {
                id: MessageId(id),
                theme: theme(query),
            }),
            ["message", message, "part", part] => {
                id(message)
                    .zip(part_id(part))
                    .map(|(id, part)| Self::MessagePart {
                        id: MessageId(id),
                        part,
                    })
            }
            ["attachment", attachment] => id(attachment).map(|id| Self::Attachment { id }),
            _ => None,
        };
        route.unwrap_or(Self::NotFound)
    }
}
// ANCHOR_END: content_route

/// A part number in a URL: percent-encoded, since `$` is reserved.
fn part_id(segment: &str) -> Option<PartId> {
    PartId::parse(&segment.replace("%24", "$"))
}

fn theme(query: Option<&str>) -> Theme {
    let dark = query
        .unwrap_or_default()
        .split('&')
        .any(|pair| pair == "theme=dark");
    if dark { Theme::Dark } else { Theme::Light }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_routes() {
        assert_eq!(
            ContentRoute::parse("/message/7/body", Some("theme=dark&v=3")),
            ContentRoute::MessageBody {
                id: MessageId(7),
                theme: Theme::Dark
            }
        );
        assert_eq!(
            ContentRoute::parse("message/7/body", None),
            ContentRoute::MessageBody {
                id: MessageId(7),
                theme: Theme::Light
            }
        );
        assert_eq!(
            ContentRoute::parse("/message/7/part/1.2", None),
            ContentRoute::MessagePart {
                id: MessageId(7),
                part: PartId::parse("1.2").unwrap()
            }
        );
        assert_eq!(
            ContentRoute::parse("/message/7/part/2%24.1", None),
            ContentRoute::MessagePart {
                id: MessageId(7),
                part: PartId::parse("2$.1").unwrap()
            }
        );
        assert_eq!(
            ContentRoute::parse("/attachment/12", None),
            ContentRoute::Attachment { id: 12 }
        );
    }

    #[test]
    fn everything_else_is_not_found() {
        for path in [
            "",
            "/",
            "/message",
            "/message/7",
            "/message/x/body",
            "/message/0/body",
            "/message/-1/body",
            "/message/7/body/extra",
            "/message/7/part/../../etc",
            "/message/7/part/a",
            "/attachment",
            "/attachment/x",
            "/blob/abc",
            "//message/7/body",
        ] {
            assert_eq!(
                ContentRoute::parse(path, None),
                ContentRoute::NotFound,
                "{path}"
            );
        }
    }
}
