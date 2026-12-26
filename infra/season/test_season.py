"""No network, root, live credentials or service manager required."""
import base64
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest
from unittest.mock import patch

import configure
import probe
import receive

SHA = "a" * 40
HERE = Path(__file__).parent


def archive(extra=None):
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode="w") as tar:
        for name in receive.REQUIRED:
            entry = tarfile.TarInfo(name)
            entry.size = len(SHA)
            tar.addfile(entry, io.BytesIO(SHA.encode()))
        if extra:
            tar.addfile(extra)
    return data.getvalue()


class Environment(unittest.TestCase):
    def setUp(self):
        self.model = configure.parse((HERE.parent / ".env.production.example").read_text())
        self.env = {k: ("sample-value" if "replace-with" in v else v) for k, v in self.model.items()}
        self.env.update(SURREALDB_PASSWORD="0123456789abcdef" * 2,
                        GAME_TICKET_SIGNING_KEY="abcdef0123456789" * 2,
                        DOWNLOAD_AUTHORIZATION_SIGNING_KEY=base64.b64encode(bytes(range(32))).decode(),
                        R2_ENDPOINT="https://" + "a" * 32 + ".r2.cloudflarestorage.com")

    def test_scopes(self):
        configure.validate(self.env, self.model)
        files = configure.render(self.env)
        self.assertNotIn("SECRET", files["web"])
        self.assertNotIn("SURREAL", files["download"])
        self.assertNotIn("R2_", files["game"])
        self.assertIn("GAME_JOURNAL_DIR=/var/lib/toph-game", files["game"])
        self.assertIn("GAME_SERVER_LOGIN_ENDPOINT=" + probe.ENDPOINT, files["api"])
        self.assertIn("SURREAL_PASS=", files["db"])

    def test_bad_environment(self):
        for k, bad in {"GAME_SERVER_LOGIN_ENDPOINT": "wss://example.org",
                       "GAME_TRANSPORT_ADDR": "127.0.0.1:4433", "GAME_JOURNAL_DIR": "",
                       "TOPH_BIND_ADDR": "0.0.0.0:8080", "TURNSTILE_SECRET_KEY": "",
                       "SURREALDB_ENDPOINT": "memory", "R2_ACCESS_KEY_ID": "replace-with-key",
                       "GAME_TICKET_SIGNING_KEY": "x" * 40, "DOWNLOAD_AUTHORIZATION_SIGNING_KEY": "bad"}.items():
            with self.subTest(name=k), self.assertRaises(ValueError):
                configure.validate(self.env | {k: bad}, self.model)
        with self.assertRaises(ValueError):
            configure.parse("A=a\nA=b")

    def test_tls_identity(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for host in (probe.GAME, "wrong.invalid"):
                subprocess.run(["openssl", "req", "-x509", "-newkey", "ec", "-nodes",
                                "-pkeyopt", "ec_paramgen_curve:prime256v1", "-days", "3",
                                "-subj", "/CN=" + host, "-addext", "subjectAltName=DNS:" + host,
                                "-keyout", host + ".key", "-out", host + ".crt"],
                               check=True, cwd=root, capture_output=True)
            for host, key, expected in [(probe.GAME, probe.GAME, True), (probe.GAME, "wrong.invalid", False),
                                        ("wrong.invalid", "wrong.invalid", False)]:
                cert = (root / (host + ".crt")).read_bytes()
                (root / "fullchain.pem").write_bytes(cert)
                (root / "privkey.pem").write_bytes((root / (key + ".key")).read_bytes())
                result = subprocess.run(["bash", HERE / "tls.sh", "check", root], capture_output=True,
                                        env=dict(os.environ, SSL_CERT_FILE=str(root / "fullchain.pem")))
                self.assertEqual(result.returncode == 0, expected)


class Deployment(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.base = Path(tmp.name)
        self.current = self.base / "active"
        self.previous = self.base / "previous"
        self.previous.mkdir()
        self.current.symlink_to(self.previous)
        self.pending = self.base / "pending"
        self.enterContext(patch.multiple(receive, BASE=self.base, CURRENT=self.current, PENDING=self.pending))
        self.enterContext(patch.object(receive.subprocess, "run"))
        self.healthy = self.enterContext(patch.object(receive, "healthy"))
        self.servers = self.enterContext(patch.object(receive, "urlopen"))
        self.servers.return_value.__enter__.return_value.read.return_value = b'[{"available":false}]'
        self.bundle = archive()
        self.digest = hashlib.sha256(self.bundle).hexdigest()

    def activate(self):
        receive.activate(SHA, self.digest, io.BytesIO(self.bundle))

    def test_activate_confirm(self):
        self.activate()
        self.assertTrue((self.current / "bin/toph-game").is_file())
        with self.assertRaises(ValueError):
            receive.finish("confirm", "b" * 40)
        with self.assertRaises(RuntimeError):
            self.activate()
        receive.finish("confirm", SHA)
        self.assertFalse(self.pending.exists())
        self.assertNotEqual(self.current.resolve(), self.previous)

    def test_rollback_on_probe_failure_or_disconnect(self):
        for action in ("rollback", "expire"):
            self.activate()
            with patch.object(receive.time, "time", return_value=10**11):
                receive.finish(action, SHA)
            self.assertEqual(self.current.resolve(), self.previous)
            self.assertFalse(self.pending.exists())

    def test_first_deployment_failure(self):
        self.current.unlink()
        self.healthy.side_effect = RuntimeError("unhealthy")
        with self.assertRaises(RuntimeError):
            self.activate()
        self.assertFalse(self.current.is_symlink())
        self.assertFalse(self.pending.exists())

    def test_failed_readiness_restores_previous(self):
        self.healthy.side_effect = [RuntimeError("unhealthy"), None]
        with self.assertRaises(RuntimeError):
            self.activate()
        self.assertEqual(self.current.resolve(), self.previous)

    def test_refuse_live_realm_and_corrupt_package(self):
        self.servers.return_value.__enter__.return_value.read.return_value = b'[{"available":true}]'
        with self.assertRaises(RuntimeError):
            self.activate()
        self.servers.return_value.__enter__.return_value.read.return_value = b'[{"available":false}]'
        self.bundle += b"unexpected"
        with self.assertRaises(ValueError):
            self.activate()
        self.assertEqual(self.current.resolve(), self.previous)
        self.healthy.assert_not_called()

    def test_refuse_unsafe_files_and_wrong_revision(self):
        for name in ("../outside", "portal/public/../../escape", "portal/public/.env",
                     "portal/public/key.pem", "portal/public/link", "bin/unknown", None):
            extra = tarfile.TarInfo(name) if name else None
            if name == "portal/public/link":
                extra.type = tarfile.SYMTYPE
                extra.linkname = "/etc/toph"
            with self.subTest(name=name), tempfile.TemporaryDirectory() as tmp, self.assertRaises(ValueError):
                receive.unpack(io.BytesIO(archive(extra)), Path(tmp), SHA if name else "b" * 40)


class ExternalProbe(unittest.TestCase):
    def test_http_contract(self):
        channel = dict.fromkeys(("manifestUrl", "signatureUrl", "filesBaseUrl", "launcherUrl"),
                                "https://downloads.example.org/test")
        channel.update(version=SHA, totalSize=10, publishedAt="2026-01-01T00:00:00Z")
        replies = [(SHA + "\n").encode(), b'{"status":"healthy"}', b"\0asm", b"MZ",
                   json.dumps([{"id": "toph-alpha", "loginEndpoint": probe.ENDPOINT}]).encode(),
                   json.dumps(channel).encode()]
        with patch.object(probe.socket, "gethostbyname_ex", return_value=("", [], ["192.0.2.1"])):
            with patch.object(probe, "get", side_effect=replies):
                probe.check_http(SHA, "192.0.2.1")
            with patch.object(probe, "get", side_effect=replies), self.assertRaises(ValueError):
                probe.check_http("b" * 40, "192.0.2.1")
            with self.assertRaises(ValueError):
                probe.check_http(SHA, "192.0.2.2")
            replies[-1] = json.dumps(channel | {"manifestUrl": "http://example.org"}).encode()
            with patch.object(probe, "get", side_effect=replies), self.assertRaises(ValueError):
                probe.check_http(SHA, "192.0.2.1")


class Runner(unittest.TestCase):
    def test_deploy_protocol(self):
        scenarios = [
            ("success", ["activate", "confirm"]),
            ("obsolete", []),
            ("failed-probe", ["activate", "rollback"]),
            ("main-moved", ["activate", "rollback"]),
            ("lost-ssh", ["activate"]),
        ]
        for scenario, expected in scenarios:
            with self.subTest(scenario=scenario), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                (root / "release.tar").write_bytes(archive())
                (root / "probe/bin").mkdir(parents=True)
                log = root / "requests"
                log.touch()
                scripts = {
                    "git": """
if [[ $SCENARIO == obsolete || ( $SCENARIO == main-moved && -s requests ) ]]; then
    echo stale
else
    echo "$GITHUB_SHA"
fi""",
                    "ssh": """
[[ -z ${SSH_KEY:-} && -z ${HOST_KEY:-} ]] || exit 2
read -r command revision hash
[[ $revision == "$GITHUB_SHA" ]] || exit 3
if [[ $command == activate ]]; then
    [[ $(sha256sum | cut -d' ' -f1) == "$hash" ]] || exit 4
fi
echo "$command" >> requests
[[ $SCENARIO != lost-ssh ]]""",
                    "probe/bin/python": '[[ $SCENARIO != failed-probe ]]',
                }
                for name, body in scripts.items():
                    path = root / name
                    path.write_text("#!/bin/bash\n" + body + "\n")
                    path.chmod(0o700)
                env = dict(PATH=tmp + ":/usr/bin:/bin", SCENARIO=scenario, RUNNER_TEMP=tmp,
                           GITHUB_SHA=SHA, VPS_IP="192.0.2.1", SSH_KEY="fake", HOST_KEY="fake")
                result = subprocess.run(["bash", HERE.resolve() / "deploy.sh"], cwd=root, env=env)
                self.assertEqual(result.returncode == 0, scenario == "success")
                self.assertEqual(log.read_text().splitlines(), expected)
