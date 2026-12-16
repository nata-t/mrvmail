# Glossary

**Backoff**: how long a failed job waits before it is tried again: 2, 4, 8…
seconds, doubling with each attempt, so a broken import doesn't spin.

**Blob**: one raw message stored as a file named by its content hash. Two
identical messages share one blob.

**Budget**: a performance limit with an ID (B1–B17), measured on the benchmark
corpus and recorded in `bench/baseline.json`.

**Claim**: a worker taking the next queued job in one write, so no two workers
run the same job.

**Container** (threading): JWZ's node for one Message-ID. It holds a message,
or nothing if the message was only referenced: a placeholder.

**Corpus**: the generated benchmark mailbox. The same seed writes the same
bytes on every machine.

**Frame sampler**: the perf page's timer of the gaps between
`requestAnimationFrame` callbacks. It stands in for the long-animation-frame
API WebKitGTK lacks.

**Ingest**: turning raw messages into stored ones: parse on many threads,
write blobs, then commit rows and threads in one transaction per chunk.

**JWZ**: Jamie Zawinski's threading algorithm, which links messages through
`References` and `In-Reply-To`. Thunderbird and mrvmail follow it.

**Live view**: an open, ordered list of rows the core keeps for the UI: a
filter, a sort, threading or groups, and the keys in order.

**Local Folders**: the account that holds imported and local-only mail, as in
Thunderbird. It always exists.

**Mbox**: one file holding many messages, each starting with a `From ` line;
`>From` in a body is unescaped on reading.

**Prefix** (live views): the first 200 keys a date-sorted folder view opens
with, before its full order is built in the background.

**Read pool**: the read-only database connections that serve views and
queries while the writer writes.

**Row key**: one entry in a view's order: a message, a thread or a group
heading.

**`.sbd`**: the folder Thunderbird keeps a folder's subfolders in, beside its
mbox file.

**Window**: a slice of a view's rows by position, such as rows 5,000 to 5,099.
The list fetches windows of 100.

**Writer actor**: the one thread that owns the database's write connection.
Every write is queued to it and runs in order.
