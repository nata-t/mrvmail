//! The fake authorization server on a random local port
//! (`OAuth2TestUtils.startServer`, `OAuth2Server`).
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

use super::state::{Decision, State};
use super::{FakeOAuthOptions, TokenRegistry, authorize, http, token};

// ANCHOR: fake_oauth
/// `/authorize` and `/token`; stops when dropped.
pub struct FakeOAuth {
    addr: SocketAddr,
    state: Arc<Mutex<State>>,
    task: JoinHandle<()>,
}

impl FakeOAuth {
    /// Starts on `127.0.0.1` with a free port.
    ///
    /// # Errors
    /// If the port can't be bound.
    pub async fn start(options: FakeOAuthOptions) -> std::io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
        let addr = listener.local_addr()?;
        let state = Arc::new(Mutex::new(State {
            options,
            ..State::default()
        }));
        let shared = Arc::clone(&state);
        let task = tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(serve(stream, Arc::clone(&shared)));
            }
        });
        Ok(Self { addr, state, task })
    }
    // ANCHOR_END: fake_oauth

    #[must_use]
    pub fn auth_endpoint(&self) -> String {
        format!("http://{}/authorize", self.addr)
    }

    #[must_use]
    pub fn token_endpoint(&self) -> String {
        format!("http://{}/token", self.addr)
    }

    /// The table the fake mail servers validate access tokens against.
    #[must_use]
    pub fn registry(&self) -> TokenRegistry {
        self.lock().registry.clone()
    }

    /// A valid refresh token for `scope`, as if the user had signed in
    /// earlier; for tests that start from a stored grant.
    #[must_use]
    pub fn grant(&self, scope: &str) -> String {
        self.lock().issue_refresh_token(scope)
    }

    /// Revokes every refresh token: the next refresh gets `invalid_grant`.
    pub fn revoke_grants(&self) {
        self.lock().refresh_tokens.clear();
    }

    pub fn set_decision(&self, decision: Decision) {
        self.lock().options.decision = decision;
    }

    pub fn set_expires_in(&self, seconds: Option<u64>) {
        self.lock().options.expires_in = seconds;
    }

    /// `/authorize` requests so far.
    #[must_use]
    pub fn authorize_requests(&self) -> u32 {
        self.lock().authorize_requests
    }

    /// Token requests so far: (code grants, refresh grants).
    #[must_use]
    pub fn token_requests(&self) -> (u32, u32) {
        let state = self.lock();
        (state.code_grants, state.refresh_grants)
    }

    /// Refresh tokens that still work.
    #[must_use]
    pub fn valid_refresh_tokens(&self) -> Vec<String> {
        self.lock().refresh_tokens.keys().cloned().collect()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for FakeOAuth {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn serve(mut stream: TcpStream, state: Arc<Mutex<State>>) {
    let Some(request) = http::read_request(&mut stream).await else {
        return;
    };
    let lock = || state.lock().unwrap_or_else(PoisonError::into_inner);
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/authorize") => {
            let location = authorize::redirect_location(&mut lock(), &request);
            match location {
                Some(location) => http::redirect(&mut stream, &location).await,
                None => http::status(&mut stream, "400 Bad Request").await,
            }
        }
        ("POST", "/token") => {
            let (status, body) = token::answer(&mut lock(), &request);
            http::json(&mut stream, status, &body.to_string()).await;
        }
        _ => http::status(&mut stream, "404 Not Found").await,
    }
}
