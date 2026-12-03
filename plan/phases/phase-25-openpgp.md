# Phase 25: OpenPGP and Autocrypt

> Part H: Security and privacy · Previous: [Phase 24](phase-24-calendar.md) · Next: [Phase 26](phase-26-smime.md)

## Goal and visible result

**Goal:** Read and send OpenPGP mail. Add a new crate, `mrv-crypto`, built on
Sequoia. It holds a keyring whose secret keys are protected by the OS keyring
or a user passphrase, decrypts and verifies PGP/MIME and inline messages,
encrypts and signs outgoing mail, collects keys from Autocrypt headers, WKD and
attachments, and stores per-identity security settings. Decrypted content stays
out of the database and out of AI.

**Visible result:**

1. Open Settings → Accounts → your identity → **End-to-end encryption**. Click
   **Generate key**. A new Ed25519/Cv25519 key appears and is set as the
   identity's key.
2. Open the **Key manager** tab (command palette: "Key manager"). Import
   `bob@openpgp.example` from a file, mark it **Verified**, and see its
   fingerprint, user IDs and expiry.
3. Compose to Bob, switch on **Encrypt** and **Sign**. The composer shows a green
   lock. Send it. The copy in Sent opens with "Encrypted · Signed by you".
4. Open the fixture message `bob-enc-html-nbsp.eml`. The reader shows the
   decrypted body with a security indicator. Clicking it shows the signer, key
   and acceptance.
5. Receive a plain message with an `Autocrypt:` header. The sender's key appears
   under **Collected keys**, ready to accept from the key assistant.

## Pre-phase checklist

- [ ] Phase 24 is marked done in `plan/README.md`.
- [ ] Decisions 0060 (OpenPGP library), 0061 (secret-key protection) and 0062 (decrypted content handling) are written as **Proposed** in step 25.1.1, and the user has accepted them.
- [ ] Phase 6.2 credential storage (`keyring` crate wrapper in `mrv-accounts`) works on the dev machine (Secret Service is running).
- [ ] Phase 13.1 MIME builder and Phase 5.1 part tree exist; Phase 15.1 text extraction and 15.8 chunking exist.
- [ ] New design surfaces `security-indicator`, `key-manager` and `key-assistant` are in [12-design-surfaces.md](../foundations/12-design-surfaces.md) (requested when this phase was written). If the user has no Notion reference for them, follow `message-header`, `contacts-list` and `dialog`, and add `missing-reference` entries to the catalogue.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 25` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mail/extensions/openpgp/content/modules/RNP.sys.mjs` | `decryptArray`, `verifyDetached`, `encryptAndOrSign`, `genKey`, `getSuitableSubkey`, `findKeyByEmail`, `getAutocryptKeyB64`, `isBadKey`, `backupSecretKeys` | **Copy** the behavior (which subkey signs/encrypts, which keys count as bad, self-signature checks). **Skip** RNP itself: Sequoia replaces it (decision 0060) |
| `TB/mail/extensions/openpgp/content/modules/RNPLib.sys.mjs` | `protectUnprotectedKeys`, `getProtectedKeysCount`, keyring files `pubring.gpg`/`secring.gpg` | **Simplify**: certs live in SQLite, not ring files |
| `TB/mail/extensions/openpgp/content/modules/masterpass.sys.mjs` | `retrieveOpenPGPPassword`: one auto passphrase protects all secret keys, itself protected by the primary password | **Copy** the idea; the auto passphrase goes in the OS keyring instead |
| `TB/mail/extensions/openpgp/content/modules/sqliteDb.sys.mjs` | Tables `acceptance_decision` and `acceptance_email`; decisions `undecided`, `rejected`, `unverified`, `verified` | **Copy** the acceptance model into `openpgp_acceptance` |
| `TB/mail/extensions/openpgp/content/modules/mimeDecrypt.sys.mjs` | `MimeDecryptHandler.onStopRequest`, `handleResult`, `extractEncryptedHeaders`, `extractAutocryptGossip`, `updateHeadersInMsgDb` | **Copy** the flow. **Change** `updateHeadersInMsgDb`: the inner subject is written to the DB only with the index opt-in (decision 0062) |
| `TB/mail/extensions/openpgp/content/modules/mimeVerify.sys.mjs` | `parseContentType`, `getBodyPart`, `isAllowedSigPart`: only a top-level multipart/signed gets a status | **Copy** the "only the outermost layer counts" rule |
| `TB/mail/extensions/openpgp/content/modules/mimeEncrypt.sys.mjs` | `MIME_SIGNED`, `MIME_ENCRYPTED`, `MIME_OUTER_ENC_INNER_SIG`; `writeSecureHeaders`, `encryptedHeaders`, `finishCryptoEncapsulation`; Autocrypt-Gossip headers | **Copy**: one combined sign+encrypt layer by default (`mail.openpgp.separate_mime_layers` = false), protected subject |
| `TB/mail/extensions/openpgp/content/modules/mime.sys.mjs` | `extractProtectedHeaders`, `getProtocol`, `getBoundary` | **Copy** the protected-headers parsing |
| `TB/mail/extensions/openpgp/content/modules/armor.sys.mjs` | `locateArmoredBlock`, `locateArmoredBlocks` for inline PGP | **Copy** the block detection rules |
| `TB/mail/extensions/openpgp/content/modules/CollectedKeysDB.sys.mjs` | `storeKey`, `mergeExisting`, `findKeysForEmail`; sources (`attachment`, `autocrypt`, `wkd`, `keyserver`) | **Copy** as `openpgp_collected_keys` |
| `TB/mail/extensions/openpgp/content/modules/wkdLookup.sys.mjs` | `getDownloadUrlFromEmail` (SHA-1 + z-base-32, advanced and direct URLs), `downloadKey` (padding header, reject `text/html`), `EXCLUDE_DOMAINS`, `getProviderUrlFromEmail` | **Copy** all of it |
| `TB/mail/extensions/openpgp/content/ui/enigmailMessengerOverlay.js` | `commonProcessAttachedKey`; Autocrypt header only used when `addr` matches From; gossip keys collected after decrypt | **Copy** the matching rules |
| `TB/mail/components/compose/content/MsgComposeCommands.js` | `sendAutocryptHeaders` + `getAutocryptKey`, keydata folded at 72 columns | **Copy** |
| `TB/mail/extensions/openpgp/content/ui/keyAssistant.js` | `buildMainView`, `buildResolveView`, `acceptSelectedKey`, `initOnlineDiscovery` | **Copy** the flow; rebuild the UI |
| `TB/mail/extensions/openpgp/content/ui/enigmailKeyManager.js` | `enigmailDeleteKey`, `enigmailRevokeKey`, `enigmailExportKeys`, `enigmailImportFromClipbrd`, `determineHiddenKeys` | **Copy** the action list; **Skip** keyserver upload/search |
| `TB/mail/extensions/openpgp/content/ui/keyWizard.js` | Key generation defaults, expiry bounds (1 day to 100 years) | **Copy** |
| `TB/mail/extensions/am-e2e/am-e2e.js` | `initOpenPgpSettings`, `saveE2EEncryptionSettings`, `useOpenPGPKey`, `e2etechpref` | **Copy** the settings list |
| `TB/mail/extensions/am-e2e/prefs/e2e-prefs.js` | Defaults: `sendAutocryptHeaders` true, `attachPgpKey` false, `autoEncryptDrafts` true, `protectSubject` true, `encryptionpolicy` 0, `sign_mail` false, `mail.e2ee.auto_enable` false | **Copy** the defaults |
| `TB/mail/extensions/openpgp/content/modules/GPGME.sys.mjs` | External GnuPG for secret keys | **Skip**: smartcards and external GnuPG are out of scope for now |
| `TB/mail/base/content/msgSecurityPane.js` | `showMessageReadSecurityInfo`, `viewSignatureKey` | **Copy** the popover content |

