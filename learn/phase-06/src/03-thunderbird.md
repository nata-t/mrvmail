# Thunderbird inspiration

Paths are relative to the Thunderbird source tree. Most of the account setup
lives in `mail/components/accountcreation/modules/`, written `modules/` below.
Each section says what we copy, what we simplify and what we skip. Sections are
completed as each topic's code lands.

## The account config (`modules/AccountConfig.sys.mjs`)

- The constructor starts `incoming` and `outgoing` as empty server objects,
  both alternative lists empty, and the identity as
  `{realname: "%REALNAME%", emailAddress: "%EMAILADDRESS%"}`.
- `source` is one of `user`, `xml`, `guess` or `exchange`; XML configs also
  carry a `subSource` (`xml-from-disk`, `-db`, `-isp-https`, `-isp-http`).
- `isComplete` asks for a host, port, socket type, auth method and username
  on both servers. `isOauthOnly` and `usesPasswordlessAuthentication` decide
  whether the password step is shown: `none`, GSSAPI and OAuth2 need no
  password.
- `replaceVariables(account, realname, email, password)`:
  - fails unless the address splits on `@` into exactly two parts with a
    non-empty local part; the domain goes through `InputSanitizer.hostname`,
    which lowercases it; the real name must not be empty;
  - fills `%EMAILADDRESS%` (as typed), `%EMAILLOCALPART%`, `%EMAILDOMAIN%`
    and `%REALNAME%` into every server's username and host, the identity and
    the display name; every placeholder works in every field;
  - fills the incoming alternatives but **not** the outgoing alternatives.

**Copy:** the model (`AccountConfig`, `ServerConfig`, `IdentityDraft`), the
completeness checks and the placeholder rules. `ConfigSource` folds
`source` and `subSource` into one enum. **Simplify:** the password isn't part
of the config; it goes straight to the keychain (6.2). **Fix:** outgoing
alternatives are filled too, so they never keep a literal `%EMAILADDRESS%`.
**Skip:** the Exchange, OWA and EAS fields (Phase 21), the POP3 options
(Phase 20), and `inputFields`, whose custom variables Thunderbird never
substitutes either.

Ported test: `test_replaceVariables` (`test_autoconfigXML.js`), in
`crates/mrv-accounts/src/model/placeholders_tests.rs`.

## Saving an account (`modules/CreateInBackend.sys.mjs`)

- Thunderbird creates the incoming server, then reuses an outgoing server
  with the same host and username or creates one, then the identity, then
  the account.
- An account named after an address that's already taken becomes
  `"<email> (IMAP)"`, then `_2`, `_3`.

**Simplify:** one transaction writes the account, its default identity and
both servers; nothing is shared between accounts yet, so there is no outgoing
server reuse. The duplicate check is described under "Duplicate accounts"
below.

## Saved passwords (`modules/CreateInBackend.sys.mjs`, `rememberPassword`)

- Thunderbird saves each password in its login manager under an origin:
  `<localStoreType>://<host>` for the incoming server (`imap://`,
  `mailbox://` for POP3) and `<type>://<host>` for the outgoing one
  (`smtp://`), with the username as the login's user.
- It only saves when `enforcePrimaryPassword()` allows it, and a login that
  already exists is left unchanged (a `TODO modify` in the source).
- The login manager is Thunderbird's own store (`logins.json`, key in
  `key4.db`); without a primary password, anyone who copies the profile can
  read the passwords.

**Copy:** the origin idea, one entry per server. **Change:** the entry name
also holds the username and port (`imap://ann@host:993`), so two accounts on
one host, or IMAP and SMTP on one host, never share an entry; saving again
replaces the password instead of keeping the old one. **Skip:** Thunderbird's
login manager and primary password; secrets go to the desktop keychain
(decision 0020).

Later, **Change password** in the account's settings writes the new
password through the same `set_password`, for each server that signs in
with one, and a server edit that changes the login moves the password to
the new entry and deletes the old one when nothing else uses it. Removal
follows Thunderbird's rule below.

## Reading config files (`modules/readFromXML.sys.mjs`, `modules/InputSanitizer.sys.mjs`)

