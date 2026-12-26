#!/usr/bin/env bash
set -euo pipefail

[[ $GITHUB_SHA =~ ^[a-f0-9]{40}$ ]]
for name in api game download portal; do
    test -s "bundle/bin/toph-$name"
done
for asset in region.json toph-game.js toph-game_bg.wasm TophLauncher.exe; do
    test -s "apps/portal/public/game/$asset"
done
mkdir -p bundle/portal
cp -R apps/portal/public bundle/portal/
printf '%s\n' "$GITHUB_SHA" >bundle/portal/public/game/revision.txt
tar -C bundle -cf release.tar bin portal
python3 infra/season/receive.py check "$GITHUB_SHA" release.tar
