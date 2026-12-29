# Open questions for the user

Decisions only you can make. Each one is also a pre-phase checklist item in the
phase named, so it only has to be answered before that phase starts. Proposed
defaults are in *italics*. When you answer, the agent records it in the decision
record and ticks it here.

## Before Phase 1–3
- [x] **License** (0011). *MPL-2.0*, because Thunderbird code may be ported closely and `ms_graph_tb` may be vendored. **Answered 2026-12-03:** MPL-2.0.
- [x] **App identifier**, for example *`app.mrvmail.desktop`*. Hard to change after the first release. **Answered 2026-12-03:** `app.mrvmail.desktop`.
- [x] **Design references.** Add screenshots to `design/references/screenshots/` and links to `figma-links.md` (Phase 2 lists the surfaces it needs most). If any Figma files are private, connect Figma. **Answered 2026-12-04:** continue with what exists; missing surfaces (`settings-modal`, `dialog`, `tooltip`, `empty-state`, clear `toast` and `message-card`, light `command-palette` and `dropdown-menu`) are built from the nearest references, marked `missing-reference`, and re-checked when you add captures.
- [x] **Icon and illustration licenses** (0013). Your library includes the Notion Icons pack and the Notion/Office/Ecommerce Club illustration packs. The Figma community files hold samples (194 icons, 15 illustrations per set), and the full packs are sold separately. Do you hold rights to ship them in mrvmail (sample terms, or a purchased full bundle)? *Use them in development now; Phase 32 blocks the release until this is answered.* **Answered 2026-12-03:** you hold full rights and may ship them freely.
- [x] **Figma access for agents.** The Figma tools can already read the files in your library (checked on 2026-12-03). Keep that connection signed in, so agents can pull exact values and export icons and illustrations. *Note (2026-12-04): your Starter plans allow about 20 MCP calls a month; you chose to ration them. A Professional Full seat would raise it to 200 a day.* **Answered 2026-12-11:** stay signed in on Starter and keep rationing; agents check `catalog.md`, `figma-values.md` and `figma-export/` before any Figma call.
- [x] **Notion Icons full pack** (2.2.7). The free sample has 194 icons and lacks search, archive, star, trash, settings, tag, paperclip, clock, reply, forward, envelope, eye, lock, filter, refresh and plain chevrons. If you have the purchased full-pack SVGs (1,120 icons), put them in `design/references/figma-export/notion-icons-full/`. *Otherwise agents draw the missing ones on the same 24px grid as `<name>.derived.svg`.* **Answered 2026-12-04:** draw derived icons from sample strokes now; swap in full-pack icons if you add them later.
- [x] **UI font** (0012). Decided with you in 2.2.4, once the references show which font is used. **Answered 2026-12-04:** Inter (what the Figma page designs use), with JetBrains Mono for monospace.
- [x] **Muted text contrast** (found in 2.6.2). The light `--text-muted` sampled from Notion Mail (`#92928f`, used for dates, counts, section labels and secondary text) is 3.1:1 on white and 2.9:1 on the sidebar, below the 4.5:1 WCAG AA asks of small text. Keep the reference look, or darken it? *Darken light `--text-muted` to `#706f6c` (5.0:1 on white, 4.6:1 on the sidebar); dark `--text-muted` already passes (5.3:1). `--text-faint` (2.4:1) stays for hints next to readable text.* Phase 31 (accessibility) checks it either way. **Answered 2026-12-11:** darken light `--text-muted` to `#706f6c` (decision 0029).
- [x] **Ctrl+K** goes to the command palette, and the quick filter moves to *Ctrl+Shift+K*. Thunderbird uses Ctrl+K for the quick filter. **Answered 2026-12-03:** yes, as proposed.

## Phase 4–5
- [x] **`subject_key` stripping.** Strip reply prefixes only, as Thunderbird does (*yes*), or also `Fwd:`? **Answered 2026-12-14:** reply prefixes only, not `Fwd:`.
- [x] **Message frame design** (0010). An opaque-origin sandbox that allows one hashed height-reporting script. *Approve.* **Answered 2026-12-14:** approved (decision 0010).
- [x] **"Allow remote content once"** applies to the current session only, *not saved*. **Answered 2026-12-14:** session only, not saved.
- [x] **Confirm before opening executable attachments** (`.desktop`, `.sh`, `.AppImage`, `.exe`). *Keep it.* Thunderbird doesn't ask. **Answered 2026-12-14:** keep the confirm.

## Phase 6–9 (accounts and sync)
- [x] **Docker or Podman installed?** The local Dovecot, Stalwart and GreenMail test servers need one. **Checked 2026-12-21:** Docker 29.7.1 is installed and the daemon answers.
- [x] **Autoconfig privacy** (0022). Query Thunderbird's ISPDB and the provider's autoconfig host, *yes to both, each switchable in settings*. **Answered 2026-12-21:** yes to both, each switchable (decision 0022).
- [x] **OAuth registration** (0023). **Answered 2026-12-21:** Google stays in Testing, no Microsoft publisher verification for now, and every scope group below is registered now (decision 0023).
  - **Google.** Stay in "Testing" (up to 100 named test users, sign-in again every 7 days), or pay for verification with a yearly CASA security assessment?
  - **Microsoft.** Publisher verification: yes or no?
  - **Scopes you'll add:** Gmail, CardDAV, Calendar, EWS, Graph.
