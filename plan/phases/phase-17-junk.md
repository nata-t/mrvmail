# Phase 17: Junk and spam

> Part E: Find and organize · Previous: [Phase 16](phase-16-filters.md) · Next: [Phase 18](phase-18-folders-tags-archive.md)

## Goal and visible result

**Goal:** Port Thunderbird's Bayesian junk filter: its tokenizer, Robinson
probabilities with chi-squared combining, and its training data. Trust server
spam headers (SpamAssassin and others) when the user allows it. Add the junk
actions, per-account junk settings, and a rule that junk mail never loads remote
content. Measure accuracy on a ham/spam corpus.

**Visible result:**

1. Select three spam messages in the Inbox and press `J`. They move to Junk, a
   toast says "Marked 3 messages as junk · Undo", and Settings → Junk shows
   "Trained on 3 junk, 0 good messages".
2. Send yourself a similar spam message. It goes straight to Junk with no
   notification. Its header shows "mrvmail thinks this message is junk" with a
   **Not junk** button, and its images stay blocked even if the sender is allowed.
3. Press `Shift+J` on it: it moves back to the Inbox, unread, and the counts
   update.
4. Turn on "Trust SpamAssassin headers" for the account. A message with
   `X-Spam-Flag: YES` is junk at once; the header says "Marked junk by the server".
5. `mrv junk eval --corpus crates/mrv-testkit/fixtures/junk-generated` prints a
   table with false-positive and false-negative rates at thresholds 0.90 and 0.99.

## Pre-phase checklist

