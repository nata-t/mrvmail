# Architecture

Everything OAuth lives in `mrv-accounts/src/oauth/`, below the core, with the
SASL strings in `mrv-net`. The app only supplies the browser.

```text
 Sign in with Google (UI)
      │ account_setup_oauth_start
      ▼
 AccountSetup (setup_session/oauth.rs)            OAuthContext (one per app)
   request_for(host, user) ───────────────────▶   ClientIds, HttpClient,
   OAuthFlow::run(request, browser, cancel)       OAuthFlow (gate + cooldown),
      │                                            BrowserOpener (Tauri opener)
      ├─ FlowGate::claim(issuer)
      ├─ LoopbackListener::bind  (127.0.0.1:0, [::1] for localhost)
      ├─ PkceVerifier + random_state ─▶ authorization_url ─▶ browser
      ├─ wait_for_redirect ─▶ parse_redirect (state, iss)
      └─ exchange_code ─▶ TokenSet
      │
      ▼ ConfigVerifier::verify(config, access token)  (XOAUTH2 / OAUTHBEARER)
 finish_setup ─▶ TokenStore::save (keychain oauth://issuer/user, scope in settings)

 Later logins
   verify_login(Credential::OAuth(TokenManager))
     TokenManager::access_token ─▶ cache (30 s grace) or refresh (single flight)
       invalid_grant ─▶ clear grant, auth.state = needs_auth, AccountNeedsAuth
     refused token ─▶ invalidate, one retry ─▶ OAuthRejected { server_text }
   Core::check_logins at startup; "Test connection"; "Sign in again" (reauth)
```

- `mrv-net` knows SASL and HTTP but nothing about providers or the store.
- `mrv-accounts` owns providers, tokens and the flow; the keychain and the
  `settings` table are its storage.
- `mrv-core` adds the app's `BrowserOpener` (`CoreConfig::with_browser`) and
  runs the startup check; the Tauri app forwards `AccountNeedsAuth`.