- [ ] **Microsoft directory** (0023 amendment, 2026-12-23). Entra no longer lets a personal account register apps outside a directory. Get one by signing up for Azure (card and phone verification) or the M365 Developer Program, then follow `docs/dev/oauth-providers.md` § Microsoft. *Deferred: Phase 7 ships with the Microsoft button hidden; needed before the live Microsoft checks and before Phase 21.* *Still deferred (checked 2026-12-24, confirmed again the same day at the start of Phase 9).*
- [x] **OAUTHBEARER.** Prefer it over XOAUTH2 when a server offers both? *Yes.* **Answered 2026-12-21:** yes (7.4.1 already orders `[OAUTHBEARER, XOAUTH2]`).
- [x] **Connection limits.** Gmail *10*, Microsoft *4*. **Answered 2026-12-21:** Gmail 10 (8.3.2), Microsoft 4 (19.5.1), as planned.
- [x] **Body prefetch defaults** (0028). *365 days, 5 MB per message.* **Answered 2026-12-21:** all mail, no size limit, as Thunderbird does (decision 0028).
- [x] **Create Trash on the server** (8.5.2, found in the Thunderbird study 2026-12-24). When an IMAP account has no Trash, Thunderbird creates one on the server (`test_imapTrashDiscovery.js`): `CREATE Trash`, plus SUBSCRIBE. *Copy it, only while the account deletes by moving to Trash (the default).* **Answered 2026-12-24:** copy Thunderbird, only in move-to-Trash mode (decision 0090).

## Phase 10–14 (live updates, actions, compose)
- [x] **Close to tray** *off*, **new-mail sound** *on* (Thunderbird's Linux defaults). **Answered 2026-12-29:** keep Thunderbird's Linux defaults (`general.close_to_tray` false, `notifications.play_sound` true).
- [x] **Going back online with queued mail.** *Ask before sending* (as Thunderbird does), or send on its own? **Answered 2026-12-29:** ask before sending (`offline.send_unsent_on_online` = `ask`, 14.4.4).
- [x] **Undo send** *10 s*. Scheduled send works only while the app is running; overdue mail goes out at the next start. OK? (0039) **Answered 2026-12-29:** yes, as proposed (decision 0039).
- [x] **Draft autosave interval.** *5 minutes*, plus a save on close. Shorter? **Answered 2026-12-29:** 5 minutes plus a save on close (14.3.4).
- [x] **Reply.** Opens inline in the thread (*Notion style*), with a pop-out to a tab or window? **Answered 2026-12-29:** inline in the thread with a pop-out (14.8b).

## Phase 15–18 (search, filters, junk, folders)
- [ ] **SpamAssassin public corpus.** May it be used for tests? It contains real people's mail and has no explicit license. *No: use generated fixtures.*
- [ ] **Junk threshold** (0046). *0.90* (what Thunderbird users get) or 0.99?
- [ ] **Auto-move new junk** to the Junk folder. *On*, as the roadmap's visible result expects. Thunderbird ships it off.
- [ ] **Chunking for AI stays off** until AI is set up. *Yes.*
- [ ] **Deleting a tag also removes its keyword from messages on the server** (0048). *Yes.* Thunderbird leaves it.

## Phase 19–24 (providers, contacts, calendar)
- [ ] **Exchange** (0053). Graph for Microsoft 365 and Outlook.com, EWS only for on-premises. Microsoft is retiring EWS in Exchange Online; please confirm the current status.
- [ ] **NTLM** for on-premises Exchange. Is it needed? *Skipped for now.*
- [ ] **Vendoring `ms_graph_tb`** puts MPL-2.0 code in the repo (0052). OK with the license?
- [ ] **Calendar.** First day of the week (*Monday* or Sunday)? Hide declined events (*yes*)?

## Phase 25–29 (security, settings, import)
- [ ] **OpenPGP library** (0060). Sequoia is LGPL-2.0+, so static linking means users must be able to relink the app; rPGP is MIT/Apache. *Decide with the license.*
- [ ] **Tracker block list** (0066). Disconnect (GPL-3.0), EasyPrivacy (GPL-3.0 / CC BY-SA), or DuckDuckGo Tracker Radar (non-commercial only)?
- [ ] **S/MIME roots** (0064). Bundle Mozilla's email-trusted root certificates, or trust only the CAs you add?
- [ ] **Nightly Rust in CI**, used only for fuzzing (0065). *Yes.*
- [ ] **Encrypted subjects.** Store the inner subject of encrypted mail in the database (as Thunderbird does), or show it only while reading (*default*)?

## Phase 30–34 (performance, a11y, release, extras)
- [ ] **Thunderbird baseline** (Phase 30). Install the Thunderbird release, run the measurements in an X11 session, and allow sudo to drop the page cache.
- [ ] **Languages** (Phase 31). One more left-to-right language and one right-to-left language (Arabic or Hebrew). Who reviews the translations?
- [ ] **Releases** (Phase 32).
  - GitHub owner, repo name, and public or private.
  - Generate the updater signing keys yourself; agents never handle the private key.
  - App icon at `design/brand/icon.svg`.
  - Any crash or log upload at all (0074)? *Local export only.*
- [ ] **"Load unpacked plugin"** in release builds (Phase 34). *Behind a setting, off.*
- [ ] **Optional test accounts.** A Usenet server (Phase 33) and a Nextcloud account (FileLink example).

## Phase 35–39 (AI)
- [ ] **Providers** (0081). Local Ollama-compatible plus a cloud OpenAI-compatible API. Also keep an optional Anthropic Messages provider?
- [ ] **Embedding scope and model** (0083). All mail, or only the last N years? Which local models will you install?
- [ ] **Daily digest** (0085). *Off*, 08:00.
- [ ] **Inline suggestions** (0086). *Local provider only.*
- [ ] **Chat** (0089). Follow each account's allowed providers, or *local only by default*?
- [ ] **Request log** stores message IDs, token counts and status, never prompt text. *Confirm.*
- [ ] **Frozen evaluation vectors** (38.4.4). You run this once with your local model.
