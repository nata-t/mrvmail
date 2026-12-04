# mrvmail learning hub

mrvmail is a local-first desktop email client for Linux. It aims to do
everything Thunderbird does, with a modern interface: a Rust core
(`crates/mrv-*`) that does all the mail work, and a Tauri + React app on top.

It is built in 39 phases. Each phase ends with something you can run and see,
and with its own small site explaining how it was built, using the real code
from the repository.

## How to read these sites

- Start with [Phases](phases.md) and open the phase you're curious about.
- Every phase site has the same shape:
  - **Overview** and **Run it**: what was built and how to try it.
  - **Architecture** and **Thunderbird inspiration**: how it fits, and what was
    learned from Thunderbird's code.
  - **Walkthrough**: one page per topic, with real code. Each snippet names
    its file, then says *what* it does and *why* it is written that way.
  - **Reference**: data model, design, tests, decisions and glossary.
- The code shown is pulled from the source at build time, so it is always the
  code that actually runs.

The "All phases" link at the top of every phase page brings you back here.