- `readFromXML` needs `<clientConfig><emailProvider>`; the provider's `id`
  must be a host name, `displayName` falls back to it, and at least one
  `<domain>` must be valid.
- Each `<incomingServer>` and `<outgoingServer>` is read inside its own
  `try`: an unknown type, socket type or authentication drops that server
  only. The first valid one becomes `incoming`/`outgoing`, the rest
  alternatives; with none left, the last server's error is thrown.
- Repeated elements (two `<hostname>`s) use the first. `<socketType>` takes
  the first of `plain`, `SSL`, `STARTTLS`.
- `readAuthentication` takes the first mapped `<authentication>`; `OAuth2`
  counts only if `OAuth2Providers` knows the host ("Lacking OAuth2 config").
  Outgoing servers also map `none`, `client-IP-address` and `smtp-after-pop`
  to "no auth".
- `InputSanitizer.hostname` trims, allows placeholder patterns such as
  `imap.%EMAILDOMAIN%`, otherwise needs an RFC 1123 name or an IP address,
  and lowercases. `integerRange` uses `parseInt`, so `587abc` is 587.

**Copy:** all of the above, in `autoconfig/xml.rs`, `xml_servers.rs` and
`sanitize.rs`. **Simplify:** incoming servers are IMAP only (POP3 joins in
Phase 20); GSSAPI and NTLM aren't supported, so a server offering only those
is skipped like any other unusable one; `inputField` and `password` elements
are ignored. A missing `<username>` is an empty string, not Thunderbird's
`"undefined"`, and a missing incoming port is 0 for the user to fill in.
**Skip:** Exchange, EWS, OWA and Graph servers (Phase 21), the POP3 options
and `useGlobalPreferredServer`.

Ported tests (`crates/mrv-accounts/src/autoconfig/xml_tests.rs`, fixtures in
`crates/mrv-testkit/fixtures/autoconfig/`): `test_readFromXML_config1`,
`test_unsupported_OAuth_with_alternative_auth`,
`test_unsupported_OAuth_with_alternative_servers`,
`test_unsupported_OAuth_without_alternatives`,
`test_supported_auth_methods_for_incoming_server` and `_outgoing_server`
(two fewer alternatives: GSSAPI and NTLM),
`test_missing_auth_method_for_incoming_server` and `_outgoing_server`,
`test_skipping_unsupported_auth_methods`. `test_supported_OAuth` and
`test_supported_OAuth_in_alternative_servers` are ported but ignored until the
OAuth provider table lands (7.2.1). Not ported: `test_ews_exchange_config`
and `test_graph_exchange_config` (Exchange, Phase 21).

## Fetching over HTTP (`modules/FetchHTTP.sys.mjs`)

- `fetchHTTP(url, args)` runs an `XMLHttpRequest` with a 5-second default
  timeout, appends `urlArgs` to the query, and sends Basic credentials only
  when both a username and a password are given.
- The browser follows redirects and drops the credentials on the way. If an
  authenticated request then fails after a redirect, `retryRedirectWithAuth`
  repeats it once at the new URL with credentials, but only when
  `canForwardCredentials` allows it: https and the same schemeless site
  (`Services.eTLD.getSchemelessSite`). Otherwise it fails, setting
  `redirectURL` when the target is https so the caller can ask the user.
- An authenticated https request whose answer came from plain http is
  refused (code -2).

**Copy:** the timeout, the credential rule, the retry and the downgrade
guard, in `crates/mrv-net/src/http/`. **Change:** redirects are followed by
hand (at most 5), sending credentials only to the requested origin, and the
error cases are separate `HttpError` variants (`RedirectNeedsConsent`,
`Downgraded`, `Status`, `Timeout`) instead of one numeric code. **Skip:**
POST bodies and JSON/XML response decoding (callers parse the text).

Ported tests (`crates/mrv-net/src/http/client_tests.rs`, `redirect_tests.rs`):
`test_get`, `test_get_urlArgs`, `test_get_headers`, `test_get_authenticated`,
`test_get_serverError`, `test_get_timeout`, `test_get_redirect`,
`test_get_redirect_sameSite`, `_crossSite`, `_downgrade` and
`_downgradeUnauthenticated`. Thunderbird's `HttpsProxy` becomes
`mrv_net::testing::MockSite`.

