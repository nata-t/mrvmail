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
server reuse. The duplicate check comes in 6.5.5.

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

## Still to come in this phase

Discovery (`FindConfig.sys.mjs`, `FetchConfig.sys.mjs`, `FetchHTTP.sys.mjs`),
guessing (`GuessConfig.sys.mjs`), login verification (`ConfigVerifier.sys.mjs`)
and account removal (`mailnews/base/prefs/content/removeAccount.js`) get their
sections as their steps land.