- [ ] Phase 16 is marked done in `plan/README.md`.
- [ ] These names from earlier phases exist; if one differs, fix the steps first (rules §9): the post-ingest stage and its hook slot between incoming and PostPlugin filters (16.4.1, 16.4.5), `ActionService::perform` with `MoveOrigin` and `ActionOptions` (11.2, 16.3.1), keywords in `SetFlagsOp` (11.1.2), the remote content policy (5.5), `ContactSource` (15.7.2), the remote content `decide` function (5.5.3), `BodyService::ensure_body` (9.7.3), the Junk special-use folder flag `0x40000000` (8.5), `html_to_text` (15.1.2), and `mrv_filters::import` (16.7).
- [ ] **User decision:** may the SpamAssassin public corpus be used? It has no explicit license and contains real people's mail. If yes, the user downloads it into `bench/corpora/spamassassin/` (gitignored); tests skip when it is missing. If no, only generated fixtures are used (17.6.1). Record the answer in decision 0046.
- [ ] **User decision:** the default junk threshold. Thunderbird compiles in 0.99 (`kDefaultJunkThreshold`) but ships the pref `mail.adaptivefilters.junk_threshold` = 90, so users get 0.90. The plan proposes 0.90 and lets 17.6.2 confirm it; record the answer in decision 0046.
- [ ] **User decision:** whether new junk moves to Junk by default. Thunderbird ships `moveOnSpam` off, and Phase 28's settings table copies that (`move_on_junk` false). The visible result here assumes on. Record the answer in decision 0046 and update Phase 28's table if it changes.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 17` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/extensions/bayesian-spam-filter/nsBayesianFilter.cpp` | `Tokenizer`: delimiters `" \t\n\r\f."`, `kMinLengthForToken` 3, `kMaxLengthForToken` 12, `tokenize_ascii_word` ("email name:", "email addr:", "skip:c N"), `tokenizeHeaders` (lower-case `name:value`, tokenized subject, `content-type/type`, `charset`, skipped `x-mozilla*`, sender and reply-to left out), `tokenizeAttachments`, `tokenize_japanese_word` ("JA:" char-class runs), one Han character per token, `stripHTML`; `classifyMessage` (Robinson `(0.225 + n·p)/(0.45 + n)`, distance ≥ 0.1, top 150 tokens, `chi2P`, `(S − H + 1)/2`); `SetMessageClassification` (untrain old user class, train new); `CorpusStore::writeTrainingData` (shrink halves counts), `readTokens` (big-endian `training.dat`) | **Copy** closely in MPL-2.0 files; **Skip** custom traits beyond junk/good |
| `TB/mailnews/extensions/bayesian-spam-filter/nsIncompleteGamma.h` | `nsIncompleteGammaP` series and continued-fraction branches | **Copy** (MPL-2.0 header) |
| `TB/mailnews/extensions/bayesian-spam-filter/nsBayesianFilter.h` | `Token`, `CorpusToken`, `TraitAnalysis` layouts | **Simplify** into Rust structs |
| `TB/mailnews/base/src/nsMsgDBFolder.cpp` | `CallFilterPlugins`: skip already-scored messages, whitelist first (`junkscoreorigin = whitelist`), then classify; `SetJunkScoreForMessage` | **Copy** the flow |
| `TB/mailnews/base/src/nsSpamSettings.cpp` | `Initialize` (spamLevel, moveOnSpam, moveTargetMode, purge, useWhiteList, useServerFilter), `CheckWhiteList` (trusted domains, address books, `inhibitWhiteListingIdentityUser`), `GetServerFilterFile`, `LogJunkHit` | **Copy** the settings and the whitelist rules |
| `TB/mailnews/search/src/SpamAssassin.sfd` | `X-Spam-Status` / `X-Spam-Flag` / `***SPAM***` subject rules in filter-file format | **Copy**; parsed with the Phase 16 reader |
| `TB/mailnews/search/src/Bogofilter.sfd` | `X-Bogosity` rules (also `DSPAM.sfd`, `POPFile.sfd`, `SpamPal.sfd`, `SpamCatcher.sfd`, `Habeas.sfd` in the same folder) | **Copy** all seven |
| `TB/mailnews/base/src/nsMsgDBView.cpp` | `SetMsgHdrJunkStatus`: old user class from `junkscoreorigin`, then `SetMessageClassification`, then origin `user` | **Copy** |
| `TB/mailnews/imap/src/nsImapMailFolder.cpp` | Storing `Junk`/`NonJunk` keywords on the server after classification | **Copy**, plus `$Junk`/`$NotJunk` |
| `TB/mailnews/base/content/junkCommands.js` | `performActionsOnJunkMsgs`, `analyzeMessagesForJunk`, `deleteJunkInFolder` | **Copy** the commands |
| `TB/mailnews/base/prefs/content/am-junk.xhtml` | The per-account junk page: enable, move target, purge after N days, whitelist address books, trust server filter | **Copy** the settings list; rebuild the UI |
| `TB/mailnews/mailnews.js` | `junk_threshold` 90, `junk_maxtokens` 100000, `purgeSpamInterval` 14, `markAsNotJunkMarksUnRead`, `manualMarkAsJunkMarksRead`, `trusteddomains` | **Copy** the defaults (two exceptions in decision 0046) |
| `TB/mail/base/content/msgHdrView.js` | `gMessageNotificationBar.setJunkMsg`, junk button state from `junkscore` | **Copy** the banner behavior |

**Thunderbird tests to port:** `TB/mailnews/extensions/bayesian-spam-filter/test/unit/test_traits.js` (exact percentages on `ham1.eml`, `ham2.eml`, `spam1–4.eml`), `test_customTokenization.js` (`tokenTest.eml` token lists), `test_bug228675.js` (shrink), `test_msgCorpus.js`; `TB/mailnews/search/test/unit/test_junkWhitelisting.js` and `test_searchJunk.js`; `TB/mailnews/imap/test/unit/test_trustSpamAssassin.js`; `TB/mailnews/base/test/unit/test_junkActions.js` and `test_postPluginFilters.js`; `TB/mail/test/browser/junk-commands/browser_junkCommands.js` (as a Playwright spec).

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `row-hover-actions` | 17.5.1 | Junk button beside Archive and Delete |
| `row-selected` | 17.5.1 | "Mark as junk" in the bulk action bar |
| `context-menu` | 17.5.1 | Mark as junk / Not junk / Run junk controls |
| `toast` | 17.5.1 | "Marked 3 messages as junk · Undo" |
| `message-header` | 17.5.2 | Junk status line and Not junk button |
| `remote-content-banner` | 17.5.2 | Nearest reference for the junk banner (no junk-specific reference yet) |
| `settings-modal`, `settings-row` | 17.5.3 | Junk settings page per account |
| `inbox-row` | 17.5.1 | Junk rows in Junk folder |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 17` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis); **U6** right side panel (Page 2); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/1701_junk.sql`:

