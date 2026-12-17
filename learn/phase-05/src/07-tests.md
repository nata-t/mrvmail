# Tests

| Test | Where | What it proves |
|---|---|---|
| Part numbers | `crates/mrv-mime/tests/mime_tree.rs` | jsmime's numbering on jsmime's own messages; the 64-level cap |
| Body choice | `crates/mrv-mime/tests/body_select.rs` | All 31 `tb-data` messages; `multipart/related` `start` |
| Attachments | `crates/mrv-mime/tests/attachments.rs` | Seven Thunderbird attachment tests |
| Charsets | `crates/mrv-mime/tests/charset.rs`, `src/text/charset.rs` | Detection with no charset; aliases; `<meta>` |
| Flowed text | `src/text/flowed.rs`, `tests/trailing_blank_lines.rs` | RFC 3676; trailing blank lines |
| Snippets | `crates/mrv-mailbox/tests/body_summary.rs` | Ingest and backfill |
| Sanitizer | `crates/mrv-mime/tests/sanitize_hostile.rs`, `src/sanitize/*_tests.rs` | Hostile HTML; Thunderbird's content-policy element types |
| Content | `crates/mrv-core/tests/content.rs` | Bodies, parts, 404s; the CSP hash matches the reporter |
| Navigation | `apps/desktop/src-tauri/src/navigation.rs` | In-app, external, refused |
| Frame | `features/reader/message-frame/message-frame.test.tsx` | Heights from other windows are ignored |
| Isolation | `apps/desktop/e2e-desktop/reader-security.spec.ts`, `navigation.spec.ts` | In the real app: nothing runs, nothing reaches the app, links leave |
