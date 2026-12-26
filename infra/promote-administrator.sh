#!/usr/bin/env bash
set -euo pipefail

if (( $# != 1 )); then
  echo "usage: $0 ACCOUNT_NAME" >&2
  exit 2
fi

readonly api_binary="${TOPH_API_BIN:-/opt/toph/bin/toph-api}"
readonly env_file="${TOPH_ENV_FILE:-/etc/toph/toph.env}"

if [[ $EUID -eq 0 && -r $env_file ]]; then
  runuser -u toph -- bash -c \
    'set -a; . "$1"; set +a; exec "$2" admin promote "$3"' _ "$env_file" "$api_binary" "$1"
else
  "$api_binary" admin promote "$1"
fi
