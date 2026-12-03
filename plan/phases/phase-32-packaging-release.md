# Phase 32: Packaging, auto-update and release

> Part J: Quality, performance and release · Previous: [Phase 31](phase-31-a11y-i18n.md) · Next: [Phase 33](phase-33-news-feeds.md)

## Goal and visible result

**Goal:** Ship mrvmail as installable Linux packages, signed for the updater,
published on GitHub Releases with stable and beta channels, with a privacy-first
diagnostics story and a repeatable release workflow.

**Visible result:**

1. Download `mrvmail_0.1.0_amd64.AppImage` from the v0.1.0 GitHub release
   (or install the `.deb`, `.rpm` or local Flatpak build). It starts and shows
   your mail.
2. Publish v0.1.1 with the release workflow. Within a minute of the next update
   check, v0.1.0 shows "mrvmail 0.1.1 is available" with the changelog. Click
   **Restart to update**; the app restarts and Settings → About shows 0.1.1.
3. Settings → Privacy → Diagnostics → **Export log bundle** writes a zip you can
   open and read, with no message content and with private values masked.

## Pre-phase checklist

- [ ] Phase 31 is marked done in `plan/README.md`.
- [ ] **User decision:** the GitHub repository (owner/name) that hosts releases, and whether it is public. Updates from a private repository need a token in the app, which we do not do; a private repo means a different update host (record in 0073).
- [ ] **User action:** generate the updater signing key pair on your own machine: `pnpm -C apps/desktop tauri signer generate -w ~/.tauri/mrvmail-updater.key`. Keep the private key and its password **outside the repo** (a password manager). Give the agent only the **public key** text. Agents never read, copy or handle the private key.
- [ ] **User action:** add two GitHub Actions secrets in the repo settings: `TAURI_SIGNING_PRIVATE_KEY` (the key file content) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Agents do not enter secrets.
- [ ] **User decision (made in 32.1.1):** package formats, decision 0072.
- [x] **User decision:** you hold shipping rights for the Notion Icons and Notion/Office/Ecommerce Club illustration packs used in the app (decision 0013). Without them, the release can't ship those assets; replace them first.
- [ ] **User action:** an app icon exists as `design/brand/icon.svg` (square, at least 1024 px). If there is none, ask the user for one before 32.1.2.
- [ ] **User decision (made in 32.4.1):** crash and log reporting, decision 0074. The default is local export only.
- [ ] Tools installed: `rpmbuild` (for `.rpm`), `flatpak` and `flatpak-builder` with the `org.gnome.Platform` runtime that matches the WebKitGTK version Tauri needs, `appstreamcli`, `desktop-file-validate`.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 32` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mail/installer/linux/app/debian/control.in` | Debian package fields: section `mail`, `Depends`, description | **Copy** the field choices into the Tauri `bundle.linux.deb` config |
| `TB/mail/installer/linux/app/debian/thunderbird.desktop.in` | `Categories=Network;Email;`, `MimeType=` list (`message/rfc822`, `x-scheme-handler/mailto`, `x-scheme-handler/mid`, `text/calendar`, `text/vcard`), `StartupWMClass`, desktop `Actions` | **Copy** the categories, the `message/rfc822` and `mailto` types and a "Compose" action; **Skip** handlers we do not route yet (`mid`, `webcal`) |
| `TB/mail/branding/thunderbird/net.thunderbird.Thunderbird.appdata.xml` | AppStream metadata: id, summary, description, categories, branding colors, URLs, `mimetypes`, `update_contact` | **Copy** the structure into `com.<id>.metainfo.xml` |
| `TB/taskcluster/docker/tb-flatpak/` (`launch_script.in`, `org.mozilla.thunderbird.metainfo.xml.in`, `repack.sh`) | How Thunderbird builds its Flatpak by repacking a release tarball; `TMPDIR` under `$XDG_RUNTIME_DIR/app/$FLATPAK_ID`; Freedesktop runtime version pinned | **Simplify**: our manifest builds from the release `.deb`; **Copy** the `TMPDIR` fix in the launcher |
| `TB/mail/locales/en-US/messenger/flatpak.ftl` | Localized desktop-file name, comment, generic name and actions | **Copy**: our desktop file strings come from Fluent (Phase 31) |
| `TB/mail/app/profile/all-thunderbird.js` | `app.update.*` prefs: `timerFirstInterval`, `interval` in branding, `auto`, `staging.enabled`, `download.promptMaxAttempts`, `notifyDuringDownload` | **Copy** the behavior: first check shortly after startup, then every N hours, download in the background, ask only to restart |
| `TB/mail/app/profile/channel-prefs.js` | `app.update.channel` baked in at build time | **Copy**: channel is a build constant plus a user setting to opt into beta |
| `TB/mail/base/content/aboutDialog-appUpdater.js` | `appUpdater`: `checkForUpdates`, `startDownload`, `buttonRestartAfterDownload`, `selectPanel` states (checking, downloading, ready, no updates, failed, manual link) | **Copy** the state machine for our About page |
| `TB/mail/test/browser/update/browser_showWhatsNewPageTest.js` | "What's new" shown once after an update | **Copy** as an e2e scenario (32.3.6) |
| `TB/mail/components/about-support/content/export.js` | `createCleanedUpContents(aHidePrivateData)`, `cleanUpText`, the `CLASS_DATA_PRIVATE` marking; private data hidden unless the user ticks a box | **Copy** the "private by default, user can reveal" rule for the log bundle |
| `TB/mail/components/about-support/content/aboutSupport.js` | Which facts go in a support report (version, build, OS, profile paths, accounts summary) | **Copy** the list, minus anything identifying by default |