## Where configs come from (`modules/FetchConfig.sys.mjs`, `modules/DNS.sys.mjs`)

- `fetchConfigFromISP` races `https://autoconfig.<d>/mail/config-v1.1.xml`,
  `https://<d>/.well-known/autoconfig/mail/config-v1.1.xml` and the same two
  over http (unless `fetchFromISP.sslOnly`), with `?emailaddress=` unless
  `fetchFromISP.sendEmailAddress` is off.
- `fetchConfigFromDB` asks `mailnews.auto_config_url`, replacing
  `{{domain}}` or appending the domain, with a 10-second timeout and
  `Accept: application/xml,text/xml,*/*`; it sends no address.
- `fetchConfigForMX` looks up the MX host (`getMX`, lowest preference),
  gives up when its base domain is the address's own, then races the
  provider (https only, no well-known) and the ISPDB for the MX host's parent
  domain (`getNextSubDomain`) and then its base domain.
- `fetchConfigFromDisk` reads `<install dir>/isp/<domain>.xml`.

**Copy:** all three network sources and their order, in
`crates/mrv-accounts/src/autoconfig/sources.rs`; the MX choice and the
domain helpers in `crates/mrv-net/src/dns/`. **Change:** each provider URL's
file is parsed as it arrives, so a parked domain's HTML page doesn't hide a
valid well-known file; configs found through MX are labelled `Mx`.
**Skip:** `fetchConfigFromDisk` (we ship no `isp/` folder).

Ported tests (`sources_tests.rs`, `sources_mx_tests.rs`, fixtures with the
POP3 servers changed to IMAP): `testFetchConfigFromISP`,
`testFetchConfigFromDB`, `testFetchConfigForMX`,
`testFetchConfigFromProviderViaMX`. Not ported: `testFetchConfigFromDisk`.

## Racing the lookups (`modules/FindConfig.sys.mjs`, `modules/AccountCreationUtils.sys.mjs`)

- `parallelAutoDiscovery` starts `fromDisk`, `fromISP`, `fromDB` and
  `forMX` together; `promiseFirstSuccessful` waits in list order, so the
  highest-priority success wins even if a lower one was faster, and then
  aborts the rest. When everything fails, or the user aborts, the result is
  `null`.
- Exchange Autodiscover runs beside them, outside the order, and can add an
  Exchange alternative or ask before sending credentials to another host.

**Copy:** the order, the waiting rule and the cancellation, as
`first_successful` (dropping a future cancels it) and `discover`.
**Change:** the abort signal is `mrv_types::CancelToken`, checked every
20 ms. **Skip:** `fromDisk`, and Exchange Autodiscover until Phase 21.4.1.

Ported tests: `test_promiseFirstSuccessful_success`, `_allFailed`,
`_cleanupRemainingFailures` (`first_successful_tests.rs`, on paused tokio
time); `testFindConfigFound`, `testFindConfigNotFound`,
`test_findConfigAbort` (`discover_tests.rs`). Not ported (Exchange, Phase 21):
`testFindConfigExchange`, `testFindConfigExchangeAuthRequired` and the other
Exchange cases in `test_findConfig.js`, and `testEWSifyConfig`.

## Guessing (`modules/GuessConfig.sys.mjs`)

- `guessConfig(domain, progress, resultConfig, which, signal)` returns the
  config untouched when its incoming auth is OAuth2, sets `source = guess`,
  and runs an `IncomingHostDetector` and an `OutgoingHostDetector` side by
  side; when one throws, both are cancelled. A host the user typed
  (`hostIsPrecise`) is the only host tried.
- Host names: incoming `imap.<d>`, `pop3.<d>`, `pop.<d>`, `mail.<d>`, `<d>`;
  outgoing `smtp.<d>`, `mail.<d>`, `<d>`. Ports: IMAP 143/993, POP3
  110/995, SMTP 587/465 (`*_PORTS`). `getIncomingTryOrder` tries STARTTLS,
  SSL, then plain; `getOutgoingTryOrder` tries STARTTLS on 587 and 25, SSL
  on 465, then plain on 587 and 25, fewer when the port or socket type is
  known. `sortTriesByPreference` is a stable sort: encrypted first, IMAP
  before POP3, SSL before STARTTLS. `guess.sslOnly` drops plain tries.
