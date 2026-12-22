# What's next

- **Phase 7, OAuth2:** "Sign in with Google" and "Sign in with Microsoft" in
  the same Add Account flow, tokens in the same keychain, and OAUTHBEARER or
  XOAUTH2 instead of a password (decision 0023).
- **Phase 8, IMAP folders:** the first real sync: an account's folder tree,
  special folders and counts from the server, over the connection pool.
- **Phase 9, messages:** headers, then bodies in the background, so your
  inbox reads offline.

Open from this phase:

- The sidebar lists each account twice (as its folder tree and in the
  Accounts section), to settle when Phase 8 fills the trees.
- Closing the Add Account tab during "Verifying" stops the lookup but lets a
  running sign-in check finish on its own (up to 30 s per attempt).
- The keychain is written before the database; if the database write then
  fails, an unused keychain entry stays behind.
- Settings can't trust a new self-signed certificate after a host change, and
  switching a server from no sign-in to a password needs the password set
  first.
