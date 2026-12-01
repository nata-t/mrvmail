# status [N]: progress report

Read-only.

## Without N

1. Run `python3 .claude/skills/mrvmail/scripts/status.py`.
2. Report:
   - the current phase,
   - phases done,
   - total steps ticked out of the total,
   - the last 5 commits,
   - the number of uncommitted files.
3. Cross-check: is any phase marked ✅ in `plan/README.md` with unticked steps or
   done criteria in its file? Flag that as an inconsistency.

## With N

1. Run `python3 .claude/skills/mrvmail/scripts/status.py N`.
2. Report:
   - the open pre-phase items,
   - the open user questions for that phase,
   - the next 5 unticked steps (ID and title),
   - the done criteria still open.
3. If steps are ticked, sample two of them, open the files they name, and
   confirm the files exist (`check_work.py N` does this for every ticked step).

## Output

A compact table plus at most 5 bullets. End with the next command to run.