- `HostDetector._tryAll` starts every try, try *n* after *n* × 100 ms, each
  limited by `guess.timeout` (10 s), and asks `_checkFinished` after each
  success: a success counts only when every better try has failed; SMTP
  stops at the first, incoming waits for a success of the other protocol
  (POP3 versus IMAP) or for every try to end. The rest are then cancelled.
- `socketUtil` sends `CMDS` (`1 CAPABILITY`/`2 LOGOUT`, `CAPA`/`QUIT`,
  `EHLO we-guess.mozilla.org`/`QUIT`). A STARTTLS try never upgrades: it
  only checks that `STARTTLS` appears in the reply (`_hasSTARTTLS`).
- `_processResult`: a host-name mismatch fails the try; an untrusted or
  expired certificate (`ERROR_UNTRUSTED`, `ERROR_TIME`) is retried once with
  a temporary override and marks the result `selfSignedCert`, but only when
  `guess.requireGoodCert` is off (it is on by default, so such servers are
  simply skipped).
- `_advertisesAuthMethods` reads `AUTH=` (IMAP) or `AUTH.*` (SMTP) for
  GSSAPI, CRAM-MD5, NTLM, LOGIN and PLAIN, and adds a cleartext password at
  the end unless IMAP says `LOGINDISABLED`. `chooseBestAuthMethod` takes the
  first, or a cleartext password when there is none.

**Copy:** all of the above for IMAP and SMTP, in
`crates/mrv-accounts/src/guess/`: `try_order.rs`, `probe.rs`,
`auth_methods.rs`, `check_finished.rs`, `host_detector.rs` and
`guess_config.rs`. **Change:** an untrusted or expired certificate is always
retried with its own fingerprint pinned and kept as a `CertProblem` for the
user to judge (decision 0025), instead of being skipped by default; `EHLO`
names `[127.0.0.1]` instead of a Mozilla host; connections go through a
`Dialer` so tests can map host names to local fakes. A partial config marks
"detect" with an empty host and port 0, since `ServerConfig` has no `-1`
socket type. **Skip:** POP3 tries and the POP3 alternative (Phase 20.5.1),
the SOCKS proxy lookup (`doProxy`) and the offline shortcut. The progress
callback became `Guesser::with_progress`, which the setup session turns into
`Guessing { host, port }` stages (6.5.6).

Ported tests: `test_getHostEntry`, `test_getIncomingTryOrder` (IMAP cases),
`test_getOutgoingTryOrder` (`try_order_tests.rs`); `testSocketUtilIMAP`,
`…IMAPStartTLS`, `…IMAPSecure`, `…SMTP` and `…SMTPStartTLS`
(`probe_tests.rs`); `testSocketUtilIMAPExpiredCert1`/`2` and
`…MistmatchedCert1`/`2` (`crates/mrv-net/src/tls/connector_tests.rs` and
`host_detector_tests.rs`); `testHostDetectorGivenValues*`, `…Auto*` and
`…AlternateHostname*` for IMAP and SMTP (`host_detector_tests.rs`);
`testGuessConfig`, `testGuessConfigKnownSubdomains` and
`testGuessConfigExpiredCert` (`guess_config_tests.rs`, and at the detector).
Not ported until Phase 20: the POP3 variants and `testSocketUtilPOP3*`.

## Certificate exceptions (`modules/GuessConfig.sys.mjs` `SSLErrorHandler`)

- On a bad certificate, Thunderbird classifies the error as
  `ERROR_UNTRUSTED`, `ERROR_TIME` or `ERROR_MISMATCH` and, for the first
  two, adds an override in `nsICertOverrideService` for that host and port.
  The account setup clears the temporary override once the guess is done.

**Change:** rustls has no override list, so `mrv_net::tls` pins a
certificate by its SHA-256 per server (`TlsPolicy::Pinned`), stored as the
account setting `tls.<role>.pinned_sha256` once the user agrees; a mismatch
can never be pinned (decision 0025).

