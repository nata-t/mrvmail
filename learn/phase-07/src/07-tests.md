# Tests

| What | Where | Covers |
|---|---|---|
| Client IDs | `oauth/client_ids_tests.rs` | Baked, `.env.local`, empty values, the secret never prints |
| Provider table | `oauth/providers_tests.rs`, `autoconfig/xml_tests.rs` | Parent-domain matching, look-alikes, `test_autoconfigXML.js` OAuth cases |
| PKCE | `oauth/pkce.rs` | The RFC 7636 Appendix B vector |
| Loopback | `oauth/loopback_tests.rs` | First request wins, 8192-byte limit, IPv6, time-out, port closed after |
| Redirect | `oauth/authorize_tests.rs` | `state`, RFC 9207 `iss`, denied, `testExternalRequestRejectsMismatchedState` |
| Token client | `oauth/token_client_tests.rs`, `mrv-net` `http/post.rs` | Form bodies, errors, Microsoft `offline_access` |
| Fake authorization server | `mrv-testkit/src/fake_oauth/` | Real PKCE checks, rotation, revocation |
| Whole flow | `tests/oauth_flow.rs` | `testExternalRequestRedirectURI`, `testCooldown`, one flow per issuer, cancel |
| Token store | `oauth/token_store_tests.rs` | `testGetRefreshToken`, `testSetRefreshToken`, `testSetRefreshTokenWithNewScope` |
| Token manager | `oauth/token_manager_tests.rs`, `refresher_tests.rs`, `invalid_grant_tests.rs` | Grace time, single flight, rotation, refreshing ahead, exactly one `AccountNeedsAuth` |
| SASL strings | `mrv-net/src/sasl/` | Google's XOAUTH2 example, RFC 7628 examples, the error dance |
| Fake mail servers | `mrv-testkit/src/fake_server/oauth2_tests.rs` | XOAUTH2, OAUTHBEARER, SASL-IR, 334 then 535, the 512-byte line |
| OAuth logins | `tests/oauth_verify.rs` | IMAP and SMTP, the one retry, `OAuthRejected` with the server's words |
| Login check, re-auth | `service/login_check_tests.rs`, `reauth_tests.rs` | Password and OAuth accounts, a revoked grant, signing in again |
| Setup | `tests/setup_oauth.rs` | Sign-in, grant saved with the account, denied, cancel and restart, no client |
| UI | `account-setup/**/*.test.tsx`, `account-settings/**/*.test.tsx`, `sidebar/accounts-section` | Provider button, waiting screen, app password, sign-in rows, warning mark |
| E2E | `e2e/oauth-setup.spec.ts`, `e2e/oauth-reauth.spec.ts` | The scripted flows in browser mode |
| Live | `tests/smoke_live_oauth.rs` (`just smoke-live`) | A real Gmail account; passed 2026-12-24 |
