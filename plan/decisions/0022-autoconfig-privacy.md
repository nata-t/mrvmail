# 0022: Autoconfig privacy

- Status: Accepted
- Date: 2026-12-21
- Phase: 6.3

## Context
Account discovery (6.3) follows Thunderbird's order: the provider's own
autoconfig host, Thunderbird's public ISPDB, then the MX domain, then guessing.
Two of those lookups leave the machine with something about the user:

- the ISPDB query (`https://live.thunderbird.net/autoconfig/v1.1/<domain>`)
  tells Mozilla's server which mail domain is being set up;
- the provider query (`autoconfig.<domain>/mail/config-v1.1.xml`) can carry
  `?emailaddress=<address>`, as Thunderbird does when
  `mailnews.auto_config.fetchFromISP.sendEmailAddress` is true (its default),
  so the provider can return a per-user config.

See `TB/mail/components/accountcreation/modules/FetchConfig.sys.mjs`.

## Options
1. **Both on, each switchable in settings**: matches Thunderbird, highest
   discovery success. The domain goes to Mozilla, the address to the user's own
   provider (which already knows it).
2. ISPDB on, never send the address: slightly fewer per-user configs found.
3. Both off by default: no lookups leave the machine beyond DNS, but most
   providers fall through to port guessing or manual setup.

## Decision
- Query Thunderbird's ISPDB: **on** by default (`autoconfig.use_ispdb`, with
  `autoconfig.ispdb_url`).
- Send the email address to the provider's autoconfig host: **on** by default
  (`autoconfig.send_email_address`).
- Both are switchable in settings.
- Chosen by the user on 2026-12-21.

## Consequences
- 6.3.6 implements both sources with these defaults; the settings keys are
  typed in Phase 28.
- The privacy page of the learning site and the Add Account screen say which
  hosts are asked.
- Revisit if the ISPDB URL or its terms change.
