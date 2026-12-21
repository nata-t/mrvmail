# Discovery in parallel

When the user types an address, three places may know its settings:

1. **the provider itself**, at `autoconfig.<domain>` or
   `<domain>/.well-known/autoconfig/`;
2. **Thunderbird's ISPDB**, a public list of big providers;
3. **the MX host's provider**: a company on Google Workspace publishes
   nothing, but its mail goes to Google, which the ISPDB knows.

Asking them one after another would add their waits up; a provider without
an autoconfig host can take the whole 5-second timeout to fail. So all three
start at once, and an order of trust decides between the answers.

## The first-success helper

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/autoconfig/first_successful.rs:first_successful}}
```

The rule is "the best answer, as soon as it is certain", not "the fastest
answer". If the ISPDB answers in 50 ms but the provider is still loading, the
helper waits: the provider knows its own servers better. Once the provider
fails, the ISPDB's answer is used at once. When the winner is known, the
futures still running are dropped, and dropping a Rust future cancels it:
its sockets close, nothing keeps running in the background.

The same helper runs inside each source. `from_isp` races its four URLs
(https first, then http) and `for_mx` races the provider and the ISPDB for
the MX host's domains.

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/autoconfig/sources.rs:from_isp}}
```

## Discover

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/autoconfig/discover.rs:discover}}
```

Failures aren't errors here: "nothing found" is a normal answer, and the app
moves on to guessing (6.4) or the manual form. Only an address that isn't an
address is an error. What gets sent where is decided by the options
(decision 0022):

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/autoconfig/options.rs:autoconfig_options}}
```

`CancelToken` is the plain shared flag the rest of the core already uses
for imports and jobs. A flag can't wake anyone up, so discovery checks it
every 20 ms while the lookups run; when it is set, `discover` returns `None`
and the lookups are dropped.

## From the terminal

```bash
mrv account discover someone@posteo.de
mrv account discover someone@posteo.de --json
mrv account discover someone@example.com --ispdb-url http://localhost:8080/{{domain}}
```

```rust,ignore
{{#include ../../../../crates/mrv-cli/src/commands/account/discover.rs:report}}
```

The output shows the settings as the config publishes them, placeholders
included (`user %EMAILADDRESS%`); the Add Account screen fills them in.
Ctrl-C sets the cancel token.

## Tests

The tests run every lookup against `MockSite` and `FakeMxResolver`, so they
are fast and never leave the machine. `test_find_config_found` also checks
that a discovery against the mock returns in under 500 ms.
