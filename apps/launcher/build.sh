#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
dest="../portal/web/public/game"
mkdir -p "$dest"
if command -v x86_64-w64-mingw32-gcc >/dev/null; then
  cc=(x86_64-w64-mingw32-gcc)
else
  cache="${XDG_CACHE_HOME:-$HOME/.cache}/toph"
  version=zig-x86_64-linux-0.14.1
  if [[ ! -x "$cache/$version/zig" ]]; then
    mkdir -p "$cache"
    tmp="$(mktemp -d "$cache/build.XXXXXX")"
    trap 'rm -rf "$tmp"' EXIT
    curl --retry 3 -fsSL "https://files.pythonhosted.org/packages/9d/ef/494f128ea7ec3345850bbd75d2cb7b987006fb5601c37543e8fa83e5e3d4/ziglang-0.14.1-py3-none-manylinux_2_12_x86_64.manylinux2010_x86_64.musllinux_1_1_x86_64.whl" -o "$tmp/zig.zip"
    echo "6eb9d4d759b292c83810dbee2e9e8e3fbfbf01d864e6e9811bae711fd74e1c2f  $tmp/zig.zip" | sha256sum -c -
    unzip -q "$tmp/zig.zip" 'ziglang/*' -d "$tmp"
    chmod +x "$tmp/ziglang/zig"
    mv "$tmp/ziglang" "$cache/$version"
  fi
  cc=("$cache/$version/zig" cc -target x86_64-windows-gnu)
fi
"${cc[@]}" -Os -s -Wl,--subsystem,windows main.c -lshell32 -luser32 -o "$dest/TophLauncher.exe"
test "$(head -c 2 "$dest/TophLauncher.exe")" = MZ