**Thunderbird tests to port:** `TB/mail/test/browser/update/browser_showWhatsNewPageTest.js` (as `apps/desktop/e2e/whats-new.spec.ts`). Thunderbird's updater itself (Mozilla's MAR system) is not ported.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `settings-modal`, `settings-row` | 32.3.4, 32.4.3 | "Updates" and "Diagnostics" sections; About page |
| `toast` | 32.3.4 | "Update ready, restart to install" with an action |
| `dialog` | 32.3.4, 32.4.3 | Changelog dialog; bundle preview before export or upload |
| `loading-state` | 32.3.4 | Download progress |
| `error-state` | 32.3.4 | Update failed, with a manual download link |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 32` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

None. New settings keys in the typed settings schema (Phase 28.1, app scope; new groups `updates` and `diagnostics`):
`updates.channel` (`"stable" | "beta"`, default from the build channel),
`updates.auto_check` (bool, default `true`),
`updates.last_check_at` (ms), `updates.whats_new_version`,
`diagnostics.upload_enabled` (bool, default `false`, only present if 0074 accepts uploads).

## Sub-phases and steps

### 32.1 Linux packages

**Outcome:** `just bundle` builds an AppImage, `.deb` and `.rpm`, and
`just flatpak` builds a local Flatpak, all of which install and run.

- [ ] **32.1.1 Record decision 0072 (package formats).** Options: AppImage (self-updating with the Tauri updater), `.deb` and `.rpm` (system package managers; updater support depends on the plugin version, see 32.3.1), Flatpak (sandbox; updates through Flatpak, not our updater; Flathub needs review), Snap. Recommended: AppImage + `.deb` + `.rpm` from the Tauri bundler now, a Flatpak manifest in the repo built locally, Flathub submission later (parking lot). Write `plan/decisions/0072-linux-packages.md`.
  **Check:** decision recorded and accepted by the user.
- [ ] **32.1.2 Configure the bundler.** In `apps/desktop/src-tauri/tauri.conf.json`: `bundle.active = true`, `bundle.targets = ["appimage", "deb", "rpm"]`, `bundle.category = "Email"`, icons from `src-tauri/icons/` (generate with `pnpm tauri icon design/brand/icon.svg`), `bundle.linux.deb.depends` (WebKitGTK 4.1 and `libayatana-appindicator3-1`), `bundle.linux.deb.section = "mail"`, `bundle.linux.rpm.depends`. `bundle.createUpdaterArtifacts = true`.
  **Check:** `pnpm -C apps/desktop tauri build` writes the three packages under `src-tauri/target/release/bundle/`.
- [ ] **32.1.3 Write the desktop file and AppStream metadata.** `apps/desktop/src-tauri/linux/mrvmail.desktop.hbs` (Tauri's custom template): `Categories=Network;Email;`, `MimeType=message/rfc822;x-scheme-handler/mailto;` (add `text/calendar` and `text/vcard` only once 32.1.4 routes them to the Phase 23 and 22 importers), `StartupWMClass`, and `Actions=Compose;`. `apps/desktop/src-tauri/linux/<app-id>.metainfo.xml` following `net.thunderbird.Thunderbird.appdata.xml` (id, name, summary, description, screenshots from the learning site images, `releases` filled by 32.5.2). Point `bundle.linux.deb.desktopTemplate` and `bundle.linux.rpm.desktopTemplate` at the desktop template, and install the metainfo through `bundle.linux.deb.files` and `bundle.linux.rpm.files` (`/usr/share/metainfo/`).
  **Check:** `desktop-file-validate` and `appstreamcli validate --no-net` pass.
- [ ] **32.1.4 Handle `mailto:` and `.eml` launches.** Add `tauri-plugin-single-instance` and `tauri-plugin-deep-link`: a second launch with `mailto:` opens a composer in the running app (Phase 13 compose model, `ComposeService::from_mailto`); with a `.eml` path it opens the message in a reader tab (Phase 5.8). Parse `mailto:` per RFC 6068 in `crates/mrv-mime/src/mailto/parse.rs`.
  **Check:** `mailto/parse.rs` tests (to, cc, subject, body, encoded chars); `xdg-open mailto:a@b.c?subject=Hi` opens a composer.
- [ ] **32.1.5 Add the Flatpak manifest.** `packaging/flatpak/<app-id>.yml` (new folder `packaging/`): `org.gnome.Platform` runtime, `finish-args` (`--share=network`, `--socket=wayland`, `--socket=fallback-x11`, `--device=dri`, `--talk-name=org.freedesktop.secrets` for the keychain, `--talk-name=org.freedesktop.Notifications`, `--filesystem=xdg-download`), a module that unpacks the release `.deb`, and a launcher that sets `TMPDIR` like `launch_script.in`. Inside Flatpak the in-app updater is disabled (detect `FLATPAK_ID`). Recipe `just flatpak`.
  **Check:** `flatpak-builder --user --install --force-clean build packaging/flatpak/<app-id>.yml` and `flatpak run <app-id>` shows the app; About says "Updates are managed by Flatpak".
- [ ] **32.1.6 Smoke-test each package.** `tools/release/smoke/` holds Dockerfiles for Ubuntu LTS, Debian stable and Fedora: install the package, start the app under `xvfb-run` with `MRV_DATA_DIR=/tmp/d` and `--smoke-test` (a new CLI flag that opens the core, renders first rows from the demo data, prints `SMOKE OK` and exits).
  **Check:** `just release-smoke` prints `SMOKE OK` for each image.
- [ ] **32.1.7 Commit.** `build(release): linux packages, desktop integration and flatpak manifest`.

### 32.2 Signing

**Outcome:** Every updater artifact is signed with the user's key, the app
trusts only that key, and the private key never enters the repo or an agent's
hands.

- [ ] **32.2.1 Add the public key.** Put the public key text the user provides into `tauri.conf.json` `plugins.updater.pubkey`. Add `docs/release/signing.md` (new folder `docs/release/`): where the private key lives (user's machine and the two GitHub secrets), how to rotate it (ship a release signed with the old key that carries the new public key), and what happens if it is lost (users must reinstall by hand).
  **Check:** `git grep -n "secret key" -- ':!docs'` finds nothing; the pubkey is in the config.
- [ ] **32.2.2 Guard against committing keys.** Add `*.key` and `.tauri/` to `.gitignore`; extend `tools/scripts/pre-commit.sh` to refuse files containing `untrusted comment: rsign encrypted secret key` or `TAURI_SIGNING_PRIVATE_KEY=`.
  **Check:** a temporary file with that header is refused by the hook.
- [ ] **32.2.3 Publish checksums for manual downloads.** The release workflow writes `SHA256SUMS` for every artifact. `docs/release/verify.md` shows users how to check it.
  **Check:** `sha256sum -c SHA256SUMS` passes on a local build.
- [ ] **32.2.4 Commit.** `build(release): updater public key and key hygiene`.

### 32.3 Update server and updater

**Outcome:** The app checks GitHub Releases for a signed update on its channel,
downloads it in the background and installs it on restart.

- [ ] **32.3.1 Record decision 0073 (update hosting and channels).** Options: GitHub Releases + `latest.json` (static, free, works with the Tauri updater plugin); a custom update server; CrabNebula Cloud. Channels: **stable** reads `https://github.com/<owner>/<repo>/releases/latest/download/latest.json` (GitHub's "latest" skips pre-releases); **beta** reads `https://github.com/<owner>/<repo>/releases/download/beta-channel/latest.json`, a fixed release whose `latest.json` asset the workflow replaces on each beta. Also confirm in the current `tauri-plugin-updater` docs which Linux formats it can install (AppImage for sure; `.deb`/`.rpm` depending on version). For formats it cannot install, the app only notifies and links to the release. Write `plan/decisions/0073-update-hosting-and-channels.md`.
  **Check:** decision accepted by the user.