**Thunderbird tests to port:**

- `TB/mail/extensions/openpgp/test/unit/rnp/test_encryptAndOrSign.js` → `crates/mrv-crypto/tests/test_encrypt_and_or_sign.rs`
- `TB/mail/extensions/openpgp/test/unit/rnp/test_integrityProtection.js` → `tests/test_integrity_protection.rs` (tampered ciphertext fails closed)
- `TB/mail/extensions/openpgp/test/unit/rnp/test_wkdLookup.js` → `src/openpgp/wkd/url.rs` tests
- `TB/mail/extensions/openpgp/test/unit/rnp/test_badKeys.js`, `test_revocation.js`, `test_secretKeys.js` → `tests/test_keyring_*.rs`
- `TB/mail/test/browser/openpgp/browser_viewMessage.js`, `browser_viewPartialMessage.js`, `browser_collectKeys.js` → reader scenarios in `crates/mrv-crypto/tests/test_read_fixtures.rs`, using the `.eml` files from `TB/mail/test/browser/openpgp/data/eml/` and keys from `TB/mail/test/browser/openpgp/data/keys/`

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `security-indicator` (new) | 25.2.7, 25.3.6 | Lock and seal badges in the header and composer: encrypted, signed (good, unverified, bad), partial. Popover with details. Light and dark |
| `key-manager` (new) | 25.4.1–25.4.4 | Keys list, detail sheet, collected keys, empty state |
| `key-assistant` (new) | 25.5.6 | Recipient key resolution in the composer |
| `message-header` | 25.2.7 | Where the indicator sits |
| `composer-toolbar` | 25.3.6 | Encrypt and Sign toggles |
| `settings-row` | 25.4.2, 25.6.2 | Key detail rows; identity encryption settings |
| `settings-modal` | 25.6.2 | Account page layout |
| `composer-recipients` | 25.5.6 | Recipient list in the key assistant |
| `dialog` | 25.4.3 | Passphrase prompt, generate, export backup |
| `empty-state` | 25.4.1 | No keys yet |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 25` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis); **U6** right side panel (Page 2); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/2501_openpgp_keys.sql`:

