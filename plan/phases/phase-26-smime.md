# Phase 26: S/MIME

> Part H: Security and privacy · Previous: [Phase 25](phase-25-openpgp.md) · Next: [Phase 27](phase-27-security-hardening.md)

## Goal and visible result

**Goal:** Read and send S/MIME mail. Add an X.509 certificate store with
personal certificates (imported from PKCS#12), other people's certificates
collected from signed mail, and trusted authorities. Decrypt and verify
enveloped and signed messages, and sign and encrypt outgoing mail, all through
the same hooks and indicator that Phase 25 built for OpenPGP.

**Visible result:**

1. Key manager → **Certificates** → **Import** `Bob.p12` from the test
   fixtures (the fixture messages are addressed to Bob). Bob's certificate
   appears under "Your certificates", with its chain shown as valid against the
   test CA `TestCA.pem` (which you also import and trust).
2. Open the fixture `alice.env.sig.SHA256.opaque.eml`. The reader shows the
   body, a lock and a seal, and the popover says "S/MIME · Signed by
   Alice@example.com · Certificate issued by NSS Test CA (RSA)".
3. Open `alice.dsig.SHA256.multipart.bad.eml` → a red seal: "Signature is not
   valid". Open `alice.future.dsig.SHA256.multipart.eml` → an amber seal: "The
   signing time doesn't match the message date".
4. Set Bob's certificate as the identity's signing and encryption
   certificate, compose to Dave (whose certificate was collected when
   `alice.plain.dsig.SHA256.multipart.dave.dsig.SHA256.multipart.eml` was
   read), turn on Encrypt and Sign, and send. The Sent copy opens as
   "S/MIME · Encrypted · Signed by you".

## Pre-phase checklist

- [ ] Phase 25 is marked done in `plan/README.md`.
- [ ] Decisions 0063 (S/MIME library) and 0064 (S/MIME trust store) are written as Proposed in 26.1.1 and accepted by the user.
- [ ] `libssl-dev` (OpenSSL 3) is installed; Phase 25 already links it through Sequoia's `crypto-openssl` backend.
- [ ] **User decision:** whether to bundle Mozilla's email-trusted root CAs (MPL-2.0 data from CCADB) or rely only on certificates the user trusts. Recorded in 0064.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 26` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/extensions/smime/nsCMS.cpp` | `CommonVerifySignature` (signer cert, `certUsageEmailSigner`, digest mismatch), `myNSS_CMSSignedData_ImportCerts` (collect certs from signed messages), `FindOwnRecipientCert` (match recipient by issuer and serial), `CreateEncrypted`, `CreateSigned` (adds the encryption cert preference), `IsAllowedHash` | **Copy** the checks and the cert collection; **Skip** NSS: OpenSSL CMS replaces it (decision 0063) |
| `TB/mailnews/extensions/smime/nsICMSMessageErrors.idl` | The error list: `VERIFY_NOT_SIGNED`, `VERIFY_BAD_SIGNATURE`, `VERIFY_DIGEST_MISMATCH`, `VERIFY_UNTRUSTED`, `VERIFY_HEADER_MISMATCH`, `VERIFY_CERT_WITHOUT_ADDRESS`, `VERIFY_TIME_MISMATCH`, … | **Copy** as `SmimeVerifyError` |
| `TB/mailnews/extensions/smime/nsMsgComposeSecure.cpp` | `GetSigningHashFunction` (hash strength from key size, NIST SP 800-57), `MimeInitMultipartSigned`, `MimeInitEncryption`, `MimeFinishMultipartSigned`, `MimeCryptoHackCerts` (own certs must verify; collect recipient certs by email; encrypt to self) | **Copy** the rules; never choose SHA-1 |
| `TB/mailnews/mime/src/mimecms.cpp` | `MimeCMS_init`, `MimeCMS_eof`, `nsSMimeVerificationListener::Notify`: From/Sender vs cert email (`MimeCMSHeadersAndCertsMatch`), signing time within one hour of Date, `mail.smime.accept_insecure_sha1_message_signatures` | **Copy** exactly |
| `TB/mailnews/mime/src/mimemcms.cpp` | `MimeMultCMS_data_hash`, `MimeMultCMS_sig_eof`: detached `multipart/signed` handling | **Copy** the flow |
| `TB/mailnews/extensions/smime/SMimeCertEmail.cpp` | Which emails a cert covers | **Copy** (SAN rfc822Name plus subject emailAddress) |
| `TB/mailnews/extensions/smime/msgReadSMIMEOverlay.js` | What the reader shows for each status | **Copy** the messages |
| `TB/mailnews/extensions/smime/msgCompSecurityInfo.js` | Per-recipient certificate status in the composer | **Copy** as the missing-certificates list |
| `TB/mailnews/extensions/smime/certpicker.js` | Choosing a personal cert | **Simplify** into a select on the identity page |
| `TB/mail/extensions/am-e2e/am-e2e.js` | `initSMIMESettings`, `smimeSelectCert`, `smimeVerifyCert`, `checkOtherCert` (offer the same cert for both signing and encryption), `smimeClearCert` | **Copy** the settings flow |
| `TB/mailnews/extensions/smime/nsCertGen.cpp` | CSR generation | **Skip**: out of scope for now |

**Thunderbird tests to port:**

- `TB/mailnews/mime/test/unit/test_smime_decrypt.js` → `crates/mrv-crypto/tests/test_smime_decrypt.rs`, table-driven over the fixtures in `TB/mailnews/test/data/smime/` (copied to `crates/mrv-testkit/fixtures/smime/` with a README naming the source and the expiry in `expiration.txt`)
- `TB/mailnews/mime/test/unit/test_smime_decrypt_allow_sha1.js` → the SHA-1 opt-in cases
- `TB/mailnews/mime/test/unit/test_smime_perm_decrypt.js` → skip (permanent decryption is not offered)
- `TB/mail/test/browser/smime/browser_nestedSMimeSigs.js` → nested signature cases in `tests/test_smime_nested.rs`

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `key-manager` (from Phase 25) | 26.4.1, 26.4.2 | Adds a Certificates section: yours, people, authorities |
| `security-indicator` (from Phase 25) | 26.2.6, 26.3.5 | S/MIME label and cert details in the popover |
| `settings-row` | 26.4.3 | Signing and encryption certificate selects |
| `settings-modal` | 26.4.3 | Account page layout |
| `message-header` | 26.2.6 | Where the indicator sits |
| `dialog` | 26.4.1 | PKCS#12 password prompt, trust confirmation |
| `composer-toolbar` | 26.3.5 | Technology shown next to the lock |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 26` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U5** document layout (Page 1, Page 2, Wikis); **U6** right side panel (Page 2); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/2601_smime_certs.sql`:

```sql
CREATE TABLE smime_certs (
  sha256 TEXT PRIMARY KEY,                      -- hex SHA-256 of the DER
  der BLOB NOT NULL,
  subject TEXT NOT NULL, issuer TEXT NOT NULL, serial TEXT NOT NULL,
  not_before INTEGER NOT NULL, not_after INTEGER NOT NULL,
  is_ca INTEGER NOT NULL DEFAULT 0,
  key_usage INTEGER NOT NULL DEFAULT 0,         -- bitset: sign=1, encrypt=2, cert_sign=4
  trust TEXT NOT NULL DEFAULT 'inherit',        -- 'inherit' | 'trusted' | 'distrusted' (CAs and leaf overrides)
  origin TEXT NOT NULL,                         -- 'personal' | 'collected' | 'imported' | 'bundled_root'
  encrypted_private_key BLOB,                   -- PKCS#8 EncryptedPrivateKeyInfo; NULL unless personal
  first_seen INTEGER NOT NULL, updated_at INTEGER NOT NULL,
  UNIQUE(issuer, serial));
CREATE TABLE smime_cert_emails (sha256 TEXT NOT NULL REFERENCES smime_certs(sha256) ON DELETE CASCADE,
  email TEXT NOT NULL, PRIMARY KEY(sha256, email));
CREATE INDEX smime_cert_emails_email ON smime_cert_emails(email);
```

Message status reuses `message_security` from Phase 25 (`technology = 'smime'`,
`signer_id` = cert SHA-256). Identity settings are `settings` scope
`identity:<id>` keys `e2e.smime_signing_cert` and `e2e.smime_encryption_cert`.
The new tables extend the "`certificates` metadata" line in
[06-data-model.md](../foundations/06-data-model.md); report them.

## Sub-phases and steps

### 26.1 Certificate store

**Outcome:** Certificates and personal keys can be imported, listed, trusted
and verified for email use.

- [ ] **26.1.1 Write decisions 0063 and 0064.**
  - `plan/decisions/0063-smime-library.md`: compare RustCrypto `cms` + `x509-cert` (pure Rust, can build structures, but has no EnvelopedData decryption helpers and no path validation for the emailProtection purpose) with the `openssl` crate (`openssl::cms::CmsContentInfo` sign/verify/encrypt/decrypt, `X509Store` with S/MIME purposes, PKCS#12). Recommend `openssl`, already linked by 0060. Use `x509-cert` only for read-only field parsing if it gives clearer types.
  - `0064-smime-trust-store.md`: trust anchors are (a) a bundled PEM of Mozilla roots that carry the email trust bit, regenerated per release by `tools/scripts/update-smime-roots.sh` from the CCADB report, and (b) CAs the user marks trusted. The system TLS bundle is not used: its trust bits are for servers. Revocation (OCSP/CRL) is not checked yet; the popover says so.

  **Check:** both files exist; the user has accepted them.
- [ ] **26.1.2 Add migration 2601** and `crates/mrv-crypto/src/smime/store/cert_repo.rs`: `insert_cert`, `get_cert(sha256)`, `certs_for_email(email)`, `personal_certs()`, `trusted_anchors()`, `set_trust(sha256, Trust)`, `delete_cert`. **Check:** `cargo nextest run -p mrv-crypto smime::store`.
- [ ] **26.1.3 Parse certificates.** `src/smime/cert/cert_info.rs`: `fn cert_info(der: &[u8]) -> Result<SmimeCertInfo, CryptoError>` with subject, issuer, serial, validity, `is_ca` (basicConstraints), key usage, `has_email_protection_eku`, and emails from SAN `rfc822Name` plus the subject `emailAddress` attribute, lowercased (`SMimeCertEmail.cpp`). **Check:** tests on every `.pem` and `.p12` in `fixtures/smime/`.
- [ ] **26.1.4 Import PKCS#12.** `src/smime/cert/pkcs12_import.rs`: `fn import_pkcs12(bytes, password: &Password) -> Result<ImportReport, CryptoError>` with `Pkcs12::from_der(..).parse2`. Store the leaf as `personal` and chain certs as `imported`. Re-encrypt the private key as PKCS#8 (AES-256-CBC, PBKDF2) with a random passphrase kept in the OS keyring entry `mrvmail/smime/<sha256>` (same pattern as decision 0061). A wrong password returns `CryptoError::BadPassphrase`. **Check:** tests import `Bob.p12`, `Alice.p12`, `Fran-ec.p12`, and reject a wrong password; the DB row has no unencrypted key bytes.
- [ ] **26.1.5 Build the trust store and the bundled roots.** `tools/scripts/update-smime-roots.sh` downloads the CCADB CSV, keeps roots with the email trust bit, and writes `crates/mrv-crypto/data/smime-roots.pem` with a header naming the source date (runs only by hand; downloading needs the user's OK). `src/smime/trust/trust_store.rs`: `fn build_store(repo, at: SystemTime) -> Result<X509Store, CryptoError>` adds bundled roots (unless distrusted) and user-trusted CAs. **Check:** a test that a distrusted bundled root is excluded.
- [ ] **26.1.6 Verify a cert for a purpose.** `src/smime/trust/verify_cert.rs`: `fn verify_for(cert, chain: &[X509], usage: EmailSigner|EmailRecipient, at: SystemTime) -> CertVerdict { Valid, Expired, NotYetValid, Untrusted, WrongUsage, Revoked(unknown) }` with `X509StoreContext`, purpose `SMIME_SIGN` or `SMIME_ENCRYPT`, and `X509VerifyParam::set_time`. Reject SHA-1 signed certs (`nsCMS.cpp IsAllowedHash`). **Check:** tests with the fixture CA trusted and untrusted, and a time past `expiration.txt`.
- [ ] **26.1.7 Service and CLI.** Extend `crates/mrv-core/src/crypto/service.rs` with `list_certs`, `cert_details`, `import_pkcs12`, `import_cert`, `set_cert_trust`, `delete_cert`, `export_cert`. Tauri commands in `src-tauri/src/features/crypto/smime_commands.rs`. CLI `mrv certs list|import` in `crates/mrv-cli/src/commands/certs.rs` (the PKCS#12 password is read from a prompt, never a flag). **Check:** `cargo run -p mrv-cli -- certs import crates/mrv-testkit/fixtures/smime/Alice.p12 --data-dir .devdata` prompts, then `certs list` shows Alice.
- [ ] **26.1.8 Commit.** `feat(crypto): add s/mime certificate store`.

### 26.2 Reading signed and encrypted mail

**Outcome:** Enveloped, opaque-signed and detached-signed messages open with
the right status, including nested layers.

- [ ] **26.2.1 Detect S/MIME layers.** Finish the S/MIME arms of `crates/mrv-mime/src/security/layer.rs` (Phase 25.2.1): `application/pkcs7-mime` (or `x-pkcs7-mime`) with `smime-type=enveloped-data` or `signed-data`, or no `smime-type` and a `.p7m` name (RFC 8551 §3.2); `multipart/signed` with `protocol="application/pkcs7-signature"` or `x-pkcs7-signature` (§3.5.3). **Check:** `cargo nextest run -p mrv-mime security::layer smime` over `fixtures/smime/*.eml`.
- [ ] **26.2.2 Decrypt enveloped data.** `src/smime/read/decrypt.rs`: `fn decrypt_enveloped(der: &[u8], keys: &PersonalKeys) -> Result<Zeroizing<Vec<u8>>, CryptoError>`. Find the recipient info that matches a personal cert by issuer and serial (`nsCMS.cpp FindOwnRecipientCert`), unlock its key (from the OS keyring), and call `CmsContentInfo::decrypt`. RSA-OAEP and ECDH recipients from `fixtures/smime-interop` are covered. **Check:** port `test_smime_decrypt.js` env cases: `alice.env.eml` decrypts with Bob's key; the same message without Bob's key returns `KeyNotFound`.
- [ ] **26.2.3 Verify signatures.** `src/smime/read/verify.rs`: `fn verify_detached(content_raw, sig_der, ctx) -> SmimeSignature` and `fn verify_opaque(der, ctx) -> (Vec<u8>, SmimeSignature)` with `CmsContentInfo::verify` and `CMSOptions::NO_SIGNER_CERT_VERIFY`, then run `verify_for(EmailSigner)` (26.1.6) on the signer cert with certs embedded in the message as untrusted intermediates. Like `nsCMS.cpp CommonVerifySignature`, check only the first SignerInfo, require the cert to be valid both now (TB bug 324474) and at the signing time, and accept only SHA-256/384/512 digests by default. **Check:** fixtures `alice.dsig.SHA256.multipart.eml` good, `*.bad.eml` bad, `*.mismatch-econtent.eml` bad, `alice.sig.SHA256.opaque.eml` good.
- [ ] **26.2.4 Apply the message-level checks.** `src/smime/read/message_checks.rs`, copied from `mimecms.cpp nsSMimeVerificationListener::Notify`: the cert must cover the From or Sender address, else `HeaderMismatch` (or `CertWithoutAddress` if it has none); if a signing-time attribute exists it must be within one hour of the Date header, else `TimeMismatch`; a SHA-1 digest is `UnsupportedAlgo` unless `smime.accept_insecure_sha1_signatures` is on. Map each `SmimeVerifyError` to the shared `SignatureStatus`. **Check:** `alice.future.dsig.SHA256.multipart.eml` gives `TimeMismatch`; SHA-1 fixtures fail by default and pass with the setting (port `test_smime_decrypt_allow_sha1.js`).
- [ ] **26.2.5 Collect certificates.** After a good or unverified signature, store the signer cert and the `SMIMEEncryptionKeyPreference` cert as `collected` (`nsCMS.cpp myNSS_CMSSignedData_ImportCerts`), and any embedded intermediates as `imported`. Collected certs never become trust anchors. **Check:** after reading `alice.plain.dsig.SHA256.multipart.dave.dsig.SHA256.multipart.eml`, `certs_for_email("dave@example.com")` returns his cert.
- [ ] **26.2.6 Plug into the reader.** `src/smime/read/unwrapper.rs` implements `SecurityUnwrapper` for the three S/MIME kinds; register it next to the OpenPGP one in `crates/mrv-core/src/crypto/wiring.rs`. The Phase 25.2.6 unwrap loop handles nesting (port `browser_nestedSMimeSigs.js`: `alice.env.sig.SHA256.opaque.dave.sig.SHA256.opaque.eml`). The security popover gets an S/MIME section: subject, issuer, validity, SHA-256 fingerprint, chain verdict, "Revocation not checked". The FTS and AI rules of Phase 25.2.8 apply unchanged because they key on `message_security`. **Design refs:** `security-indicator`, `message-header`. **Check:** `crates/mrv-crypto/tests/test_smime_decrypt.rs` passes over the whole fixture table; `just test-web` for the popover.
- [ ] **26.2.7 Commit.** `feat(crypto): decrypt and verify s/mime mail`.

### 26.3 Sending signed and encrypted mail

**Outcome:** The composer signs and encrypts with S/MIME when the identity uses
it or when Auto picks it.

- [ ] **26.3.1 Choose the signing hash.** `src/smime/send/hash_choice.rs`: `fn signing_digest(cert) -> MessageDigest`: RSA above 3072 bits or EC P-521 → SHA-512, P-384 → SHA-384, otherwise SHA-256 (`nsMsgComposeSecure.cpp GetSigningHashFunction`, without its SHA-1 branch). **Check:** unit tests per key type.
- [ ] **26.3.2 Build multipart/signed.** `send/sign.rs`: canonicalize the inner part to CRLF and 7-bit transfer encoding, sign with `CmsContentInfo::sign` (`DETACHED | BINARY`), include the signer chain, `SMIMECapabilities` and `SMIMEEncryptionKeyPreference` naming the encryption cert (`nsCMS.cpp CreateSigned`). Emit `multipart/signed; protocol="application/pkcs7-signature"; micalg=sha-256` with an `smime.p7s` part. **Check:** sign then verify with 26.2.3; `insta` snapshot of headers.
- [ ] **26.3.3 Build enveloped data.** `send/encrypt.rs`: sign first when both are on, then encrypt with AES-256-CBC (`CmsContentInfo::encrypt`) to every To/Cc/Bcc cert and to self, as `application/pkcs7-mime; smime-type=enveloped-data; name=smime.p7m` (RFC 8551 §3.3). The inner part keeps the real Subject; the outer Subject stays (S/MIME has no protected-subject default in TB). **Check:** encrypt to Dave (public cert from `Dave.p12`), decrypt with Dave's key through 26.2.2.
- [ ] **26.3.4 Resolve recipient certificates.** `send/recipient_certs.rs`: `fn resolve_recipient_certs(recipients, at) -> RecipientCertReport { ready, missing, invalid }`, using only certs that pass `verify_for(EmailRecipient)`. The identity's own certs must verify for their usage, or sending fails with `SenderCertInvalid` (`MimeCryptoHackCerts`). Implement `SecurityWrapper` for S/MIME in `send/wrapper.rs`. **Check:** unit tests for each report bucket.
- [ ] **26.3.4a Encrypt S/MIME drafts and Sent copies.** When S/MIME encryption is on, drafts are enveloped to the identity's own encryption cert only (mirrors `autoEncryptDrafts` from Phase 25.3.5), and the Sent copy is the same encrypted MIME that went over SMTP. Reopening a draft decrypts it through 26.2.2. **Check:** `crates/mrv-crypto/tests/test_smime_send.rs` saves, reopens and re-sends an encrypted draft.
- [ ] **26.3.5 Composer: technology choice and missing certs.** In `features/composer/security/`, extend `security-toggles.logic.ts` with `chooseTechnology(identity, recipientsStatus)`: Auto picks OpenPGP when the identity has a key and every recipient has an accepted key, else S/MIME when certs cover all, else OpenPGP (TB `e2etechpref` 0). Add `missing-certs/missing-certs.tsx`, a per-recipient list like `msgCompSecurityInfo.js`. **Design refs:** `composer-toolbar`, `security-indicator`. **Check:** `just test-web` (logic table tests); manual check 4.
- [ ] **26.3.6 Commit.** `feat(crypto): sign and encrypt outgoing s/mime mail`.

### 26.4 Certificate UI

**Outcome:** Users can see, import, trust and choose certificates.

- [ ] **26.4.1 Certificates section in the key manager.** `apps/desktop/src/features/key-manager/certificates/` with `certificates-list.tsx` (tabs: Yours, People, Authorities), `use-certificates.ts`, `import-pkcs12-dialog/` (file pick, password prompt, `ImportReport`), and `trust-toggle/` for CAs (confirmation dialog explains what trusting means). **Design refs:** `key-manager`, `dialog`. **Check:** `just test-web`; manual check 1.
- [ ] **26.4.2 Certificate detail.** `certificates/cert-detail/cert-detail.tsx`: subject, issuer, emails, validity, key usage, SHA-256 and SHA-1 fingerprints, chain with a verdict per link, export (PEM/DER), delete (refuses a cert an identity uses). **Design refs:** `key-manager`. **Check:** component test with fixture data.
- [ ] **26.4.3 Identity S/MIME settings.** In `features/account-settings/e2e-page/` (Phase 25.6.2) add selects for the signing and encryption certificate, filtered to personal certs covering the identity email and valid for that usage (`am-e2e.smimeSelectCert`, `smimeVerifyCert`). Selecting one offers the same cert for the other role when it allows both (`checkOtherCert`). **Design refs:** `settings-modal`, `settings-row`. **Check:** `just test-web`.
- [ ] **26.4.4 Commit.** `feat(key-manager): add s/mime certificate management`.

## Learning site pages

Site: `learn/phase-26/`. Walkthrough topics:

1. `04-walkthrough/01-smime-in-one-page.md`: CMS, SignedData, EnvelopedData, certificates and chains, with `cert_info` as the example.
2. `04-walkthrough/02-why-openssl-cms.md`: decision 0063 and what the pure-Rust stack is missing.
3. `04-walkthrough/03-trust-anchors.md`: decision 0064, `build_store`, `verify_for`.
4. `04-walkthrough/04-importing-pkcs12.md`: `import_pkcs12` and re-protecting the key.
5. `04-walkthrough/05-decrypting-enveloped-data.md`: `decrypt_enveloped` and recipient matching.
6. `04-walkthrough/06-verifying-signatures.md`: `verify_detached`, `verify_opaque`, and the TB error list.
7. `04-walkthrough/07-message-level-checks.md`: From vs cert email, signing time, SHA-1.
8. `04-walkthrough/08-building-smime-messages.md`: `sign.rs`, `encrypt.rs`, `signing_digest`.
9. `04-walkthrough/09-auto-technology-choice.md`: `chooseTechnology` and the composer.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Cert parsing | `crates/mrv-crypto/src/smime/cert/cert_info.rs` | Emails, usage, CA flag |
| PKCS#12 import | `crates/mrv-crypto/src/smime/cert/pkcs12_import.rs` | Good and bad passwords; key encrypted at rest |
| Chain verification | `crates/mrv-crypto/src/smime/trust/verify_cert.rs` | Trusted, untrusted, expired, wrong usage |
| Decrypt and verify fixtures | `crates/mrv-crypto/tests/test_smime_decrypt.rs` | Port of TB `test_smime_decrypt.js` over every fixture |
| SHA-1 opt-in | `crates/mrv-crypto/tests/test_smime_sha1.rs` | Port of `test_smime_decrypt_allow_sha1.js` |
| Nested signatures | `crates/mrv-crypto/tests/test_smime_nested.rs` | Port of `browser_nestedSMimeSigs.js` |
| Round trip | `crates/mrv-crypto/tests/test_smime_send.rs` | Sign, encrypt, decrypt, verify |
| Technology choice | `apps/desktop/src/features/composer/security/security-toggles.logic.test.ts` | Auto rules |
| Certificate UI | `apps/desktop/src/features/key-manager/certificates/**/*.test.tsx` | Lists, import, trust |

Command: `just test` (plus `cargo nextest run -p mrv-crypto smime`)

Fixture certificates expire. Tests verify at a fixed time read from
`fixtures/smime/expiration.txt` minus 30 days, so CI doesn't break on a date.

**Manual checks**

1. Key manager → Certificates → Import `Bob.p12` → a password prompt; after it, Bob is under Yours. Import `TestCA.pem` and trust it → Bob's chain turns green.
2. Open `alice.env.sig.SHA256.opaque.eml` → body shown, lock and seal, popover with Alice's certificate details.
3. Open `alice.dsig.SHA256.multipart.bad.eml` → red seal, "Signature is not valid".
4. Read the Dave-signed fixture, then Identity settings → choose Bob for signing and encryption → compose to Dave@example.com with Encrypt and Sign on → Sent copy shows "S/MIME · Encrypted · Signed by you".
5. Distrust the test CA → reopen message 2 → the seal becomes "Signed, but the certificate isn't trusted".

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Every fixture in `fixtures/smime/` gets the same verdict as TB's `test_smime_decrypt.js` expects (table in `07-tests.md`).
- [ ] No personal private key appears unencrypted in the database or logs (test greps the data dir for the PKCS#8 header of the raw key).
- [ ] Opening a 100 KB signed and encrypted S/MIME message stays within B6 + 40 ms.
- [ ] Decisions 0063 and 0064 are Accepted.
- [ ] The learning site `learn/phase-26/` builds with `just learn-phase 26`, all 9 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists Phase 26.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md`.
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-26/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 26`.
- [ ] Demo the visible result to the user. List what was built, anything skipped (CSR generation, OCSP/CRL, LDAP certificate lookup) and why, and any open questions.
