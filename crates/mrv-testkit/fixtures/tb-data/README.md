# Thunderbird MIME fixtures

Copied unchanged from Thunderbird's `mailnews/test/data/` (files `01-plaintext.eml`
… `30-plaintext+(HTML+embedded-image)+attachment.eml`, plus
`11-plaintext-greek.eml`, which shares the numbering). Source path:
`../thunderbird-desktop/mailnews/test/data/`.

These files are covered by the Mozilla Public License 2.0
(<https://mozilla.org/MPL/2.0/>). They are test data only and are never shipped.

Series 01–10, 11–20 and 21–30 repeat the same ten shapes (plain, HTML,
`multipart/alternative`, `multipart/related` with `cid:` images, attachments)
with different charsets and transfer encodings. The body-choice and
attachment tests in `crates/mrv-mime/tests/` read them.
