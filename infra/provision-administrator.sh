#!/usr/bin/env bash
set -euo pipefail

if (( $# != 1 )); then
  echo "usage: $0 ACCOUNT_NAME" >&2
  exit 2
fi

if [[ -t 0 ]]; then
  read -r -s -p "Initial administrator password: " administrator_password
  printf '\n' >&2
else
  IFS= read -r administrator_password
fi

if (( ${#administrator_password} < 10 )); then
  echo "administrator password must contain at least 10 characters" >&2
  exit 2
fi

readonly api_binary="${TOPH_API_BIN:-/opt/toph/bin/toph-api}"
readonly env_file="${TOPH_ENV_FILE:-/etc/toph/toph.env}"

if [[ $EUID -eq 0 && -r $env_file ]]; then
  printf '%s\n' "$administrator_password" | runuser -u toph -- bash -c \
    'set -a; . "$1"; set +a; exec "$2" admin provision "$3"' _ "$env_file" "$api_binary" "$1"
else
  printf '%s\n' "$administrator_password" | "$api_binary" admin provision "$1"
fi