- [ ] **32.3.2 Add the updater plugin.** `tauri-plugin-updater` and `tauri-plugin-process` in `src-tauri/Cargo.toml` and capabilities. `src-tauri/src/features/updates/`:
  - `channel.rs`: `fn endpoint_for(channel: UpdateChannel, repo: &RepoRef) -> Url`.
  - `check.rs`: `check_for_update(app, channel) -> Result<Option<UpdateInfo>, UpdateError>` using `app.updater_builder().endpoints(vec![url]).build()?.check()`.
  - `install.rs`: `download_update` (emits `CoreEvent::UpdateProgress { done, total }`) and `restart_to_update`.
  - `commands.rs`: `update_check`, `update_download`, `update_restart`, each under 15 lines.
  - `install_kind.rs`: detect AppImage (`APPIMAGE` env), Flatpak (`FLATPAK_ID`), or system package; only AppImage (and any formats 0073 confirms) self-install.

  **Check:** unit tests for `endpoint_for` and `install_kind`.
- [ ] **32.3.3 Schedule checks.** Updating is shell work, so it stays in `src-tauri`. In `src-tauri/src/features/updates/scheduler.rs`, register with the Phase 30 `StartupScheduler` `Idle` phase: first check 30 s after idle (like `app.update.timerFirstInterval`), then every 12 hours, only if `updates.auto_check`. Downloads happen in the background; the user is asked only to restart, as Thunderbird's `app.update.auto` flow does.
  **Check:** `scheduler.rs` test with a paused clock.
