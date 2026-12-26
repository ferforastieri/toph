"""Compile the single-realm production template into service-specific files."""
import base64
import grp
import os
from pathlib import Path
import re
import secrets
import sys

ROOT = Path("/etc/toph")
TEMPLATE = Path(__file__).with_name(".env.production.example")
if not TEMPLATE.exists():
    TEMPLATE = TEMPLATE.parent.parent / TEMPLATE.name
DB = "SURREALDB_"
TICKET = "GAME_TICKET_SIGNING_KEY"
DOWNLOAD = "DOWNLOAD_AUTHORIZATION_SIGNING_KEY"
PASSWORD = DB + "PASSWORD"


def parse(text):
    values = {}
    for line in text.splitlines():
        if not line or line.startswith("#"):
            continue
        name, sep, value = line.partition("=")
        if not sep or name in values or not re.fullmatch("[A-Z_]+[A-Z0-9_]*", name):
            raise ValueError("invalid or duplicate setting")
        values[name] = value
    return values


def validate(values, model):
    if values.keys() != model.keys():
        raise ValueError("unexpected or missing settings")
    for name, value in values.items():
        if "replace-with-" not in model[name]:
            if value != model[name]:
                raise ValueError("unexpected " + name)
        elif "replace-with-" in value or not re.fullmatch(r"[A-Za-z0-9._+/=:-]{8,512}", value):
            raise ValueError("invalid " + name)
    for name in (PASSWORD, TICKET):
        if len(values[name]) < 32 or len(set(values[name])) < 12 or values[name].startswith("dev-"):
            raise ValueError("weak " + name)
    key = base64.b64decode(values[DOWNLOAD], validate=True)
    if len(key) != 32 or len(set(key)) < 12 or len({values[k] for k in (TICKET, DOWNLOAD, PASSWORD)}) != 3:
        raise ValueError("use independent random secrets and a 32-byte download key")
    if not re.fullmatch(r"https://[a-f0-9]{32}\.r2\.cloudflarestorage\.com", values["R2_ENDPOINT"]):
        raise ValueError("invalid R2 endpoint")


def render(values):
    common = {"TOPH_ENVIRONMENT"}
    storage = {k for k in values if k.startswith(DB)}
    primary = {TICKET, "GAME_SERVER_ID", "GAME_SERVER_LOGIN_ENDPOINT"}
    groups = {
        "game": storage | primary | {"GAME_JOURNAL_DIR", "GAME_TLS_CERT", "GAME_TLS_KEY", "GAME_TRANSPORT_ADDR"},
        "api": storage | primary | {DOWNLOAD, "TURNSTILE_SECRET_KEY", "ALLOWED_ORIGINS",
                                     "CLIENT_RELEASE_CHANNEL_URL", "GAME_SERVER_NAME",
                                     "GAME_SERVER_REGION", "GAME_SERVER_AVAILABLE"},
        "download": {DOWNLOAD} | {k for k in values if k.startswith("R2_")},
        "web": {"TOPH_API_INTERNAL_URL", "TOPH_SITE_URL", "TOPH_TURNSTILE_SITE_KEY"},
    }
    files = {service: "".join(f"{k}={values[k]}\n" for k in sorted(names | common))
             for service, names in groups.items()}
    files["db"] = f"SURREAL_USER={values[DB+'USERNAME']}\nSURREAL_PASS={values[PASSWORD]}\n"
    return files


def configure(mode):
    os.umask(0o077)
    source = ROOT / "toph.env"
    template = TEMPLATE.read_text()
    if mode == "init":
        for name in (PASSWORD, TICKET, DOWNLOAD):
            random = base64.b64encode(secrets.token_bytes(32)).decode()
            template = template.replace(parse(template)[name], random)
        with source.open("x") as file:
            file.write(template)
        return
    if source.stat().st_uid or source.stat().st_mode & 0o777 != 0o600:
        raise ValueError("toph.env must be private to root")
    values = parse(source.read_text())
    validate(values, parse(template))
    for service, contents in render(values).items():
        path = ROOT / (service + ".env")
        if mode == "install":
            tmp = path.with_suffix(".new")
            tmp.write_text(contents)
            if service == "api":
                os.chown(tmp, 0, grp.getgrnam("toph").gr_gid)
                tmp.chmod(0o640)
            tmp.replace(path)
        info = path.stat()
        group = grp.getgrnam("toph").gr_gid if service == "api" else 0
        expected = 0o640 if service == "api" else 0o600
        if info.st_uid or info.st_gid != group or info.st_mode & 0o777 != expected:
            raise ValueError("unsafe permissions: " + service)
        if contents != path.read_text():
            raise ValueError("configuration drift: " + service)


if __name__ == "__main__":
    if sys.argv[1:] not in (["init"], ["install"], ["check"]):
        sys.exit("use init, install or check")
    configure(sys.argv[1])