```sql
CREATE TABLE junk_tokens (
  token TEXT PRIMARY KEY,
  good_count INTEGER NOT NULL DEFAULT 0,
  junk_count INTEGER NOT NULL DEFAULT 0) WITHOUT ROWID;
CREATE TABLE junk_corpus (                 -- NEW (not in 06): trained message counts per class
  class INTEGER PRIMARY KEY,               -- 1 good, 2 junk (Thunderbird trait ids)
  message_count INTEGER NOT NULL DEFAULT 0);
INSERT INTO junk_corpus(class, message_count) VALUES (1, 0), (2, 0);
CREATE TABLE junk_training (
  message_id INTEGER PRIMARY KEY REFERENCES messages(id) ON DELETE CASCADE,
  class INTEGER NOT NULL,                  -- what the user trained it as
  trained_at INTEGER NOT NULL);
```

The training model is global, as in Thunderbird. Per-message results use
Thunderbird's property names in `message_properties` (Phase 10.4.3 already reads
`junkscore`): `junkscore` (0 or 100), `junkpercent` (0–100) and `junkscoreorigin`
(`plugin`, `filter`, `server`, `imapflag`, `whitelist`, `user`). Settings use the key
names of Phase 28's junk groups, so 28.2.7 can move them to typed settings.
Account scope (`account:<id>`): `junk.spam_level` (100 on, 0 off),
`junk.move_on_junk`, `junk.move_target`, `junk.purge_junk`, `junk.purge_junk_days`
(14), `junk.trust_server_filter`, `junk.server_filter_name` (`SpamAssassin`),
`junk.whitelist_contacts`. App scope: `junk.mark_read_on_junk` (false),
`junk.manual_mark_action` (`move`), `junk.manual_mark_marks_read` (true),
`junk.not_junk_marks_unread` (true), `junk.threshold`, `junk.max_tokens` (100000).
Trusted domains reuse Phase 5's `privacy.remote_content.trusted_domains`
(Thunderbird reads `mail.trusteddomains` for both).

## Sub-phases and steps

### 17.1 Tokenizer

**Outcome:** The tokenizer produces Thunderbird's tokens for the same message.

