"""Download the CC0 sources into a local cache outside the Godot project."""

import hashlib
import sys
from pathlib import Path
from urllib.request import urlopen

MPFB = "https://raw.githubusercontent.com/makehumancommunity/mpfb2/30c159e4632ce72a6c0c6ec9650987cf432608cc/src/mpfb/data/"
TARGETS = MPFB + "targets/macrodetails/"
SOURCES = {
    "base.obj": (
        MPFB + "3dobjs/base.obj",
        "8e761e6624b8f54536409135d1636da63b32486a90d4897f84e121d144f6fb4c",
    ),
    "weights.mixamo.json": (
        MPFB + "rigs/standard/weights.mixamo.json",
        "4561be4d7c0093d70e3dba4fbacbbbb6d66781573779fb12a0509cefa181b8ae",
    ),
    "asian-male-young.target.gz": (
        TARGETS + "asian-male-young.target.gz",
        "0928ed8b9f08f60afb9884cf9e9f33a939ed3a85d7f136de9ccc88a76981d6d7",
    ),
    "caucasian-male-young.target.gz": (
        TARGETS + "caucasian-male-young.target.gz",
        "ffe69537e53148edff2776204ba48cf3bf1f3cbc72966592c8a562ab80b07333",
    ),
    "muscle.gz": (
        TARGETS + "universal-male-young-maxmuscle-averageweight.target.gz",
        "833caafc302bd9306de494f32ee1bc51d3a2e6641183329b031ac06ef0f4277e",
    ),
    "mh.zip": (
        "https://files.makehumancommunity.org/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip",
        "b542127a8e25547c7c29c19f2d1d2adb9a664c80396ecd694095dbc8028a0107",
    ),
    "wolf.zip": (
        "https://opengameart.org/sites/default/files/Wolf_1.zip",
        "6cc13fea5f2a84956dd213c4ae9bc3550ee3f0aed3776968cc70132302c06798",
    ),
}


def fetch(cache):
    cache.mkdir(parents=True, exist_ok=True)
    for name, (url, checksum) in SOURCES.items():
        path = cache / name
        if not path.exists():
            with urlopen(url, timeout=120) as response:
                data = response.read()
            if hashlib.sha256(data).hexdigest() != checksum:
                raise ValueError(f"Unexpected content from {url}")
            path.write_bytes(data)
        else:
            with path.open("rb") as source:
                if hashlib.file_digest(source, "sha256").hexdigest() != checksum:
                    raise ValueError(f"Unexpected content in {path}")


if __name__ == "__main__":
    fetch(Path(sys.argv[1]))
