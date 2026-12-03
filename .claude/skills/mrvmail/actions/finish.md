# finish N: close a phase

1. **Every step is ticked.** Run `status.py N`. If any are open, stop and offer
   `/mrvmail continue N`.
2. **Run `/mrvmail verify N`** (follow `actions/verify.md`). Blockers or majors
   must be fixed first.
3. **Done criteria.** Go through each item in the phase's "Done criteria":
   - Prove it with a command or a manual check, then tick it.
   - For performance criteria, run the benchmark and write the number into
     `bench/baseline.json`.
4. **Post-phase checklist.** Do each item in order:
   - Remove dead code and debug logging. Every remaining TODO names a future step.
   - Record decisions in `plan/decisions/NNNN-*.md` (status Accepted) and plan
     changes in `PLAN-CHANGES.md`.
   - Design provenance audit: `check_work.py` passes, every UI `.tsx` names its
     references, and no screen was invented where the library had one. Extend
     `usage-map.md` with new uses.
   - Update `design/references/catalog.md`: accepted differences and missing
     references.
   - Take demo screenshots into `learn/phase-NN/src/images/` and fill
     `00-overview.md`.
   - Complete the learning site (`actions/learn.md`). `check_learn.py N` must
     pass, and so must `just learn` once it exists.
   - Add the phase row to `learn/hub/src/phases.md` and merge the glossary into
     the hub glossary.
   - Mark the phase ✅ in `plan/README.md`. Tick the answered items in
     `OPEN-QUESTIONS.md`.
   - Commit: `docs(plan): complete phase N`.
5. **Demo to the user**, following the phase's "Visible result" and "Manual
   checks":
   - what was built,
   - what was skipped and why,
   - open questions for the next phase (`status.py N+1`).

## Output

A done-criteria table (item, proof), the demo script, and the next command:
`/mrvmail start N+1`.
