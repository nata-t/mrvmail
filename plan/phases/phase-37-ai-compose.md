# Phase 37: Smart compose and reply drafting

> Part L: AI and RAG · Previous: [Phase 36](phase-36-ai-summaries.md) · Next: [Phase 38](phase-38-semantic-search.md)

## Goal and visible result

**Goal:** Help the user write. Draft a reply from a short instruction, rewrite
selected text, and offer short inline suggestions as ghost text. All three work
through the composer hooks from Phase 13.4 and the Phase 35 gateway, so nothing
is sent unless the identity's account allows that provider.

**Visible result:**

1. Run `just dev`, open a thread, press **Reply**, then **AI → Draft reply**.
   Type "say yes and propose Tuesday at 10" and press Enter. A preview card
   streams a reply in the thread's language. **Insert** puts it above the quote
   and the signature; one Undo removes it.
2. Select a paragraph, choose **Rewrite → More formal**. A word diff shows the
   change; **Replace** swaps it in.
3. Type a sentence and pause. Grey ghost text continues it; **Tab** accepts it,
   any other key dismisses it.
4. Type `/ai` in the body: the slash menu lists "Draft reply", "Continue
   writing" and "Rewrite selection".
5. Set the account to **Off** in AI settings: the AI entries are disabled, with
   a tooltip that links to the setting.

## Pre-phase checklist

- [ ] Phase 36 is marked done in `plan/README.md`.
- [ ] The composer (13.4.4) exports `useComposerApi` and `ComposerApi { insertText, replaceSelection, getContext }` from `features/composer/index.ts`. Read them, and note the editor library chosen in 13.4's decision record; step 37.3.1 adds a decoration to that editor.
- [ ] The composer exposes extension points for toolbar buttons, the slash-command menu and the selection menu (Phase 34.3). If an internal feature can't use them yet, 37.4.1 adds that in the composer first.
- [ ] Signatures (14.6) and quoting (14.2) exist, and the composer knows where the quote and the signature start.
- [ ] `thread_text` (15.1) and the fencing helper (36.1.3) exist.
- [ ] **User decision:** default for inline suggestions: off, local provider only, or always (proposed: local only). Record in decision 0086.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 37` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

Thunderbird has no AI writing help. The closest code decides **where reply text
goes** relative to the quote and the signature, how plain text becomes
paragraphs in the editor, and how a background "as you type" feature (inline
spell check) is switched on and off. Drafting, rewriting and ghost text are
**new** with no Thunderbird equivalent.

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/compose/src/nsMsgCompose.cpp` | `QuotingOutputStreamListener` (constructor and `OnStopRequest`: the reply header and what is quoted), `QuoteOriginalMessage`, `ConvertAndLoadComposeWindow` (`reply_on_top`, `sig_bottom`, `sigOnTop`), `ProcessSignature`, `MoveToAboveQuote`, `InsertDivWrappedTextAtSelection` (text split on newlines into nodes) | **Copy** the placement rules: drafted text goes where the user's reply goes, above or below the quote per identity, never inside the quote or after the signature. **Copy** newline-to-paragraph insertion. **Skip** the stream plumbing |
| `TB/mailnews/compose/src/nsMsgQuote.cpp` | `GetStreamListener`: quoting runs as a separate pass before the user types | **Skip**; Phase 14.2 already gives us the quote |
| `TB/mail/components/compose/content/MsgComposeCommands.js` | `enableInlineSpellCheck`, `toggleSpellCheckingEnabled`, `getInlineSpellChecker`: a per-composer toggle for a background helper that never blocks typing | **Copy** the "per composer, off switch, never blocks input" rules for ghost text |

