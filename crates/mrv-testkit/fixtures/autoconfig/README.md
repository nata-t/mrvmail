# Autoconfig fixtures

Config files (`config-v1.1.xml` format) for the autoconfig tests in
`crates/mrv-accounts/src/autoconfig/`. They come from Thunderbird
(`mail/components/accountcreation/test/xpcshell/`), MPL-2.0, Mozilla
Foundation and contributors.

- `basic.imap.test.xml`, `example.com.xml`, `imap.test.test.xml`,
  `pop.test.test.xml`: copied unchanged from `data/`.
- `imap.example.com.xml`, `starttls.test.test.xml`: `example.com.xml` and
  `pop.test.test.xml` with the POP3 incoming server changed to IMAP
  (`imap.example.com:993`, `imap.test.test:143`), because only IMAP is read
  until Phase 20 adds POP3. Everything else is unchanged.
- The other files are the XML strings inlined in `test_autoconfigXML.js`,
  one file per test, named after it (`test_<name>` → `<name>.xml`).
  `readFromXML_config1.xml` joins the JavaScript string pieces and keeps the
  inline `//` remarks as XML comments.
