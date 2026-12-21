# Decisions

| # | Decision | Status |
|---|---|---|
| [0020](../../../plan/decisions/0020-credential-storage.md) | Passwords live only in the system keychain (Secret Service); no plaintext fallback | Accepted |
| [0021](../../../plan/decisions/0021-network-stack.md) | `reqwest` on rustls (aws-lc-rs, platform verifier), `hickory-resolver` for DNS, `psl` for registrable domains | Accepted |
| [0022](../../../plan/decisions/0022-autoconfig-privacy.md) | Ask Thunderbird's ISPDB and the provider's autoconfig host, each switchable | Accepted |
| [0025](../../../plan/decisions/0025-self-signed-certificates.md) | Trust a self-signed or expired certificate only by pinning its SHA-256 per server; a host mismatch is never overridable | Accepted |
