# questions [N]: open user decisions

## Show

1. Run `python3 .claude/skills/mrvmail/scripts/status.py N` (or the current
   phase). It lists the open items from `plan/OPEN-QUESTIONS.md` for that
   phase's group, and the pre-phase items that say **User decision** or **User
   action**.
2. Also check the decision log in `plan/decisions/README.md` for rows with
   status "User" in this phase that have no record file yet.
3. Ask them all at once. Give each one:
   - a short context sentence;
   - the options, with the proposed default first and marked as recommended;
   - what it affects (phase and step).

   Use the question tool if it's available. Don't ask about things the user has
   already answered (a decision file or a ticked item).

## Record the answers

- For each answer:
  - write `plan/decisions/NNNN-<slug>.md` from the template, with status
    Accepted and today's date;
  - update the log row's status to Accepted;
  - tick the item in `OPEN-QUESTIONS.md`, adding the answer in a few words;
  - tick the matching pre-phase item in the phase file.
- If an answer changes the plan (for example, rPGP instead of Sequoia), edit the
  affected steps and log it in `PLAN-CHANGES.md`.
- Commit: `docs(plan): record decisions NNNN–MMMM`.

## Never

- Answer for the user or choose a default silently when the item says **User**.
- Enter secrets, register accounts, or spend money for the user. Explain the
  steps instead, for example "create the Google OAuth client, then put the ID
  in `.env.local` as `MRV_GOOGLE_CLIENT_ID`".
