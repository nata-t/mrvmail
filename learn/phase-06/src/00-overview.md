# Overview

Phase 6 adds email accounts that sign in with a password. Type an address and
the app finds the server settings the way Thunderbird does, proves them with a
real IMAP and SMTP login, keeps the password in the desktop keychain, and lets
you rename, edit or remove the account later. Mail itself starts syncing in
Phases 8 and 9.

![The configuration the lookup found](images/add-account-found.png)

## What we built

- **The model:** `identities` and `servers` tables beside `accounts`, a
  config model copied from Thunderbird's `AccountConfig`, and placeholders
  such as `%EMAILLOCALPART%` filled in from what the user typed (6.1).
- **The keychain:** passwords go only to the Secret Service (GNOME Keyring,
  KWallet); the database stores the entry's name, and a test reads every byte
  of the database, its WAL and the log to prove it (6.2, decision 0020).
- **Discovery:** the provider's autoconfig host, Thunderbird's ISPDB and the
  domain's MX host asked in parallel, the most trusted answer winning
  (6.3, decisions 0021 and 0022).
- **Guessing:** when nothing is published, likely hosts and ports are probed
  100 ms apart in Thunderbird's order, with self-signed certificates kept for
  the user to judge (6.4, decision 0025).
- **Proving the login:** PLAIN, LOGIN and CRAM-MD5 for IMAP and SMTP (SMTP
  really verified, unlike Thunderbird), retried with the full address and the
  next auth method as `tryNextLogon` does; duplicates refused (6.5).
- **The screens:** welcome, email, looking up, configuration found, manual
  settings with Re-test, password with errors that name the server,
  certificate trust, success, and the accounts in the sidebar (6.6).
- **Settings:** server, identity, outgoing server and copies pages, an account
  name, change password, and removal that deletes the keychain entry only
  when no other server uses it (6.7).

![Server settings typed by hand](images/add-account-manual.png)

## The demo in six steps

1. `just dovecot-up`, then `just dev` with no accounts: the welcome screen
   offers **Add email account**.
2. Type `alice@mrv.test`: nothing is published for `mrv.test`, so the app
   offers **Configure manually**. Enter `127.0.0.1`, IMAP `10993` SSL/TLS,
   SMTP `10587` STARTTLS, then the password from
   `tools/docker/dovecot/users`.
3. Check the certificate's fingerprint and trust it: **Verified**, and the
   account is in the sidebar. Adding it again says it already exists.
4. Type `someone@fastmail.com`: **Configuration found**, labeled with where it
   came from. `mrv account discover someone@posteo.de --json` prints a config.
5. Settings → Accounts: name the account "Work", set "Check for new messages
   every" to 5 minutes.
6. Remove the account with "Also remove the saved password" checked:
   `secret-tool search --all service mrvmail 2>/dev/null | grep -v '^secret ='` no longer lists it.

![Trusting a self-signed certificate](images/add-account-certificate.png)
