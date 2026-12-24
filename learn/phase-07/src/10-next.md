# What's next

- **Phase 8, IMAP folders:** the first real sync. Its account supervisor also
  starts the five-minute token refresher for OAuth accounts and replaces the
  startup login check.
- **Phase 21, Exchange:** the Microsoft registration (Graph and EWS scopes)
  is needed by then at the latest.

Open from this phase:

- Microsoft sign-in waits for a registration in a Microsoft directory
  ("Microsoft directory" in `OPEN-QUESTIONS.md`).
- Google apps in Testing ask to sign in again every 7 days; publishing the app
  (verification and a yearly security assessment) is a Phase 32 decision.
- The provider buttons use the library's browser icon, not Google's or
  Microsoft's marks.
