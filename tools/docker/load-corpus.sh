#!/usr/bin/env bash
# Loads a generated corpus into alice's INBOX on the local Dovecot
# (`just dovecot-up`), for the Phase 9 visible result, the real-server
# message sync test and the B8/B9 benches.
#
#   tools/docker/load-corpus.sh [--messages N] [--container NAME] [--keep]
#
# Generates N messages (default 2000) with `mrv corpus generate` into
# .devdata/sync-corpus/<N>, empties INBOX unless --keep, and imports the
# corpus with `doveadm import`. Prints the message count INBOX holds after.
set -euo pipefail
cd "$(dirname "$0")/../.."

messages=2000
container=""
keep=0
while [ $# -gt 0 ]; do
  case "$1" in
    --messages) messages="$2"; shift 2 ;;
    --container) container="$2"; shift 2 ;;
    --keep) keep=1; shift ;;
    *) echo "unknown option $1" >&2; exit 2 ;;
  esac
done
if [ -z "$container" ]; then
  container=$(docker ps --format '{{.Names}}' | grep -E 'dovecot' | head -1)
fi
[ -n "$container" ] || { echo "no Dovecot container is running (just dovecot-up)" >&2; exit 1; }

user="alice@mrv.test"
out=".devdata/sync-corpus/$messages"
if [ ! -f "$out/corpus.json" ]; then
  cargo run -q --release -p mrv-cli -- corpus generate \
    --messages "$messages" --folders 1 --inbox "$messages" --seed 42 --out "$out"
fi

if [ "$keep" = 0 ]; then
  docker exec "$container" doveadm expunge -u "$user" mailbox INBOX all 2>/dev/null || true
fi
# The image has no shell utilities: only `docker cp` and `doveadm` run there.
# An mbox root whose one file, `inbox`, is the INBOX of that location. The
# tar stream overwrites a previous load's file (`docker cp` of a directory
# that already exists would nest it instead).
rm -rf "$out/mrvbox" && mkdir -p "$out/mrvbox" && cp "$out/Inbox.mbox" "$out/mrvbox/inbox"
tar -C "$out" -c mrvbox | docker cp - "$container:/tmp/"
docker exec "$container" doveadm import -u "$user" "mbox:/tmp/mrvbox" "" mailbox INBOX
docker exec "$container" doveadm mailbox status -u "$user" messages INBOX
