# Import test fixtures

- `mbox_cases.json` is generated from Thunderbird's
  `mailnews/base/test/gtest/MboxTestData.cpp` (MPL-2.0): each case is an mbox
  and the messages it holds, grouped as `mboxValidCases`, `mboxOddCases` and
  `mboxAmbiguities`. Regenerate it rather than editing it by hand.
- Nothing here is real mail. Real mailboxes stay in the git-ignored
  `.devdata/`.
