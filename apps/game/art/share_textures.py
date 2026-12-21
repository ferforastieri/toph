"""Move Blender's embedded Solmar textures into the shared glTF material folder."""

import json
import os
from pathlib import Path
import struct


def chunk(kind, data, pad):
    data += pad * (-len(data) % 4)
    return struct.pack("<I4s", len(data), kind) + data


def convert(path, folder=None):
    raw = path.read_bytes()
    magic, version, length, size, kind = struct.unpack_from("<4sIII4s", raw)
    if (magic, version, length, kind) != (b"glTF", 2, len(raw), b"JSON"):
        raise ValueError(f"Expected GLB 2.0: {path}")
    doc = json.loads(raw[20:20 + size])
    binary = raw[28 + size:]
    images = [i for i in doc.get("images", []) if "bufferView" in i]
    if not images:
        return
    extra = set(doc.get("extensionsUsed", [])) - {"KHR_materials_emissive_strength"}
    if len(doc["buffers"]) != 1 or extra or any(
        "sparse" in a for a in doc["accessors"]
    ):
        raise ValueError(f"Only ordinary uncompressed Blender exports supported: {path}")
    folder = folder or path.parent / "materiais"
    folder.mkdir(parents=True, exist_ok=True)
    removed = set()
    for image in images:
        name = image["name"]
        if not name.replace("_", "").isalnum():
            raise ValueError(f"Unexpected texture name: {name}")
        ext = {"image/png": ".png", "image/jpeg": ".jpg"}[image["mimeType"]]
        target = folder / (name + ext)
        index = image.pop("bufferView")
        removed.add(index)
        view = doc["bufferViews"][index]
        offset = view.get("byteOffset", 0)
        data = binary[offset:offset + view["byteLength"]]
        if target.exists() and target.read_bytes() != data:
            raise ValueError(f"Different image with the same name: {target}")
        if not target.exists():
            target.write_bytes(data)
        image["uri"] = Path(os.path.relpath(target, path.parent)).as_posix()

    # Blender interleaves images and vertex data. Rebuild aligned offsets and indices.
    views, remap, content = [], {}, bytearray()
    for index, view in enumerate(doc["bufferViews"]):
        if index in removed:
            continue
        remap[index] = len(views)
        views.append(view)
        offset = view.get("byteOffset", 0)
        content.extend(b"\0" * (-len(content) % 4))
        view["byteOffset"] = len(content)
        content.extend(binary[offset:offset + view["byteLength"]])
    for accessor in doc["accessors"]:
        accessor["bufferView"] = remap[accessor["bufferView"]]
    doc["bufferViews"] = views
    doc["buffers"][0]["byteLength"] = len(content)
    metadata = json.dumps(doc, separators=(",", ":")).encode()
    payload = chunk(b"JSON", metadata, b" ") + chunk(b"BIN\0", content, b"\0")
    path.write_bytes(struct.pack("<4sII", magic, version, len(payload) + 12) + payload)


if __name__ == "__main__":
    client = Path(__file__).parent.parent / "client"
    for source in ("solmar", "atlas"):
        for asset in (client / source).glob("*.glb"):
            if asset.stem not in {"arbusto", "barril", "caixote", "cesto", "lanterna"}:
                convert(asset, client / "solmar/materiais")