- [ ] **32.3.4 Build the update UI.** `apps/desktop/src/features/updates/` in the standard feature layout:
  - `updates.store.ts` with the `appUpdater` states from `aboutDialog-appUpdater.js`: `idle`, `checking`, `downloading(progress)`, `ready`, `upToDate`, `failed(manualUrl)`, `managedExternally`.
  - `update-toast.tsx`: "mrvmail X is available — Restart to update" with the release notes link.
  - `about-section/about-section.tsx` in Settings → About: version, channel selector, "Check now", state line, changelog dialog.

  **Design refs:** `settings-modal`, `settings-row`, `toast`, `dialog`, `loading-state`, `error-state`.
  **Check:** `updates.store.test.ts` (every transition) and `about-section.test.tsx` with MockTransport.
- [ ] **32.3.5 Test against a local update server.** `tools/release/local-update-server/serve.sh` serves a folder with `latest.json` and a signed AppImage over `http://127.0.0.1:8765`. A debug-only env `MRV_UPDATE_ENDPOINT` overrides the endpoint. Build 0.0.1 and 0.0.2 locally (signing with a **throwaway test key** generated by the script into the scratch folder, never the real one), run 0.0.1, and update.
  **Check:** `apps/desktop/e2e-desktop/update.spec.ts` sees the version change after restart.
- [ ] **32.3.6 Show "What's new" once.** After an update, the first start opens a "What's new" tab with the changelog section for that version, then sets `updates.whats_new_version`. Port of `browser_showWhatsNewPageTest.js`.
  **Design refs:** `dialog`.
  **Check:** `apps/desktop/e2e/whats-new.spec.ts`.
