"""Check local Cargo dependencies across the three independently built targets."""
from pathlib import Path
import subprocess
import json
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def read_toml(path):
    with path.open("rb") as file:
        return tomllib.load(file)


def layer(path):
    return path.resolve().relative_to(ROOT).parts[0]


def check_workspace(directory):
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version=1", "--locked"],
        cwd=directory,
    ))
    for package in metadata["packages"]:
        origin = Path(package["manifest_path"]).parent
        for dep in package["dependencies"]:
            target = dep.get("path")
            if not target:
                continue
            dest = Path(target)
            if layer(dest) not in {layer(origin), "shared"}:
                raise SystemExit(f"Forbidden dependency: {origin} -> {dest}")
            if layer(origin) == "apps" and layer(dest) == "apps":
                if not dest.is_relative_to(directory):
                    raise SystemExit(f"Apps must communicate via shared contracts: {dest}")
            if origin.parent.name == "crates" and dest.parent.name == "services":
                raise SystemExit(f"Private library depends on a service: {origin} -> {dest}")
    print(f"{directory.relative_to(ROOT)}: {len(metadata['packages'])} packages")


def versions(workspace, names):
    packages = read_toml(workspace / "Cargo.lock")["package"]
    return {name: sorted(p["version"] for p in packages if p["name"] == name)
            for name in names}


if __name__ == "__main__":
    client = ROOT / "apps/game/client"
    for workspace in [ROOT, ROOT / "apps/portal", client]:
        check_workspace(workspace)
    for name in ("bevy", "lightyear"):
        server_versions = versions(ROOT, [name])[name]
        client_versions = versions(client, [name])[name]
        if len(server_versions) != 1 or server_versions != client_versions:
            raise SystemExit(f"{name} mismatch: {server_versions} vs {client_versions}")
        print(f"{name} {server_versions[0]} on client and server")
