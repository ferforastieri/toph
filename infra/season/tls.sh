#!/usr/bin/env bash
# Certbot deploy hook. The game loads its identity only at startup.
set -euo pipefail
check_pair() {
    local chain="$1/fullchain.pem" key="$1/privkey.pem"
    openssl verify -purpose sslserver -verify_hostname toph-game.vira.ia.br \
        -untrusted "$chain" "$chain"
    openssl x509 -in "$chain" -noout -checkend 86400
    openssl pkey -in "$key" -passin pass: -check -noout
    cmp <(openssl x509 -in "$chain" -pubkey -noout) <(openssl pkey -in "$key" -passin pass: -pubout)
}
if [[ ${1:-} == check ]]; then
    check_pair "$2"
    exit
fi
case "$RENEWED_LINEAGE" in
    /etc/letsencrypt/live/toph-http) nginx -t && systemctl reload nginx; exit ;;
    /etc/letsencrypt/live/toph-game) ;;
    *) exit 0 ;;
esac
cd /etc/toph
check_pair "$RENEWED_LINEAGE"
if cmp -s "$RENEWED_LINEAGE/fullchain.pem" tls/fullchain.pem &&
    cmp -s "$RENEWED_LINEAGE/privkey.pem" tls/privkey.pem; then
    exit 0
fi
pair=$(mktemp -d /etc/toph/pair.XXXXXXXX)
chgrp toph-game "$pair"
chmod 0750 "$pair"
install -g toph-game -m 0640 "$RENEWED_LINEAGE"/{fullchain,privkey}.pem "$pair/"
ln -sfn "$pair" tls.next
mv -Tf tls.next tls
systemctl try-restart toph-game
