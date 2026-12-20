#!/usr/bin/env bash
# Linux x86_64 runners. Install into the user's cache, without sudo.
set -euo pipefail
cache="${XDG_CACHE_HOME:-$HOME/.cache}/toph/godot-4.5.1"
templates="${XDG_DATA_HOME:-$HOME/.local/share}/godot/export_templates/4.5.1.stable"
mkdir -p "$cache" "$templates"
cd "$cache"

download() {
  local file="Godot_v4.5.1-stable_$1"
  curl -fsSL --retry 3 "https://github.com/godotengine/godot-builds/releases/download/4.5.1-stable/$file" -o "$file"
  echo "$2  $file" | sha512sum --check -
}

if [[ ! -x "$cache/godot" ]]; then
  download linux.x86_64.zip 5bccbed65a94b82c7c319fdb15719ee8113a6e503976cc54e16f1c61fe95f3d74e5e40b8449b5bb89ff7f424574c20af01a4f5ef08b389e4dc338b245185b0b9
  unzip -o Godot_v4.5.1-stable_linux.x86_64.zip
  mv Godot_v4.5.1-stable_linux.x86_64 godot
  rm Godot_v4.5.1-stable_linux.x86_64.zip
fi
if [[ ! -s "$templates/web_nothreads_release.zip" || ! -s "$templates/web_nothreads_debug.zip" ]]; then
  download export_templates.tpz 8a65c73541184fbcf1a7afedb37c9c15ed0f3babdaafe36ff47ccc515548ac84bc7563ba5b94c253e6085b121ac608b7e03d35dfc0b2c8c690a646a8755b57e5
  unzip -jo Godot_v4.5.1-stable_export_templates.tpz 'templates/web_nothreads_*.zip' -d "$templates"
  rm Godot_v4.5.1-stable_export_templates.tpz
fi
