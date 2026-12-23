//! Form POSTs, for `OAuth2` token endpoints (RFC 6749 §4.1.3, §6). Unlike
//! [`HttpClient::fetch`], an error status still returns its body: that is
//! where the provider explains a refusal (§5.2).
use std::time::Duration;

use reqwest::header::{ACCEPT, CONTENT_TYPE};
use url::Url;
use url::form_urlencoded::Serializer;

use super::{HttpClient, HttpError};

/// A response of any status.
#[derive(Debug, Clone)]
pub struct FormResponse {
    pub status: u16,
    pub text: String,
}

impl HttpClient {
    /// POSTs `form` as `application/x-www-form-urlencoded` and returns the
    /// answer whatever its status. Redirects aren't followed. The form isn't
    /// logged: it carries codes and tokens.
    ///
    /// # Errors
    ///
    /// [`HttpError::Network`] or [`HttpError::Timeout`] when no answer came.
    pub async fn post_form(
        &self,
        url: &Url,
        form: &[(&str, &str)],
        timeout: Duration,
    ) -> Result<FormResponse, HttpError> {
        let body = Serializer::new(String::new()).extend_pairs(form).finish();
        tracing::debug!(%url, "posting a form");
        let response = self
            .inner
            .post(url.clone())
            .timeout(timeout)
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header(ACCEPT, "application/json")
            .body(body)
            .send()
            .await
            .map_err(|error| failed(url, error))?;
        let status = response.status().as_u16();
        let text = response.text().await.map_err(|error| failed(url, error))?;
        Ok(FormResponse { status, text })
    }
}

fn failed(url: &Url, source: reqwest::Error) -> HttpError {
    if source.is_timeout() {
        HttpError::Timeout { url: url.clone() }
    } else {
        HttpError::Network {
            url: url.clone(),
            source,
        }
    }
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::{body_string, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    #[tokio::test]
    async fn posts_an_encoded_form_and_returns_any_status() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .and(header("content-type", "application/x-www-form-urlencoded"))
            .and(body_string("a=1+2&b=x%26y"))
            .respond_with(ResponseTemplate::new(400).set_body_string("{\"error\":\"e\"}"))
            .mount(&server)
            .await;
        let url = Url::parse(&format!("{}/token", server.uri())).unwrap();
        let client = HttpClient::new().unwrap();
        let reply = client
            .post_form(&url, &[("a", "1 2"), ("b", "x&y")], Duration::from_secs(5))
            .await
            .unwrap();
        assert_eq!(reply.status, 400);
        assert_eq!(reply.text, "{\"error\":\"e\"}");
    }

    #[tokio::test]
    async fn an_unreachable_server_is_a_network_error() {
        let url = Url::parse("http://127.0.0.1:9/token").unwrap();
        let client = HttpClient::new().unwrap();
        let error = client
            .post_form(&url, &[], Duration::from_secs(5))
            .await
            .unwrap_err();
        assert!(matches!(error, HttpError::Network { .. }), "{error:?}");
    }
}
