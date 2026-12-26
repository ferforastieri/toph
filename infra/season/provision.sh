#!/usr/bin/env bash
# Run from a reviewed, root-owned copy on a dedicated Ubuntu 24.04 VPS.
set -euo pipefail
cd "$(dirname "$0")"
: "${ADMIN_IP:?}" "${RUNNER_IP:?}" "${ACME_EMAIL:?}"
[[ $EUID == 0 && $(uname -m) == x86_64 ]]
grep -qx 'VERSION_ID="24.04"' /etc/os-release
python3 -c 'import ipaddress,sys; [ipaddress.IPv4Address(ip) for ip in sys.argv[1:]]' "$ADMIN_IP" "$RUNNER_IP"
if [[ -n ${SSH_CONNECTION:-} && ${SSH_CONNECTION%% *} != "$ADMIN_IP" ]]; then
    echo "ADMIN_IP differs from SSH source, check console access" >&2
    exit 1
fi
[[ ! -e /opt/toph || -L /opt/toph ]]
[[ ! -f /srv/toph/pending ]]
[[ $(stat -c '%u:%a' /etc/toph/cloudflare.ini) == 0:600 ]]
[[ $(wc -l </etc/toph/deploy.pub) == 1 ]]
grep -qxE 'ssh-ed25519 [A-Za-z0-9+/=]+( .*)?' /etc/toph/deploy.pub
ssh-keygen -lf /etc/toph/deploy.pub >/dev/null
export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y docker.io nginx certbot python3-certbot-dns-cloudflare ufw curl sudo
ufw default deny incoming
ufw allow from "$ADMIN_IP" to any port 22 proto tcp
ufw allow from "$RUNNER_IP" to any port 22 proto tcp
ufw allow 443/tcp
ufw allow 4433/udp
ufw --force enable

for user in toph toph-web toph-game toph-download toph-db; do
    id "$user" >/dev/null 2>&1 || useradd --system --user-group --no-create-home --shell /usr/sbin/nologin "$user"
done
for user in toph-game toph-db; do
    install -d -o "$user" -g "$user" -m 0700 "/var/lib/$user"
done
install -d -m 0755 /srv/toph /usr/local/lib/toph /opt
chmod 0711 /etc/toph
install -m 0755 receive.py preflight.sh tls.sh /usr/local/lib/toph/
install -m 0644 configure.py /usr/local/lib/toph/
install -m 0644 ../.env.production.example /usr/local/lib/toph/.env.production.example
python3 -I /usr/local/lib/toph/configure.py install
install -m 0644 ../systemd/toph-* /etc/systemd/system/
install -d /etc/systemd/system/toph-db.service.d
printf '[Service]\nEnvironment=TOPH_DB_USER=%s:%s\n' "$(id -u toph-db)" "$(id -g toph-db)" \
    >/etc/systemd/system/toph-db.service.d/user.conf
systemctl daemon-reload
systemctl enable --now docker nginx toph-rollback.timer
systemctl enable --now toph-db
systemctl enable toph-api toph-game toph-download toph-web

issue() {
    certbot certonly -n --agree-tos -m "$ACME_EMAIL" --keep-until-expiring \
        --dns-cloudflare --dns-cloudflare-credentials /etc/toph/cloudflare.ini \
        --dns-cloudflare-propagation-seconds 60 "$@"
}
issue --cert-name toph-http -d toph.vira.ia.br -d toph-api.vira.ia.br -d toph-downloads.vira.ia.br
issue --cert-name toph-game -d toph-game.vira.ia.br
install -m 0644 nginx.conf /etc/nginx/conf.d/toph.conf
nginx -t
systemctl reload nginx
install -m 0755 tls.sh /etc/letsencrypt/renewal-hooks/deploy/toph
RENEWED_LINEAGE=/etc/letsencrypt/live/toph-game /usr/local/lib/toph/tls.sh
systemctl enable --now certbot.timer

id toph-deploy >/dev/null 2>&1 || useradd --system --create-home --shell /bin/sh toph-deploy
install -d -o root -g root -m 0755 /home/toph-deploy /home/toph-deploy/.ssh
printf 'restrict,from="%s",command="sudo -n /usr/local/lib/toph/receive.py" %s\n' \
    "$RUNNER_IP" "$(cut -d' ' -f1,2 /etc/toph/deploy.pub)" >/home/toph-deploy/.ssh/authorized_keys
printf '%s\n' 'toph-deploy ALL=(root) NOPASSWD: /usr/local/lib/toph/receive.py ""' >/etc/sudoers.d/toph-deploy
chmod 0440 /etc/sudoers.d/toph-deploy
visudo -cf /etc/sudoers.d/toph-deploy
/usr/local/lib/toph/preflight.sh
