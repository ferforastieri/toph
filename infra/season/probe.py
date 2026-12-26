"""Run outside the VPS. Use Chromium's public trust store, never a certificate pin."""
import json
import re
import socket
import sys
from urllib.parse import urlsplit
from urllib.request import urlopen

SITE = "https://toph.vira.ia.br"
GAME = "toph-game.vira.ia.br"
ENDPOINT = f"https://{GAME}:4433"


def get(url):
    with urlopen(url, timeout=8) as response:
        if response.url != url or response.status != 200:
            raise ValueError("unexpected HTTP response")
        return response.read(1024 * 1024)


def check_http(sha, address):
    for host in (GAME, urlsplit(SITE).hostname, "toph-api.vira.ia.br", "toph-downloads.vira.ia.br"):
        if set(socket.gethostbyname_ex(host)[2]) != {address}:
            raise ValueError("unexpected DNS for " + host)
    if get(SITE + "/game/revision.txt").decode().strip() != sha:
        raise ValueError("wrong portal revision")
    if json.loads(get(SITE + "/api/health")).get("status") != "healthy":
        raise ValueError("portal unhealthy")
    if not get(SITE + "/game/toph-game_bg.wasm").startswith(b"\0asm"):
        raise ValueError("missing WASM")
    if not get(SITE + "/game/TophLauncher.exe").startswith(b"MZ"):
        raise ValueError("missing launcher")
    servers = json.loads(get("https://toph-api.vira.ia.br/v1/game-servers"))
    if not any(s["id"] == "toph-alpha" and s["loginEndpoint"] == ENDPOINT for s in servers):
        raise ValueError("wrong game endpoint")
    channel = json.loads(get("https://toph-downloads.vira.ia.br/channels/alpha.json"))
    for field in ("manifestUrl", "signatureUrl", "filesBaseUrl", "launcherUrl"):
        url = urlsplit(channel[field])
        if url.scheme != "https" or not url.hostname:
            raise ValueError("invalid R2 release URL")
    if (not re.fullmatch("[a-f0-9]{40}", channel["version"]) or not channel["publishedAt"]
            or type(channel["totalSize"]) is not int or channel["totalSize"] <= 0):
        raise ValueError("invalid R2 release channel")


def handshake():
    from playwright.sync_api import sync_playwright

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        page = browser.new_page()
        page.goto(SITE + "/api/health", timeout=10000)
        page.evaluate("""async url => {
            for (let i = 0; i < 2; i++) {
                const transport = new WebTransport(url);
                try {
                    await Promise.race([transport.ready, new Promise((_, reject) =>
                        setTimeout(() => reject(Error("WebTransport timeout")), 10000))]);
                } finally { transport.close(); }
            }
        }""", ENDPOINT)
        browser.close()


if __name__ == "__main__":
    check_http(*sys.argv[1:])
    handshake()
    print("HTTPS, R2 and two external WebTransport handshakes OK")
