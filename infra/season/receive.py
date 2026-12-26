#!/usr/bin/python3 -I
"""Root-owned SSH receiver. No shell commands, unit files or secrets in a release."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import tarfile
import tempfile
import time
from urllib.request import urlopen

BASE = Path("/srv/toph")
CURRENT = Path("/opt/toph")
PENDING = BASE / "pending"
SERVICES = ("toph-api", "toph-game", "toph-download", "toph-web")
LIMIT = 512 * 1024 * 1024
GAME = "portal/public/game/"
BINS = {"bin/toph-" + name for name in ("api", "game", "download", "portal")}
REQUIRED = BINS | {GAME + name for name in (
    "revision.txt", "region.json", "toph-game.js", "toph-game_bg.wasm", "TophLauncher.exe")}


def unpack(archive, dest, sha):
    seen = set()
    with tarfile.open(fileobj=archive, mode="r:") as tar:
        for item in tar:
            name = item.name
            if item.isdir():
                continue
            if (not item.isfile() or item.issparse() or name in seen or
                    (name not in BINS and not name.startswith("portal/public/")) or
                    any(p.startswith(".") or not p for p in name.split("/")) or
                    name.endswith((".pem", ".key", ".env")) or len(seen) >= 5000):
                raise ValueError("unexpected release member")
            path = dest / name
            path.parent.mkdir(mode=0o755, parents=True, exist_ok=True)
            with tar.extractfile(item) as src, path.open("xb") as out:
                shutil.copyfileobj(src, out)
            path.chmod(0o755 if name in BINS else 0o644)
            seen.add(name)
    if not REQUIRED <= seen or any(not (dest / n).stat().st_size for n in REQUIRED):
        raise ValueError("incomplete release")
    if (dest / GAME / "revision.txt").read_text().strip() != sha:
        raise ValueError("wrong revision")


def systemctl(*args):
    subprocess.run(["systemctl", *args], stdin=subprocess.DEVNULL, check=True, timeout=90)


def healthy():
    deadline = time.monotonic() + 60
    while time.monotonic() < deadline:
        try:
            for port in (8080, 8081, 8082, 3000):
                route, expected = ("/api/health", "healthy") if port == 3000 else ("/health/ready", "ready")
                with urlopen(f"http://127.0.0.1:{port}{route}", timeout=2) as response:
                    if json.load(response)["status"] != expected:
                        raise ValueError("not ready")
            return
        except (OSError, ValueError, KeyError):
            time.sleep(2)
    raise RuntimeError("readiness failed")


def switch(target):
    systemctl("stop", *SERVICES)
    if not target:
        CURRENT.unlink(missing_ok=True)
        return
    link = CURRENT.with_name("toph.next")
    link.unlink(missing_ok=True)
    link.symlink_to(target)
    link.replace(CURRENT)
    systemctl("start", *SERVICES)
    healthy()


def finish(action, sha):
    tx = json.loads(PENDING.read_text())
    if sha != tx["sha"]:
        raise ValueError("stale deployment")
    expired = time.time() >= tx["deadline"]
    if action == "expire" and not expired:
        return
    if action == "confirm" and not expired:
        try:
            healthy()
        except Exception:
            switch(tx["previous"])
            PENDING.unlink()
            raise
    else:
        switch(tx["previous"])
        print("Reverted unconfirmed release", sha)
    PENDING.unlink()
    if action == "confirm" and expired:
        raise RuntimeError("confirmation expired")


def activate(sha, digest, stream):
    if PENDING.exists() or (CURRENT.exists() and not CURRENT.is_symlink()):
        raise RuntimeError("pending deployment or unmanaged installation")
    subprocess.run(["/usr/local/lib/toph/preflight.sh"], stdin=subprocess.DEVNULL, check=True, timeout=45)
    if CURRENT.is_symlink():
        with urlopen("http://127.0.0.1:8080/v1/game-servers", timeout=5) as response:
            servers = json.load(response)
        if not servers or any(server["available"] for server in servers):
            raise RuntimeError("put all realms in maintenance before publishing")
    with tempfile.TemporaryFile(dir=BASE) as archive:
        checksum = hashlib.sha256()
        while chunk := stream.read(1024 * 1024):
            if archive.tell() + len(chunk) > LIMIT:
                raise ValueError("oversize release")
            checksum.update(chunk)
            archive.write(chunk)
        if checksum.hexdigest() != digest:
            raise ValueError("corrupt release")
        archive.seek(0)
        target = Path(tempfile.mkdtemp(prefix=sha + "-", dir=BASE))
        try:
            unpack(archive, target, sha)
        except Exception:
            shutil.rmtree(target)
            raise
    target.chmod(0o755)
    previous = str(CURRENT.resolve(strict=True)) if CURRENT.is_symlink() else ""
    state = {"sha": sha, "previous": previous, "deadline": time.time() + 300}
    tmp = PENDING.with_suffix(".new")
    tmp.write_text(json.dumps(state))
    tmp.replace(PENDING)
    try:
        switch(target)
    except Exception:
        finish("rollback", sha)
        raise


def main():
    if sys.argv[1:2] == ["check"]:
        if Path(sys.argv[3]).stat().st_size > LIMIT:
            raise ValueError("oversize release")
        with tempfile.TemporaryDirectory() as dest, open(sys.argv[3], "rb") as src:
            unpack(src, Path(dest), sys.argv[2])
        return
    os.umask(0o022)
    signal.alarm(480)
    with (BASE / "lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        if sys.argv[1:] == ["expire"]:
            if PENDING.exists():
                finish("expire", json.loads(PENDING.read_text())["sha"])
            return
        line = sys.stdin.buffer.readline(160).decode("ascii")
        if re.fullmatch(r"activate [a-f0-9]{40} [a-f0-9]{64}\n", line):
            _, sha, digest = line.split()
            activate(sha, digest, sys.stdin.buffer)
        elif re.fullmatch(r"(confirm|rollback) [a-f0-9]{40}\n", line):
            finish(*line.split())
        else:
            raise ValueError("invalid request")


if __name__ == "__main__":
    main()