## The fake servers (`mailnews/test/fakeserver/`)

- `Maild.sys.mjs` runs a line-based daemon; `Imapd.sys.mjs`
  (`IMAP_RFC3501_handler` with `IMAP_RFC2195_extension`) answers
  `CAPABILITY`, `STARTTLS`, `LOGIN`, `AUTHENTICATE` with `kAuthSchemes`, and
  refuses `LOGIN` under `LOGINDISABLED`; `Smtpd.sys.mjs`
  (`SMTP_RFC2821_handler`) answers `EHLO` with an `AUTH` line, `STARTTLS`,
  `AUTH` with an initial response, and `QUIT`.
- `Auth.sys.mjs` decodes PLAIN (`authzid NUL user NUL password`), LOGIN
  (one base64 line at a time) and CRAM-MD5 (`user SP hex-digest`, checked
  against HMAC-MD5 of a `<timestamp@domain>` challenge).

**Copy:** the replies the probe and the login code see, and the three SASL
decoders (`crates/mrv-testkit/src/sasl_decode.rs`). **Simplify:** an
auth-only `FakeImap` and `FakeSmtp` with plain, implicit-TLS and STARTTLS
modes, a self-signed or expired certificate, one accepted user, the
advertised mechanisms, and an option to answer `AUTHENTICATE CRAM-MD5` with
a bare tagged `OK` (exactly `test_imapCramMD5NoChallenge.js`) or a tagged
`NO`. Failed logins get a tagged `NO`, as RFC 9051 says, where Thunderbird's
fake answers `BAD`. Like `playTransaction`, they log the commands they
received; they also log the user name of each sign-in attempt (never the
password), which the ported `test_configVerifier.js` reads. Phase 8.1a grows
them into full servers.

## Signing in (`mailnews/base/src/MailAuthenticator.sys.mjs`, `mailnews/compose/src/SmtpClient.sys.mjs`, `mailnews/imap/src/nsImapProtocol.cpp`)

- `MailAuthenticator` builds the tokens: `getPlainToken` is base64 of
  `NUL user NUL password` as UTF-8 byte strings (RFC 4616);
  `getCramMd5Token` is base64 of `user SP hex(HMAC-MD5(password, challenge))`;
  `getLoginUsernameToken` and `getLoginPasswordToken` send Latin-1 when the
  text fits it (`mail.smtp_login_pop3_user_pass_auth_is_latin1`), else UTF-8.
- `SmtpClient._preferredAuthMethods` maps the method to mechanisms: a
  cleartext password to PLAIN then LOGIN, an encrypted one to CRAM-MD5. They
  are filtered by the EHLO `AUTH` line and tried in turn on one connection.
  With no preferred mechanism or no `AUTH` line, `_authenticateUser` doesn't
  authenticate at all. STARTTLS required but not advertised, or `EHLO`
  refused under STARTTLS, is `smtp-starttls-failed`. An initial response
  goes inline only when the `AUTH` line fits 512 bytes with its CRLF.
- `nsImapProtocol::InitPrefAuthMethods` turns the method into capability
  flags (a cleartext password allows PLAIN, LOGIN and the old `LOGIN`
  command; an encrypted one CRAM-MD5); `ChooseAuthMethod` picks the best
  flag the server has and that hasn't failed, in the order EXTERNAL,
  GSSAPI, CRAM-MD5, NTLM, MSN, XOAUTH2, PLAIN, LOGIN, old LOGIN;
  `MarkAuthMethodAsFailed` drops a refused one and the loop tries the next.
- `test_imapCramMD5NoChallenge.js`: a server that answers `AUTHENTICATE
  CRAM-MD5` with `OK` and no challenge must not count as a login; the client
  gives up after `CAPABILITY` and `AUTHENTICATE CRAM-MD5`.

**Copy:** the token formats (`crates/mrv-net/src/sasl/`), both mechanism
orders (`mechanisms_for`), the mark-failed loop, the 512-byte rule, the
no-`AUTH`-line rule and the STARTTLS failures
(`crates/mrv-accounts/src/verify/`). **Change:** STARTTLS servers are asked
for their capabilities again after the upgrade (RFC 9051 §6.2.1), and SMTP is
verified for real. **Skip:** GSSAPI, NTLM, MSN and EXTERNAL; XOAUTH2 and
OAUTHBEARER come in Phase 7.4; the password prompts (`promptAuthFailed`),
since the setup asks again itself; IMAP `CLIENTID`.

