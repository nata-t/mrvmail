# Glossary

**Autoconfig**: an XML file (`config-v1.1.xml`) listing a provider's servers,
served by the provider or by Thunderbird's ISPDB.

**CRAM-MD5**: a SASL mechanism that proves the password with an HMAC of a
server challenge, so the password never crosses the wire.

**Credential ref**: the name of a keychain entry
(`imap://user@host:993`), the only trace of a password in the database.

**ISPDB**: Thunderbird's public database of provider configs at
`live.thunderbird.net/autoconfig/v1.1/`.

**MX record**: the DNS record naming a domain's mail server; its provider may
publish the config the domain itself doesn't.

**Pinning**: trusting one certificate, by its SHA-256 fingerprint, for one
server, instead of trusting its issuer.

**SASL**: the framework IMAP and SMTP use to sign in (PLAIN, LOGIN,
CRAM-MD5, later XOAUTH2 and OAUTHBEARER).

**Secret Service**: the D-Bus keychain API that GNOME Keyring and KWallet
offer.

**STARTTLS**: a connection that starts in plain text and is upgraded to TLS,
as opposed to SSL/TLS from the first byte.
