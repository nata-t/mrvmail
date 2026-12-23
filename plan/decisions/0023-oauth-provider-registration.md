# 0023: OAuth app registration and verification level

- Status: Accepted
- Date: 2026-12-21
- Phase: 7.1

## Context
Gmail and Microsoft accounts sign in with OAuth 2.0 (Phase 7), which needs
mrvmail's own client registrations at Google and Microsoft Entra.

- **Google:** the scope `https://mail.google.com/` is restricted. An app in
  "Testing" allows up to 100 named test users, shows an "unverified app" screen,
  and its refresh tokens expire after 7 days. Leaving Testing for real users
  needs brand review plus a yearly CASA security assessment by a third-party
  lab, which costs money.
- **Microsoft:** a multi-tenant + personal-account public client works without
  review. Publisher verification (needs a Microsoft Partner Network ID and a
  verified domain) removes the "unverified" label; some organizations block
  unverified apps or require admin consent either way.

## Options
1. Google in Testing, no Microsoft publisher verification: free, enough for
   personal and development use; weekly re-sign-in for Google.
2. Google published without verification: the warning stays and the user cap
   applies, so it gains little over 1.
3. Full Google verification and Microsoft publisher verification: needed for a
   public release; costs money and time every year.

## Decision
- **Google:** stay in **Testing**; the user adds test users by hand.
- **Microsoft:** **no publisher verification** for now.
- **Scopes registered now** (all of them, so later phases need no new consent
  screen setup):
  - Google: Gmail (`https://mail.google.com/`), CardDAV
    (`https://www.googleapis.com/auth/carddav`) and Calendar
    (`https://www.googleapis.com/auth/calendar`);
  - Microsoft: `IMAP.AccessAsUser.All`, `SMTP.Send`, Office 365 Exchange Online
    `EWS.AccessAsUser.All`, and Microsoft Graph `User.Read`,
    `MailboxFolder.ReadWrite`, `Mail.ReadWrite`, `Mail.Send`, plus
    `offline_access`.
- Chosen by the user on 2026-12-21.

## Amendment (2026-12-23): Microsoft registration deferred
Microsoft Entra no longer lets a personal Microsoft account register an app
outside a directory ("The ability to create applications outside of a
directory has been deprecated"). A directory needs an Azure account (card and
phone verification) or an M365 Developer Program sandbox. The user chose to
**defer the Microsoft registration**:

- Phase 7 builds and tests all Microsoft code against the fake OAuth server;
  with no `MRV_MICROSOFT_CLIENT_ID` the Microsoft button stays hidden
  (`OAuthError::NotConfigured`), as 7.1.4 already does.
- The live Microsoft checks (visible result 3, the Microsoft half of
  `just smoke-live`) wait until the registration exists. Phase 21's
  pre-phase item creates it at the latest. Open question: "Microsoft
  directory" in `OPEN-QUESTIONS.md`.
- Outlook.com no longer accepts app passwords for most third-party clients, so
  Microsoft accounts can't be added until then.

## Consequences
- Google accounts must sign in again every 7 days; Phase 7.5's re-auth toast
  covers it, and the learning site explains why.
- Some work tenants will refuse the unverified Microsoft app.
- Phase 32 (release) revisits both: a public release needs Google verification
  (CASA) and Microsoft publisher verification. Record that as a new decision
  superseding this one.
- 7.1.2's registration guide lists every scope above; Phase 21's pre-phase
  permission item is then already done.
