#!/usr/bin/env bash
set -euo pipefail
umask 077
keys=$(mktemp -d)
trap 'rm -rf "$keys"' EXIT
printf '%s\n' "$SSH_KEY" >"$keys/id"
printf '%s\n' "$HOST_KEY" >"$keys/known_hosts"
unset SSH_KEY HOST_KEY
python3 -c 'import ipaddress, sys; ipaddress.IPv4Address(sys.argv[1])' "$VPS_IP"
remote() {
    ssh -T -F /dev/null -i "$keys/id" -o BatchMode=yes -o IdentitiesOnly=yes \
        -o StrictHostKeyChecking=yes -o UserKnownHostsFile="$keys/known_hosts" \
        -o ConnectTimeout=10 -o ServerAliveInterval=10 -o ServerAliveCountMax=3 \
        "toph-deploy@$VPS_IP"
}
is_current() {
    [[ $(git ls-remote --exit-code origin refs/heads/main | cut -f1) == "$GITHUB_SHA" ]]
}
digest=$(sha256sum release.tar | cut -d' ' -f1)
is_current
{ echo "activate $GITHUB_SHA $digest"; cat release.tar; } | remote
if timeout 90 "$RUNNER_TEMP/probe/bin/python" infra/season/probe.py "$GITHUB_SHA" "$VPS_IP" && is_current; then
    echo "confirm $GITHUB_SHA" | remote
else
    echo "rollback $GITHUB_SHA" | remote
    exit 1
fi
