#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/client"
trunk build --release
if [[ "${TOPH_BUILD_WEBGPU:-0}" == 1 ]]; then
    trunk build --release --no-default-features --features webgpu --dist dist/webgpu
fi

dest="$(cd ../.. && pwd)/portal/public/game"
mkdir -p "$dest"
# Validate before replacing the web runtime. The native launcher shares this folder.
bundle="$(mktemp -d "$dest/.bundle.XXXXXXXX")"
trap 'rm -rf -- "$bundle"' EXIT
cp -a dist/assets dist/toph-game.js dist/toph-game_bg.wasm "$bundle/"
if [[ "${TOPH_BUILD_WEBGPU:-0}" == 1 ]]; then
    mkdir -p "$bundle/webgpu"
    cp dist/webgpu/toph-game.js dist/webgpu/toph-game_bg.wasm "$bundle/webgpu/"
fi
python3 ../package-region.py "$bundle" ../solmar.toml
rm -rf -- "$dest/assets" "$dest/webgpu"
mv "$bundle"/* "$dest/"

test -f "$dest/toph-game.js"
test -f "$dest/toph-game_bg.wasm"
test -f "$dest/assets/characters/knight.glb"
test -f "$dest/assets/audio/ambient_solmar.wav"
echo "game web build: $dest ($(du -sh "$dest" | awk '{print $1}'))"
