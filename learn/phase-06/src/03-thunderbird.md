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

## Still to come in this phase

Discovery (`FindConfig.sys.mjs`, `FetchConfig.sys.mjs`, `readFromXML.sys.mjs`),
guessing (`GuessConfig.sys.mjs`), login verification (`ConfigVerifier.sys.mjs`)
and account removal (`mailnews/base/prefs/content/removeAccount.js`) get their
sections as their steps land.
