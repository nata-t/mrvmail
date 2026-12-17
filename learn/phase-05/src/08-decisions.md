# Decisions

- **0010 — HTML sanitizer and message rendering.** HTML is cleaned in Rust
  with `ammonia`, plus our own CSS filter, and shown in an opaque-origin
  sandboxed iframe served by `mrv://`. Its per-response CSP allows exactly
  one script, the height reporter, by hash. DOMPurify was rejected because it
  would put raw hostile HTML in the app's process, and a custom html5ever
  walker because it would be ours alone to maintain. The user approved the
  frame on 2026-12-14.
- **0019 — Remote-content permissions.** A table keyed by pattern
  (`user@example.com` or `@example.com`) with Thunderbird's allow/deny
  values, rather than a JSON list in settings. The reader looks a sender up
  on every message, and a table makes that one indexed read per pattern.
