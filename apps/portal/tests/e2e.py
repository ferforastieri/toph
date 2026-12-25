#!/usr/bin/env python3
"""Fluxo real do portal Rust + cliente Bevy + servidor de jogo Lightyear.

Pré-requisitos: portal em http://127.0.0.1:3000, API, servidor de jogo e
SurrealDB reais (compartilhando o banco), `public/game` compilado e Playwright
instalado. Exemplo:
    uv run --with playwright python apps/portal/tests/e2e.py --out /tmp/toph-e2e

O Chromium do CI roda com SwiftShader (rasterização por CPU): em 1280x800 o
frame leva ~1,7 s, então as capturas visuais de desktop são feitas nesse
tamanho e os testes funcionais de teclado/toque usam viewports menores, onde o
cliente mantém o passo de 60 Hz dentro da janela de input do Lightyear.
"""
import argparse
import os
import time
from pathlib import Path

from playwright.sync_api import sync_playwright

CHROME = os.environ.get(
    "TOPH_CHROME",
    "/var/lib/openbot/.cache/ms-playwright/chromium-1259/chrome-linux64/chrome",
)
BASE = os.environ.get("TOPH_TEST_URL", "http://127.0.0.1:3000")
ARGS = [
    "--no-sandbox",
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--ignore-gpu-blocklist",
    "--enable-webgl",
]


def wait_game(page) -> None:
    """The portal overlay is hidden by the Bevy client after auth or an error."""
    page.wait_for_function(
        "() => { const el = document.getElementById('toph-game-overlay');"
        " return !el || getComputedStyle(el).display === 'none'; }",
        timeout=90000,
    )
    page.wait_for_timeout(4000)


def create_account_and_character(page, user: str, password: str) -> None:
    stamp = user.removeprefix("e2e")
    page.goto(BASE + "/pt", wait_until="networkidle")
    page.screenshot(path=str(OUT / "01-home.png"))

    page.goto(BASE + "/pt/criar-conta", wait_until="networkidle")
    page.fill('input[name="userName"]', user)
    page.fill('input[name="password"]', password)
    page.fill('input[name="passwordConfirmation"]', password)
    page.click('button[type="submit"]')
    page.wait_for_url("**/pt/conta", timeout=20000)
    page.wait_for_load_state("networkidle")

    page.goto(BASE + "/pt/conta?novo=1&classe=warrior", wait_until="networkidle")
    page.fill('input[name="name"]', f"Heroi{stamp}")
    page.click('form.acc-creator button[type="submit"]')
    page.wait_for_url("**/pt/conta?char=*", timeout=20000)
    page.wait_for_load_state("networkidle")
    page.screenshot(path=str(OUT / "02-account.png"))


def login(page, user: str, password: str, *, new_page_shots: bool = False) -> None:
    page.goto(BASE + "/pt/entrar", wait_until="networkidle")
    page.fill('input[name="userName"]', user)
    page.fill('input[name="password"]', password)
    page.click('button[type="submit"]')
    page.wait_for_url("**/pt/conta", timeout=20000)
    page.wait_for_load_state("networkidle")
    if new_page_shots:
        page.screenshot(path=str(OUT / "07-account-mobile.png"))


