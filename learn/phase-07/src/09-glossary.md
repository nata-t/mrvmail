# Glossary

**Access token**: a short-lived bearer token (about an hour) that logs in to
IMAP and SMTP.

**Grant**: what a sign-in leaves behind: a refresh token and the scope it
covers.

**Issuer**: an authorization server (`accounts.google.com`).

**Loopback redirect**: the provider sends the browser back to a one-shot web
server on `127.0.0.1`, where the app reads the code (RFC 8252).

**OAUTHBEARER**: the standard SASL mechanism for a bearer token (RFC 7628).

**PKCE**: a secret verifier whose hash goes with the sign-in, so a stolen code
is useless without it (RFC 7636).

**Refresh token**: a long-lived token in the keychain that gets new access
tokens without the browser.

**Scope**: what a token may be used for (`https://mail.google.com/`).

**State**: a random value the redirect must echo, tying it to this sign-in.

**XOAUTH2**: Google's pre-standard SASL mechanism for a bearer token.
