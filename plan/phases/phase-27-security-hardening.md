# Phase 27: Security hardening

> Part H: Security and privacy · Previous: [Phase 26](phase-26-smime.md) · Next: [Phase 28](phase-28-settings.md)

## Goal and visible result

**Goal:** Find and close the gaps that a mail client exposes to hostile input.
Write a threat model, audit the webview's CSP and IPC permissions, fuzz every
parser that reads untrusted bytes, warn about phishing, suspicious links and
risky attachments, block trackers inside allowed remote content, audit
dependencies in CI, and prove that secrets never reach logs.

**Visible result:**

1. Open the fixture `crates/mrv-testkit/fixtures/safety/phish-link-mismatch.eml`.
   A banner says "This message may be a scam" and lists the reason
   ("Link text shows paypal.com but goes to paypa1-login.example").
2. Click that link. A dialog offers "Go to paypal.com", "Go to
   paypa1-login.example" and Cancel. A link to `http://0xC0A80001/` asks "Open
   192.168.0.1?" with the address unobscured.
3. Open `newsletter-trackers.eml` and allow remote content. The banner reads
   "Remote content shown · 4 trackers blocked"; the popover lists the domains.
4. Open `invoice-double-ext.eml` and click its attachment `invoice.pdf.exe`.
   A warning explains why the file is risky before anything opens.
5. Run `just fuzz-report`. A table shows each fuzz target with run time,
   executions, corpus size and crashes (zero).
6. Open `docs/security/threat-model.md` in the repo and the "Security" page of
   the learning site.

## Pre-phase checklist

