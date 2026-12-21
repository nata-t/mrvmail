# Test fixtures

Small, made-up mailboxes for import tests. Addresses use the reserved
`.invalid` domain; nothing here is real mail.

- `maildir/`: `cur/` holds three messages with `:2,` info flags (`S`, `FRS`,
  `P`), `new/` one unseen message, plus a dotfile the reader must skip. `tmp/`
  is empty, as a maildir's is between deliveries.
- `threads/`: fifteen messages forming six conversations, with a manifest; see its README.
- `eml/`: two `.eml` files (one with an upper-case extension) and a text file
  the reader must skip.
- `tb-data/`: Thunderbird's 30 numbered MIME test messages (MPL-2.0), for the
  body-choice, attachment and charset tests; see its README.
- `jsmime/`: the jsmime parser test messages (MPL-2.0) for the part-number tests; see its README.
- `tb-browser/`: messages from Thunderbird's attachment browser tests (MPL-2.0); see its README.
- `autoconfig/`: autoconfig XML files from Thunderbird's account setup tests (MPL-2.0); see its README.
