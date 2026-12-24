# Run it

## In the browser, no Rust needed

```bash
just dev-web
```

Open the app with `?accounts=none` and choose **Add email account**. The mock
transport scripts the browser (`mock-account-oauth-calls.ts`):

| Type | What happens |
|---|---|
| `ada@gmail.com` (or `@outlook.com`, `@hotmail.com`) | **Sign in with Google / Microsoft**, "Continue in your browser", then the account is added |
| `denied@gmail.com` | "Access wasn't allowed" on the waiting screen |
| **Use an app password instead** | The password step, with the provider's advice |
| `revoked@gmail.com`, then its settings, **Test connection** | The sidebar warning, a "Sign-in expired" toast, and **Sign in** clears it |

![A revoked sign-in in the sidebar](images/oauth-sidebar.png)

## In the desktop app, with a real Gmail account

1. Register mrvmail with Google (`docs/dev/oauth-providers.md`) and fill
   `.env.local`; `just check-env` shows which names are set.
2. `just dev`, then **Add account** with your Gmail address.
3. **Sign in with Google**: your browser opens; sign in, click **Continue**
   past "Google hasn't verified this app", then **Allow**.
4. The browser says "Signed in"; the app shows the account is ready.

Restart the app: the startup login check refreshes the token without a
prompt. With `RUST_LOG=mrv_accounts=debug` the log shows the refresh.

## The live test

```bash
just smoke-live
```

Signs in to the address in `MRV_SMOKE_GOOGLE_EMAIL` through your browser,
then IMAP, SMTP, a forced refresh, and both logins again. It never runs in CI
and never prints a token.
