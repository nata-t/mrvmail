# Registering apps

An OAuth2 sign-in starts with a client registration: the provider has to know
which app is asking. Thunderbird ships its own registrations in
`OAuth2Providers.sys.mjs`; mrvmail never copies them and registers its own
with Google and Microsoft. The step-by-step clicks are in
`docs/dev/oauth-providers.md`.

## What each provider asks for

- **Google** wants a Cloud project, a consent screen ("Google Auth Platform")
  and a client of type **Desktop app**. Desktop clients accept a loopback
  redirect on any port, so the app doesn't have to register one. Google still
  issues a client secret, but documents that an installed app can't keep it
  secret.
- **Microsoft Entra** wants an app registration that accepts both work and
  personal accounts, a **Mobile and desktop** redirect of `http://localhost`,
  and **Allow public client flows**. It issues no secret.

## How far verification goes (decision 0023)

Gmail's `https://mail.google.com/` scope is *restricted*: leaving Google's
**Testing** mode needs brand review and a yearly paid security assessment. The
project stays in Testing, which means:

- only named test users (up to 100) can sign in;
- the consent page shows an "unverified app" warning;
- refresh tokens expire after 7 days, so Google accounts sign in again weekly.

Microsoft works without review; publisher verification (which needs a Partner
ID) would only remove the "unverified" label, so it is skipped for now. Some
work tenants still block unverified apps.

Every scope group is registered now (Gmail, CardDAV, Calendar; IMAP, SMTP,
EWS, Graph) so later phases need no new consent setup.

## Loading the IDs

The IDs never enter git. Release builds bake them in at compile time from CI
secrets with `option_env!`; debug builds read `.env.local` at the repository
root. A missing ID makes that provider "not configured", and the UI hides its
button:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/client_ids.rs:load}}
```

`just check-env` shows which variables `.env.local` sets, by name only:

```bash
{{#include ../../../../tools/scripts/check-env.sh:check_env}}
```
