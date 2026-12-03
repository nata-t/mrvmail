# Phase 35: AI foundations: providers, privacy and embeddings

> Part L: AI and RAG · Previous: [Phase 34](phase-34-plugins.md) · Next: [Phase 36](phase-36-ai-summaries.md)

## Goal and visible result

**Goal:** Give `mrv-ai` real providers (a local Ollama-compatible server and a
user-configured cloud API), put every AI call behind a privacy policy and a
request log, and fill an `embeddings` table from `text_chunks` with a
resumable background job.

**Visible result:**

1. Run `just dev`, open **Settings → AI & privacy**, add a local Ollama provider
   (`http://127.0.0.1:11434`), press **Test connection**: "Connected · Local · 4 models".
2. Set one account to **Local only**. The **Embedding index** row shows a
   progress bar ("12,400 of 81,000 chunks") that keeps moving.
3. **Request log** shows one row per embedding batch: time, provider (Local
   badge), model, purpose `embed`, message count, tokens, status.
4. **Delete all AI data**, confirm: the counts drop to zero.

## Pre-phase checklist

- [ ] Phase 34 is marked done in `plan/README.md`.
- [ ] The Phase 15.8 hooks exist and match [09-ai-readiness.md](../foundations/09-ai-readiness.md): the `mrv-ai` crate with `EmbeddingProvider`, `ChatProvider` and `ProviderInfo { locality }`, the chunker, and the `text_chunks` table. Read `crates/mrv-ai/src/` in full. Steps below use the names from 09; if 15.8 chose other names, use the real ones and fix this file in the same commit.
- [ ] The job queue (4.7), settings scopes (6.1), the keyring credential store (6.2), the junk marker (`message_properties` `junkscore`, 17) and the encryption marker (`message_security.is_encrypted`, table from `2503_message_security.sql`, written by 25.2 and 26.2) exist; step 35.2.3 reads both.
- [ ] **User action:** install Ollama (or another Ollama-compatible server) on this machine and pull one embedding model and one chat model. The user picks the models; agents may suggest small ones. Agents do not download models without the user's OK.
- [ ] **User action (optional):** if the user wants to try a cloud provider, they create the API key themselves and type it into the settings form during manual checks. Agents never enter or handle keys.
- [ ] **User decision:** whether the embedding backfill covers all mail or only the last N years by default (step 35.4.1 reads `ai.embedding.max_age_days`). Record it in decision 0083.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 35` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

Thunderbird has no AI features. The closest code is gloda, a background indexer
that skips junk and encrypted content, resumes after restarts and reports
progress. Providers, policy, redaction and the request log are **new**.

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/db/gloda/modules/GlodaIndexer.sys.mjs` | `IndexingJob`, `registerIndexer`, `callbackDriver`/`workBatch`, adaptive throttling (`_cpuTargetIndexTime`, `_CPU_TARGET_INDEX_TIME_ACTIVE`/`_IDLE`, `_cpuAverageTimePerToken`), commit pacing (`_MINIMUM_COMMIT_TIME`), `addListener` progress callbacks, and the header comment on "no information loss on quit" | **Copy** adaptive batch sizing and resumability. **Skip** the generator/token machinery; `mrv-jobs` and tokio replace it |
| `TB/mailnews/db/gloda/modules/IndexMsg.sys.mjs` | `GlodaMsgIndexer` (exported here): `_worker_indexingSweep`, `shouldIndexFolder`, the `kFolderFilthy`/`kFolderDirty` states, the "Junk Mail" header comment ("we act like it was deleted"), `msgsJunkStatusChanged`, `_folderRenameHelper` (Trash/Junk never indexed) | **Copy** the sweep for stale items and junk-as-deletion. **Simplify** dirty states into the stale-chunk query |
| `TB/mailnews/db/gloda/modules/GlodaMsgIndexer.sys.mjs` | Despite the name, this file holds `GlodaABIndexer` (address-book cards) | **Skip**; the message indexer is `IndexMsg.sys.mjs` |
| `TB/mailnews/db/gloda/modules/MimeMessage.sys.mjs` | `MsgHdrToMimeMessage` and its `examineEncryptedParts` option (off by default), `stripEncryptedParts` | **Copy** the default: encrypted content is not handed to indexers |
| `TB/mailnews/base/content/folderProps.js` | The `folderIncludeInGlobalSearch` checkbox and `setFolderIndexingPriority(…, kIndexingNeverPriority)` | **Copy** as the per-folder "exclude from AI" control |
| `TB/mail/components/activity/modules/glodaIndexer.sys.mjs` | `onJobBegun`, `onJobProgress`, `onJobCompleted`: how indexing progress reaches the Activity Manager | **Copy** the progress text shape ("N of M") |
| `TB/mailnews/base/public/nsMsgFolderFlags.idl` | The `Junk` and `Trash` folder bits | **Copy**; our flags already mirror these |
| `TB/mailnews/base/src/MsgIncomingServer.sys.mjs` | How passwords go through the login manager and never into prefs | **Simplify**: API keys use the Phase 6.2 keyring store |

