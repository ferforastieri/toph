"""Validate the runtime files and emit a portable, region-specific CDN index."""
import hashlib
import json
from pathlib import Path
import struct
import sys
import tomllib

SIGNATURES = {
    ".glb": b"glTF\x02\0\0\0",
    ".ktx2": b"\xabKTX 20\xbb\r\n\x1a\n",
    ".ogg": b"OggS",
    ".wav": b"RIFF",
    ".ttf": b"\0\x01\0\0",
}


def validate(path, data):
    if path.suffix == ".txt":
        if not data.decode().strip():
            raise ValueError(f"Empty credits: {path}")
        return
    if not data.startswith(SIGNATURES[path.suffix]):
        raise ValueError(f"Unexpected format: {path}")
    if path.suffix == ".wav" and data[8:12] != b"WAVE":
        raise ValueError(f"Invalid WAV: {path}")
    if path.suffix == ".glb":
        length, chunk, kind = struct.unpack_from("<II4s", data, 8)
        scene = json.loads(data[20:20 + chunk])
        if length != len(data) or kind != b"JSON" or not scene.get("scenes"):
            raise ValueError(f"Invalid GLB: {path}")
        for part in scene.get("buffers", []) + scene.get("images", []):
            if "uri" in part and not part["uri"].startswith("data:"):
                raise ValueError(f"External GLB dependency: {path}")


def build(root, source):
    spec = tomllib.loads(source.read_text())
    assets = root / "assets"
    licenses = {}
    for group in spec["groups"]:
        credit = group["license"]
        if not credit.startswith("LICENSES/") or not credit.endswith(".txt"):
            raise ValueError(f"Missing license: {credit}")
        licenses[credit] = credit
        for name in group["files"]:
            if name in licenses or Path(name).suffix not in SIGNATURES:
                raise ValueError(f"Duplicate or unsupported asset: {name}")
            licenses[name] = credit
    actual = {p.relative_to(assets).as_posix() for p in assets.rglob("*") if p.is_file()}
    if actual != licenses.keys():
        raise ValueError(f"Missing or undeclared assets: {actual ^ licenses.keys()}")
    files = []
    for name, credit in sorted(licenses.items()):
        path = assets / name
        if not path.resolve().is_relative_to(assets.resolve()):
            raise ValueError(f"Path outside bundle: {name}")
        data = path.read_bytes()
        validate(path, data)
        files.append(dict(path="assets/" + name, license="assets/" + credit,
                          bytes=len(data), sha256=hashlib.sha256(data).hexdigest()))
    total = sum(f["bytes"] for f in files)
    sizes = {}
    for renderer, path in [("webgl2", root), ("webgpu", root / "webgpu")]:
        if renderer == "webgpu" and not path.exists():
            continue
        size = total + sum((path / f).stat().st_size for f in ("toph-game.js", "toph-game_bg.wasm"))
        sizes[renderer] = size
    index = json.dumps(dict(region=spec["region"], files=files, renderers=sizes), indent=2)
    for renderer, size in sizes.items():
        print(f"{renderer}: {size + len(index)} bytes including credits and index")
        if size + len(index) > spec["max_download_bytes"]:
            raise ValueError(f"Download exceeds budget: {renderer}")
    (root / "region.json").write_text(index)


if __name__ == "__main__":
    build(Path(sys.argv[1]), Path(sys.argv[2]))
