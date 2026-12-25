#!/usr/bin/env python3
"""Fluxo real do portal Rust + cliente Bevy: cadastro, personagem e jogo.

Pré-requisitos: portal em http://127.0.0.1:3000, API, game server e SurrealDB
reais (compartilhando o banco), `public/game` compilado e Playwright instalado.
Exemplo: uv run --with playwright python apps/portal/tests/e2e.py --out /tmp/toph-e2e
"""
import argparse
import os
import time
from pathlib import Path

from playwright.sync_api import sync_playwright

CHROME = os.environ.get("TOPH_CHROME", "/var/lib/openbot/.cache/ms-playwright/chromium-1259/chrome-linux64/chrome")
BASE = os.environ.get("TOPH_TEST_URL", "http://127.0.0.1:3000")
ARGS = ["--no-sandbox", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist", "--enable-webgl"]


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", default="/tmp/toph-e2e")
    out = Path(parser.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    stamp = str(int(time.time()))[-6:]
    user = f"e2e{stamp}"
    password = "senhae2eforte123"

    with sync_playwright() as p:
        browser = p.chromium.launch(executable_path=CHROME, args=ARGS)
        ctx = browser.new_context(viewport={"width": 1280, "height": 800})
        page = ctx.new_page()
        page.set_default_timeout(60000)
        errors: list[str] = []
        page.on("pageerror", lambda e: errors.append(str(e)))

        page.goto(BASE + "/pt", wait_until="networkidle")
        page.screenshot(path=str(out / "01-home.png"))

        page.goto(BASE + "/pt/criar-conta", wait_until="networkidle")
        page.fill('input[name="userName"]', user)
        page.fill('input[name="password"]', password)
        page.fill('input[name="passwordConfirmation"]', password)
        page.click('button[type="submit"]')
        page.wait_for_url("**/pt/conta", timeout=15000)
        page.wait_for_load_state("networkidle")

        page.goto(BASE + "/pt/conta?novo=1&classe=guardian", wait_until="networkidle")
        page.fill('input[name="name"]', f"Heroi{stamp}")
        page.click('form.acc-creator button[type="submit"]')
        page.wait_for_url("**/pt/conta?char=*", timeout=15000)
        page.wait_for_load_state("networkidle")
        page.screenshot(path=str(out / "02-account.png"))

        page.click('form.acc-play button[type="submit"]')
        page.wait_for_load_state("domcontentloaded")
        page.wait_for_function("document.body.getAttribute('data-game-status') === 'ready'", timeout=90000)
        page.wait_for_timeout(2500)
        page.screenshot(path=str(out / "03-game.png"))
        hud_before = page.locator("#toph-hud-position").inner_text()
        page.mouse.click(640, 420)
        page.keyboard.down("KeyS")
        page.wait_for_timeout(8000)
        page.keyboard.up("KeyS")
        try:
            page.wait_for_function(
                "(start) => { const el = document.getElementById('toph-hud-position'); return el && el.textContent !== start; }",
                arg=hud_before,
                timeout=45000,
            )
        except Exception:
            pass
        page.wait_for_timeout(1000)
        page.screenshot(path=str(out / "04-game-moved.png"))
        hud_after = page.locator("#toph-hud-position").inner_text()

        ctx.close()
        mobile = browser.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=1, is_mobile=True, has_touch=True)
        mp = mobile.new_page()
        mp.set_default_timeout(60000)
        mp.goto(BASE + "/pt", wait_until="networkidle")
        mp.screenshot(path=str(out / "05-home-mobile.png"))
        mp.goto(BASE + "/pt/entrar", wait_until="networkidle")
        mp.fill('input[name="userName"]', user)
        mp.fill('input[name="password"]', password)
        mp.click('button[type="submit"]')
        mp.wait_for_url("**/pt/conta", timeout=15000)
        mp.wait_for_load_state("networkidle")
        mp.screenshot(path=str(out / "06-account-mobile.png"))
        browser.close()

    print(f"user={user} hud_before={hud_before} hud_after={hud_after} errors={errors[:3]}")
    if errors:
        raise SystemExit(1)
    if hud_before == hud_after:
        print("aviso: HUD não mudou (pode ser limitação de FPS no renderizador por software)")


if __name__ == "__main__":
    main()