Ported test: `test_imapCramMD5NoChallenge.js`
(`verify/imap_login_tests.rs`).

## Verifying a config (`modules/ConfigVerifier.sys.mjs`)

- `verifyConfig` refuses a config whose incoming server already exists,
  creates a temporary incoming server and calls `verifyLogon`, a real IMAP
  or POP3 login. Any failure other than a certificate error calls
  `tryNextLogon` when `alter` is set.
- `tryNextLogon`: if the username isn't the address and both forms weren't
  tried, switch to the address and keep the old name in `usernameSaved`;
  else go back to `usernameSaved`, and try it now if the guess put it there
  (`guessConfigFromEmail` saves the local part); else take the next entry of
  `authAlternatives`, and move the outgoing server to it too when it used
  the broken method; else give up.
- A certificate error opens the exception dialog and, once the user adds
  an exception, logs in again.

**Copy:** `tryNextLogon` as a pure state machine (`verify/logon_order.rs`)
and its use in `ConfigVerifier::verify`. **Change:** only a refused login is
retried, since another username can't fix a certificate, STARTTLS or
network error; the outgoing server is then verified for real with the
username that worked, trying its own `auth_alternatives`; a certificate
error goes back to the UI with the server it happened on, which pins the
fingerprint (`trust_certificate`) instead of adding an override. **Skip:**
OAuth2 (Phase 7.4.3) and the Exchange fields.

Ported tests: `test_guessConfigLogonOrder` and
`test_localPartConfigLogonOrder` (`verify/config_verifier_tests.rs`, against
the fake servers; the order alone in `logon_order.rs`).

## Port and connection security in the manual form (`content/widgets/email-manual-incoming-form.mjs`, `email-manual-outgoing-form.mjs`)

- Typing a port runs `#adjustSSLToPort`: only for a port in
  `standardPorts` (`AccountCreationUtils.sys.mjs`: 143, 993, 110, 995, 587,
  25, 465, 443), and only when the chosen security can't work there. IMAP
  993 switches to SSL/TLS, 143 with SSL/TLS to STARTTLS; SMTP 465 switches to
  SSL/TLS, 587 or 25 with SSL/TLS to STARTTLS.
- Choosing a security runs `#adjustPortToSSLAndProtocol`: unless the user
  typed a non-standard port, IMAP gets 993 for SSL/TLS and 143 otherwise;
  SMTP gets 465 for SSL/TLS, and 587 for STARTTLS when the port was 465 or
  empty.

```ts
{{#include ../../../apps/desktop/src/features/account-setup/manual-config/manual-config.logic.ts:port_security_sync}}
```

**Copy:** both rules as pure functions (`securityForPort`,
`portForSecurity`), run by `usePortSecuritySync` on the user's own edits
only. **Skip:** POP3 (110/995) and Exchange (443) until those protocols
exist. Added after a manual test, 2026-12-22: SSL/TLS on Dovecot's
submission port 10587 isn't caught here (the port isn't standard, as in
Thunderbird), so the login now says so instead (`SetupFailure::NoTlsOnPort`).

## Duplicate accounts (`modules/CreateInBackend.sys.mjs`)

- `checkIncomingServerAlreadyExists` asks `findServer(username, hostname,
  type, port)` and, when the username has no `@`, again with the address.
- `checkOutgoingServerAlreadyExists` looks for an SMTP server with the same
  host, port and username, skipping servers without a host (a fix tested by
  `test_checkOutgoingServerAlreadyExistsSkipsUnconfigured`). Thunderbird
  reuses such a server for the new account.

**Copy:** both checks (`service/duplicates.rs`, on `find_servers_at`); a
duplicate incoming server is `AccountsError::AlreadyExists`, which the app
reports as invalid input. **Simplify:** outgoing servers belong to one
account, so a matching outgoing server is found but not shared, and every
outgoing row has a host, so there is nothing unconfigured to skip; the
ported test checks that the matching row is found past another account's
and that a host matching nothing finds nothing.