```sql
CREATE TABLE openpgp_certs (
  fingerprint TEXT PRIMARY KEY,                 -- uppercase hex, v4 = 40 chars, v6 = 64
  key_id TEXT NOT NULL,                         -- last 16 hex chars
  cert BLOB NOT NULL,                           -- binary public cert (TPK)
  secret_tsk BLOB,                              -- binary TSK, secrets S2K-encrypted; NULL = public only
  protection TEXT,                              -- 'auto' | 'passphrase' | NULL
  created_at INTEGER NOT NULL, expires_at INTEGER, revoked INTEGER NOT NULL DEFAULT 0,
  origin TEXT NOT NULL,                         -- 'generated' | 'imported' | 'accepted_collected'
  updated_at INTEGER NOT NULL);
CREATE TABLE openpgp_cert_emails (fingerprint TEXT NOT NULL REFERENCES openpgp_certs(fingerprint) ON DELETE CASCADE,
  email TEXT NOT NULL, user_id TEXT NOT NULL, PRIMARY KEY(fingerprint, email));
CREATE INDEX openpgp_cert_emails_email ON openpgp_cert_emails(email);
CREATE TABLE openpgp_acceptance (               -- TB sqliteDb.sys.mjs acceptance_decision + acceptance_email
  fingerprint TEXT NOT NULL, email TEXT NOT NULL,
  decision TEXT NOT NULL,                       -- 'undecided' | 'rejected' | 'unverified' | 'verified'
  decided_at INTEGER NOT NULL, PRIMARY KEY(fingerprint, email));
CREATE TABLE openpgp_collected_keys (           -- TB CollectedKeysDB seen_keys
  fingerprint TEXT PRIMARY KEY, cert BLOB NOT NULL, emails TEXT NOT NULL,   -- JSON array, lowercase
  created_at INTEGER NOT NULL, expires_at INTEGER, first_seen INTEGER NOT NULL, last_seen INTEGER NOT NULL);
CREATE TABLE openpgp_collected_sources (fingerprint TEXT NOT NULL REFERENCES openpgp_collected_keys(fingerprint) ON DELETE CASCADE,
  kind TEXT NOT NULL,                           -- 'autocrypt' | 'gossip' | 'attachment' | 'wkd' | 'file'
  source_ref TEXT NOT NULL, seen_at INTEGER NOT NULL, PRIMARY KEY(fingerprint, kind, source_ref));
```

`crates/mrv-store/migrations/2502_autocrypt_peers.sql`:

```sql
CREATE TABLE autocrypt_peers (addr TEXT PRIMARY KEY,         -- Autocrypt Level 1 peer state
  fingerprint TEXT, prefer_encrypt TEXT NOT NULL DEFAULT 'nopreference',  -- 'mutual' | 'nopreference'
  last_seen INTEGER NOT NULL, autocrypt_timestamp INTEGER,
  gossip_fingerprint TEXT, gossip_timestamp INTEGER);
```

`crates/mrv-store/migrations/2503_message_security.sql` (Phase 26 reuses it):

```sql
CREATE TABLE message_security (message_id INTEGER PRIMARY KEY REFERENCES messages(id) ON DELETE CASCADE,
  technology TEXT NOT NULL,                     -- 'openpgp' | 'smime'
  is_encrypted INTEGER NOT NULL DEFAULT 0,
  signature TEXT NOT NULL DEFAULT 'none',       -- 'none'|'good'|'unverified'|'bad'|'mismatch'|'expired'|'revoked'
  signer_id TEXT,                               -- OpenPGP fingerprint or S/MIME cert sha256
  signer_email TEXT, details TEXT,              -- JSON SecurityDetails, never plaintext content
  checked_at INTEGER NOT NULL);
CREATE INDEX message_security_encrypted ON message_security(is_encrypted) WHERE is_encrypted = 1;
```

These tables are new to [06-data-model.md](../foundations/06-data-model.md) (it lists "`keys` and `certificates` metadata"); report them for the foundations file. Identity settings use the existing `settings` table (scope `identity:<id>`).

## Sub-phases and steps

### 25.1 Sequoia setup and the keyring

**Outcome:** `mrv-crypto` exists. Keys can be generated, imported, exported,
listed and deleted, with secrets protected by the OS keyring or a passphrase.

