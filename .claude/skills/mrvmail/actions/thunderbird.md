# tb <topic|N>: compare with the Thunderbird repository

`TB/` is `../thunderbird-desktop` (or `$MRV_TB_DIR`). It is read-only. Never
edit it.

## With a phase number N

1. Run `python3 .claude/skills/mrvmail/scripts/tb.py refs N`. It checks that
   every cited file exists.
2. For each cited file, read the named functions and summarize:
   - **Behavior:** what it does, its edge cases, server quirks (search for
     "workaround", "broken", "bug ", gmail, zimbra, exchange, yahoo), error
     handling and pref defaults.
   - **Ours:** the matching code in our repo (grep for the step's names). Does
     it do the same thing? Is anything missing?
   - **Tests:** the Thunderbird test files for the area (`tb.py tests <term>`),
     and whether we ported their scenarios.
3. Report the gaps as a table: TB file and function, behavior, our status
   (✅ matches, ⚠️ partial, ❌ missing, ➖ skipped on purpose with a reason). Turn
   each gap into a proposed plan step or fix.

## With a topic

Examples: "QRESYNC", "threading", "autoconfig", "junk", "reply quoting".

1. `python3 .claude/skills/mrvmail/scripts/tb.py map <topic>` gives the map
   rows and the verdict.
2. `python3 .claude/skills/mrvmail/scripts/tb.py find <term>` gives the source
   files. Then `tb.py tests <term>` gives the tests.
3. Read the key files. Explain how Thunderbird does it, in 5–10 bullets, with
   `TB/path` and function names.
4. Find where the plan covers it: grep `plan/phases` for the topic. Compare.
   What would we do differently, and why: architecture, simplification, or an
   RFC that Thunderbird doesn't follow?
5. If code exists, compare it with ours side by side, as in step 2 above.

## Rules

- Copy behavior, not structure. If you port code closely (tables, state
  machines), that file gets the MPL-2.0 header and a source note.
- Never reuse Thunderbird's OAuth client IDs or secrets.
- If Thunderbird and an RFC disagree, follow the RFC, unless Thunderbird
  documents a real-server quirk. Then handle the quirk explicitly and test it.

## Output

Findings with file and function references, a gap table, and proposed plan
edits. Apply them only if the user asks, or as part of `review-plan`.