**Thunderbird tests to port:**
- `TB/mailnews/db/gloda/test/unit/base_index_junk.js`: `test_never_indexes_a_message_marked_as_junk`, `test_mark_as_junk_is_deletion_mark_as_not_junk_is_exposure`, `test_message_moving_to_junk_folder_is_deletion` → `crates/mrv-ai/tests/embed_junk.rs`.
- `TB/mailnews/db/gloda/test/unit/test_index_sweep_folder.js`: `test_propagate_filthy_from_folder_to_messages` → stale-chunk sweep in `crates/mrv-ai/tests/embed_stale.rs`.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `ai-settings` | 35.5.1–35.5.7 | Main reference for every section. States: no provider, testing, connected, error, dark |
| `settings-modal` | 35.5.1 | New "AI & privacy" nav entry |
| `settings-row` | 35.5.2–35.5.5 | Selects, switches, inputs, the masked key field |
| `dialog` | 35.5.2, 35.5.7 | Provider form, delete confirmation |
| `sync-status` | 35.5.5 | Progress bar and paused/running states for the embedding index |
| `loading-state`, `empty-state`, `error-state` | 35.5.5, 35.5.6 | Empty request log, provider unreachable |
| `label-pill` | 35.5.2, 35.5.6 | "Local" and "Cloud" badges |
| `toast` | 35.5.7 | "AI data deleted" |

Sections without a reference follow `settings-row` and get a `missing-reference` entry.

**Library entries** (from `design/references/usage-map.md`; `design.py refs 35` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis); **U8** AI presentation (Notion Ai, Pricing); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/3501_ai.sql`:

```sql
CREATE TABLE embeddings (
  chunk_id INTEGER NOT NULL REFERENCES text_chunks(id) ON DELETE CASCADE,
  model_id TEXT NOT NULL,                    -- '<provider kind>:<model name>', e.g. 'ollama:nomic-embed-text'
  dim INTEGER NOT NULL,
  chunker_version INTEGER NOT NULL,          -- text_chunks.chunker_version when embedded
  vector BLOB NOT NULL,                      -- little-endian f32 × dim, L2-normalized
  created_at INTEGER NOT NULL,
  PRIMARY KEY (chunk_id, model_id));
CREATE INDEX embeddings_model ON embeddings(model_id);

CREATE TABLE ai_vector_index (               -- one row per sqlite-vec table that exists
  model_id TEXT PRIMARY KEY, table_name TEXT NOT NULL UNIQUE, dim INTEGER NOT NULL,
  element_type TEXT NOT NULL,                -- 'float' | 'int8' | 'bit' (decision 0080)
  state TEXT NOT NULL,                       -- 'building' | 'ready'
  created_at INTEGER NOT NULL, ready_at INTEGER);

CREATE TABLE ai_requests (
  id INTEGER PRIMARY KEY, created_at INTEGER NOT NULL,
  account_id INTEGER REFERENCES accounts(id) ON DELETE SET NULL,   -- NULL when several accounts
  provider_id TEXT NOT NULL, locality TEXT NOT NULL,               -- 'local' | 'cloud'
  model_id TEXT NOT NULL,
  purpose TEXT NOT NULL,     -- 'embed'|'query_embed'|'summary'|'digest'|'draft'|'rewrite'|'suggest'|'chat'|'test'
  message_ids TEXT NOT NULL DEFAULT '[]',    -- JSON array of messages.id whose text was sent
  input_tokens INTEGER, output_tokens INTEGER, tokens_estimated INTEGER NOT NULL DEFAULT 0,
  redaction_count INTEGER NOT NULL DEFAULT 0, duration_ms INTEGER,
  status TEXT NOT NULL,                      -- 'ok' | 'error' | 'blocked' | 'cancelled'
  error TEXT);
