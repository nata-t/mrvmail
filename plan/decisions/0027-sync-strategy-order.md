# 0027: Sync strategy order; CONDSTORE and QRESYNC on by default

- Status: Accepted
- Date: 2026-12-24
- Phase: 9.1

## Context

A folder can be kept current three ways. With QRESYNC (RFC 7162 §3.2) one
`SELECT … (QRESYNC (uidvalidity modseq known-uids))` returns every expunge
(`VANISHED (EARLIER)`) and every flag change since the stored MODSEQ. With
CONDSTORE alone (§3.1) `UID FETCH 1:* (FLAGS) (CHANGEDSINCE m)` returns the
flag changes, but expunges must be found by comparing counts and, when they
don't add up, a `UID SEARCH ALL`. Without either, every known UID's flags
are re-read in chunks and expunges come from the same UID search.

Thunderbird (`nsImapProtocol::ProcessMailboxUpdate`) implements the second
and third paths and has no QRESYNC. Its `mail.server.default.use_condstore`
defaults to **false**, with the comment "in case client or server has bugs
in condstore implementation" (`TB/mailnews/mailnews.js:585`). That default
dates from 2010; Dovecot, Cyrus, Stalwart, Gmail, Fastmail, iCloud and
Exchange Online all advertise CONDSTORE today, and most of them QRESYNC.

## Options

1. **Thunderbird's default, CONDSTORE off.** Safe against a buggy server;
   every check-for-new-mail re-reads every flag, which is the B9 budget
   (200 ms per unchanged folder) lost for anything above a few thousand
   messages.
2. **CONDSTORE and QRESYNC on by default, per-folder fallback.** QRESYNC
   when the server has it and we have a MODSEQ to resume from, then
   CONDSTORE, then plain. A server that rejects `CHANGEDSINCE` or answers
   `[NOMODSEQ]` marks that folder `imap.condstore_broken` and uses the plain
   path from then on. `imap.use_condstore` stays as the account-wide switch.
3. **QRESYNC only, otherwise plain.** Simpler, but CONDSTORE-only servers
   (GreenMail, older Exchange, some Zimbra) would pay the full flag scan.

## Decision

Option 2. The order is fixed in `choose_strategy`
(`crates/mrv-sync/src/folder_sync/strategy.rs`): no stored state → Initial;
account switch off or folder broken → Plain; QRESYNC with a stored MODSEQ →
Qresync; CONDSTORE → Condstore; else Plain.

## Consequences

- An unchanged folder costs one `SELECT` on QRESYNC servers, which is what
  B9 measures.
- The convergence property test (9.10.1) must run on all four server
  profiles, because every path has to agree with the server.
- A folder that once answered `[NOMODSEQ]` stays plain until the property is
  cleared; the account settings page may expose that in a later phase.
- Thunderbird's `use_condstore` caution is kept as an account setting rather
  than a default, so a user with a broken server can still turn it off.
