#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"
dest="$PWD/../portal/web/public/game"
mkdir -p "$dest"
engine="${GODOT_BIN:-godot}"
if [[ "$("$engine" --version)" != 4.5.1.stable.* ]]; then
  echo "Use Godot 4.5.1 stable e os templates de exportação da mesma versão." >&2
  exit 1
fi
for asset in client/*.glb client/solmar/*.glb client/atlas/*.glb; do
  if [[ "$(head -c 4 "$asset")" != glTF ]]; then
    echo "GLB ausente: $asset. Recupere os arquivos com git lfs pull." >&2
    exit 1
  fi
done
# Godot can exit successfully even when a GDScript failed to parse.
log=$(mktemp)
trap 'rm -f "$log"' EXIT
run_godot() {
  "$engine" --headless --path client "$@" 2>&1 | tee "$log"
  if grep -Eq '^(SCRIPT ERROR|ERROR):' "$log"; then
    exit 1
  fi
}
run_godot --import
run_godot --script ../tests/solmar.gd --quit-after 100
grep -q '^Atlas: 15 regiões' "$log"
run_godot --export-release Web "$dest/toph.html"
# Next.js supplies the page and loading screen; discard Godot's shell and splash.
rm -f "$dest/toph.html" "$dest/toph.png"
bash ../launcher/build.sh
