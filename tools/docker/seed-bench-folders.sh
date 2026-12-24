#!/usr/bin/env bash
# Creates (or removes, with `--remove`) the 100 subscribed `bench-NNN` folders
# the `folder_refresh` benchmark expects on the integration Dovecot
# (`just integration-up`). Safe to run twice. The image's shell has no seq
# or xargs, hence the plain loops.
set -euo pipefail
count="${COUNT:-100}"
container="mrv-integration-dovecot-1"
user="alice@mrv.test"
if [ "${1:-}" = "--remove" ]; then
  docker exec "$container" sh -c "for box in \$(doveadm mailbox list -u $user 'bench-*'); do doveadm mailbox delete -u $user \"\$box\"; done"
  exit 0
fi
docker exec "$container" sh -c "n=0; while [ \$n -lt $count ]; do doveadm mailbox create -s -u $user \$(printf 'bench-%03d' \$n) 2>/dev/null || true; n=\$((n + 1)); done"
docker exec "$container" doveadm mailbox list -u "$user" 'bench-*' | wc -l