- [ ] **32.3.7 Commit.** `feat(updates): signed updates from github releases with channels`.

### 32.4 Crash and log reports (opt-in)

**Outcome:** Crashes are captured locally, the user can export a readable,
redacted log bundle, and nothing is uploaded unless the user opts in.

- [ ] **32.4.1 Record decision 0074 (diagnostics).** Default: no network reporting at all; local crash files and a manual log bundle export. Options for later uploads: none; a self-hosted Sentry-compatible server (GlitchTip) chosen by the user; attaching the bundle to a GitHub issue by hand. Any upload must be off by default, show a preview of exactly what is sent, and never include message content, addresses, subjects or credentials. Write `plan/decisions/0074-crash-and-log-reports.md`.
  **Check:** decision accepted by the user.
- [ ] **32.4.2 Capture crashes locally.** `crates/mrv-core/src/diagnostics/panic_hook.rs`: a panic hook that writes `logs/crash-<ts>.txt` (message, location, backtrace, core version, OS) and flushes the tracing appender. In the UI, `app/error-boundary.tsx` and a `window.onerror` / `unhandledrejection` handler send `log_frontend_error { message, stack, route }` to the core, which logs it at `error`. The next start shows a toast "mrvmail closed unexpectedly. Export a report?".
  **Check:** `panic_hook.rs` test (spawned thread panics, file written); `error-boundary.test.tsx`.
- [ ] **32.4.3 Build the log bundle export.** `crates/mrv-core/src/diagnostics/bundle/`:
  - `collect.rs`: last 5 log files, crash files, `CoreInfo`, OS and WebKitGTK versions, settings with secrets removed, account summary (kind, server host, capability list, never usernames).
  - `redact.rs`: masks email addresses, `Message-ID`s, subjects and IP addresses in log lines (`[email]`, `[subject]`), the same "private unless revealed" rule as `createCleanedUpContents`. A checkbox "Include private data" turns masking off for that export only.
  - `write_zip.rs`: writes the zip with a `README.txt` listing every file.

  UI: Settings → Privacy → Diagnostics → **Export log bundle** opens a preview dialog listing files and a sample of redacted lines, then a save dialog.
  **Design refs:** `settings-row`, `dialog`.
  **Check:** `redact.rs` tests (addresses, subjects, message IDs, IPv4/IPv6); `crates/mrv-core/tests/diagnostics_bundle.rs` checks no fixture address appears in the zip.
- [ ] **32.4.4 Add the logging guard.** A test `crates/mrv-core/tests/no_content_in_logs.rs` runs an import and a sync against the fake IMAP server with `TRACE` on and asserts that no subject, body line or address from the fixtures appears in the log file. Fix any log call it catches.
  **Check:** the test passes.
- [ ] **32.4.5 Opt-in upload (only if decision 0074 accepts one).** If the user chose an upload target: `diagnostics/upload.rs` sends the redacted bundle only, only when `diagnostics.upload_enabled` is on, only after the preview dialog's "Send" button, to the endpoint the user configured. If 0074 says "no upload", mark this step skipped with the reason.
  **Check:** with the setting off, a test asserts no HTTP request is made (fake `mrv-net` client).
- [ ] **32.4.6 Commit.** `feat(diagnostics): local crash capture and redacted log bundle`.

### 32.5 Release checklist and the first release

**Outcome:** A tagged commit builds, signs and drafts a GitHub release with
changelog and `latest.json`; v0.1.0 and v0.1.1 are published with the user's
approval, and the update between them works.

- [ ] **32.5.1 Record decision 0079 (versioning and changelog).** Semver; `0.y.z` until the data format is stable (a minor bump may change it, always with a migration). Commits already follow Conventional Commits, so the changelog is generated with `git-cliff` (`cliff.toml`): `feat` → Added, `fix` → Fixed, `perf` → Performance, `BREAKING CHANGE` → a note at the top. Pre-releases are `X.Y.Z-beta.N` and go to the beta channel. Write `plan/decisions/0079-versioning-and-changelog.md`.
  **Check:** decision accepted.