- [ ] **17.1.1 Create `crates/mrv-junk`.** Deps: `mrv-types`, `mrv-store`, `mrv-mime`, `mrv-mailbox`, `mrv-jobs`, `mrv-search` (for `html_to_text`), `mrv-filters`, `mrv-sync`, `unicode-segmentation`, `thiserror`. `src/lib.rs`, `src/error.rs` (`JunkError`). Copy Thunderbird's `ham1.eml`, `ham2.eml`, `spam1–4.eml`, `tokenTest.eml` and `aliases*.eml` into `crates/mrv-junk/tests/fixtures/tb/` with a `NOTICE` naming the source and MPL-2.0. Add the migration above. **Check:** `cargo nextest run -p mrv-store migrate`.
- [ ] **17.1.2 Port word tokenizing.** `src/tokenizer/words.rs` (MPL-2.0 header, source noted): `tokenize_ascii_word(word, bag)`: lower-case; length 3–12 is a token; longer words under 40 bytes with one `@` split into `email name:` and `email addr:`; anything else longer adds `skip:<first char> <len rounded down to 10>`; decimal numbers are dropped. **Check:** `cargo nextest run -p mrv-junk words`.
- [ ] **17.1.3 Port non-ASCII tokenizing.** `src/tokenizer/cjk.rs`: `tokenize_japanese_word` (runs of the same char class become `JA:<run>`, numerals dropped); Han characters one per token; other scripts split with `unicode-segmentation` word bounds (our stand-in for the ICU breaker in `ScannerNext`); full-width space (U+3000) becomes a space first. **Check:** `cargo nextest run -p mrv-junk cjk`.
- [ ] **17.1.4 Port header and attachment tokens.** `src/tokenizer/headers.rs`: `tokenize_headers(headers, bag, cfg)` with the `tokenizeHeaders` rules, plus `TokenizerConfig` for per-header overrides (the `mailnews.bayesian_spam_filter.tokenizeheader.*` prefs). `src/tokenizer/attachments.rs`: `attachment/content-type:` and `attachment/filename:` tokens. **Check:** `cargo nextest run -p mrv-junk headers`.
- [ ] **17.1.5 Tokenize a whole message.** `src/tokenizer/message.rs`: `fn tokenize_message(raw: &[u8], cfg) -> TokenBag` parses with `mrv-mime`, tokenizes all headers, attachments, then each text part (HTML through `html_to_text`, as `stripHTML` does) split on the body delimiters. `TokenBag` is `HashMap<String, u32>`. **Check:** port `test_customTokenization.js` to `crates/mrv-junk/tests/test_custom_tokenization.rs` (`important`, `subject:eat`, `message-id:14159` present; `idonotexist`, `subject:to` absent).
- [ ] **17.1.6 Commit.** `feat(junk): port thunderbird bayesian tokenizer`.

### 17.2 Bayesian classifier

**Outcome:** The classifier returns Thunderbird's percentages for Thunderbird's
test messages.

