#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/client"
trunk build --release

dest="$(cd ../.. && pwd)/portal/public/game"
rm -rf "$dest"
mkdir -p "$dest"
cp -a dist/. "$dest/"
rm -rf "$dest/index.html" "$dest/.trunk-lock" "$dest/.stage"

test -f "$dest/toph-game.js"
test -f "$dest/toph-game_bg.wasm"
test -f "$dest/assets/characters/knight.glb"
test -f "$dest/assets/audio/ambient_solmar.wav"
echo "game web build: $dest ($(du -sh "$dest" | awk '{print $1}'))"