- [ ] **25.1.1 Write decisions 0060, 0061 and 0062.**
  - `plan/decisions/0060-openpgp-library.md`: compare `sequoia-openpgp`, RNP through FFI (what TB uses, `TB/mail/extensions/openpgp/content/modules/RNPLib.sys.mjs`) and rPGP (`pgp` crate). Recommend Sequoia with the `crypto-openssl` backend, so Phase 26 shares one crypto library. Reasons: pure-Rust API, streaming, strong policy object (`StandardPolicy` rejects SHA-1 signatures), active maintenance. Record the license: `sequoia-openpgp` is LGPL-2.0-or-later, so a statically linked binary must let users relink (ship object files or link dynamically). If the user's project license (decision 0011) makes that unwelcome, choose rPGP (MIT/Apache-2.0) and adjust 25.2–25.3 type names; the module layout stays the same.
  - `0061-openpgp-secret-key-protection.md`: default "auto" mode, where one random 32-byte passphrase per key lives in the OS keyring (entry `mrvmail/openpgp/<fingerprint>`) and protects the secret with OpenPGP S2K. Optional "passphrase" mode prompts and caches the unlocked key in memory for 5 minutes (TB `temp.openpgp.maxIdleMinutes`).
  - `0062-decrypted-content-handling.md`: decrypted bytes never reach the blob store or disk; FTS indexing of decrypted text only with the `privacy.index_decrypted` opt-in (default off, unlike TB's `mail.search_encrypted_bodies`); never chunked or sent to AI ([09-ai-readiness.md](../foundations/09-ai-readiness.md) rule 3).

  **Check:** the three files exist with Status "Proposed"; the user has accepted them (status changed to Accepted).
- [ ] **25.1.2 Create the crate.** `crates/mrv-crypto/` with `src/lib.rs` (re-exports), `src/error.rs` (`CryptoError` with `thiserror`: `KeyNotFound`, `Locked`, `BadPassphrase`, `Policy`, `Malformed`, `Io`, `Store`), and module folders `openpgp/keyring/`, `openpgp/read/`, `openpgp/send/`, `openpgp/autocrypt/`, `openpgp/wkd/`, `openpgp/collected/`, `status/`. Dependencies: `sequoia-openpgp` (`default-features = false`, features `crypto-openssl`, `compression`), `mrv-types`, `mrv-store`, `mrv-mime`, `mrv-net`, `mrv-accounts` (keyring wrapper). Add the crate under `mrv-mime`/`mrv-accounts` in the dependency diagram notes of the learning site. **Check:** `cargo build -p mrv-crypto` and `cargo deny check licenses` (if 27.6 not done yet: `cargo tree -p mrv-crypto` reviewed by eye).
- [ ] **25.1.3 Add migration 2501** and the repository `crates/mrv-crypto/src/openpgp/keyring/cert_repo.rs`: `insert_cert`, `get_cert(fpr)`, `certs_for_email(email)`, `list_certs(filter)`, `delete_cert(fpr)`, `set_acceptance(fpr, email, Decision)`, `acceptance(fpr, email)`. Use the Phase 4.1 writer actor and read pool. **Check:** `cargo nextest run -p mrv-crypto cert_repo` (round trip and cascade delete).
- [ ] **25.1.4 Parse and classify certs.** `src/openpgp/keyring/cert_info.rs`: `fn cert_info(cert: &Cert, policy: &StandardPolicy) -> CertInfo { fingerprint, key_id, user_ids, emails, created_at, expires_at, revoked, can_encrypt, can_sign, has_secret }`. Port `RNP.isBadKey` and `getSuitableSubkey`: a key with no valid self-signature, a revoked primary, or no usable encryption subkey is not usable for encryption. Emails come from user IDs, lowercased and trimmed (TB `CollectedKeysDB.mergeExisting`). **Check:** tests with `alice@openpgp.example-…-pub.asc`, `expired-enc-subkey.pub.asc`, `invalid-pubkey-nosigs.pgp`, `revoked-then-signed.pgp` copied to `crates/mrv-testkit/fixtures/openpgp/keys/` (with a `README.md` naming the MPL-2.0 source folder).
- [ ] **25.1.5 Protect secrets.** `src/openpgp/keyring/protection.rs`: `fn protect_auto(tsk: Cert, keyring: &CredentialStore) -> Result<Cert, CryptoError>` (random passphrase via `rand::rngs::OsRng`, stored with the Phase 6.2 `CredentialStore::set`), `fn protect_with_passphrase(tsk, &Password)`, and `fn unlock(fpr, mode) -> Result<UnlockedKey, CryptoError>`. `UnlockedKey` zeroizes on drop. `src/openpgp/keyring/unlock_cache.rs`: in-memory cache with a 5-minute idle timeout using `tokio::time`. **Check:** tests with `tokio::time::pause` that the cache expires; a test with a fake `CredentialStore` that the passphrase never appears in the DB row.
- [ ] **25.1.6 Generate keys.** `src/openpgp/keyring/generate.rs`: `fn generate_key(req: GenerateKeyRequest) -> Result<Fingerprint, CryptoError>` with `CertBuilder::general_purpose`, cipher suite `Cv25519` (default) or `RSA3k`/`RSA4k`, one user ID `Name <email>`, expiry 3 years (bounds 1 day to 100 years, `TB/mail/extensions/openpgp/content/ui/keyWizard.js`). Store the cert, protect the secret (25.1.5), set acceptance `verified` for own emails. **Check:** `cargo nextest run -p mrv-crypto generate` (generated key can sign and encrypt; expiry bounds rejected).
- [ ] **25.1.7 Import and export.** `import.rs`: `fn import_keys(bytes: &[u8]) -> Result<ImportReport, CryptoError>` accepts armored or binary, several certs per file (TB `armor.splitArmoredBlocks`), merges with existing certs (`Cert::merge_public_and_secret`), and keeps secrets only after asking for their passphrase once and re-protecting them in auto mode. `export.rs`: `export_public(fpr) -> String` (armored), `export_secret_backup(fprs, backup_passphrase) -> String` (TB `RNP.backupSecretKeys`). **Check:** tests with `bob@…-secret-with-pp.asc` (needs passphrase), `key-binary.gpg`, `kylie-…-secret-subkeys.asc` (primary secret missing).
- [ ] **25.1.8 Expose the service.** `crates/mrv-core/src/crypto/service.rs`: `CryptoService` with `list_keys`, `key_details`, `generate_key`, `import_keys`, `export_public`, `export_secret_backup`, `delete_key`, `revoke_key`, `set_acceptance`, `set_expiry`. Add `Core::crypto()`. Events: `CoreEvent::KeysChanged`. Tauri glue: `apps/desktop/src-tauri/src/features/crypto/commands.rs`. Add `mrv keys list|import|generate` to `mrv-cli` (`src/commands/keys.rs`). **Check:** `cargo run -p mrv-cli -- keys generate --email me@example.test --data-dir .devdata` then `keys list` shows it; `just bindings`.
- [ ] **25.1.9 Commit.** `feat(crypto): add openpgp keyring on sequoia`.

### 25.2 Decrypt and verify on read

**Outcome:** PGP/MIME and inline messages open decrypted and verified, with a
status in the header. Nothing decrypted is written to disk.

- [ ] **25.2.1 Detect crypto layers.** `crates/mrv-mime/src/security/layer.rs`: `pub enum CryptoLayerKind { PgpMimeEncrypted, PgpMimeSigned, InlinePgp, SmimeEnveloped, SmimeOpaqueSigned, SmimeDetachedSigned }` and `fn detect_crypto_layer(tree: &PartTree) -> Option<CryptoLayerAt>`. PGP rules from RFC 3156 §4 (multipart/encrypted, `protocol="application/pgp-encrypted"`, two parts, first contains `Version: 1`) and §5 (multipart/signed, `protocol="application/pgp-signature"`, two parts). Inline: a text part containing a `-----BEGIN PGP MESSAGE-----` or `SIGNED MESSAGE` block (`armor.locateArmoredBlocks`). S/MIME kinds are detected now and handled in Phase 26. **Check:** `cargo nextest run -p mrv-mime security::layer` against every `.eml` in `fixtures/openpgp/eml/`.
- [ ] **25.2.2 Define the unwrapper hook.** `crates/mrv-mime/src/security/unwrapper.rs`: `pub trait SecurityUnwrapper: Send + Sync { fn unwrap(&self, layer: &CryptoLayerAt, raw: &[u8]) -> Result<Unwrapped, UnwrapError>; }` and `Unwrapped { inner_mime: Zeroizing<Vec<u8>>, status: SecurityStatus }`. `SecurityStatus` goes in `crates/mrv-types/src/security.rs` (`EncryptionStatus`, `SignatureStatus`, `Technology`, `PartialScope`) so specta exports it. **Check:** `cargo build --workspace`.
- [ ] **25.2.3 Decrypt PGP/MIME.** `crates/mrv-crypto/src/openpgp/read/decrypt.rs`: `fn decrypt_pgp_mime(body: &[u8], keys: &KeyAccess) -> Result<Decrypted, CryptoError>` using `parse::stream::DecryptorBuilder` with a `DecryptionHelper` that tries each PKESK against our secret subkeys (wildcard key IDs too, for hidden recipients). Fail closed on a missing MDC/AEAD integrity check (TB `test_integrityProtection.js`). Combined signatures inside the ciphertext feed `VerificationHelper`. **Check:** tests on `bob-enc-html-nbsp.eml`, `encrypted-to-alice-as-hidden-recipient.eml`, `encrypted-to-bob-and-100-others.eml`, plus a tampered copy that must return `CryptoError::Malformed`.
- [ ] **25.2.4 Verify signatures.** `read/verify.rs`: `fn verify_detached(signed_part_raw: &[u8], sig: &[u8], ctx: VerifyContext) -> SignatureStatus` using `DetachedVerifierBuilder`. The signed bytes are the raw first part with CRLF line ends (RFC 3156 §5). Map to `good` only when the signer key is in the keyring, its acceptance is `unverified` or `verified`, and a user ID email matches From; else `unverified` with reason (`NoKey`, `Undecided`, `EmailMismatch`, `Expired`, `Revoked`), or `bad`. Unknown signer key IDs are looked up in collected keys and offered for import. **Check:** tests on `alice-signed.eml`, `bob-to-alice-signed-damaged-signature.eml`, `multiple-signatures.eml`, `fwd-signed.eml`.
- [ ] **25.2.5 Inline PGP and protected headers.** `read/inline.rs`: decrypt or verify each armored block in a text part and mark the result `PartialScope::Partial` when text exists outside the block (TB `browser_viewPartialMessage.js`). `read/protected_headers.rs`: `fn protected_headers(inner: &[u8]) -> ProtectedHeaders { subject, from, to, cc }` following `mime.sys.mjs extractProtectedHeaders` and its `protected-headers="v1"` content-type parameter. **Check:** tests on `inline-signed-utf8.eml`, `inline-signed-latin1.eml`, `partial-encrypt-for-alice-plaintext.eml`.
- [ ] **25.2.6 Wire unwrapping into the reader.** `crates/mrv-crypto/src/openpgp/read/unwrapper.rs` implements `SecurityUnwrapper`. In the Phase 5.3 content service (`crates/mrv-core/src/content/`, before `body_document` from 5.3.2 builds the page), unwrap up to 4 nested layers (TB fixtures `outer-pgp-sig-inner-pgp-enc-sig.eml`, `outer-smime-bad-sig-inner-pgp-enc.eml`); only the outermost layer sets the message status (`mimeVerify.isAllowedSigPart`). Keep decrypted MIME in `crates/mrv-crypto/src/openpgp/read/decrypted_cache.rs` (LRU, 20 messages or 50 MB, memory only, zeroized on eviction). Write `message_security` rows (migration 2503). The `snippet` stays "Encrypted message". **Check:** `crates/mrv-crypto/tests/test_read_fixtures.rs` renders each fixture and asserts the status; `grep` of the data dir after the test finds no plaintext marker string.
- [ ] **25.2.7 Show the security indicator.** Create `apps/desktop/src/features/message-security/` in the standard feature layout: `security-indicator.tsx` (lock and seal icons with states), `security-popover/security-popover.tsx` (technology, encryption, signer name, email, fingerprint, acceptance, "View key", "Accept key"), `use-message-security.ts` (query `message_security(message_id)`). Mount it in the reader header next to the date. **Design refs:** `security-indicator`, `message-header`. **Check:** `just test-web` (component tests for each status from fixtures); manual check 4.
- [ ] **25.2.8 Keep decrypted text out of search and AI.** In `crates/mrv-search/src/extract/` (Phase 15.1), skip bodies of messages with `message_security.is_encrypted = 1`: `body_text` is empty unless `privacy.index_decrypted` is true. With the opt-in, a job `crypto.index_decrypted` decrypts (auto-mode keys only, no prompts) and writes `message_text` and FTS rows, and the inner subject to `messages.subject`. The Phase 15.8 chunker filters out encrypted messages always. Turning the opt-in off queues `crypto.purge_decrypted_index`, which deletes those FTS and `message_text` rows. **Check:** `cargo nextest run -p mrv-search encrypted` (no FTS hit for a word in the decrypted body by default; hit with opt-in; no `text_chunks` rows either way).
- [ ] **25.2.9 Commit.** `feat(crypto): decrypt and verify openpgp mail on read`.

### 25.3 Encrypt and sign on send

**Outcome:** The composer can sign, encrypt or both. Sent and draft copies are
encrypted too.

- [ ] **25.3.1 Define the wrapper hook.** `crates/mrv-mime/src/security/wrapper.rs`: `pub trait SecurityWrapper: Send + Sync { fn wrap(&self, mime: &[u8], req: &WrapRequest) -> Result<Vec<u8>, WrapError>; }` with `WrapRequest { sign: bool, encrypt: bool, technology, sender: IdentityId, recipients: Vec<EmailAddress>, bcc: Vec<EmailAddress>, protect_subject: bool }`. Call it in `ComposeService::send` (14.4.2) right after `build_message` (13.1.1) and before the outbox blob is written, so SMTP and the Sent copy get the wrapped bytes. **Check:** `cargo build --workspace`.
- [ ] **25.3.2 Build multipart/signed.** `crates/mrv-crypto/src/openpgp/send/sign.rs`: canonicalize the inner part to CRLF and 7-bit safe encoding (QP or base64 for 8-bit content; RFC 3156 §5), sign with the identity's signing subkey (`RNP.findSuitableSigningKeyID`), emit `multipart/signed; micalg=pgp-sha256; protocol="application/pgp-signature"`. **Check:** test that signs then verifies with `verify_detached` (25.2.4); `insta` snapshot of the structure.
- [ ] **25.3.3 Build multipart/encrypted.** `send/encrypt.rs`: one combined sign+encrypt layer by default (`MIME_ENCRYPTED`), separate layers when `openpgp.separate_mime_layers` is on. Encrypt to every To/Cc key, to self (`temp.openpgp.encryptToSelf`), and to Bcc keys as hidden (wildcard) recipients. Protected headers: the inner part carries the real Subject with `protected-headers="v1"`; the outer Subject becomes `...` when `protect_subject` is on (`mimeEncrypt.writeSecureHeaders`). Add `Autocrypt-Gossip` headers in the inner part when there are 2+ recipients. **Check:** port `test_encryptAndOrSign.js`: encrypt to Bob, decrypt as Bob with 25.2.3, compare bytes.
- [ ] **25.3.4 Check recipients before send.** `send/recipient_keys.rs`: `fn resolve_recipient_keys(recipients) -> RecipientKeyReport { ready: Vec<(email, fpr)>, missing: Vec<email>, undecided: Vec<(email, Vec<fpr>)> }`. Only accepted (`unverified`/`verified`), unexpired, unrevoked keys count (TB `RNP.findKeyByEmail` with `onlyIfAcceptableAsRecipientKey`). Sending encrypted with anything missing is blocked with a typed error. **Check:** unit tests for each case.
- [ ] **25.3.5 Encrypt drafts and add the Autocrypt header.** When encryption is on, drafts are encrypted to self (`autoEncryptDrafts`, TB `browser_openPGPDrafts.js`). For every outgoing message of an identity with a key and `autocrypt.send_header` on, add `Autocrypt: addr=<from>; keydata=<base64>` folded at 72 columns, using a minimal cert (primary + encryption subkey + matching user ID, `RNP.getAutocryptKeyB64`). **Check:** tests on header format and that reopening an encrypted draft restores the body.
- [ ] **25.3.6 Composer security controls.** In `apps/desktop/src/features/composer/`, add the sub-part `security/` with `security-toggles.tsx` (Encrypt, Sign, a status lock), `use-compose-security.ts` (state from identity defaults, `mail.e2ee.auto_enable`, and "reply to encrypted keeps encryption"), and `security-toggles.logic.ts` (pure rules, unit-tested). When encrypt is on and keys are missing, show "Resolve…" that opens the key assistant (25.5.6). **Design refs:** `composer-toolbar`, `security-indicator`. **Check:** `just test-web`; manual check 3.
- [ ] **25.3.7 Commit.** `feat(crypto): encrypt and sign outgoing openpgp mail`.

### 25.4 Key manager UI

**Outcome:** A Key manager tab lists own keys, others' keys and collected keys,
with details and the actions people need.

- [ ] **25.4.1 Create `features/key-manager/`** in the standard feature layout, registered as tab type `key-manager` (a `TabTypeDefinition` registered in `app/tab-types.ts` (3.5.1, 3.5.5)) and as a command palette entry. `key-manager.tsx` has three lists: **My keys**, **Other people's keys**, **Collected keys**, with search by name, email or key ID (`determineHiddenKeys`). Rows show name, email, short key ID, expiry and an acceptance pill. **Design refs:** `key-manager`, `empty-state`. **Check:** `just test-web` (renders fixtures; filter test).
- [ ] **25.4.2 Key detail sheet.** `key-detail/key-detail.tsx`: fingerprint grouped in 4s, user IDs, subkeys with usage and expiry, acceptance radio (rejected, undecided, unverified, verified; `keyDetailsDlg.js`), and for own keys: protection mode, change expiry, change passphrase. **Design refs:** `key-manager`, `settings-row`. **Check:** component test changes acceptance and calls `setAcceptance`.
- [ ] **25.4.3 Actions.** `key-actions/`: generate (dialog with name, email, algorithm, expiry), import from file or clipboard (shows `ImportReport`, then asks per key: accept as unverified or keep undecided — TB `confirmPubkeyImport.js`), export public, back up secret keys (passphrase dialog), revoke (with confirmation), delete (refuses an identity's active key, TB `am-e2e.js enigmailDeleteKey`). Passphrase prompts use one `passphrase-dialog/` sub-part. **Design refs:** `dialog`, `key-manager`. **Check:** `just test-web`; Playwright `apps/desktop/e2e/key-manager.spec.ts` generates, exports and deletes a key in browser mode.
- [ ] **25.4.4 Commit.** `feat(key-manager): add openpgp key manager tab`.

### 25.5 Autocrypt and WKD

**Outcome:** Keys arrive on their own from Autocrypt headers, gossip, attached
keys and WKD, and wait in Collected keys until the user accepts them.

- [ ] **25.5.1 Collected keys store.** `src/openpgp/collected/collected_repo.rs` with `store_collected(cert, source)`, `merge_existing` (merge certs, keep old sources; `CollectedKeysDB.mergeExisting`), `find_for_email`, `delete`. **Check:** `cargo nextest run -p mrv-crypto collected`.
- [ ] **25.5.2 Parse Autocrypt headers.** `src/openpgp/autocrypt/header.rs`: `fn parse_autocrypt(value: &str) -> Result<AutocryptHeader, CryptoError>` per Autocrypt Level 1 §2.1: `addr`, `prefer-encrypt`, `keydata` (base64, spaces removed); reject unknown critical attributes (names without a leading `_`). `fn format_autocrypt(addr, cert, prefer)` for 25.3.5. **Check:** unit tests, including a header whose `addr` doesn't match From.
- [ ] **25.5.3 Collect on ingest.** Extend 9.2.1 `fetch_headers`: add `AUTOCRYPT` to its fixed `HEADER.FIELDS` list (as 14.8a.2 did; 16.2.6's `extra_fields` is only for filter headers) and parse it with the Phase 4.3 header parser. A `CoreEvent::MessagesIngested` subscriber queues the job `crypto.collect_autocrypt` (`crates/mrv-crypto/src/openpgp/autocrypt/collect_job.rs`). It takes the header only when `addr` equals the From address and the message is not in Junk (`enigmailMessengerOverlay.js`), stores the key as collected, and updates `autocrypt_peers` (migration 2502) only if the message date is newer than `last_seen` (Autocrypt Level 1 §2.3). **Check:** integration test ingests three messages out of date order and checks the final peer state.
- [ ] **25.5.4 Collect gossip and attached keys.** After a decrypt (25.2.6), read `Autocrypt-Gossip` headers from the inner part (`mimeDecrypt.extractAutocryptGossip`) and store them as `gossip`. Attachments of type `application/pgp-keys` are offered in the reader with "Import key". **Check:** test on a gossip fixture built in `crates/mrv-testkit/src/builders/openpgp.rs`.
- [ ] **25.5.5 WKD lookup.** `src/openpgp/wkd/url.rs`: `fn wkd_urls(email) -> [Url; 2]` (advanced `openpgpkey.<domain>` first, then direct), SHA-1 of the lowercased local part, z-base-32 (`zbase32.sys.mjs`). `wkd/fetch.rs`: GET through `mrv-net` with the `X-OpenPGP-Padding` header to a 512-byte multiple, reject `text/html`, cap at 256 KB, skip `EXCLUDE_DOMAINS`. Lookups run only from "Discover keys online" unless `openpgp.auto_wkd_lookup` is on. **Check:** port `test_wkdLookup.js testWkdUrl`/`testShouldLookUpByDomain`; a fetch test against a local `wiremock` server.
- [ ] **25.5.6 Key assistant.** `apps/desktop/src/features/key-assistant/` (standard layout): opened from the composer. Main view lists recipients as ready or needing attention; the resolve view shows candidate keys from the keyring, collected keys and WKD with origin and dates (`keyAssistant.fillKeyOriginAndStatus`), and accepts one (`acceptSelectedKey`: moves a collected key into `openpgp_certs` with origin `accepted_collected`). **Design refs:** `key-assistant`, `dialog`, `composer-recipients`. **Check:** `just test-web`; manual check 5.
- [ ] **25.5.7 Commit.** `feat(crypto): collect keys from autocrypt, gossip and wkd`.

### 25.6 Per-identity security settings

**Outcome:** Each identity has its own key, defaults and Autocrypt choice.

- [ ] **25.6.1 Typed identity settings.** `crates/mrv-crypto/src/status/identity_settings.rs`: `IdentitySecuritySettings { technology: Auto|OpenPgp|Smime, openpgp_key: Option<Fingerprint>, encrypt_by_default: bool, sign_by_default: bool, autocrypt_send_header: bool, attach_public_key: bool, encrypt_drafts: bool, protect_subject: bool }` with serde defaults from `e2e-prefs.js` (false, false, true, false, true, true). Stored in `settings` scope `identity:<id>` under `e2e.*`; Phase 28.1 folds these into the typed schema. **Check:** unit test for defaults and round trip.
- [ ] **25.6.2 Identity encryption page.** `apps/desktop/src/features/account-settings/e2e-page/` (next to the Phase 6.7.3 account pages): choose key (own keys with matching email first, `am-e2e.initOpenPgpSettings`), generate or import a key, toggles for the settings above, and a "Technology" select. **Design refs:** `settings-modal`, `settings-row`. **Check:** `just test-web`; manual check 1.
- [ ] **25.6.3 Commit.** `feat(settings): add per-identity end-to-end encryption settings`.

## Learning site pages

Site: `learn/phase-25/`. Walkthrough topics:

1. `04-walkthrough/01-openpgp-in-one-page.md`: certs, subkeys, user IDs, signatures, PKESK/SEIPD, with `cert_info` as the example.
2. `04-walkthrough/02-why-sequoia.md`: decision 0060 and how the `crypto-openssl` backend is chosen in `Cargo.toml`.
3. `04-walkthrough/03-protecting-secret-keys.md`: `protect_auto`, `unlock`, the unlock cache; TB's `masterpass.sys.mjs` compared.
4. `04-walkthrough/04-acceptance.md`: the four decisions and `resolve_recipient_keys`.
5. `04-walkthrough/05-finding-crypto-layers.md`: `detect_crypto_layer` and RFC 3156 structures.
6. `04-walkthrough/06-decrypting-and-verifying.md`: `decrypt_pgp_mime`, `verify_detached`, fail-closed integrity.
7. `04-walkthrough/07-nested-and-partial-messages.md`: the unwrap loop and the outermost-layer rule.
8. `04-walkthrough/08-keeping-plaintext-off-disk.md`: `DecryptedCache`, the search opt-in, the chunker filter.
9. `04-walkthrough/09-building-signed-and-encrypted-mime.md`: `sign.rs`, `encrypt.rs`, protected subject.
10. `04-walkthrough/10-autocrypt-and-gossip.md`: `parse_autocrypt`, peer state updates, gossip.
11. `04-walkthrough/11-wkd.md`: `wkd_urls` and the padding header.
12. `04-walkthrough/12-security-indicator.md`: the reader indicator and composer toggles.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Cert classification | `crates/mrv-crypto/src/openpgp/keyring/cert_info.rs` | Bad, expired, revoked keys |
| Secret protection | `crates/mrv-crypto/src/openpgp/keyring/protection.rs` | Auto and passphrase modes, cache expiry |
| Encrypt/sign round trip | `crates/mrv-crypto/tests/test_encrypt_and_or_sign.rs` | Port of TB test |
| Integrity | `crates/mrv-crypto/tests/test_integrity_protection.rs` | Tampered ciphertext fails closed |
| Reader fixtures | `crates/mrv-crypto/tests/test_read_fixtures.rs` | Every TB fixture `.eml` gets the expected status |
| Layer detection | `crates/mrv-mime/src/security/layer.rs` | RFC 3156 structures |
| Search exclusion | `crates/mrv-search/tests/encrypted_messages.rs` | No FTS or chunks without opt-in |
| Autocrypt | `crates/mrv-crypto/src/openpgp/autocrypt/header.rs`, `tests/test_autocrypt_peers.rs` | Parsing, date ordering |
| WKD | `crates/mrv-crypto/src/openpgp/wkd/url.rs`, `fetch.rs` | URLs, padding, html rejection |
| UI | `apps/desktop/src/features/{message-security,key-manager,key-assistant}/**/*.test.tsx` | States and actions |
| E2E | `apps/desktop/e2e/key-manager.spec.ts` | Generate, export, delete |

Command: `just test` (plus `cargo nextest run -p mrv-crypto`)

**Manual checks**

1. Identity settings → Generate key → a key appears and is selected for the identity.
2. Key manager → Import `bob@openpgp.example-…-pub.asc` → it lists as Undecided; set Verified → the pill turns green.
3. Compose to `bob@openpgp.example`, turn on Encrypt and Sign, send to the fake SMTP server → the Sent copy shows a lock and "Signed by you"; its raw source shows `multipart/encrypted` and Subject `...`.
4. Import `bob-enc-html-nbsp.eml` into Local Folders with Bob's secret key present → the body is readable; the indicator popover shows Bob's fingerprint.
5. Ingest a message with an `Autocrypt:` header → Key manager → Collected keys lists the key with source "Autocrypt".
6. Search for a word that only appears in a decrypted body → no result. Turn on "Index decrypted messages" → the result appears. Turn it off → it disappears.
7. Open a fixture with a damaged signature → a red seal and "Signature is not valid".

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Every fixture `.eml` from `TB/mail/test/browser/openpgp/data/eml/` that has a matching key gets the status Thunderbird shows for it (table in `07-tests.md`).
- [ ] After running the reader fixture tests, no decrypted marker string exists anywhere under the data dir (blobs, database, logs).
- [ ] Opening a 100 KB signed and encrypted message stays within budget B6 + 40 ms (measured with `mrv:message-rendered`).
- [ ] Decisions 0060–0062 are Accepted.
- [ ] The learning site `learn/phase-25/` builds with `just learn-phase 25`, all 12 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists Phase 25.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md`, including the new tables and surfaces.
- [ ] Update `design/references/catalog.md` (accepted differences, missing references for the new surfaces).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-25/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 25`.
- [ ] Demo the visible result to the user. List what was built, anything skipped (external GnuPG, smartcards, keyserver upload) and why, and any open questions.
