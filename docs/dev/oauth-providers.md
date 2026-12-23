# Registering mrvmail with Google and Microsoft

mrvmail signs in to Gmail and Microsoft accounts with OAuth2 (Phase 7). Each
provider needs its own app registration owned by you. This guide lists the
exact clicks. Decision
[0023](../../plan/decisions/0023-oauth-provider-registration.md) sets how far
verification goes: Google stays in **Testing**, Microsoft has **no publisher
verification**, and every scope group is registered now so later phases
(CardDAV, Calendar, EWS, Graph) need no new setup.

The client IDs go only into `.env.local` (git-ignored). Never paste them into
an issue, a commit or a chat. Check what is set with `just check-env`, which
prints variable names, never values.

## Google

You need a Google account that can create a Google Cloud project.

### 1. Create the project

1. Open <https://console.cloud.google.com/> and sign in.
2. In the project picker at the top, click **New project**.
3. Name it `mrvmail` (any name works), click **Create**, then select it.

### 2. Enable the APIs

The scope picker only lists scopes of enabled APIs.

1. Go to **APIs & Services → Library**.
2. Search for and **Enable** each of: **Gmail API**, **CalDAV API**,
   **Google Contacts CardDAV API**.

### 3. Configure Google Auth Platform

Go to **APIs & Services → OAuth consent screen** (it opens **Google Auth
Platform**). If asked, click **Get started**.

1. **App information:** app name `mrvmail`, your email as the user support
   email. **Next.**
2. **Audience:** choose **External**. **Next.**
3. **Contact information:** your email. **Next.**
4. Agree to the user data policy, then **Create**.

Then fill the sections in the left menu:

1. **Branding:** leave the logo empty (a logo triggers brand review). Leave
   the app domain and authorized domains empty.
2. **Audience:**
   - **Publishing status** must say **Testing**. Don't click **Publish app**.
   - Under **Test users**, click **Add users** and add every Google address
     that will sign in, including `MRV_SMOKE_GOOGLE_EMAIL`. Up to 100.
3. **Data Access:** click **Add or remove scopes**. These scopes usually
   don't appear in the list, even with the APIs enabled: scroll to **Manually
   add scopes** at the bottom, paste all three (one per line) and click **Add
   to table**:
   - `https://mail.google.com/` (Gmail IMAP and SMTP; listed under
     **restricted scopes**)
   - `https://www.googleapis.com/auth/carddav` (contacts, Phase 21)
   - `https://www.googleapis.com/auth/calendar` (calendar, Phase 21)

   Click **Update**, then **Save**.

### 4. Create the client

1. **Clients → Create client.**
2. **Application type:** **Desktop app**. Name: `mrvmail desktop`.
3. Click **Create**. The dialog shows the **Client ID** and **Client secret**.
   Click **Download JSON** now: newer projects show the secret only once.
4. Desktop clients need no redirect URI: Google accepts
   `http://127.0.0.1:<any port>` and `http://localhost:<any port>`.

Google issues a secret for desktop clients but doesn't treat it as
confidential; mrvmail still keeps it out of git.

### What Testing means

- Each sign-in shows a "Google hasn't verified this app" screen. Click
  **Continue**.
- Only the test users above can sign in.
- Refresh tokens expire after **7 days**, so Google accounts ask to sign in
  again weekly (the "Sign in again" toast, 7.5.3).

## Microsoft

**Deferred (decision 0023 amendment, 2026-12-23).** Entra no longer lets a
personal Microsoft account register apps outside a directory; the portal says
"The ability to create applications outside of a directory has been
deprecated". You need a directory first: sign up for Azure (card and phone
verification) or join the M365 Developer Program. Until then leave
`MRV_MICROSOFT_CLIENT_ID` empty; the Microsoft button stays hidden.

Once you have a directory, sign in to it and follow these steps.

### 1. Register the app

1. Open <https://entra.microsoft.com/> and sign in.
2. Go to **Identity → Applications → App registrations → New registration**.
3. **Name:** `mrvmail`.
4. **Supported account types:** **Accounts in any organizational directory
   (Any Microsoft Entra ID tenant - Multitenant) and personal Microsoft
   accounts (e.g. Skype, Xbox)**.
5. **Redirect URI:** platform **Public client/native (mobile & desktop)**,
   value `http://localhost`.
6. Click **Register**. The **Overview** page shows the **Application (client)
   ID**: that is `MRV_MICROSOFT_CLIENT_ID`. There is no secret.

### 2. Authentication

1. Open **Authentication**.
2. Under **Mobile and desktop applications**, check `http://localhost` is
   listed. Click **Add URI** and add `http://127.0.0.1` as well if the portal
   accepts it.
3. Under **Advanced settings**, set **Allow public client flows** to **Yes**.
4. **Save.**

Microsoft ignores the port on `http://localhost` redirects for desktop apps, so
the random loopback port works.

### 3. API permissions

Open **API permissions → Add a permission**, and add each group as
**Delegated permissions**. `User.Read` is usually there already.

1. **Microsoft Graph:**
   - `offline_access`
   - `IMAP.AccessAsUser.All`
   - `SMTP.Send`
   - `User.Read`
   - `MailboxFolder.ReadWrite`
   - `Mail.ReadWrite`
   - `Mail.Send`
2. **APIs my organization uses → Office 365 Exchange Online:**
   - `EWS.AccessAsUser.All`

   This entry only appears in a directory with Exchange Online. In a personal
   directory, skip it: mrvmail requests the scope at sign-in anyway.

Don't click **Grant admin consent**: each user consents at sign-in. Some work
tenants require an admin to approve unverified apps; that is expected
(decision 0023).

## Fill `.env.local`

Copy `.env.example` to `.env.local` if you haven't, then fill these lines:

```sh
MRV_GOOGLE_CLIENT_ID=
MRV_GOOGLE_CLIENT_SECRET=
MRV_MICROSOFT_CLIENT_ID=
MRV_SMOKE_GOOGLE_EMAIL=
MRV_SMOKE_MS_EMAIL=
```

Then run:

```sh
just check-env
```

It prints `set`, `missing` or `optional` (the Microsoft lines, while deferred) for each name. A missing client ID hides that
provider's sign-in button; the app-password path keeps working.