**Thunderbird tests to port:** None.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `ai-compose` | 37.3.1, 37.4.1–37.4.5 | AI menu, instruction input, preview card, rewrite diff, ghost text; light and dark |
| `composer-toolbar` | 37.4.1 | AI button and slash-command menu entries |
| `composer-full`, `composer-inline` | 37.4.3 | Preview card placement in both composer forms |
| `dropdown-menu`, `tooltip` | 37.4.4, 37.4.5 | Rewrite menu, disabled-state tooltip |
| `label-pill` | 37.4.3 | "Local" / "Cloud" badge on the preview card |
| `settings-row` | 37.4.6 | Inline suggestion setting |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 37` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis); **U8** AI presentation (Notion Ai, Pricing); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

None. Requests are logged in `ai_requests` (Phase 35) with purposes `draft`,
`rewrite` and `suggest`. New settings key: `app` scope
`ai.compose.inline_suggestions` = `"off" | "local_only" | "always"`.

## Sub-phases and steps

### 37.1 Reply drafting

**Outcome:** `ai_draft_reply` streams a reply written from the thread, the
identity, the signature and the user's instruction.

- [ ] **37.1.1 Record decision 0086 (compose AI behavior).**
  `plan/decisions/0086-ai-compose.md`: drafts and rewrites show in a preview and
  are inserted only when the user accepts; inline suggestions default to local
  providers only (cost and latency); one request in flight per composer; the
  word diff uses the `diff` npm package. **Check:** the file exists.
- [ ] **37.1.2 Make sure `getContext()` has what AI needs.** In
  `features/composer/editor/composer-context.logic.ts`, `ComposerContext` must
  carry `mode` (`new | reply | replyAll | forward`), `draftId`, `identityId`,
  `accountId`, `threadId`, `replyToMessageId`, `bodyText` (without quote and
  signature), `selection: { text, hasFormatting, overlapsQuote } | null` and
  `caret: { textBefore, textAfter, inQuote, inSignature }`. Add missing fields
  inside the composer feature only. **Check:** `composer-context.logic.test.ts`.
- [ ] **37.1.3 Build the reply context.** `crates/mrv-ai/src/compose/reply_context.rs`:
  `build_reply_context(ReplyContextInput { blocks, reply_to, identity, signature_text, budget }) -> ReplyContext`.
  - The message being answered goes in full (clipped at 6,000 chars); up to 5
    earlier messages go in after it if the budget allows. All are fenced with
    `Fence` (36.1.3) and filtered with `filter_allowed`.
  - `identity` gives name, email and organization.
  - `signature_text` is the identity's signature as plain text, given only so
    the model doesn't write a second sign-off.

  **Check:** `cargo nextest run -p mrv-ai compose::reply_context` (budget, excluded message, no signature).
- [ ] **37.1.4 Write the prompt.** `crates/mrv-ai/src/prompts/reply_draft/v1.md`,
  variables `identity`, `instruction`, `thread`, `draft_so_far`. Rules: plain
  paragraphs only; no subject line, greeting placeholders, quote or signature;
  write in the language of the message being answered unless the instruction
  asks otherwise. **Check:** `insta` snapshot of the rendered prompt.
- [ ] **37.1.5 Write the drafter.** `crates/mrv-ai/src/compose/drafter.rs`:
  `Drafter::draft_reply(DraftCall { thread_id, reply_to, identity_id, instruction, draft_so_far, sink, cancel })`
  calls `AiGateway::chat` with purpose `draft` and the account of the identity,
  and restores redacted values with `StreamRestorer` so real addresses appear
  in the draft. `compose/clean_output.rs`: `clean_draft(text, &signature_text)`
  drops a leading `Subject:` line, wrapping code fences and a trailing sign-off
  that repeats the signature. **Check:** `crates/mrv-ai/tests/drafter.rs` with
  `fake_ai::scripted_chat`, and unit tests for `clean_draft`.
- [ ] **37.1.6 Add the command.** `apps/desktop/src-tauri/src/features/ai_compose/commands.rs`:
  `ai_draft_reply(args, on_event: Channel<ComposeEvent>) -> RequestHandle` with
  `ComposeEvent = Started { locality } | Delta { text } | Done { excluded_count } | Error { kind, message }`.
  Add the method to `Transport`, `TauriTransport` and `MockTransport` (fixture
  replies stream word by word). **Check:** `just bindings`; a core-client test.
- [ ] **37.1.7 Commit.** `feat(ai): draft replies from an instruction`.

### 37.2 Rewrite actions

**Outcome:** A selection can be made shorter, friendlier, more formal or
grammatically correct, or rewritten from a custom instruction.

- [ ] **37.2.1 Add account-level checks for requests without messages.**
  Rewrites and suggestions send only the user's own draft text, so
  `message_ids` is empty. Add a test to `crates/mrv-ai/tests/gateway.rs` that the
  gateway still denies a provider not in the account's `ai.allowed_providers`
  and logs a `blocked` row. Fix the gateway if it fails. **Check:**
  `cargo nextest run -p mrv-ai --test gateway`.
- [ ] **37.2.2 Write the rewriter.** `crates/mrv-ai/src/compose/rewrite.rs`:
  `RewriteAction { Shorter, Friendlier, MoreFormal, FixGrammar, Custom(String) }`,
  `Rewriter::rewrite(RewriteCall { action, selection, paragraph_context, account_id, sink, cancel })`.
  Prompt `prompts/rewrite/v1.md` with one instruction line per action;
  `FixGrammar` asks for the smallest edit and the same language. Purpose
  `rewrite`. Selections over 6,000 chars return `AiError::InputTooLong`.
  **Check:** `crates/mrv-ai/tests/rewrite.rs` (each action renders the right
  instruction; too-long input is refused before any request).
- [ ] **37.2.3 Add the command** `ai_rewrite(args, on_event: Channel<ComposeEvent>) -> RequestHandle`
  next to `ai_draft_reply`, plus transports. **Check:** `just bindings`.
- [ ] **37.2.4 Write the frontend rules.** `features/ai-compose/rewrite/rewrite.logic.ts`:
  `canRewrite(ctx) -> { ok: true } | { ok: false, reason }` refuses an empty
  selection and a selection that overlaps the quote or the signature (the
  quote boundary that `MoveToAboveQuote` respects). `apply-rewrite.logic.ts`
  applies the result with `replaceSelection` as one undo step, and returns a
  "formatting will be removed" warning when `selection.hasFormatting`.
  **Check:** `rewrite.logic.test.ts`, `apply-rewrite.logic.test.ts`.
- [ ] **37.2.5 Commit.** `feat(ai): rewrite selected text`.

### 37.3 Inline suggestions

**Outcome:** After a typing pause, a short continuation shows as ghost text.
Tab accepts it. It never blocks or slows typing.

- [ ] **37.3.1 Add ghost text to the composer editor.** In the composer feature,
  `features/composer/editor/ghost-text/`: an editor decoration (in the 13.4
  editor library) with `showGhostText(text)`, `clearGhostText()`,
  `acceptGhostText()` and `onTypingPause(cb, ms)`, exported through
  `features/composer/index.ts`.
  - Tab accepts only while ghost text is visible; otherwise Tab keeps its normal job.
  - Escape clears. Typing the next ghost character consumes it; any other key clears it.
  - Ghost text uses the `--text-muted` token, is `aria-hidden`, and a polite
    live region says "Suggestion available, press Tab to accept" once per composer.

  **Check:** `ghost-text.test.tsx` (accept, dismiss, consume-as-you-type, Tab without ghost).
  **Design refs:** `ai-compose`.
- [ ] **37.3.2 Decide when to suggest.** `features/ai-compose/suggest/suggest-trigger.logic.ts`:
  `shouldSuggest(ctx, settings) -> boolean`. True only when there is no
  selection, the caret is at the end of a text block, not in the quote or the
  signature, the current paragraph has at least 3 words, the mode setting
  allows the account's provider locality, and the provider is allowed.
  **Check:** `suggest-trigger.logic.test.ts`, one case per condition.
- [ ] **37.3.3 Run one request at a time.** `features/ai-compose/suggest/use-inline-suggestion.ts`:
  `onTypingPause(…, 600)` starts a request; any key cancels it (`ai_cancel`); a
  `revision` counter drops replies that arrive after the text changed.
  **Check:** `use-inline-suggestion.test.ts` with fake timers: typing during a
  request cancels it; a late reply is ignored.
- [ ] **37.3.4 Write the suggester.** `crates/mrv-ai/src/compose/suggest.rs`:
  `Suggester::suggest(SuggestCall { text_before, text_after, account_id, sink, cancel })`.
  Sends the last 1,500 chars before the caret and 200 after; no thread text,
  so suggestions never carry other people's mail. Prompt
  `prompts/inline_suggest/v1.md`, at most 24 output tokens, low temperature.
  `compose/clean_suggestion.rs` trims, cuts at the first newline or sentence
  end, and returns nothing if the text repeats `text_before`. Purpose `suggest`.
  Command `ai_suggest(args, on_event: Channel<ComposeEvent>) -> RequestHandle`.
  **Check:** `crates/mrv-ai/tests/suggest.rs` and unit tests for `clean_suggestion`.
- [ ] **37.3.5 Measure.** Emit `performance.mark("mrv:ghost-shown")` and measure
  pause-to-ghost time with the local provider by hand; record p50 in
  `bench/baseline.json` as `ai.suggest_p50_ms` (target ≤ 800 ms on the
  development machine). Confirm B16 (composer open) has not changed.
  **Check:** the numbers are in the baseline file.
- [ ] **37.3.6 Commit.** `feat(ai): inline suggestions as ghost text`.

### 37.4 Composer AI UI

**Outcome:** The AI menu, slash commands, instruction popover, preview card,
rewrite diff and the disabled state, built from the references.

- [ ] **37.4.1 Create `features/ai-compose/`** in the standard feature layout.
  `register-composer-ai.ts` registers, through the composer's extension
  points: a toolbar **AI** button, a `/ai` slash-command group ("Draft reply…",
  "Continue writing", "Rewrite selection…" when there is a selection) and
  selection-menu items. Register it from `app/providers.tsx`.
  **Check:** `register-composer-ai.test.tsx`.
  **Design refs:** `ai-compose`, `composer-toolbar`.
- [ ] **37.4.2 Build the instruction popover.** `instruction-popover/instruction-popover.tsx`:
  a text input with a placeholder example and quick chips ("Accept",
  "Decline politely", "Ask for details"); Enter starts `draftReply`. It shows
  "1 message in this thread is not shared with AI" when the context reports
  exclusions. **Check:** `instruction-popover.test.tsx`.
  **Design refs:** `ai-compose`.
- [ ] **37.4.3 Build the preview card.** `draft-preview/draft-preview.tsx` and
  `use-draft-stream.ts`: streamed text with Stop, then **Insert**, **Retry** and
  **Discard**. Insert calls `insertText` at the reply position (above the quote
  when the identity replies on top, else below it, never after the signature;
  the `ConvertAndLoadComposeWindow` rules) as one undo step. "Continue writing"
  uses the same card with `draft_so_far`. A Local/Cloud badge names the
  provider. **Check:** `draft-preview.test.tsx` (insert position for both
  reply-on-top settings; one undo removes the insert).
  **Design refs:** `ai-compose`, `composer-full`, `composer-inline`, `label-pill`.
- [ ] **37.4.4 Build the rewrite menu and diff.** `rewrite-menu/rewrite-menu.tsx`
  (four actions and "Custom…") and `rewrite-diff/rewrite-diff.tsx` with
  `word-diff.logic.ts` (wraps `diff`'s `diffWords`): removed words struck
  through, added words highlighted, **Replace**, **Retry**, **Cancel**.
  **Check:** `word-diff.logic.test.ts`, `rewrite-diff.test.tsx`.
  **Design refs:** `ai-compose`, `dropdown-menu`.
- [ ] **37.4.5 Show the disabled state.** `use-compose-ai-availability.ts`
  reads the account policy for the composer's identity. When the provider is
  not allowed, every AI entry is disabled with a tooltip "AI is off for
  <account>" and an "Open AI settings" action; inline suggestions stay silent.
  **Check:** `use-compose-ai-availability.test.ts`.
  **Design refs:** `ai-compose`, `tooltip`.
- [ ] **37.4.6 Add the inline-suggestion setting** to `features/ai-settings/`:
  Off / Local provider only / Always, with a note that "Always" sends draft text
  to the cloud while typing. **Check:** `ai-settings` tests updated.
  **Design refs:** `ai-settings`, `settings-row`.
- [ ] **37.4.7 Add end-to-end and visual tests.** `apps/desktop/e2e/ai-compose.spec.ts`
  walks the visible result with `MockTransport`;
  `apps/desktop/e2e/visual/ai-compose.spec.ts` captures the popover, preview
  card, diff and ghost text in light and dark. **Check:** `just e2e`.
- [ ] **37.4.8 Commit.** `feat(ai-compose): composer ai menu, previews and ghost text`.

## Learning site pages

Site: `learn/phase-37/`. Walkthrough topics:

1. `04-walkthrough/01-composer-hooks.md`: `insertText`, `replaceSelection`, `getContext()` and the extension points.
2. `04-walkthrough/02-reply-context.md`: `build_reply_context`, fencing and the signature rule.
3. `04-walkthrough/03-where-the-draft-goes.md`: insert position, compared with `ConvertAndLoadComposeWindow` and `MoveToAboveQuote`.
4. `04-walkthrough/04-cleaning-model-output.md`: `clean_draft`, `clean_suggestion` and redaction restore.
5. `04-walkthrough/05-rewrite-and-diff.md`: `RewriteAction`, `canRewrite`, the word diff.
6. `04-walkthrough/06-ghost-text-decoration.md`: the editor decoration and its key handling.
7. `04-walkthrough/07-debounce-and-cancel.md`: `use-inline-suggestion`, the revision counter and `ai_cancel`.
8. `04-walkthrough/08-privacy-in-the-composer.md`: account checks without message IDs and the disabled state.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Composer context | `features/composer/editor/composer-context.logic.test.ts` | Fields AI relies on |
| Reply context | `crates/mrv-ai/src/compose/reply_context.rs` | Budget, exclusions, signature |
| Drafter | `crates/mrv-ai/tests/drafter.rs` | Stream, restore, cleanup |
| Gateway account check | `crates/mrv-ai/tests/gateway.rs` | Denied with no message IDs |
| Rewriter | `crates/mrv-ai/tests/rewrite.rs` | Actions, length limit |
| Suggester | `crates/mrv-ai/tests/suggest.rs` | Short output, no thread text |
| Ghost text | `features/composer/editor/ghost-text/ghost-text.test.tsx` | Tab, Escape, consume |
| Trigger and debounce | `features/ai-compose/suggest/*.test.ts` | Conditions, cancel, stale replies |
| UI | `features/ai-compose/**/*.test.tsx` | Popover, preview, diff, disabled |
| E2E | `apps/desktop/e2e/ai-compose.spec.ts` | The visible result in browser mode |

Command: `just test` (plus `just e2e`)

**Manual checks**

1. Reply to a thread in German, instruction in English "agree and thank them" → the draft is in German.
2. Insert the draft with reply-on-top on, then off → it lands above the quote, then below it; never after the signature.
3. Press Undo once after Insert → the whole draft is gone.
4. Select text that includes part of the quote → Rewrite is disabled with a reason.
5. Rewrite → Fix grammar on a sentence with two typos → the diff shows only those words.
6. Type quickly for 10 seconds → no ghost text flickers in, and typing never lags; pause → ghost text appears; Tab accepts.
7. Open the request log → `draft`, `rewrite` and `suggest` rows; `suggest` rows list no message IDs.
8. Set the account to Off → AI button disabled with tooltip; pausing while typing shows no ghost text and the log shows no new rows.
9. With a cloud provider and redaction on, draft a reply to a message that contains a phone number → the draft shows the real number; the log row shows a redaction count.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Decision 0086 is recorded.
- [ ] No AI request is made for an identity whose account does not allow the provider (gateway test and manual check 8).
- [ ] Pause-to-ghost p50 with the local provider is recorded (target ≤ 800 ms); B16 composer open still ≤ 150 ms.
- [ ] The learning site `learn/phase-37/` builds with `just learn-phase 37`, all 8 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (composer API additions: ghost text, context fields).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references for ghost text and the diff).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-37/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 37`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
