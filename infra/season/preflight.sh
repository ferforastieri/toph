#!/usr/bin/env bash
set -euo pipefail
cd /usr/local/lib/toph
python3 -I configure.py check
systemctl is-active --quiet toph-rollback.timer
systemctl is-active --quiet toph-db
systemctl is-active --quiet nginx
curl --max-time 5 -fsS -o /dev/null http://127.0.0.1:8000/health
runuser -u toph-game -- ./tls.sh check /etc/toph/tls
[[ $(stat -c '%U:%G:%a' /var/lib/toph-game) == toph-game:toph-game:700 ]]
runuser -u toph-game -- test -w /var/lib/toph-game
[[ $(df --output=avail -B1 /srv/toph | tail -1) -gt 2147483648 ]]
