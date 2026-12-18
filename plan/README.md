# mrvmail master plan

mrvmail is a modern desktop email client for Linux. It has a Rust core
(`mrv-core`), a React + Tauri interface built on heavily customized
**shadcn/ui** to match Notion Mail references, and Thunderbird's source code as
the reference for behavior.

This folder is the complete plan, from an empty folder to AI features. **Agents:
start with the rules.**

## Read in this order

1. [Rules for agents](foundations/01-rules-for-agents.md). Required, every time.
2. [Roadmap](ROADMAP.md): all phases and sub-phases.
3. Foundations, read once and then look things up as needed:

| # | Document | What it defines |
|---|---|---|
| 01 | [Rules for agents](foundations/01-rules-for-agents.md) | How to work, size limits, Thunderbird use, git, changing the plan |
| 02 | [Architecture](foundations/02-architecture.md) | `mrv-core` crates, the Core facade, concurrency, IPC, where data lives |
| 03 | [Repo layout](foundations/03-repo-layout.md) | Monorepo tree, **the standard feature layout**, promotion rule, import boundaries |
| 04 | [Tooling and CI](foundations/04-tooling-and-ci.md) | Toolchain, `just` commands, lint and size gates, CI jobs |
| 05 | [Testing strategy](foundations/05-testing-strategy.md) | Test levels, fake servers, porting Thunderbird tests, fixtures |
| 06 | [Data model](foundations/06-data-model.md) | SQLite schema by phase, blob store |
| 07 | [Design language](foundations/07-design-language.md) | Reference folder, from tokens to shadcn, pixel-perfect process |
| 08 | [Learning sites](foundations/08-learning-sites.md) | mdBook setup, phase site layout, page template, hub |
| 09 | [AI readiness](foundations/09-ai-readiness.md) | Privacy decisions and the early hooks for the AI phases |
| 10 | [Thunderbird map](foundations/10-thunderbird-map.md) | Where everything is in `TB/`, plus copy/simplify/skip verdicts and the RFC list |
| 11 | [Phase template](foundations/11-phase-template.md) | The required sections of every phase file |
| 12 | [Design surfaces](foundations/12-design-surfaces.md) | Notion Mail surface IDs that every UI step refers to |
| 13 | [Performance budgets](foundations/13-performance-budgets.md) | The benchmark corpus and targets measured against Thunderbird |

Also: [**open questions for you**](OPEN-QUESTIONS.md) · [decision records](decisions/README.md) · [plan change log](PLAN-CHANGES.md)

## Phase status

Mark a phase ✅ only after its done criteria and post-phase checklist are complete.

| Phase | Name | Status |
|---|---|---|
| 1 | [Project bootstrap and core handshake](phases/phase-01-bootstrap.md) | ✅ |
| 2 | [Design language and component preview](phases/phase-02-design-language.md) | ✅ |
| 3 | [App shell, tabs and navigation](phases/phase-03-app-shell.md) | ✅ |
| 4 | [Local store and mailbox import](phases/phase-04-local-store-import.md) | ✅ |
| 5 | [Message reader](phases/phase-05-message-reader.md) | ✅ |
| 6 | [Accounts, autoconfig and password sign-in](phases/phase-06-accounts-autoconfig.md) | ⬜ |
| 7 | [OAuth2 for Google and Microsoft](phases/phase-07-oauth2.md) | ⬜ |
| 8 | [IMAP connection and folder sync](phases/phase-08-imap-folders.md) | ⬜ |
| 9 | [IMAP message sync](phases/phase-09-imap-message-sync.md) | ⬜ |
| 10 | [Live updates and notifications](phases/phase-10-live-updates.md) | ⬜ |
| 11 | [Message actions and offline queue](phases/phase-11-actions-offline.md) | ⬜ |
| 12 | [Multiple accounts, unified inbox and Views](phases/phase-12-unified-views.md) | ⬜ |
| 13 | [Composer and sending](phases/phase-13-composer-send.md) | ⬜ |
| 14 | [Reply, forward, drafts and the send queue](phases/phase-14-reply-drafts-queue.md) | ⬜ |
| 15 | [Search and the indexing pipeline](phases/phase-15-search-indexing.md) | ⬜ |
| 16 | [Filters and rules](phases/phase-16-filters.md) | ⬜ |
| 17 | [Junk and spam](phases/phase-17-junk.md) | ⬜ |
| 18 | [Folders, tags and archiving](phases/phase-18-folders-tags-archive.md) | ⬜ |
| 19 | [Gmail and Microsoft 365 specifics](phases/phase-19-gmail-m365.md) | ⬜ |
| 20 | [POP3 accounts](phases/phase-20-pop3.md) | ⬜ |
| 21 | [Exchange (EWS and Microsoft Graph)](phases/phase-21-exchange.md) | ⬜ |
| 22 | [Address book and contacts](phases/phase-22-contacts.md) | ⬜ |
| 23 | [Calendar invitations (iMIP)](phases/phase-23-invitations.md) | ⬜ |
| 24 | [Calendar and CalDAV](phases/phase-24-calendar.md) | ⬜ |
| 25 | [OpenPGP and Autocrypt](phases/phase-25-openpgp.md) | ⬜ |
| 26 | [S/MIME](phases/phase-26-smime.md) | ⬜ |
| 27 | [Security hardening](phases/phase-27-security-hardening.md) | ⬜ |
| 28 | [Settings and preferences](phases/phase-28-settings.md) | ⬜ |
| 29 | [Thunderbird profile import and export](phases/phase-29-tb-import-export.md) | ⬜ |
| 30 | [Performance against Thunderbird](phases/phase-30-performance.md) | ⬜ |
| 31 | [Accessibility and languages](phases/phase-31-a11y-i18n.md) | ⬜ |
| 32 | [Packaging, auto-update and release](phases/phase-32-packaging-release.md) | ⬜ |
| 33 | [Newsgroups (NNTP) and RSS/Atom feeds](phases/phase-33-news-feeds.md) | ⬜ |
| 34 | [Plugin API](phases/phase-34-plugins.md) | ⬜ |
| 35 | [AI foundations: providers, privacy and embeddings](phases/phase-35-ai-foundations.md) | ⬜ |
| 36 | [Summaries and thread digests](phases/phase-36-ai-summaries.md) | ⬜ |
| 37 | [Smart compose and reply drafting](phases/phase-37-ai-compose.md) | ⬜ |
| 38 | [Semantic and hybrid search](phases/phase-38-semantic-search.md) | ⬜ |
| 39 | [Chat with your mailbox](phases/phase-39-mailbox-chat.md) | ⬜ |

## Where things live

- **Thunderbird source:** `../thunderbird-desktop`, written as `TB/` in the plan.
- **Design references:** `design/references/` (screenshots, `figma-links.md`, `catalog.md`).
- **Learning sites:** sources in `learn/`; built into `learn/site/` (open `learn/site/index.html`).
