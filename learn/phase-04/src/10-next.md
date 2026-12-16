# What's next

**Phase 5: Message reader** opens what this phase imported:

- The full MIME part tree, with Thunderbird's rules for what counts as an
  attachment, charset fallbacks and format=flowed.
- HTML sanitized in Rust and shown in a sandboxed frame served by `mrv://`,
  with remote content blocked until you allow it.
- Attachments that open in the system app or save, inline `cid:` images, and
  a conversation view of a thread's messages as cards.
- B6, opening a message, joins the baseline.

The bodies are already in the blob store and the threads in the database, so
the reader reads; it never re-imports.