- [ ] **32.5.2 Add version tooling.** `tools/release/bump-version.mjs <version>` sets the version in the root `Cargo.toml` `[workspace.package]`, `apps/desktop/package.json`, `tauri.conf.json` and the metainfo `releases` entry, then runs `git-cliff --tag v<version> -o CHANGELOG.md`. Recipe `just release-prepare <version>` runs it and opens a commit `chore(release): v<version>` (not pushed).
  **Check:** `just release-prepare 0.0.9-test` in a scratch branch changes exactly those files; delete the branch.
- [ ] **32.5.3 Write the release workflow** `.github/workflows/release.yml`, triggered by tags `v*`:
  - Job `build` (ubuntu-22.04 for an older glibc baseline): setup-linux-deps, `pnpm install`, `tauri-apps/tauri-action` with `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` from secrets, `releaseDraft: true`, `prerelease` when the tag contains `-beta`, `includeUpdaterJson: true`.
  - Job `checksums`: downloads the assets, writes and uploads `SHA256SUMS`.
  - Job `beta-channel` (beta tags only): uploads that `latest.json` to the fixed `beta-channel` release, replacing the old asset.
  - Release notes body: the `CHANGELOG.md` section for the tag.

  The workflow only drafts. Publishing is a manual click by the user.
  **Check:** `act -j build --dryrun` or review by eye; YAML lint passes.
- [ ] **32.5.4 Write the release checklist** `docs/release/checklist.md`: CI green on `main`; `just bench-report` all passing; `just release-smoke` passing; migrations tested from the previous release's data dir (`tools/release/upgrade-test.sh <old-appimage>` imports a fixture with the old version, then opens it with the new one); changelog read by a human; version bumped; tag created; **ask the user before pushing the tag**; draft release checked (assets, `latest.json`, signatures, checksums); **ask the user before publishing**; after publishing, a v(N−1) install updates to vN.
  **Check:** the checklist exists and `upgrade-test.sh` runs locally.
- [ ] **32.5.4a Add the design asset gate.**
  - Write `tools/release/check-design-assets.py`. It fails when:
    - decision 0013 doesn't say the user holds shipping rights for the Notion
      Icons and Club illustration packs;
    - any file under `shared/design-system/icons/` or `illustrations/` has no
      entry in `design/references/asset-licenses.md` (source, pack, license);
    - the bundle contains Notion brand material: logo or wordmark SVGs, or the
      strings "Notion" or "Notion Mail" in UI text catalogs.
  - Add it to `docs/release/checklist.md` and to the release workflow, before
    the build.

  **Check:** removing a row from `asset-licenses.md` makes the script fail; with
  every row present, it passes.
- [ ] **32.5.5 Release v0.1.0.** Follow the checklist. Ask the user before pushing the tag and again before publishing the draft. Install the AppImage from the published release on a clean user account.
  **Check:** the release page shows AppImage, `.deb`, `.rpm`, `.sig` files, `latest.json` and `SHA256SUMS`.
- [ ] **32.5.6 Release v0.1.1 and watch the update.** Make a small visible change (for example the About page credits), run the checklist again, ask before pushing and publishing. On the v0.1.0 install, wait for the check or click "Check now".
  **Check:** the toast appears, restart installs it, About shows 0.1.1, and "What's new" shows the 0.1.1 changelog.
- [ ] **32.5.7 Write the macOS and Windows notes.** `docs/release/other-platforms.md` (parking lot, not built): Tauri targets (`dmg`/`app`, `msi`/`nsis`), Apple notarization and a Developer ID certificate (user cost), Windows Authenticode signing, keychain differences (`keyring` backends), WebView2 vs WKWebView rendering differences to re-run Phase 30 UI budgets, tray and notification APIs, and which CI runners are needed. Link it from the ROADMAP parking lot entry (log in `PLAN-CHANGES.md`).
  **Check:** the file exists and the ROADMAP links it.
- [ ] **32.5.8 Commit.** `ci(release): release workflow, checklist and changelog`.

## Learning site pages

Site: `learn/phase-32/`. Walkthrough topics:

1. `04-walkthrough/01-bundling-for-linux.md`: `tauri.conf.json` bundle section, desktop file and metainfo compared with Thunderbird's `.desktop` and appdata.
2. `04-walkthrough/02-flatpak.md`: the manifest, `finish-args` and why the updater is off inside Flatpak.
3. `04-walkthrough/03-signing-and-keys.md`: how updater signatures work, where keys live, rotation; no key material shown.
4. `04-walkthrough/04-the-updater.md`: `check.rs`, `install_kind.rs` and the `updates.store.ts` state machine compared with `aboutDialog-appUpdater.js`; anchors `check_for_update`, `updater_states`.
5. `04-walkthrough/05-channels.md`: stable vs beta endpoints and the `beta-channel` release trick.
6. `04-walkthrough/06-crash-capture.md`: the panic hook and the frontend error path; anchor `panic_hook`.
7. `04-walkthrough/07-redacted-log-bundles.md`: `redact.rs` and the "private unless revealed" rule from `export.js`; anchor `redact_line`.
8. `04-walkthrough/08-release-workflow.md`: `release.yml`, `git-cliff`, and the checklist.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| mailto parsing | `crates/mrv-mime/src/mailto/parse.rs` | RFC 6068 fields and encoding |
| Endpoints and install kind | `apps/desktop/src-tauri/src/features/updates/channel.rs`, `install_kind.rs` | Channel URLs, AppImage/Flatpak/system detection |
| Update schedule | `apps/desktop/src-tauri/src/features/updates/scheduler.rs` | First check and interval |
| Update states | `apps/desktop/src/features/updates/updates.store.test.ts` | Every state transition |
| Local update | `apps/desktop/e2e-desktop/update.spec.ts` | 0.0.1 → 0.0.2 via local server with a throwaway key |
| What's new | `apps/desktop/e2e/whats-new.spec.ts` | Shown once per version |
| Panic hook | `crates/mrv-core/src/diagnostics/panic_hook.rs` | Crash file written |
| Redaction | `crates/mrv-core/src/diagnostics/bundle/redact.rs` | Addresses, subjects, IDs, IPs masked |
| Bundle content | `crates/mrv-core/tests/diagnostics_bundle.rs` | No fixture PII in the zip |
| No content in logs | `crates/mrv-core/tests/no_content_in_logs.rs` | TRACE logs carry no mail content |
| Package smoke | `tools/release/smoke/` (`just release-smoke`) | Each package installs and starts |

Command: `just test` (plus `just release-smoke`, `just e2e`)

**Manual checks**

1. `just bundle` → AppImage, `.deb` and `.rpm` exist; install the `.deb` with `sudo apt install ./mrvmail_*.deb` → the app is in the launcher under Email.
2. `xdg-open "mailto:test@example.com?subject=Hello"` → a composer opens in the running app with the recipient and subject filled in.
3. `just flatpak` then `flatpak run <app-id>` → the app runs, About says updates are managed by Flatpak.
4. Settings → About → channel "Beta" → "Check now" → it checks the beta endpoint (visible in the log).
5. Settings → Privacy → Diagnostics → Export log bundle → the preview shows masked addresses; open the zip → `README.txt` lists every file; no subject or address appears.
6. Kill the app with a forced panic (`MRV_DEBUG_PANIC=1`, debug builds only) and restart → the "closed unexpectedly" toast offers an export.
7. After v0.1.1 is published, run v0.1.0 → the update toast appears; restart → About shows 0.1.1 and "What's new" opens once.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] v0.1.0 and v0.1.1 are published (with the user's approval at each step), and v0.1.0 updated itself to v0.1.1.
- [ ] The private signing key is not in the repo, not in any agent-visible file, and the pre-commit guard is active.
- [ ] No network diagnostics are sent by default; the no-content-in-logs test passes.
- [ ] `desktop-file-validate` and `appstreamcli validate` pass.
- [ ] The release build still meets every Phase 30 budget (`just bench-report` on the AppImage build).
- [ ] Decisions 0072, 0073, 0074 and 0079 are recorded.
- [ ] The learning site `learn/phase-32/` builds with `just learn-phase 32`, every walkthrough page above exists, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (new `packaging/` and `docs/release/` folders, the parking-lot link).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references for the update and diagnostics UIs).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots (update toast, About page, bundle preview) into `learn/phase-32/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 32`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
