#!/usr/bin/env bash
# Makes the throwaway self-signed certificate for the local Dovecot in
# ./certs, once. The key is never committed (certs/ is ignored); the tests
# pin the certificate by its SHA-256, as a user trusting it would.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p certs
if [[ -f certs/tls.crt && -f certs/tls.key ]]; then
  exit 0
fi
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes \
  -days 3650 -subj "/CN=localhost" \
  -addext "subjectAltName=IP:127.0.0.1,DNS:localhost" \
  -keyout certs/tls.key -out certs/tls.crt 2>/dev/null
# The container's vmail user must read both files.
chmod 0644 certs/tls.key certs/tls.crt