- [ ] Phase 26 is marked done in `plan/README.md`.
- [ ] **User decision:** the tracker list source and its license (decision 0066). Candidates: Disconnect's list (GPL-3.0), EasyPrivacy (GPL-3.0 / CC BY-SA 3.0), DuckDuckGo Tracker Radar (CC BY-NC-SA 4.0, non-commercial). Downloading a list needs the user's OK.
- [ ] **User decision:** CI may install a nightly Rust toolchain for `cargo-fuzz` (the main toolchain stays pinned stable). Recorded in decision 0065.
- [ ] `cargo install cargo-fuzz cargo-deny --locked` works on the dev machine.
- [ ] The parsers from earlier phases exist: MIME (4.3, 5.1), sanitizer (5.2), IMAP responses (8), query language (15.3), autoconfig XML (6.3), vCard (22.1), iCalendar (23.2).
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 27` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mail/modules/PhishingDetector.sys.mjs` | `analyzeMessage` (skip NNTP, RSS, Sent, Drafts, Templates, Outbox), `analyzeMessageBody` (`form[action]`), `linkTextMismatch` (http/https only, strip `<>`/`""` and spaces, compare host, then base domain), `warnOnSuspiciousLinkClick` (three-button prompt; unobscured IP prompt) | **Copy** all rules. **Add** punycode/mixed-script lookalikes, which TB doesn't check |
| `TB/mailnews/base/src/hostnameUtils.sys.mjs` | `isLegalIPv4Address` with extended formats (hex, octal, single decimal), `isLegalIPv6Address`, `isLegalLocalIPAddress` | **Copy** the parsing (MPL-2.0 header if ported closely) |
| `TB/mail/actors/LinkClickHandlerChild.sys.mjs`, `LinkClickHandlerParent.sys.mjs` | Where link clicks are caught and handed to the phishing check | **Simplify**: our frame posts link clicks to the Phase 5.3 handler |
| `TB/mail/base/content/mailContext.js` | `mailContext-reportPhishingURL` | **Skip**: no report URL service |
| `TB/mailnews/base/src/nsMsgContentPolicy.cpp` | `ShouldLoad`, `ShouldAcceptRemoteContentForMsgHdr`: what remote loads exist (img, CSS, fonts) | **Copy** the list of load types that tracker blocking must cover |
| `TB/mail/modules/AttachmentInfo.sys.mjs` | `open()`: handler choice, temp file, `targetFileIsExecutable` | **Simplify**: our own risk check before open (TB relies on Gecko's download protection) |
| `TB/mailnews/mailnews.js` | `mail.phishing.detection.enabled`, `mailnews.message_display.disable_remote_image` | **Copy** the defaults (Phase 28 folds them into the schema) |
| `TB/mail/components/accountcreation/modules/readFromXML.sys.mjs` | What the autoconfig parser accepts | Seeds and invariants for the autoconfig fuzzer |
| `TB/mailnews/addrbook/modules/VCardUtils.sys.mjs` | vCard edge cases | Seeds for the vCard fuzzer |

**Thunderbird tests to port:**

- `TB/mail/test/browser/message-header/browser_phishingBar.js` → `crates/mrv-mime/tests/test_phishing.rs` (cases: ignore warning, IP with same-ish text, subdomain, local domain, non-local IP, form action), using `TB/mail/test/browser/message-header/data/evil.eml` and `evil-attached.eml` as fixtures
- `TB/mailnews/base/test/unit/test_hostnameUtils.js` → `crates/mrv-mime/src/safety/phishing/ip_host.rs` tests
- `TB/mail/test/browser/content-policy/browser_generalContentPolicy.js` → tracker cases in `crates/mrv-mime/tests/test_trackers.rs` (remote img, CSS background, `<link>` loads)

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `remote-content-banner` | 27.4.5, 27.5.4 | Phishing banner uses the same banner with a danger tone; tracker count sits in the remote-content banner |
| `dialog` | 27.4.6, 27.7.3 | Link warning (three buttons), risky attachment warning |
| `attachment-chip` | 27.7.3 | Warning icon on risky attachments |
| `tooltip` | 27.4.6 | Real URL on link hover |
| `settings-row` | 27.5.4 | "Block trackers" and "Phishing detection" toggles (moved into the Privacy page in Phase 28) |

No new surfaces. If the references have no danger-tone banner, follow
`remote-content-banner` with `--danger` tokens and add a `missing-reference`
catalogue entry.

**Library entries** (from `design/references/usage-map.md`; `design.py refs 27` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

None. Per-message results go in `message_properties` (Phase 4):

| Name | Value |
|---|---|
| `safety.report.v1` | JSON `MessageSafetyReport` (phishing reasons, suspicious links, tracker domains, risky attachments) |
| `safety.phishing_ignored` | `1` after "Ignore warning" |
| `privacy.trackers_blocked` | count, for list views and the banner |

## Sub-phases and steps

### 27.1 Threat model

**Outcome:** A written threat model that later reviews and phases update.

- [ ] **27.1.1 Write `docs/security/threat-model.md`.** Sections:
  1. Assets: mail content, attachments, decrypted plaintext, passwords and OAuth tokens, OpenPGP/S/MIME secret keys, contacts, the local database.
  2. Trust boundaries (one diagram): network ↔ protocol crates; server data ↔ store; sanitized HTML ↔ sandboxed frame; webview ↔ IPC commands; core ↔ OS keyring; plugins (Phase 34).
  3. Attackers: malicious sender, hostile or compromised server, network attacker (TLS downgrade, STARTTLS stripping), malicious autoconfig source, compromised dependency, malicious plugin. Local malware with the user's rights is out of scope.
  4. Entry points, each with its parser and phase: MIME, HTML, attachments, IMAP/POP3/SMTP responses, autoconfig XML, OAuth redirects, vCard, iCalendar, Autocrypt headers, links, remote content.
  5. A STRIDE table per boundary with the mitigation and the code path that enforces it (e.g. "HTML script execution → ammonia allowlist in `mrv-mime/src/sanitize/` + opaque-origin `sandbox` without `allow-same-origin` + frame CSP `script-src` allowing only the height reporter's hash (5.3.3, 5.3.5)").
  6. Open risks and the phase that addresses each.

  **Check:** `just learn` builds; the hub links the page through the Phase 27 site.
- [ ] **27.1.2 Record the rules for new code.** Add a "Rules" section to the threat model: every new parser gets a fuzz target (27.3), every new Tauri command gets a capability entry (27.2.3), every new secret uses `SecretString` (27.8.1). Propose to the user, in the phase summary, a one-line link to it from `plan/foundations/01-rules-for-agents.md` (logged in `PLAN-CHANGES.md` if accepted). **Check:** the section exists; the proposal is in the phase notes.
- [ ] **27.1.3 Commit.** `docs(security): add threat model`.

### 27.2 CSP and IPC permission audit

**Outcome:** The webview can only call our commands, frames can't call any, and
tests fail if that changes.

- [ ] **27.2.1 Tighten the app CSP.** In `apps/desktop/src-tauri/tauri.conf.json` set `app.security.csp` to `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' mrv: data:; font-src 'self'; frame-src mrv:; connect-src ipc: http://ipc.localhost; object-src 'none'; base-uri 'none'; form-action 'none'`. Keep `withGlobalTauri` false and `dangerousDisableAssetCspModification` unset. **Check:** `just dev` works with no CSP errors in the devtools console; manual check 7.
- [ ] **27.2.2 Test the CSP and frame headers.** `apps/desktop/src-tauri/tests/csp_audit.rs` parses `tauri.conf.json` and asserts every directive above. Extend the Phase 5.3 `protocol.rs` tests: every `mrv://message/...` response carries the frame CSP (`default-src 'none'`, `script-src` with only the 5.3.4 height reporter's `'sha256-…'` hash, `form-action 'none'`, `img-src` limited to `mrv:` and `data:` unless remote content is allowed) and `X-Content-Type-Options: nosniff`. **Check:** `cargo nextest run --manifest-path apps/desktop/src-tauri/Cargo.toml csp_audit protocol`.
- [ ] **27.2.3 Audit capabilities.** Generate app command permissions in `src-tauri/build.rs` with `tauri_build::AppManifest::new().commands(&COMMANDS)`, where `COMMANDS` is the list from `src-tauri/src/command_list.rs`. `capabilities/default.json` grants exactly those, for window `main` only, no `remote` URLs, and plugin permissions from a reviewed list (`core:default`, `dialog:allow-open`, `dialog:allow-save`, `notification:default`). `src-tauri/tests/capabilities_audit.rs` fails on any other permission or an unlisted command. **Check:** `cargo nextest run --manifest-path apps/desktop/src-tauri/Cargo.toml capabilities_audit`; adding a fake `fs:default` makes it fail.
- [ ] **27.2.4 Replace raw paths with path grants.** Commands that read or write files (save attachment, import, export, key import) take a `PathGrantId` instead of a `PathBuf`. `src-tauri/src/features/files/path_grants.rs` records paths returned by the dialog plugin in this session; a command resolves the grant once and rejects unknown IDs. **Check:** a unit test calls `save_attachment` with a made-up grant and gets `CoreError::PermissionDenied`.
- [ ] **27.2.5 Prove scripts in mail don't run.** Playwright `apps/desktop/e2e/security/script-injection.spec.ts` loads fixtures with `<script>`, `onerror=`, `javascript:` links, SVG with script, and `<meta http-equiv=refresh>`, and asserts no side effect (a sentinel `window.__pwned` stays undefined in the app and the frame). **Check:** `just e2e`.
- [ ] **27.2.6 Commit.** `fix(security): tighten csp and command permissions`.

### 27.3 Parser fuzzing

**Outcome:** Every parser of untrusted bytes has a `cargo-fuzz` target that runs
nightly, and every crash it ever found is a regular regression test.

- [ ] **27.3.1 Write decision 0065** (`plan/decisions/0065-fuzzing.md`): `cargo-fuzz` (libFuzzer) on nightly, fuzz crates outside the workspace (`exclude = ["crates/*/fuzz"]` in the root `Cargo.toml`), 5 minutes per target per night, crash inputs committed as regression files replayed on stable. **Check:** file exists; user accepted.
- [ ] **27.3.2 Add the MIME and sanitizer targets.** `crates/mrv-mime/fuzz/Cargo.toml` and `fuzz_targets/parse_message.rs` (bytes → Phase 5.1 part tree; invariant: part numbering is unique) and `fuzz_targets/sanitize_html.rs` (invariants: output has no `<script`, no `on*=` attribute, no `javascript:` URL, and `sanitize(sanitize(x)) == sanitize(x)`). Seed corpus from `crates/mrv-testkit/fixtures/` via `tools/scripts/fuzz-seed.sh`; dictionary `fuzz/dicts/mime.dict`. **Check:** `cargo +nightly fuzz run sanitize_html -- -max_total_time=60` finds no crash.
- [ ] **27.3.3 Add the IMAP response target.** `crates/mrv-imap/fuzz/fuzz_targets/imap_response.rs` feeds bytes, split at a fuzzer-chosen offset to mimic CRLF split across reads (`nsImapServerResponseParser.cpp`), into the Phase 8 response decoder. Dictionary `fuzz/dicts/imap.dict` with `* OK`, `FETCH`, `VANISHED (EARLIER)`, `X-GM-LABELS`, literals `{n}`. **Check:** 60-second run, no crash.
- [ ] **27.3.4 Add query, autoconfig, vCard and iCalendar targets.** `crates/mrv-search/fuzz/fuzz_targets/query_parser.rs` (invariant: `parse(print(parse(x))) == parse(x)`), `crates/mrv-accounts/fuzz/fuzz_targets/autoconfig_xml.rs` (no panics, no entity expansion: billion-laughs seed must stay under 1 MB of memory), `crates/mrv-contacts/fuzz/fuzz_targets/vcard.rs` and `crates/mrv-calendar/fuzz/fuzz_targets/ical.rs` (parse → serialize → parse is stable). Add `crates/mrv-crypto/fuzz/fuzz_targets/autocrypt_header.rs` for Phase 25.5.2. **Check:** each runs 60 seconds without a crash.
- [ ] **27.3.5 Replay crashes on stable.** `crates/<crate>/tests/fuzz_regressions.rs` in each fuzzed crate reads every file in `crates/<crate>/tests/fuzz_regressions/<target>/` and runs the same function as the target. A found crash is fixed with its input added there first (rule 7: failing test first). **Check:** `cargo nextest run --workspace fuzz_regressions`.
- [ ] **27.3.6 Nightly CI and the report.** `.github/workflows/fuzz.yml`: nightly schedule, matrix over targets, `cargo +nightly fuzz run <t> -- -max_total_time=300 -rss_limit_mb=2048`, upload `artifacts/` on failure, then `cargo +nightly fuzz cmin` and cache the corpus. `tools/fuzz/report.sh` parses libFuzzer's final stats into `fuzz-reports/<date>.md` (target, seconds, execs, corpus size, crashes). Recipes `just fuzz <target> [secs]` and `just fuzz-report`. **Check:** `just fuzz-report` prints the table for a local 60-second run of all targets.
- [ ] **27.3.7 Commit.** `test(fuzz): add parser fuzz targets and nightly job`.

### 27.4 Phishing and link checks

**Outcome:** Suspicious messages get a banner; suspicious link clicks get a
clear choice.

- [ ] **27.4.0 Create the safety fixtures.** In `crates/mrv-testkit/fixtures/safety/` add `phish-link-mismatch.eml` (shown `https://paypal.com`, real `https://paypa1-login.example`), `ip-link.eml` (`http://0xC0A80001/`), `lookalike-host.eml` (punycode host), `form-action.eml`, `newsletter-trackers.eml` (four tracker images, one 1×1 pixel, one CSS background), `invoice-double-ext.eml` (`invoice.pdf.exe`, PE magic bytes), and copy `TB/mail/test/browser/message-header/data/evil.eml` with a README noting its MPL-2.0 source. **Check:** each file parses with `mrv import` into Local Folders.
- [ ] **27.4.1 Extract links during sanitizing.** In `crates/mrv-mime/src/sanitize/`, add `link_pass.rs`: every kept `<a href>` gets `data-mrv-link="<n>"`, and the pass returns `Vec<ExtractedLink { index, href, text }>` with text gathered like TB's `gatherTextUnder` (spaces removed). Also report whether a `<form action>` existed before stripping. **Check:** `insta` snapshot over fixtures.
- [ ] **27.4.2 Port the link mismatch rule.** `crates/mrv-mime/src/safety/phishing/link_mismatch.rs`: `fn link_text_mismatch(href: &str, text: &str) -> bool`, a direct port of `PhishingDetector.linkTextMismatch` (http/https only on both sides; strip `<…>` and `"…"`; same host → false; compare registrable domains with the `psl` crate; no public suffix → compare full hosts). **Check:** unit tests for each branch, including the TB "subdomain" and "IP same-ish text" cases.
- [ ] **27.4.3 Port IP host detection.** `safety/phishing/ip_host.rs`: `fn unobscure_ipv4(host) -> Option<Ipv4Addr>` accepting dotted, hex (`0xC0A80001`), octal and single-decimal forms; `fn is_local_ip(ip) -> bool` (`hostnameUtils.isLegalLocalIPAddress`). A link whose host is a non-local IP is suspicious. **Check:** port `test_hostnameUtils.js` cases.
- [ ] **27.4.4 Detect lookalike hosts.** `safety/phishing/lookalike.rs`: decode `xn--` labels with `idna`, then flag a label that mixes scripts or is a whole-script confusable of Latin text, using UTS #39 through the `unicode-security` crate (`MixedScript`, `skeleton`). Also flag when the skeleton of the link's registrable domain equals that of a domain the user has mailed before (contacts from Phase 22) but the domains differ. **Check:** tests: `xn--pypal-4ve.com` (Cyrillic "а") flagged, `münchen.de` not flagged, `exаmple.com` vs a known `example.com` contact flagged.
- [ ] **27.4.5 Build the report and banner.** `safety/phishing/report.rs`: `fn assess_phishing(ctx: &PhishingContext) -> PhishingReport`; skip folders with Sent, Drafts, Templates or Queue flags and NNTP/feed accounts (`PhishingDetector.analyzeMessage`), and skip when `privacy.phishing_detection` is off. Store `safety.report.v1`. In `apps/desktop/src/features/reader/safety-banner/` add `phishing-banner.tsx` with reasons and "Ignore warning" (sets `safety.phishing_ignored`). **Design refs:** `remote-content-banner`. **Check:** `crates/mrv-mime/tests/test_phishing.rs` (ported cases); `just test-web`; manual check 1.
- [ ] **27.4.6 Warn on link clicks.** Core command `reader.check_link(message_id, link_index) -> LinkVerdict { Allow, Mismatch { shown_host, real_host }, IpHost { ip } }`, called by the Phase 5.3 link handler before opening the system browser. `apps/desktop/src/features/reader/link-warning/link-warning-dialog.tsx` shows TB's choices: go to the shown host, go to the real host, or cancel; for IPs, yes or no. Hovering a link shows the real URL in a bottom-left tooltip. **Design refs:** `dialog`, `tooltip`. **Check:** `just test-web`; manual check 2.
- [ ] **27.4.7 Commit.** `feat(safety): add phishing detection and link warnings`.

### 27.5 Tracker blocking

**Outcome:** Even when remote content is allowed, known trackers and tracking
pixels don't load, and the user sees how many were blocked.

- [ ] **27.5.1 Write decision 0066** with the user's list choice, its license and update path (`tools/scripts/update-trackers.sh`, run by hand, writes `crates/mrv-mime/data/trackers.txt` with a source header). **Check:** file exists; user accepted.
- [ ] **27.5.2 Load the list.** `crates/mrv-mime/src/safety/trackers/tracker_list.rs`: `TrackerList::bundled()` parses the file once (`std::sync::OnceLock`) into a suffix set; `fn is_tracker(host) -> bool` matches the host or any parent domain. **Check:** unit tests; a benchmark shows ≤ 1 µs per lookup (`crates/mrv-bench`).
- [ ] **27.5.3 Block during sanitizing.** `safety/trackers/block.rs`, called from the sanitizer only when remote content is allowed (Phase 5.5): drop remote `<img>`, `srcset` entries, CSS `url()` in style attributes and `<style>`, and `<link>` whose host is a tracker; also drop pixels (`width`/`height` ≤ 2, or `display:none`, `visibility:hidden`, `opacity:0`) with a remote `src` (load types from `nsMsgContentPolicy.cpp`). Return the blocked domains and count; store `privacy.trackers_blocked`. **Check:** `crates/mrv-mime/tests/test_trackers.rs` with `newsletter-trackers.eml`.
- [ ] **27.5.4 Show the count.** In the Phase 5.5 remote-content banner add `tracker-count/tracker-count.tsx` ("4 trackers blocked", popover with domains). Add the `privacy.block_trackers` and `privacy.phishing_detection` toggles (default on) to the existing Privacy settings page. **Design refs:** `remote-content-banner`, `settings-row`. **Check:** `just test-web`; manual check 3.
- [ ] **27.5.5 Commit.** `feat(safety): block trackers in remote content`.

### 27.6 Dependency audit in CI

**Outcome:** Known-vulnerable or wrongly licensed dependencies fail CI.

- [ ] **27.6.1 Add `deny.toml`.** Sections: `[advisories]` (deny vulnerabilities and unmaintained, with an `ignore` list that needs a comment and date per entry), `[licenses]` (allow MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, MPL-2.0, Unicode-3.0, plus LGPL-2.0-or-later only for the Sequoia crates per decision 0060), `[bans]` (warn on duplicate versions, deny `openssl-sys` versions other than one), `[sources]` (crates.io only). **Check:** `cargo deny check` passes.
- [ ] **27.6.2 Add the `audit` CI job and recipe.** `just audit` runs `cargo deny check` and `pnpm audit --prod --audit-level=high`. `.github/workflows/audit.yml` runs it weekly and on PRs that touch `Cargo.lock` or `pnpm-lock.yaml` (as listed in [04-tooling-and-ci.md](../foundations/04-tooling-and-ci.md)). **Check:** `just audit`; a test bump to a crate with a known advisory in a scratch branch makes it fail.
- [ ] **27.6.3 Commit.** `ci: add dependency audit`.

### 27.7 Attachment risk warnings

**Outcome:** Executables and disguised files are flagged before they open.

- [ ] **27.7.1 Assess attachments.** `crates/mrv-mime/src/safety/attachment_risk.rs`: `fn assess_attachment(a: &AttachmentFacts) -> AttachmentRisk` with reasons `ExecutableExtension` (Linux `.sh .run .AppImage .desktop .deb .rpm .jar .py .pl`, Windows `.exe .scr .bat .cmd .com .pif .msi .vbs .js .jse .wsf .ps1 .lnk .hta .cpl .reg`, macOS `.app .command .pkg .dmg`), `DoubleExtension` (`invoice.pdf.exe`), `BidiOverride` (U+202E and friends in the name), `TypeMismatch` (declared type vs magic bytes from the `infer` crate: ELF, PE, Mach-O, shebang), `MacroDocument` (`.docm .xlsm .pptm`), `ArchiveWithExecutable` (zip entry names, first 1,000 entries). **Check:** table-driven unit tests.
- [ ] **27.7.2 Enforce on open and save.** In the Phase 5.6 attachment service: risky files need a confirm token from the UI before `open`; saved files never get the executable bit; `.desktop` files are never passed to `xdg-open`. **Check:** `crates/mrv-core/tests/attachment_open_risky.rs`.
- [ ] **27.7.3 Warning UI.** `attachment-chip` gets a warning icon; `apps/desktop/src/features/reader/attachment-list/risk-warning/risk-warning-dialog.tsx` (5.6.4) explains the reasons in plain words with "Open anyway" and "Cancel". **Design refs:** `attachment-chip`, `dialog`. **Check:** `just test-web`; manual check 4.
- [ ] **27.7.4 Commit.** `feat(safety): warn about risky attachments`.

### 27.8 Secret handling review

**Outcome:** Secrets live only in the OS keyring, are redacted in logs, and a
test proves it.

- [ ] **27.8.1 Wrap secrets in types.** Use the `secrecy` crate's `SecretString` for passwords, OAuth tokens, PKCS#12 passwords and key passphrases across `mrv-accounts`, `mrv-imap`, `mrv-smtp`, `mrv-pop3` and `mrv-crypto`, so `Debug` prints `[REDACTED]`. `tools/scripts/check-secret-fields.sh` fails on a `String` field named `password`, `token`, `secret` or `passphrase` outside tests. **Check:** the script passes; `just lint` runs it.
- [ ] **27.8.2 Redact log lines.** `crates/mrv-core/src/logging/redact.rs`: a `MakeWriter` wrapper that masks `Authorization:` values, `AUTH PLAIN`/`AUTHENTICATE` payloads, IMAP `LOGIN` arguments, `access_token`/`refresh_token` query values and `user=…\x01auth=Bearer` XOAUTH2 strings. Protocol transcript logging (testkit recorder) stays test-only. **Check:** unit tests per pattern.
- [ ] **27.8.3 Prove it end to end.** `crates/mrv-core/tests/log_redaction.rs`: with logging at TRACE, sign in to the fake IMAP and SMTP servers with a random password and an XOAUTH2 token, unlock an OpenPGP key, then scan `logs/`, the database file and the WAL for those strings. None may appear. **Check:** `cargo nextest run -p mrv-core log_redaction`.
- [ ] **27.8.4 Commit.** `fix(security): redact secrets and enforce keyring-only storage`.

## Learning site pages

Site: `learn/phase-27/`. Walkthrough topics:

1. `04-walkthrough/01-threat-model.md`: how to read the threat model and keep it current.
2. `04-walkthrough/02-csp-and-capabilities.md`: the app CSP, frame CSP and `capabilities_audit.rs`.
3. `04-walkthrough/03-path-grants.md`: why commands don't take raw paths.
4. `04-walkthrough/04-fuzzing-with-cargo-fuzz.md`: one target (`sanitize_html`), its invariants, seeds and dictionaries.
5. `04-walkthrough/05-from-crash-to-regression-test.md`: the replay test and the nightly job.
6. `04-walkthrough/06-link-mismatch.md`: `link_text_mismatch` next to TB's `linkTextMismatch`.
7. `04-walkthrough/07-ip-and-lookalike-hosts.md`: `unobscure_ipv4`, UTS #39 skeletons.
8. `04-walkthrough/08-tracker-blocking.md`: `TrackerList` and the sanitizer pass.
9. `04-walkthrough/09-risky-attachments.md`: `assess_attachment` reasons.
10. `04-walkthrough/10-keeping-secrets-out-of-logs.md`: `SecretString`, the redacting writer, the end-to-end test.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| CSP audit | `apps/desktop/src-tauri/tests/csp_audit.rs` | App CSP directives |
| Capabilities audit | `apps/desktop/src-tauri/tests/capabilities_audit.rs` | Only our commands and listed plugins |
| Script injection | `apps/desktop/e2e/security/script-injection.spec.ts` | Nothing in mail runs |
| Fuzz regressions | `crates/*/tests/fuzz_regressions.rs` | Every past crash input |
| Phishing | `crates/mrv-mime/tests/test_phishing.rs` | Port of `browser_phishingBar.js` |
| IP hosts | `crates/mrv-mime/src/safety/phishing/ip_host.rs` | Port of `test_hostnameUtils.js` |
| Lookalikes | `crates/mrv-mime/src/safety/phishing/lookalike.rs` | Mixed script, confusables |
| Trackers | `crates/mrv-mime/tests/test_trackers.rs` | Images, CSS, pixels, counts |
| Attachment risk | `crates/mrv-mime/src/safety/attachment_risk.rs` | Every reason |
| Log redaction | `crates/mrv-core/tests/log_redaction.rs` | No secret in logs, DB or WAL |
| Safety UI | `apps/desktop/src/features/reader/{safety-banner,link-warning,attachments/risk-warning}/**/*.test.tsx` | Banner, dialogs |

Command: `just test && just audit` (plus `just fuzz-report` after `just fuzz`)

**Manual checks**

1. Open `phish-link-mismatch.eml` → danger banner with the reason; "Ignore warning" hides it, and it stays hidden after reopening.
2. Click the mismatched link → three-button dialog; click a `0xC0A80001` link → "Open 192.168.0.1?".
3. Open `newsletter-trackers.eml`, allow remote content → images load except trackers; banner shows "4 trackers blocked" and the domains.
4. Click `invoice.pdf.exe` → risk dialog naming "double extension" and "Windows program".
5. Run `just fuzz sanitize_html 60`, then `just fuzz-report` → a row with 0 crashes.
6. Run `just audit` → passes.
7. In `just dev`, open devtools → no CSP violations during normal use; `window.__TAURI__` is undefined.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh), and `just audit` passes.
- [ ] Every fuzz target has run at least 5 minutes in the nightly job with zero open crashes.
- [ ] Phishing, tracker and attachment checks add ≤ 3 ms to opening a message (B6 measured with and without them).
- [ ] `docs/security/threat-model.md` exists and every entry point in it names its fuzz target or test.
- [ ] Decisions 0065 and 0066 are Accepted.
- [ ] The learning site `learn/phase-27/` builds with `just learn-phase 27`, all 10 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists Phase 27.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (sub-phases 27.7 and 27.8 were added beyond the roadmap; add them to `ROADMAP.md`).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-27/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 27`.
- [ ] Demo the visible result to the user. List what was built, anything skipped (phishing URL reporting, OCSP) and why, and any open questions.