def enter_game(page) -> None:
    page.click('form.acc-play button[type="submit"]')
    page.wait_for_load_state("domcontentloaded")
    wait_game(page)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", default="/tmp/toph-e2e")
    global OUT
    OUT = Path(parser.parse_args().out)
    OUT.mkdir(parents=True, exist_ok=True)
    stamp = str(int(time.time()))[-6:]
    user = f"e2e{stamp}"
    password = "senhae2eforte123"

    with sync_playwright() as p:
        browser = p.chromium.launch(executable_path=CHROME, args=ARGS)
        errors: list[str] = []

        # 1. Desktop visual flow at full size (Bevy world, HUD, menu, map).
        ctx = browser.new_context(viewport={"width": 1280, "height": 800})
        page = ctx.new_page()
        page.set_default_timeout(60000)
        page.on("pageerror", lambda e: errors.append(f"desktop: {e}"))
        create_account_and_character(page, user, password)
        enter_game(page)
        page.screenshot(path=str(OUT / "03-game.png"))

        page.mouse.click(640, 420)
        page.keyboard.press("Escape")
        page.wait_for_timeout(2500)
        page.screenshot(path=str(OUT / "05-menu.png"))
        page.keyboard.press("Escape")
        page.wait_for_timeout(2500)
        page.keyboard.press("KeyM")
        page.wait_for_timeout(2500)
        page.screenshot(path=str(OUT / "06-map.png"))
        page.keyboard.press("KeyM")
        page.wait_for_timeout(1500)
        ctx.close()

        # 2. Mobile visual flow at 390x844 (responsive HUD and touch controls).
        mobile = browser.new_context(
            viewport={"width": 390, "height": 844},
            device_scale_factor=1,
            is_mobile=True,
            has_touch=True,
        )
        mp = mobile.new_page()
        mp.set_default_timeout(60000)
        mp.on("pageerror", lambda e: errors.append(f"mobile: {e}"))
        mp.goto(BASE + "/pt", wait_until="networkidle")
        mp.screenshot(path=str(OUT / "07-home-mobile.png"))
        login(mp, user, password, new_page_shots=True)
        enter_game(mp)
        mp.screenshot(path=str(OUT / "08-mobile-game.png"))
        mobile.close()

        # 3. Desktop gameplay: real keyboard input moves and is confirmed by the
        # authoritative server. Smaller viewport keeps SwiftShader fast enough
        # for the 60 Hz client timeline to stay within the server input window.
        play_ctx = browser.new_context(viewport={"width": 480, "height": 300})
        gp = play_ctx.new_page()
        gp.set_default_timeout(60000)
        gp.on("pageerror", lambda e: errors.append(f"desktop-play: {e}"))
        login(gp, user, password)
        enter_game(gp)
        gp.screenshot(path=str(OUT / "04-game-start.png"))
        gp.mouse.click(240, 150)
        gp.keyboard.down("KeyD")
        gp.wait_for_timeout(3000)
        gp.keyboard.up("KeyD")
        gp.keyboard.down("KeyW")
        gp.wait_for_timeout(3000)
        gp.keyboard.up("KeyW")
        gp.wait_for_timeout(3000)
        gp.screenshot(path=str(OUT / "04-game-moved.png"))
        play_ctx.close()

        # 4. Mobile gameplay: sustained touch on the D-pad moves the character
        # through the same client input path. A 390x460 viewport keeps the
        # mobile layout and touch buttons while SwiftShader stays fast enough.
        touch_ctx = browser.new_context(
            viewport={"width": 390, "height": 460},
            device_scale_factor=1,
            is_mobile=True,
            has_touch=True,
        )
        tp = touch_ctx.new_page()
        tp.set_default_timeout(60000)
        tp.on("pageerror", lambda e: errors.append(f"mobile-touch: {e}"))
        login(tp, user, password)
        enter_game(tp)
        tp.screenshot(path=str(OUT / "09-mobile-touch-start.png"))
        cdp = touch_ctx.new_cdp_session(tp)
        # Center of the "^" D-pad button in the 390x460 narrow layout.
        cdp.send(
            "Input.dispatchTouchEvent",
            {"type": "touchStart", "touchPoints": [{"x": 88, "y": 330}]},
        )
        tp.wait_for_timeout(2200)
        tp.screenshot(path=str(OUT / "09-mobile-touch-holding.png"))
        tp.wait_for_timeout(1300)
        cdp.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})
        tp.wait_for_timeout(3000)
        tp.screenshot(path=str(OUT / "09-mobile-touch-after.png"))
        touch_ctx.close()

        browser.close()

    print(f"user={user} out={OUT} errors={errors[:5]}")
    if errors:
        raise SystemExit(1)


if __name__ == "__main__":
    OUT = Path("/tmp/toph-e2e")
    main()
