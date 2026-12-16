# jsmime test messages

Copied unchanged from Thunderbird's `mailnews/mime/jsmime/test/unit/data/`
(source path `../thunderbird-desktop/mailnews/mime/jsmime/test/unit/data/`).
They are covered by the Mozilla Public License 2.0
(<https://mozilla.org/MPL/2.0/>), are test data only and are never shipped.

`crates/mrv-mime/tests/mime_tree.rs` reads them to port the part-number
expectations of `test_mime_tree.js`. `mime-torture` is the large nested
message whose parts reach numbers like `12$.3$.4$`.
