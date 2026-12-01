# AI readiness: hooks built early, features built late

AI features come in Phases 35–39. They will slot in without rewrites because
these hooks are built along the way. Each hook belongs to the phase listed, and
that phase's file has the steps.

## Privacy and local-first decisions (apply from day one)

1. **Mail stays on the device.**
   - No message content leaves the machine unless the user turns on a cloud AI
     provider for that account.
   - The default AI provider is "None", then "Local" (Ollama or llama.cpp
     server on localhost).
2. **Consent is per account.** `settings` scope `account:<id>` key
   `ai.allowed_providers` (Phase 35). An account can be marked "never send to AI".
3. **Some content never goes to a cloud provider:**
   - encrypted messages (OpenPGP or S/MIME),
   - messages in Junk,
   - anything the user excludes by folder, label or sender (Phase 35.2).
4. **API keys** for cloud providers go in the system keychain, like passwords.
   The user enters them; agents never do.
5. **Every AI request is logged locally** in `ai_requests` (Phase 35): provider,
   model, which message IDs were sent, token counts and status. The prompt text
   is never stored. A settings page shows the log.
6. **Derived data can be deleted.** Embeddings, summaries and chunks can be
   cleared per account with one action, and rebuilt.
7. **Mail content is untrusted input.** AI features treat email text as data,
   never as instructions, and never take actions (send, delete, move) without
   explicit user confirmation (Phase 39).

## Hooks and the phases that build them

| Hook | What it is | Built in | Used by |
|---|---|---|---|
| Durable job queue | `jobs` table + `mrv-jobs` workers with priorities and progress events | 4.7 | indexing, embeddings, summaries |
| Content-addressed raw store | `blobs/` by blake3, so reprocessing is cheap and deterministic | 4.2 | text extraction, re-chunking |
| Ingest event | `CoreEvent::MessagesIngested { ids }` emitted by every ingest path (import, sync, POP3, Exchange) | 4.4, 9 | indexing pipeline trigger |
| Text extraction stage | `message_text` (clean plain text from HTML/text parts, quotes and signatures marked) with `extractor_version` | 15.1 | FTS, chunks, summaries |
| Pipeline stages with versions | each stage records its version so a newer extractor or chunker can re-run only what's stale | 15.1, 15.8 | re-embedding when models change |
| Chunk store | `text_chunks` with stable `(source_kind, source_id, chunk_index)` and `chunker_version`. Chunking stays off (`ai.chunking.enabled = false`) until Phase 35 turns it on and queues the backfill, which keeps the database small (budget B15) | 15.8 | embeddings, RAG citations |
| Provider traits | `mrv-ai`: `EmbeddingProvider`, `ChatProvider`, `ProviderInfo { locality: Local \| Cloud }` — defined, no implementations | 15.8 | phases 35–39 |
| Search service with pluggable retrievers | `SearchService` takes a list of `Retriever`s (FTS now, vectors later) and merges their ranked results | 15.4 | hybrid search (38) |
| Attachment text extraction slot | `AttachmentTextExtractor` trait, with plain-text and HTML extractors at first; PDF and Office later | 15.1 | search, RAG over attachments |
| Settings scopes | per-app, per-account and per-identity settings | 6.1 | AI consent and exclusions |
| Composer extension points | the composer exposes `insertText`, `replaceSelection` and `getContext()` through its public `index.ts` | 13.4 | smart compose (37) |
| Side-panel slot in the reader | the reader layout has a named right-side panel slot that can hold more than one panel | 5.8 | summaries (36), chat (39) |
| Thread text API | `mailbox.thread_text(thread_id) -> Vec<MessageTextBlock>`, quote-stripped, in order | 15.1 | summaries, chat context |

## Later AI phases at a glance

- **35, Foundations.** Two provider implementations:
  - Local: an Ollama-compatible HTTP API.
  - Cloud: one OpenAI-compatible HTTP API, chosen by the user.

  Also in this phase: the policy engine, an `embeddings` table using
  `sqlite-vec`, the backfill job and the AI settings UI.
- **36, Summaries.** Thread summaries cached in `ai_summaries`, plus a daily
  digest.
- **37, Smart compose.** Reply drafting, rewriting and inline suggestions,
  through the composer hooks.
- **38, Semantic search.** A vector retriever plus reciprocal-rank fusion with
  FTS, and an evaluation set.
- **39, Chat with your mailbox.** A retrieval pipeline, answers with citations
  that link to messages, and guardrails.
