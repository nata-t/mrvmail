# 0016: MIME and charset libraries

- Status: Accepted
- Date: 2026-12-14
- Phase: 4.3

## Context
Import reads millions of header blocks written by every mail program since
the 1990s. They mix RFC 2047 encoded words, raw 8-bit bytes in the message's
charset (or none declared), decomposed Unicode and odd folding. The database
must store the same text Thunderbird would show, so its ingestion tests
(`TB/mailnews/db/panorama/test/xpcshell/test_messageIngestion.js`) are our
spec. Thunderbird decodes with `nsIMimeConverter::DecodeMimeHeaderToUTF8`
(falling back to the Content-Type charset for raw bytes), detects unknown
charsets with `MIME_detect_charset`, which uses `chardetng`, and stores NFC.

Phase 5 needs a full MIME parser for bodies and attachments.

## Options
1. **`mail-parser` for everything.** Pros: one crate, fast, maintained,
   handles RFC 2047 and dates. Cons: its header decoding picks its own
   fallback for raw 8-bit bytes, and we can't apply Thunderbird's order
   (UTF-8, then the declared charset, then detection) or NFC in between.
2. **Our own header splitter and RFC 2047 decoder, `encoding_rs` for
   charsets, `chardetng` for detection, `unicode-normalization` for NFC, and
   `mail-parser` for dates now and the body tree in Phase 5.** Pros: the
   fallback order is ours and testable against Thunderbird's cases;
   `encoding_rs` and `chardetng` are the same libraries Firefox and
   Thunderbird use, so charset names and guesses match. Cons: about 200
   lines of header code to own.
3. **`mailparse`.** Pros: simple API. Cons: slower, less maintained, the same
   fallback problem as option 1.

## Decision
Option 2.
- `mrv-mime/src/headers/raw.rs` splits and unfolds fields;
  `headers/parse.rs` applies `ParseRawMailHeaders`' field rules.
- `headers/decode.rs` decodes encoded words with `encoding_rs`; raw 8-bit
  text is UTF-8 when valid, else the Content-Type charset, else the
  `chardetng` guess; every string is NFC-normalized.
- Dates use `mail_parser::DateTime::parse_rfc822`.
- Phase 5 uses `mail-parser` for the MIME tree and part decoding.

## Consequences
- Header decoding is tested against Thunderbird's ingestion cases, not a
  library's defaults.
- Two charset tables exist in the build (`encoding_rs` and mail-parser's
  own); revisit if binary size matters (Phase 32).
- Message ID parsing follows `nsMsgHdr::GetNextReference`, which threading
  relies on, rather than `ParseIdentificationFields`.