CREATE INDEX ai_requests_created ON ai_requests(created_at);
```

**The sqlite-vec table is created by code, not by this migration.** A `vec0`
column has a fixed dimension, and the dimension depends on the model the user
picks. `ensure_vector_index` (35.3.3) runs
`CREATE VIRTUAL TABLE vec_chunks_d<dim> USING vec0(chunk_id INTEGER PRIMARY KEY, embedding <element>[<dim>] distance_metric=cosine, account_id INTEGER)`
plus an `AFTER DELETE ON embeddings` trigger that removes the matching row, and
records it in `ai_vector_index`. Decision 0080 records why.

New settings keys (no DDL):

- `app` scope: `ai.chunking.enabled` (from 15.8.2), `ai.providers` (list of `ProviderConfig`, no secrets), `ai.embedding.provider_id`, `ai.embedding.model`, `ai.embedding.max_age_days`, `ai.embedding.paused`, `ai.chat.provider_id`, `ai.chat.model`, `ai.log.retention_days` (default 90).
- `account:<id>` scope: `ai.allowed_providers` (default `[]`, meaning off), `ai.excluded_folders`, `ai.excluded_tags`, `ai.excluded_senders`, `ai.allow_local_on_encrypted` (default `false`), `ai.redaction`.

## Sub-phases and steps

### 35.1 Provider implementations (local and cloud)

**Outcome:** `mrv ai providers test <id>` lists models and the embedding dimension.

- [ ] **35.1.1 Record decision 0081 (provider APIs and locality)** in
  `plan/decisions/0081-ai-provider-apis.md`: Ollama-compatible API for local,
  one OpenAI-compatible API for cloud, Anthropic Messages as a second cloud
  option (chat only), all behind the 15.8 traits on the `mrv-net` `reqwest`
  client; locality comes from the base URL, not the kind. **Check:** the file
  exists and is linked from `plan/decisions/README.md`.
- [ ] **35.1.2 Add the provider config and the locality rule.**
  `crates/mrv-ai/src/providers/config.rs`: `ProviderId(String)`,
  `ProviderKind { Ollama, OpenAiCompatible, AnthropicMessages }`,
  `ProviderConfig { id, kind, label, base_url: Url, chat_model: Option<String>, embedding_model: Option<String>, credential_ref: Option<String> }`.
  `providers/locality.rs`: `fn locality_for(url: &Url) -> Locality`:
  `localhost`, `127.0.0.0/8` and `::1` are `Local`; everything else, LAN
  addresses included, is `Cloud`, because the data leaves this machine.
  **Check:** `cargo nextest run -p mrv-ai locality` (table test: loopback, LAN, public host, IPv6).
- [ ] **35.1.3 Write the stream decoders.** `providers/stream/sse.rs`:
  `SseDecoder::push(&mut self, bytes) -> Vec<SseEvent>` handles events split
  across reads, multi-line `data:`, comment lines and `data: [DONE]`.
  `providers/stream/ndjson.rs`: `NdjsonDecoder` for Ollama's line-delimited
  JSON. **Check:** `cargo nextest run -p mrv-ai stream` including a `proptest`
  that splits a recorded stream at every byte offset and gets the same events.
- [ ] **35.1.4 Add fake AI servers to `mrv-testkit`.** `crates/mrv-testkit/src/fake_ai/`:
  `ollama.rs` (`/api/tags`, `/api/embed`, `/api/chat`), `openai.rs` (`/models`,
  `/embeddings`, `/chat/completions` with SSE), `anthropic.rs` (`/v1/messages`
  with SSE), `hash_embedder.rs` (`HashEmbedder`: deterministic vectors from
  hashed word features, any dimension), `scripted_chat.rs` (replies from a
  script). Fault injection: 401, 429 with `Retry-After`, slow first byte, drop
  mid-stream. **Check:** `cargo nextest run -p mrv-testkit fake_ai`.
- [ ] **35.1.5 Implement the Ollama provider.** `providers/ollama/client.rs`
  (`OllamaClient`), `embed.rs` (`impl EmbeddingProvider`, `POST /api/embed`
  with a batch of inputs), `chat.rs` (`impl ChatProvider`, `POST /api/chat`
  with `stream: true`, token counts from `prompt_eval_count` and
  `eval_count`), `models.rs` (`list_models` from `GET /api/tags`).
  **Check:** `cargo nextest run -p mrv-ai --test ollama_provider` against `fake_ai::ollama`.
- [ ] **35.1.6 Implement the OpenAI-compatible provider.** `providers/openai_compat/`
  with the same four files: `POST {base}/embeddings`, `POST {base}/chat/completions`
  with `stream: true` and `stream_options.include_usage`, `GET {base}/models`.
  The key is read from the Phase 6.2 credential store at call time and sent as
  `Authorization: Bearer`. It is never logged or returned to the UI.
  **Check:** `cargo nextest run -p mrv-ai --test openai_provider`, including a
  test that the key does not appear in `tracing` output.
- [ ] **35.1.7 Implement the Anthropic Messages provider (chat only).**
  `providers/anthropic/client.rs` and `chat.rs`: `POST {base}/v1/messages` with
  the `x-api-key` and `anthropic-version` headers, text from
  `content_block_delta` events and usage from `message_delta`. It does not
  implement `EmbeddingProvider`; the registry reports that. **Check:**
  `cargo nextest run -p mrv-ai --test anthropic_provider`.
- [ ] **35.1.8 Add typed errors and retries.** `crates/mrv-ai/src/error.rs`:
  `AiError { Unreachable, Unauthorized, RateLimited { retry_after }, ModelNotFound, BadResponse, Cancelled, PolicyDenied(DenyReason) }`.
  `providers/retry.rs`: `with_retry` retries 429 and 503 up to 3 times,
  honoring `Retry-After`. **Check:** tests with `tokio::time::pause` and the
  fake server's 429 mode.
- [ ] **35.1.9 Build the provider registry.** `providers/registry.rs`:
  `ProviderRegistry::load(settings, credentials)` builds
  `Arc<dyn ChatProvider>` and `Arc<dyn EmbeddingProvider>` by `ProviderId`.
  `test_provider(id) -> ProviderTestResult { reachable, locality, models, embedding_dim, error }`
  lists models and embeds the word "test" to learn the dimension. Add
  `mrv ai providers list|test <id>` in `crates/mrv-cli/src/commands/ai/providers.rs`.
  **Check:** `cargo nextest run -p mrv-ai registry`; with a local Ollama
  running, `cargo run -p mrv-cli -- ai providers test local` prints the models and the dimension.
- [ ] **35.1.10 Commit.** `feat(ai): add ollama, openai-compatible and anthropic providers`.

### 35.2 Privacy policy engine

**Outcome:** No text reaches a provider unless the policy allows each message
it came from. Every attempt, allowed or blocked, is a row in `ai_requests`.

- [ ] **35.2.1 Add migration `3501_ai.sql`** (DDL above) and register it in
  `crates/mrv-store/src/db/migrate.rs`. **Check:** `cargo nextest run -p mrv-store migrate`.
- [ ] **35.2.2 Record decision 0082 (privacy defaults and redaction).** Write
  `plan/decisions/0082-ai-privacy-policy.md` from the six rules in
  09-ai-readiness, plus: junk and user exclusions apply to every provider;
  encrypted mail never goes to the cloud and goes to a local provider only when
  `ai.allow_local_on_encrypted` is on; redaction is on for cloud and off for
  local by default. **Check:** the file exists.
- [ ] **35.2.3 Load the policy settings and message facts.**
  `crates/mrv-ai/src/policy/settings.rs`: `AccountAiPolicy { allowed_providers, excluded_folders, excluded_tags, excluded_senders, allow_local_on_encrypted, redaction: RedactionOptions }`
  with `load(settings, AccountId)` and `save`; defaults allow nothing.
  `policy/facts.rs`: `load_policy_facts(conn, &[MessageId]) -> HashMap<MessageId, MessagePolicyFacts>`
  in one query: account, folder IDs and flags (through `message_locations`, so
  Gmail labels count), tag keys, sender, junk (`message_properties.junkscore` = 100 or a Junk folder) and encrypted (`message_security.is_encrypted = 1`).
  **Check:** `cargo nextest run -p mrv-ai policy::facts` on a fixture store.
- [ ] **35.2.4 Write the rules.** `policy/rules.rs`:
  `fn decide(provider: &ProviderInfo, policy: &AccountAiPolicy, facts: &MessagePolicyFacts) -> PolicyDecision`,
  where `PolicyDecision { Allow { redact: bool }, Deny(DenyReason) }` and
  `DenyReason { ProviderNotAllowed, Junk, Encrypted, ExcludedFolder, ExcludedTag, ExcludedSender }`.
  Rules run in that order with early returns. Junk follows `IndexMsg.sys.mjs`
  ("act like it was deleted"); encrypted follows `examineEncryptedParts` being
  off by default in `MimeMessage.sys.mjs`. `policy/filter.rs`:
  `filter_allowed(ids, provider) -> (Vec<MessageId>, Vec<(MessageId, DenyReason)>)`.
  **Check:** a table test covering every rule × `Local`/`Cloud`.
- [ ] **35.2.5 Add redaction.** `policy/redaction/patterns.rs`: email
  addresses, phone numbers, IBANs (mod-97 check) and card numbers (Luhn check),
  so dates and order numbers are left alone. `policy/redaction/redactor.rs`:
  `Redactor::redact(text, &RedactionOptions) -> (String, RedactionMap)` uses
  stable placeholders such as `⟦email_1⟧`; `RedactionMap::restore(&str)` puts
  the real values back into model output. **Check:** `cargo nextest run -p mrv-ai redaction`
  with positive and negative examples for each pattern.
- [ ] **35.2.6 Add the request-log repository.**
  `crates/mrv-store/src/ai/requests_repo.rs`: `insert_request(AiRequestRow)`,
  `page_requests(RequestLogFilter, Range) -> Vec<AiRequestRow>` (filter by
  purpose, provider, status, account) and `prune_requests(older_than)`. A daily
  job kind `ai.prune_request_log` uses `ai.log.retention_days`.
  **Check:** `cargo nextest run -p mrv-store ai::requests`.
- [ ] **35.2.7 Build the gateway, the only door to a provider.**
  `crates/mrv-ai/src/gateway/gateway.rs`: `AiGateway::embed(EmbedCall)` and
  `AiGateway::chat(ChatCall) -> ChatStream`. Each call names its `purpose`,
  `account_id` and the `MessageId`s whose text it carries. The gateway
  resolves the provider; runs `filter_allowed` again as a safety net (a denied
  message logs a `blocked` row and returns `AiError::PolicyDenied`); redacts
  when the decision says so; calls the provider with a `CancellationToken`
  (`gateway/cancel.rs`); and writes the `ai_requests` row
  (`gateway/request_log.rs`) with tokens, duration and status. Missing usage
  numbers are estimated (chars / 4) with `tokens_estimated = 1`. `lib.rs` re-exports the gateway and the provider *config* types, never the
  provider clients. **Check:** `cargo nextest run -p mrv-ai --test gateway`:
  a blocked call sends nothing to the fake server; a cancelled stream logs
  `cancelled`; a cloud call is redacted and a local one is not.
- [ ] **35.2.8 Commit.** `feat(ai): add privacy policy, redaction and request log`.

### 35.3 Embedding jobs and the vector store

**Outcome:** Embeddings land in `embeddings` and sqlite-vec in one transaction; stale chunks are found.

- [ ] **35.3.1 Spike and record decision 0080 (vector store).** Add
  `crates/mrv-bench/benches/vector_knn.rs`: 1.5 million `HashEmbedder` vectors
  at 768 dimensions. Measure top-200 KNN p50/p95, insert throughput and file
  size for sqlite-vec `float`, `int8` and `bit` (with float rescoring), and for
  a separate HNSW index file (`usearch`). Write the numbers into
  `plan/decisions/0080-vector-store.md`. Expected: sqlite-vec (one database,
  transactional with `embeddings`) with the cheapest element type whose KNN p95
  is ≤ 150 ms, leaving room for B17 (Phase 38). If none meets it, choose HNSW
  and rewrite 35.3.3–35.3.4 first. **Check:** `cargo bench -p mrv-bench vector_knn` and the decision file.
- [ ] **35.3.2 Load sqlite-vec on every connection.**
  `crates/mrv-store/src/db/extensions.rs`: `register_sqlite_vec()` calls
  `sqlite3_auto_extension` once, before the writer and the read pool open.
  **Check:** `SELECT vec_version()` works on a writer and a reader connection.
- [ ] **35.3.3 Create and drop vector index tables.** `crates/mrv-store/src/ai/vector_index_repo.rs`:
  `ensure_vector_index(model_id, dim, element) -> VectorIndex` creates
  `vec_chunks_d<dim>` and its delete trigger if missing and records the
  `ai_vector_index` row as `building`; `mark_ready`, `drop_vector_index`.
  **Check:** `cargo nextest run -p mrv-store ai::vector_index`, including that
  deleting a `text_chunks` row removes its vec row (cascade, then trigger).
- [ ] **35.3.4 Write the embedding repository.**
  `crates/mrv-store/src/ai/vector_codec.rs`: `encode_f32_le`, `decode_f32_le`,
  `l2_normalize`. `crates/mrv-store/src/ai/embeddings_repo.rs`:
  `upsert_embeddings(&VectorIndex, &[EmbeddingRow])` writes both tables in one
  writer transaction; `delete_embeddings_for_messages(&[MessageId])`;
  `count_embeddings(model_id, Option<AccountId>)`. **Check:** round-trip and
  "a failed batch leaves neither table changed" tests.
- [ ] **35.3.5 Find stale chunks.** `crates/mrv-ai/src/embeddings/stale.rs`:
  `next_stale_chunks(conn, model_id, after_chunk_id, limit) -> Vec<StaleChunk>`
  returns chunks with no embedding for `model_id`, or whose
  `embeddings.chunker_version` differs from `text_chunks.chunker_version`, in
  `id` order. `count_stale(conn, model_id, accounts)` feeds the progress total.
  This replaces gloda's filthy/dirty folder states with one query.
  **Check:** `crates/mrv-ai/tests/embed_stale.rs`: new chunker version → stale;
  new model → all stale; unchanged → none.
- [ ] **35.3.6 Add embedding model profiles.** `providers/model_profiles.rs`:
  known models' document and query prefixes and dimension; unknown models get
  no prefix and the dimension from `test_provider`. **Check:** unit test.
- [ ] **35.3.7 Add the adaptive batch size.** `embeddings/batcher.rs`:
  `AdaptiveBatch { size, target: Duration }`, starting at 32 inputs and aiming
  for 2 s per request; double below 1 s, halve above 4 s, bounded 1–256. This
  copies gloda's `_cpuTargetIndexTime` idea. **Check:** unit tests with fake durations.
- [ ] **35.3.8 Commit.** `feat(ai): store embeddings in sqlite-vec and detect stale chunks`.

### 35.4 Backfill and incremental updates

**Outcome:** Embeddings fill in on their own, keep up with new mail, survive
restarts, follow policy changes and can be deleted with one action.

- [ ] **35.4.1 Write the backfill job.** `crates/mrv-ai/src/embeddings/backfill_job.rs`,
  job kind `ai.embed_backfill`, payload `{ model_id, cursor_chunk_id }`,
  priority below indexing. Each batch: `next_stale_chunks`, `load_policy_facts`,
  drop denied and too-old chunks (`ai.embedding.max_age_days`), prefix the
  text, `AiGateway::embed` with purpose `embed`, `upsert_embeddings`, store the
  new cursor in the payload, emit `JobProgress`. When nothing is stale it marks
  the index `ready`. `ai.embedding.paused` stops it between batches.
  **Check:** `crates/mrv-ai/tests/embed_backfill.rs`: kill the runner mid-way,
  restart, and the job finishes with every chunk embedded exactly once.
- [ ] **35.4.1a Turn chunking on.** Setting `ai.embedding.model` for the first time also
  sets `ai.chunking.enabled = true` (off since 15.8.2), which queues the 15.8.3
  `ai.chunk_backfill` job; `ai.embed_backfill` waits for chunks the same way
  35.4.2 does. Clearing the model leaves chunking on; "Delete AI data" turns it
  off. **Check:** `crates/mrv-core/tests/ai_enable_chunking.rs` (setting flips, backfill queued once).
- [ ] **35.4.2 Embed new mail.** `crates/mrv-core/src/ai/ingest_listener.rs`
  subscribes to `CoreEvent::MessagesIngested { ids }` and enqueues
  `ai.embed_messages { message_ids, attempt }` with `run_after` 5 s later.
  `embeddings/incremental_job.rs` embeds the stale chunks of those messages.
  Messages whose chunks don't exist yet are re-queued with `attempt + 1` (at
  most 3); the backfill sweep catches anything left. **Check:**
  `crates/mrv-core/tests/ai_incremental.rs` (ingest a fixture mbox, embeddings appear).
- [ ] **35.4.3 Follow junk, moves and exclusions.** Job kind `ai.apply_policy { account_id }`
  in `embeddings/apply_policy_job.rs` deletes embeddings of messages the policy
  now denies and resumes the backfill for newly allowed ones. Enqueue it from
  `CoreEvent::JunkStatusChanged` (17.4.4) and the move events (11) and from `AiService::set_account_policy`.
  **Check:** `crates/mrv-ai/tests/embed_junk.rs` with the three ported gloda junk scenarios.
- [ ] **35.4.4 Handle a model change.** A new `ai.embedding.model` gets its own
  `ensure_vector_index` and backfill. The old index serves searches until the
  new one is `ready`, then it and its rows are dropped. **Check:** a test that
  `active_vector_index()` returns the old model until the switch.
- [ ] **35.4.5 Make derived data deletable.** `crates/mrv-ai/src/data/registry.rs`:
  trait `AiDerivedData { fn name(&self); fn count(&self, scope); fn delete(&self, tx, scope) }`
  with `DataScope { All, Account(AccountId) }`. Register the embeddings and
  vector index here; Phases 36 and 39 register their tables. `ai_requests` is
  deleted only when the user ticks "also clear the request log". **Check:**
  `cargo nextest run -p mrv-ai data::registry`.
- [ ] **35.4.6 Expose `AiService` and the commands.**
  `crates/mrv-core/src/ai/service.rs`: `AiService` behind `core.ai()` with
  `providers()`, `save_provider`, `set_provider_key`, `test_provider`,
  `account_policy`, `set_account_policy`, `embedding_status`,
  `pause_embeddings`, `resume_embeddings`, `request_log`, `delete_ai_data`.
  `apps/desktop/src-tauri/src/features/ai_settings/commands.rs`: one command
  per method; `set_provider_key` passes the key straight to the credential
  store, and no command ever returns a key. CLI: `mrv ai status`, `mrv ai log --limit 20`.
  **Check:** `just bindings`, then `cargo run -p mrv-cli -- ai status`.
- [ ] **35.4.7 Measure.** Add `mrv-bench` scenario `embed_backfill_fake`
  (throughput with `fake_ai::ollama`) and confirm B12 and B13 have not moved.
  Record the throughput with the user's local Ollama by hand in
  `bench/baseline.json` under `ai.embed_chunks_per_s`. **Check:** `just bench`.
- [ ] **35.4.8 Commit.** `feat(ai): backfill and incremental embedding jobs`.

### 35.5 AI settings UI

**Outcome:** The **AI & privacy** settings page sets up providers, consent and
exclusions, shows index progress and the request log, and deletes AI data.

- [ ] **35.5.1 Create `features/ai-settings/`** in the standard feature layout,
  with sub-parts `providers/`, `account-access/`, `exclusions/`,
  `embedding-status/`, `request-log/` and `delete-data/`. Add the nav entry to
  the settings modal. Add the new commands to `Transport`, `TauriTransport` and
  `MockTransport`, with fixtures in `ai-settings.fixtures.ts`.
  **Check:** `just dev-web`, open the page with fixture data.
  **Design refs:** `ai-settings`, `settings-modal`.
- [ ] **35.5.2 Build the providers section.** `providers/provider-list.tsx`
  (rows with a Local/Cloud badge from `locality`), `provider-form.tsx` (kind,
  label, base URL, model selects filled after a test, a masked key field shown
  only for cloud kinds), `use-test-provider.ts`. The key field sends the value
  once to `setProviderKey` and then shows "Key saved"; it never reads a key back.
  **Check:** `provider-form.test.tsx` (model selects fill; key input clears after save).
  **Design refs:** `ai-settings`, `settings-row`, `dialog`, `label-pill`.
- [ ] **35.5.3 Build the account-access section.** One row per account:
  **Off** / **Local only** / **Local and <cloud provider>**, plus the redaction
  switches. Choosing a cloud option opens a confirm dialog that says what
  leaves the device. **Check:** `account-access.test.tsx`.
  **Design refs:** `ai-settings`, `settings-row`, `dialog`.
- [ ] **35.5.4 Build the exclusions section.** Locked rows for "Encrypted mail"
  and "Junk"; a folder picker reusing the folder tree through its `index.ts`; a
  tag picker; a sender list that accepts addresses and `@domain`. This is
  Thunderbird's "include in global search" checkbox from `folderProps.js`,
  moved to one place. **Check:** `exclusions.test.tsx`.
  **Design refs:** `ai-settings`, `settings-row`.
- [ ] **35.5.5 Build the embedding-status section.** Progress per account ("N
  of M chunks"), model name, state (building, ready, paused), Pause/Resume and
  **Rebuild**. It patches the query cache from `JobProgress` events.
  **Check:** `embedding-status.test.tsx` with a mocked progress event stream.
  **Design refs:** `ai-settings`, `sync-status`, `loading-state`.
- [ ] **35.5.6 Build the request-log viewer.** `request-log/request-log.tsx`: a
  virtualized table (time, provider with badge, model, purpose, messages,
  tokens, status) with filters for purpose, provider and status. Clicking the
  message count lists the messages as links. Show "≈" when tokens are estimated.
  **Check:** `request-log.test.tsx` (filters, empty state).
  **Design refs:** `ai-settings`, `empty-state`, `error-state`, `label-pill`.
- [ ] **35.5.7 Build "Delete AI data".** A dialog with the counts per data kind,
  the scope (all accounts or one), and an "also clear the request log" box.
  **Check:** `delete-data.test.tsx`.
  **Design refs:** `dialog`, `toast`.
- [ ] **35.5.8 Add end-to-end and visual tests.** `apps/desktop/e2e/ai-settings.spec.ts`
  walks the visible result with `MockTransport`;
  `apps/desktop/e2e/visual/ai-settings.spec.ts` captures light and dark. **Check:** `just e2e`.
- [ ] **35.5.9 Commit.** `feat(ai-settings): add ai and privacy settings page`.

## Learning site pages

Site: `learn/phase-35/`. Walkthrough topics:

1. `04-walkthrough/01-providers-and-locality.md`: `ProviderConfig`, the three provider kinds and `locality_for`.
2. `04-walkthrough/02-streaming-decoders.md`: `SseDecoder` and `NdjsonDecoder`, and the byte-split property test.
3. `04-walkthrough/03-the-policy-engine.md`: `decide`, `DenyReason` order, and gloda's junk and encrypted rules.
4. `04-walkthrough/04-redaction.md`: the patterns, Luhn and mod-97 checks, `RedactionMap::restore`.
5. `04-walkthrough/05-the-gateway-and-request-log.md`: `AiGateway::chat`, cancellation and the `ai_requests` row.
6. `04-walkthrough/06-sqlite-vec-and-the-vector-index.md`: decision 0080, `ensure_vector_index`, the trigger.
7. `04-walkthrough/07-backfill-like-gloda.md`: `ai.embed_backfill`, the cursor, `AdaptiveBatch` and `next_stale_chunks`, compared with `GlodaIndexer.sys.mjs` and the gloda sweep.
8. `04-walkthrough/08-the-ai-settings-page.md`: the key field, account access and the request log.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Locality | `crates/mrv-ai/src/providers/locality.rs` | Loopback is local, everything else cloud |
| Stream decoders | `crates/mrv-ai/src/providers/stream/*_tests.rs` | Split-anywhere SSE and NDJSON |
| Providers | `crates/mrv-ai/tests/{ollama,openai,anthropic}_provider.rs` | Embed, chat stream, usage, model list, 401, 429 |
| Policy rules | `crates/mrv-ai/src/policy/rules.rs` | Every rule × locality |
| Redaction | `crates/mrv-ai/src/policy/redaction/*_tests.rs` | Patterns, restore |
| Gateway | `crates/mrv-ai/tests/gateway.rs` | Blocked, cancelled, redacted, logged |
| Vector store | `crates/mrv-store/src/ai/*` | Transactional writes, trigger cleanup |
| Embedding jobs | `crates/mrv-ai/tests/embed_{stale,junk,backfill}.rs` | Ported gloda scenarios; restart mid-way, no duplicates |
| Incremental | `crates/mrv-core/tests/ai_incremental.rs` | New mail gets embedded |
| Settings UI | `apps/desktop/src/features/ai-settings/**/*.test.tsx` | Sections and states |
| E2E | `apps/desktop/e2e/ai-settings.spec.ts` | The visible result in browser mode |

Command: `just test` (plus `cargo bench -p mrv-bench vector_knn` once for 35.3.1)

**Manual checks**

1. Add provider "Local Ollama" at `http://127.0.0.1:11434` → Test connection → "Connected · Local", and the model selects fill in.
2. Change the base URL to a LAN address → the badge turns to **Cloud**.
3. Set one account to **Local only** → the Embedding index row counts up; quit halfway and restart → it continues from where it stopped.
4. Exclude a folder → the total drops, and `mrv ai status` shows fewer embeddings.
5. Mark a message as junk → `sqlite3 .devdata/mrvmail.sqlite "select count(*) from embeddings e join text_chunks c on c.id=e.chunk_id where c.source_id=<id>"` returns 0.
6. Open Request log → rows with purpose `embed`, Local badge and token counts; filter by `test` shows the test-connection call.
7. The user enters a cloud key in the form → Test connection works; the user searches `logs/` and the database file for the key → no match.
8. Delete all AI data → counts are zero; the request log stays unless the box was ticked.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Decisions 0080, 0081, 0082 and 0083 are recorded.
- [ ] No provider client is reachable except through `AiGateway` (`lib.rs` review plus a test that `mrv_ai::providers::ollama` is not public).
- [ ] KNN p95 on 1.5M vectors ≤ 150 ms with the chosen element type (35.3.1); B12 and B13 unchanged.
- [ ] Backfill throughput with the local provider is recorded in `bench/baseline.json`.
- [ ] The learning site `learn/phase-35/` builds with `just learn-phase 35`, all 8 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md`.
- [ ] Update `design/references/catalog.md` (accepted differences, missing references for `ai-settings` sections).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-35/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 35`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions (default embedding scope, models chosen).