- [ ] **17.2.1 Port the incomplete gamma function.** `src/classifier/incomplete_gamma.rs` (MPL-2.0 header): `fn incomplete_gamma_p(a: f64, x: f64) -> Result<f64, GammaError>` with the series and continued-fraction branches and `lgamma` from `libm`. `src/classifier/chi2.rs`: `fn chi2_p(chi2: f64, nu: f64) -> Result<f64, GammaError>` (`chi2P`). **Check:** `cargo nextest run -p mrv-junk gamma` against a table of reference values to 1e-9.
- [ ] **17.2.2 Token probabilities.** `src/classifier/probability.rs`: `fn token_probability(junk_count, good_count, n_junk_msgs, n_good_msgs) -> Option<f64>` as in `classifyMessage`: only-junk → 1.0, only-good → 0.0, then `(0.225 + n·p) / (0.45 + n)`; tokens with `|p − 0.5| < 0.1` are dropped. **Check:** `cargo nextest run -p mrv-junk probability`.
- [ ] **17.2.3 Combine.** `src/classifier/combine.rs`: keep the 150 tokens farthest from 0.5; `S = Σ ln(1 − p)`, `H = Σ ln p` (sums of logs replace Thunderbird's `frexp` scaling with the same result); `S' = chi2_p(−2S, 2n)`, `H' = chi2_p(−2H, 2n)`; probability `(S' − H' + 1) / 2`; any gamma error or no clues gives 0.5. **Check:** `cargo nextest run -p mrv-junk combine`.
- [ ] **17.2.4 Classify.** `src/classifier/classify.rs`: `fn classify(bag: &TokenBag, corpus: &JunkCorpus, threshold: f64) -> Classification { probability, percent, is_junk, top_tokens: Vec<(String, f64)> }` (`top_tokens` mirrors `DetailMessage` for a debug view). **Check:** port `test_traits.js` to `crates/mrv-junk/tests/test_traits.rs`: after training ham1, spam1, spam4, ham1 scores `[0, 100]` and ham2 `[8, 95]` (good, junk percent); allow ±1 only if the cause is written in the test.
- [ ] **17.2.5 Benchmark.** `crates/mrv-bench/benches/junk_classify.rs`: tokenize and classify 5,000 corpus messages against a 100k-token model. **Check:** `just bench junk_classify` ≥ 500 messages/s; record in `bench/baseline.json`.
- [ ] **17.2.6 Commit.** `feat(junk): port chi-squared bayesian classifier`.

### 17.3 Training data storage

**Outcome:** An in-memory model backed by SQLite, trained and untrained by user
actions, shrunk at the token limit, and importable from `training.dat`.

- [ ] **17.3.1 Write decision 0046.** `plan/decisions/0046-junk-model-and-defaults.md`: SQLite tables instead of `training.dat`; one global model; threshold default (user decision); the move-on-junk default (user decision; Thunderbird ships `moveOnSpam` off); the corpus decision. **Check:** the file exists.
- [ ] **17.3.2 Hold the model in memory.** `src/model/corpus.rs`: `JunkCorpus { tokens: HashMap<String, TokenCounts>, good_messages, junk_messages, dirty: HashSet<String> }` loaded at startup from `junk_tokens` and `junk_corpus` (Thunderbird loads `training.dat` whole too). `src/model/persist.rs`: `flush(dirty)` writes changed rows through the writer actor every 5 s and at shutdown (`mTrainingDataDirty` + timer). **Check:** `cargo nextest run -p mrv-junk persist` (train, flush, reload, same counts).
- [ ] **17.3.3 Train and untrain.** `src/model/train.rs`: `fn set_classification(corpus, bag, old: Option<Class>, new: Option<Class>)` as `SetMessageClassification`: remove the old user class counts (never below 0), add the new, adjust message counts. `src/model/shrink.rs`: when tokens exceed `junk.max_tokens` (100,000), halve every count and both message counts and drop zeros (`writeTrainingData` shrink). **Check:** port `test_bug228675.js` (limit 75 forces a shrink) and `test_msgCorpus.js` to `crates/mrv-junk/tests/`.
- [ ] **17.3.4 Read Thunderbird's `training.dat`.** `src/import/training_dat.rs`: magic `FE ED FA CE`, big-endian good and junk message counts, then for good and junk a token count followed by `(count, length, bytes)` entries (`readTokens`). `mrv junk import-training <path>` adds the counts; Phase 29 calls the same function. **Check:** `cargo nextest run -p mrv-junk training_dat` with a file written by a test helper that mirrors `writeTokens`.
- [ ] **17.3.5 Commit.** `feat(junk): store and train the junk model`.

### 17.4 Using server spam headers

**Outcome:** New mail is classified in the post-ingest stage: server verdicts and
the whitelist first, then the Bayesian classifier, then the move.

- [ ] **17.4.1 Embed the server rule sets.** Copy the seven `.sfd` files into `crates/mrv-junk/server_filters/` (with a `NOTICE`), load them with `include_str!`, and parse them with `mrv_filters::import`. `src/server_headers/rules.rs`: `fn server_verdict(name, facts) -> Option<ServerVerdict { score, rule }>`. `required_headers` (16.2.6) adds the headers of the chosen set when `junk.trust_server_filter` is on. **Check:** `cargo nextest run -p mrv-junk server_headers` (all seven sets parse; SpamAssassin yes/no cases).
- [ ] **17.4.2 Read IMAP junk keywords.** `src/server_headers/keywords.rs`: on ingest, `$Junk` or `Junk` sets `junkscore = 100`, `$NotJunk` or `NonJunk` sets 0, origin `imapflag`. **Check:** `cargo nextest run -p mrv-junk keywords`.
- [ ] **17.4.3 Check the whitelist.** `src/hooks/whitelist.rs`: `fn is_whitelisted(sender, settings, contacts: &dyn ContactSource, identities) -> bool` as `CheckWhiteList`: trusted domains, then known contacts; never whitelist our own address when `inhibitWhiteListingIdentityUser` applies. Until Phase 22 the contact source is 15.7.2's; leave `TODO(phase-22.2.2)`. **Check:** port `test_junkWhitelisting.js` to `crates/mrv-junk/tests/test_junk_whitelisting.rs`.
- [ ] **17.4.4 Add the junk hook.** `src/hooks/junk_hook.rs`: `JunkHook` (a `PostIngestHook`, registered between the incoming and PostPlugin filter hooks) does nothing when the account's `junk.spam_level` is 0; otherwise, per new message not in Junk or Trash, it does: skip if `junkscore` is already set (filters and keywords win, as in `CallFilterPlugins`); server verdict when trusted (origin `server`); whitelist (score 0, origin `whitelist`); otherwise fetch the body if needed (`BodyService::ensure_body`, 15 s, then headers only), classify, and write `junkscore`, `junkpercent`, origin `plugin`. Junk messages move with `MoveOrigin::Junk` to the account's Junk folder (created if missing, like `UpdateSpamFolderState`) or the chosen folder when `junk.move_on_junk`; they are marked read when `junk.mark_read_on_junk`. Emit `CoreEvent::JunkStatusChanged { message_ids }` (Phase 35 listens). **Check:** `crates/mrv-junk/tests/junk_hook.rs` on the fake server: a trained spam never reaches `notifiable_messages`.
- [ ] **17.4.5 Port the server and ordering tests.** `crates/mrv-junk/tests/test_trust_spam_assassin.rs` from `test_trustSpamAssassin.js`; `crates/mrv-junk/tests/test_post_plugin_filters.rs` from `test_postPluginFilters.js` (a PostPlugin filter sees the junk verdict; an incoming filter does not). **Check:** `cargo nextest run -p mrv-junk --test test_trust_spam_assassin --test test_post_plugin_filters`.
- [ ] **17.4.6 Commit.** `feat(junk): classify new mail and trust server headers`.

### 17.5 Junk UI and settings

**Outcome:** Users mark junk and not-junk, see why a message is junk, and set junk
behavior per account. Junk never loads remote content.

- [ ] **17.5.1 Mark as junk and not junk.** `src/actions/mark.rs`: `fn mark_junk(ids, junk: bool)` as `SetMsgHdrJunkStatus`: untrain the old user class, train the new, origin `user`, add `$Junk`+`Junk` (or `$NotJunk`+`NonJunk`) and remove the opposite through `SetFlagsOp` keywords; junk → mark read (`junk.manual_mark_marks_read`) and move to Junk when `junk.manual_mark_action` is `move`; not junk → mark unread (`junk.not_junk_marks_unread`) and move to the Inbox if it is in Junk. One undo group. Tauri command `junk_mark`. In the UI (resolving `TODO(phase-17.5.1)` from 11.8): the hover action, bulk bar and context menu items, keys `J` and `Shift+J`, and a toast with Undo. **Design refs:** `row-hover-actions`, `row-selected`, `context-menu`, `toast`. **Check:** port `test_junkActions.js` to `crates/mrv-junk/tests/test_junk_actions.rs` and `browser_junkCommands.js` to `apps/desktop/e2e/junk.spec.ts`.
- [ ] **17.5.2 Show the verdict and block remote content.** In `decide` (`crates/mrv-mailbox/src/remote_content/policy.rs`, 5.5.3) add a rule right after the per-message override: `junkscore = 100` blocks remote content no matter the sender or domain allow lists. Only an explicit "show images for this message" click still loads it. `features/reader/junk-banner/junk-banner.tsx` shows "mrvmail thinks this message is junk" (or "Marked junk by the server", "You marked this as junk") with **Not junk**, like `setJunkMsg`; it replaces the remote content banner for junk. **Design refs:** `message-header`, `remote-content-banner`. **Check:** `junk-banner.test.tsx` and a core test that the policy returns Block for a junk message from an allowed sender.
- [ ] **17.5.3 Build the junk settings page.** `features/settings/junk/` (standard layout), one section per account and an app section, from `am-junk.xhtml` (Phase 28.3.7 later rebinds it to typed settings): enable adaptive junk controls; move new junk to the account's Junk folder or another folder; mark moved junk as read; delete junk older than N days; trust my contacts; trust server headers from [SpamAssassin, Bogofilter, DSPAM, POPFile, SpamPal, SpamCatcher, Habeas]; app: threshold, "Trained on N junk, M good" with **Reset training data** (confirm). **Design refs:** `settings-modal`, `settings-row`. **Check:** `junk-settings.test.tsx`.
- [ ] **17.5.4 Run junk controls on a folder and purge junk.** `src/actions/classify_folder_job.rs`: `junk.classify_folder { folder }` classifies unscored messages (`analyzeMessagesForJunk`) with progress; folder context menu **Run junk controls** (**Design refs:** `context-menu`). `src/actions/purge_job.rs`: `junk.purge { account }` daily deletes Junk-folder messages older than `junk.purge_junk_days` through `ActionService` when `junk.purge_junk` is on. **Check:** `cargo nextest run -p mrv-junk classify_folder_job purge_job`.
- [ ] **17.5.5 Search and filter on junk.** `is:junk` (15.3.3) and the JunkStatus filter term read `junkscore`; verify with a port of `test_searchJunk.js` to `crates/mrv-search/tests/test_search_junk.rs`. **Check:** `cargo nextest run -p mrv-search --test test_search_junk`.
- [ ] **17.5.6 Commit.** `feat(junk): add junk actions, banner and settings`.

### 17.6 Accuracy measurement

**Outcome:** A repeatable accuracy report on a ham/spam corpus.

- [ ] **17.6.1 Generate a corpus.** `crates/mrv-testkit/src/corpus/junk.rs`: `generate_junk_corpus(seed, ham, spam) -> JunkCorpusFiles` writes `.eml` files from seeded templates (newsletters, receipts, personal mail; spam with offers, odd charsets, image-only HTML, look-alike URLs). Commit 400 ham and 400 spam from seed 42 to `crates/mrv-testkit/fixtures/junk-generated/`. **Check:** `cargo nextest run -p mrv-testkit junk_corpus` (same seed, same bytes).
- [ ] **17.6.2 Measure.** `src/eval/kfold.rs`: `fn evaluate(corpus_dir, folds: 5, thresholds) -> EvalReport { per_threshold: false_positive_rate, false_negative_rate, unsure }`; `mrv junk eval --corpus <dir> [--thresholds 0.9,0.99]` prints a Markdown table. Run it on the generated corpus and, if the user agreed, on `bench/corpora/spamassassin/`. Put both tables in the learning site and confirm or change the threshold in decision 0046. **Check:** `cargo run -p mrv-cli -- junk eval --corpus crates/mrv-testkit/fixtures/junk-generated`.
- [ ] **17.6.3 Commit.** `test(junk): add corpus and accuracy report`.

## Learning site pages

Site: `learn/phase-17/`. Walkthrough topics (one page each):

1. `04-walkthrough/01-tokens.md`: `tokenize_ascii_word`, header tokens and the "skip:" and "email addr:" tricks; anchor `tokenize_ascii_word`.
2. `04-walkthrough/02-cjk-tokens.md`: Japanese char classes, Han characters and word bounds.
3. `04-walkthrough/03-token-probability.md`: Robinson's formula and the 0.1 distance cut; anchor `token_probability`.
4. `04-walkthrough/04-chi-squared-combining.md`: `combine`, `chi2_p` and why log sums replace `frexp`; anchor `combine`.
5. `04-walkthrough/05-matching-thunderbirds-numbers.md`: the ported `test_traits.js` and what it proves.
6. `04-walkthrough/06-training-and-shrinking.md`: `set_classification`, untraining and the 100k-token shrink.
7. `04-walkthrough/07-server-verdicts.md`: `.sfd` files through the Phase 16 reader, and IMAP junk keywords.
8. `04-walkthrough/08-the-junk-hook.md`: order inside the post-ingest stage and the whitelist.
9. `04-walkthrough/09-junk-and-remote-content.md`: the policy rule and the banner.
10. `04-walkthrough/10-measuring-accuracy.md`: the generated corpus, k-fold evaluation and the threshold choice.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Word and CJK tokens | `crates/mrv-junk/src/tokenizer/` | Lengths, email split, skip tokens, JA runs, Han |
| Custom tokenization | `crates/mrv-junk/tests/test_custom_tokenization.rs` | Port of `test_customTokenization.js` |
| Gamma and chi² | `crates/mrv-junk/src/classifier/incomplete_gamma.rs` | Reference values |
| Thunderbird percentages | `crates/mrv-junk/tests/test_traits.rs` | Port of `test_traits.js` |
| Shrink and corpus | `crates/mrv-junk/tests/test_bug228675.rs`, `test_msg_corpus.rs` | Ports |
| `training.dat` reader | `crates/mrv-junk/src/import/training_dat.rs` | Big-endian format |
| Server rules | `crates/mrv-junk/tests/test_trust_spam_assassin.rs` | Port of `test_trustSpamAssassin.js` |
| Whitelist | `crates/mrv-junk/tests/test_junk_whitelisting.rs` | Port of `test_junkWhitelisting.js` |
| Hook order | `crates/mrv-junk/tests/test_post_plugin_filters.rs`, `junk_hook.rs` | Filters → junk → PostPlugin → notify |
| Junk actions | `crates/mrv-junk/tests/test_junk_actions.rs` | Port of `test_junkActions.js`; retraining |
| Search junk | `crates/mrv-search/tests/test_search_junk.rs` | Port of `test_searchJunk.js` |
| UI | `apps/desktop/e2e/junk.spec.ts`, `features/reader/junk-banner/*.test.tsx`, `features/settings/junk/*.test.tsx` | Commands, banner, settings |
| Speed | `crates/mrv-bench/benches/junk_classify.rs` | ≥ 500 messages/s |

Command: `just test` (plus `just bench junk_classify`)

**Manual checks**

1. Select three spam messages, press `J` → they move to Junk; the toast offers Undo; Settings → Junk shows "Trained on 3 junk".
2. Click Undo → they return to the Inbox and the trained count goes back to 0.
3. Send a similar spam to yourself → it lands in Junk, no notification, banner "mrvmail thinks this message is junk".
4. Add the junk sender to the remote-content allow list, open the message → images stay blocked.
5. Press `Shift+J` → back in the Inbox, unread; open it again → images follow the normal rules.
6. Turn on "Trust SpamAssassin headers", deliver a message with `X-Spam-Flag: YES` → junk at once, banner "Marked junk by the server".
7. Send yourself mail from an address you have written to before, with spammy words → it stays in the Inbox (whitelisted).
8. Settings → Junk → Reset training data → confirm → counts go to 0.
9. `mrv junk eval --corpus crates/mrv-testkit/fixtures/junk-generated` → a table for 0.90 and 0.99.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] `test_traits.rs` reproduces Thunderbird's percentages.
- [ ] On the generated corpus with 5-fold evaluation at the chosen threshold: false-positive rate ≤ 0.5% and false-negative rate ≤ 10%. Both tables are in the learning site.
- [ ] Classification speed ≥ 500 messages/s, recorded in `bench/baseline.json`.
- [ ] Decision 0046 is recorded, including both user decisions.
- [ ] The learning site `learn/phase-17/` builds with `just learn-phase 17`, all 10 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step, such as `TODO(phase-22.2.2)`).
- [ ] Check that every closely ported file (`words.rs`, `cjk.rs`, `headers.rs`, `incomplete_gamma.rs`, `combine.rs`, `training_dat.rs`) has the MPL-2.0 header and a source note, and that the copied `.eml` and `.sfd` files have their `NOTICE`.
- [ ] Record decision 0046 and plan changes in `plan/PLAN-CHANGES.md`, including the `junk_corpus` table and the added sub-phase 17.6.
- [ ] Update `design/references/catalog.md`: the junk banner follows `remote-content-banner`; add a `missing-reference` entry and tell the user.
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-17/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary (token, Robinson probability, chi-squared combining, whitelist, junk score origin).
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 17`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
