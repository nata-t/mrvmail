# Thunderbird browser-test messages

Copied unchanged from Thunderbird's `mail/test/browser/attachment/data/` and
`mail/test/browser/message-reader/data/`
(source paths under `../thunderbird-desktop/mail/test/browser/`).
They are covered by the Mozilla Public License 2.0
(<https://mozilla.org/MPL/2.0/>), are test data only and are never shipped.

`crates/mrv-mime/tests/attachments.rs` reads them to port
`browser_attachmentInAltPart.js` and `browser_unreferencedRelatedPart.js`;
`tests/charset.rs` ports `browser_detectCharset.js` and
`browser_untypedTextCteCharset.js`.
