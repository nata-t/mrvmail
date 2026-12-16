//! The `mrv://` scheme: message bodies, parts and attachments from the core.
//! On Linux the webview asks for `mrv://localhost/<path>`.

use std::sync::Arc;

use mrv_core::{ContentResponse, ContentRoute, Core};
use tauri::http::{Request, Response};
use tauri::{Manager, Runtime, UriSchemeContext, UriSchemeResponder};

use crate::core_state::CoreState;

/// The scheme name.
pub const SCHEME: &str = "mrv";

// ANCHOR: protocol
/// Tauri's handler: parses the route, lets the core answer off the UI
/// thread, and maps the answer to an HTTP response. Nothing else happens
/// here. Tauri fixes the signature, hence the allow.
#[allow(clippy::needless_pass_by_value)]
pub fn handle<R: Runtime>(
    ctx: UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let route = ContentRoute::parse(request.uri().path(), request.uri().query());
    let Some(core) = ctx
        .app_handle()
        .try_state::<CoreState>()
        .map(|state| Arc::clone(&state.0))
    else {
        responder.respond(http_response(ContentResponse::not_found()));
        return;
    };
    tauri::async_runtime::spawn(async move {
        responder.respond(http_response(serve(&core, route).await));
    });
}
// ANCHOR_END: protocol

async fn serve(core: &Core, route: ContentRoute) -> ContentResponse {
    match core.content().serve(route).await {
        Ok(response) => response,
        Err(error) => {
            tracing::warn!(%error, "mrv:// request failed");
            ContentResponse::new(500, "text/plain; charset=utf-8", b"error".to_vec())
        }
    }
}

/// The core's response as Tauri's.
pub fn http_response(response: ContentResponse) -> Response<Vec<u8>> {
    let mut builder = Response::builder()
        .status(response.status)
        .header("Content-Type", response.content_type);
    for (name, value) in response.headers {
        builder = builder.header(name, value);
    }
    builder.body(response.body).unwrap_or_else(|_| {
        let mut fallback = Response::new(b"error".to_vec());
        *fallback.status_mut() = tauri::http::StatusCode::INTERNAL_SERVER_ERROR;
        fallback
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn responses_keep_status_type_and_headers() {
        let response = http_response(
            ContentResponse::new(200, "image/png", vec![1, 2])
                .with_header("Content-Security-Policy", "default-src 'none'".into()),
        );
        assert_eq!(response.status(), 200);
        assert_eq!(response.headers()["content-type"], "image/png");
        assert_eq!(response.headers()["x-content-type-options"], "nosniff");
        assert_eq!(
            response.headers()["content-security-policy"],
            "default-src 'none'"
        );
        assert_eq!(response.body(), &vec![1, 2]);
    }
}