## Account settings (`am-server.xhtml`, `am-identity-edit.xhtml`, `am-smtp.xhtml`, `SmtpServerEdit.xhtml`, `am-copies.inc.xhtml`)

- The account manager is a tree: each account has **Server Settings**
  (`am-server.xhtml`: server name, port, user name, connection security,
  authentication method, then "Check for new messages at startup", "every
  N minutes", IDLE, what deleting does, the Trash folder, and on exit
  "Clean up Inbox" and "Empty Trash"), **Copies & Folders**
  (`am-copies.inc.xhtml`: a Sent copy and where, replies next to the
  message replied to, Cc and Bcc lists, archives, drafts and templates
  folders), and the default identity's fields (`am-identity-edit.xhtml`:
  name, address, Reply-To, organization). Outgoing servers are a separate
  list (`am-smtp.xhtml`), each edited in `SmtpServerEdit.xhtml`
  (description, server name, port, security, authentication, user name).
- Each field is a pref; an unset pref falls back to `mail.server.default.*`
  or `mail.identity.default.*` in `mailnews.js` (`check_time` 10,
  `use_idle` true, `delete_model` 1 = move to Trash, `using_subscription`
  true, `fcc` true, `archive_enabled` true, `bcc_self` false), and
  `nsImapIncomingServer.cpp` adds its own (5 cached connections, a Trash
  folder named "Trash"). New accounts get `login_at_startup` from
  `AccountConfig` (`loginAtStartup: true`).
- `am-server.js` saves what was typed when the dialog closes; nothing
  checks that the new server answers.
- The account's own page (`am-main.xhtml`) starts with **Account Name**,
  the server's `prettyName` (pref `mail.server.<key>.name`). New mail
  accounts get the address; `SetPrettyName` also renames the folder
  pane's root folder, and `GetPrettyName` falls back to a name built from
  the user and host when the pref is empty. The dialog itself
  (`checkAccountNameIsValid` in `AccountManager.js`) refuses an empty name
  and adds `_2` to a name another account already has.

**Copy:** the list of settings and their defaults, as typed keys
(`settings/keys.rs`, `settings/identity_keys.rs`); like prefs, only a value
that differs from the default is stored, in scope `account:<id>` or
`identity:<id>`. **Change:** a changed server name, port, security,
authentication or user name is signed in to first, with the saved password
and the pinned certificate (`update_server`); a failure keeps the old
values and says why, as the Add Account flow does. **Simplify:** one
outgoing server per account (no shared SMTP list), so the outgoing server
is a page of its account, with the description kept as `smtp.description`;
one identity per account for now. The account name is
`accounts.display_name` (`rename_account`); an empty name goes back to the
address instead of being refused, and two accounts may share a name, since
the address shows beside it. **Skip (for now):** folder pickers
(they need the synced folder tree, Phase 8.8.6), POP3 options, junk,
offline and return-receipt pages.

## Removing an account (`removeAccount.js`, `MailUtils.findRelatedItems`)

- `findRelatedItems` gathers what the account is tied to: outgoing servers
  no other account uses, CardDAV address books and CalDAV calendars on the
  same site, and the saved logins of all of them, each login with the set
  of items that use it.
- The dialog offers to remove those items too; "Remove saved passwords"
  removes a login only when every item that uses it is being removed
  (`items.difference(itemsRemoved).size == 0`), so a password another
  account still signs in with stays.
- `MailServices.accounts.removeAccount(account, removeData)` removes the
  account, and its local folder files when asked.

**Copy:** the rule for passwords: `remove_account` deletes the account's
rows (identities, servers, folders and messages by `ON DELETE CASCADE`) and
the settings of the account and its identities in one transaction, then,
with "Also remove the saved password" checked (the default), deletes each
keychain entry its servers used that no remaining server references
(`count_credential_users`). **Simplify:** no address books or calendars
yet, and outgoing servers belong to the account, so they always go with
it; the downloaded mail always goes (the server keeps its copy).
**Change:** Local Folders can't be removed (`LocalFoldersStay`), where
Thunderbird only disables the button.
