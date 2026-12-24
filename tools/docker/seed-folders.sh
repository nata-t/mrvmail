#!/usr/bin/env bash
# Seeds the folder set of Phase 8's visible result on every integration
# server: nested folders (Projects, Projects/2027), a folder with a non-ASCII
# name (Café) and an unsubscribed folder (Unsubscribed). Safe to run twice.
set -euo pipefail
cd "$(dirname "$0")"

wait_for() { # host port
  for _ in $(seq 60); do
    (exec 3<>"/dev/tcp/$1/$2") 2>/dev/null && return 0
    sleep 0.5
  done
  echo "nothing listens on $1:$2" >&2
  exit 1
}
wait_for 127.0.0.1 10993
wait_for 127.0.0.1 11993
wait_for 127.0.0.1 18080
wait_for 127.0.0.1 13143

# Stalwart: the domain and the account through the management API. (The
# Dovecot account comes from dovecot/users, GreenMail's from GREENMAIL_OPTS.)
admin="admin:admin-local-test-password"
curl -sf -u "$admin" -X POST http://127.0.0.1:18080/api/principal \
  -H 'content-type: application/json' -d '{"type":"domain","name":"mrv.test"}' >/dev/null || true
curl -sf -u "$admin" -X POST http://127.0.0.1:18080/api/principal \
  -H 'content-type: application/json' \
  -d '{"type":"individual","name":"alice@mrv.test","secrets":["alice-local-test-password"],"emails":["alice@mrv.test"],"roles":["user"]}' >/dev/null || true

# Folders over IMAP on every server, with the server's own delimiter and
# modified UTF-7 names, as a client would create them.
python3 - <<'PY'
import imaplib, ssl, time

def seed(client, login):
    client.login(login, "alice-local-test-password")
    # Stalwart keeps names as UTF-8 and doesn't decode modified UTF-7 on
    # CREATE, so a server with UTF8=ACCEPT gets the real name.
    accented = "Caf&AOk-"
    if "UTF8=ACCEPT" in client.capabilities:
        client.xatom("ENABLE", "UTF8=ACCEPT")
        client._encoding = "utf-8"
        accented = "Caf\u00e9"
    _, data = client.list('""', '""')
    delimiter = data[0].split(b'"')[1].decode()
    for name, subscribe in [("Projects", True), (f"Projects{delimiter}2027", True),
                            (accented, True), ("Unsubscribed", False)]:
        client.create(name)
        if subscribe:
            client.subscribe(name)
    client.logout()

insecure = ssl.create_default_context()
insecure.check_hostname = False
insecure.verify_mode = ssl.CERT_NONE

def connect(make):
    # A server may accept TCP before it can finish a TLS handshake.
    for attempt in range(30):
        try:
            return make()
        except (OSError, ssl.SSLError, imaplib.IMAP4.error):
            if attempt == 29:
                raise
            time.sleep(1)

seed(connect(lambda: imaplib.IMAP4_SSL("127.0.0.1", 10993, ssl_context=insecure)), "alice@mrv.test")
seed(connect(lambda: imaplib.IMAP4_SSL("127.0.0.1", 11993, ssl_context=insecure)), "alice@mrv.test")
seed(connect(lambda: imaplib.IMAP4("127.0.0.1", 13143)), "alice")
PY
echo "seeded Dovecot, Stalwart and GreenMail"
