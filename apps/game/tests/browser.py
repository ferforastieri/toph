"""Local integration test; creates a player in a disposable development realm."""

import argparse
import json
import secrets
import string
from pathlib import Path

from playwright.sync_api import sync_playwright


def exercise(context, screenshot, archetype="archer"):
    name = "Test" + "".join(secrets.choice(string.ascii_lowercase) for _ in range(8))
    password = secrets.token_urlsafe(20) + "Aa3!"
    registration = context.request.post(
        "/api/auth/register",
        data={
            "userName": name,
            "password": password,
            "turnstileToken": "development-bypass",
        },
    )
    assert registration.ok, f"Registration failed: HTTP {registration.status}"
    context.clear_cookies()
    page = context.new_page()
    page.set_default_timeout(120_000)
    errors = []
    page.on("pageerror", lambda error: errors.append(error.name))
    page.on(
        "console",
        lambda m: (
            errors.append(m.text[:120])
            if m.text.startswith(("ERROR:", "SCRIPT ERROR:"))
            else None
        ),
    )
    page.goto("/pt/entrar")
    page.fill("[name=userName]", name)
    page.fill("[name=password]", password)
    page.click("form button[type=submit]")
    page.wait_for_url("**/pt/conta")
    page.set_viewport_size({"width": 320, "height": 680})
    page.fill("[name=name]", name)
    assert page.locator("[name=archetype]").count() == 9
    page.locator(f"label:has([name=archetype][value={archetype}])").click()
    page.locator(f"#personagens article [data-crest={archetype}]").wait_for()
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    assert page.locator("header .toph-mobile-nav__trigger").is_visible()
    page.click("#personagens button[type=submit]")
    hero = page.locator("[name=character]").input_value()
    page.get_by_role("button", name="Novo viajante").click()
    other = name + "b"
    page.fill("[name=name]", other)
    page.click("#personagens button[type=submit]")
    page.locator(f'.character-hud h3:text-is("{other}")').wait_for()
    assert page.locator("[name=character]").input_value() != hero
    page.locator("summary:has-text('Agendar exclusão')").click()
    page.fill("[name=confirmation]", other)
    page.locator("form:has([name=confirmation]) button").click()
    restore = page.get_by_role("button", name="Cancelar exclusão")
    restore.wait_for()
    assert page.locator("[name=character]").count() == 0
    restore.click()
    page.locator("[name=character]").wait_for(state="attached")
    page.locator(f'button[aria-pressed]:has(strong:text-is("{name}"))').click()
    assert page.locator("[name=character]").input_value() == hero
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.set_viewport_size({"width": 1280, "height": 800})

    def check_hud(in_game=False):
        panel = page.locator("[data-player-hud]" if in_game else ".character-hud")
        panel.wait_for()
        assert panel.locator("h3").text_content() == name
        level = panel.locator(
            'span[aria-label="Nível 1"]' if in_game else ".prestige-badge__level"
        )
        assert (
            level.text_content() == "1"
            and level.locator("svg.level-number > g").count() == 1
        )
        crest = panel.locator(f'[data-crest="{archetype}"][data-order="bronze"]')
        assert crest.evaluate(
            """async (node, archetype) => {
            const images = Array.from(node.querySelectorAll("img"));
            await Promise.all(images.map(image => image.decode()));
            return ["prestige/bronze", `classes/${archetype}`].every(layer =>
                images.some(image => image.getAttribute("src") === `/media/${layer}.svg`));
        }""",
            archetype,
        )
        if in_game:
            assert panel.get_attribute("data-level") == "1"
            assert (
                page.locator(
                    "main .jade-card, main .toph-button, main .character-hud"
                ).count()
                == 0
            )
        for label in ("Vida", "Mana"):
            assert (
                panel.get_by_role("meter", name=label).get_attribute("aria-valuenow")
                == "100"
            )
        assert panel.evaluate("node => node.scrollWidth <= node.clientWidth + 1")

    check_hud()
    if screenshot:
        page.mouse.move(1, 799)
        page.screenshot(path=Path(screenshot).with_suffix(".conta.jpg"), full_page=True)
        page.locator(".character-hud").screenshot(
            path=Path(screenshot).with_suffix(".ficha.png")
        )

    def position(frame):
        return next(
            (
                p["y"]
                for p in json.loads(frame).get("players", [])
                if p["characterId"] == hero
            ),
            None,
        )

    entries = []

    def record(frame):
        if json.loads(frame)["type"] == "entered_world":
            entries.append(position(frame))

    page.on(
        "websocket",
        lambda ws: ws.on("framereceived", record) if ws.url.endswith("/ws") else None,
    )

    def join(click):
        entries.clear()
        with page.expect_websocket(lambda ws: ws.url.endswith("/ws")) as connection:
            click()
        socket = connection.value
        page.wait_for_selector("#toph-game")
        page.wait_for_selector("main:has(canvas) section", state="hidden")
        check_hud(in_game=True)
        assert len(entries) == 1
        return socket, entries[0]

    socket, start = join(
        lambda: page.click("form:has([name=character]) button[type=submit]")
    )
    assert start == 0 and "/pt/jogar?" in page.url and "ticket" not in page.url
    print("Entered Solmar")
    if screenshot:
        page.mouse.move(1, 799)
        page.screenshot(path=screenshot)
    page.keyboard.press("m")
    page.locator("[data-player-hud]").wait_for(state="hidden")
    if screenshot:
        page.screenshot(path=Path(screenshot).with_suffix(".mapa.jpg"))
    page.keyboard.press("Escape")
    check_hud(in_game=True)
    assert not page.locator("dialog[open]").count()
    world_map = page.get_by_role("button", name="Mapa do mundo")
    world_map.click()
    page.locator("[data-player-hud]").wait_for(state="hidden")
    world_map.focus()
    page.keyboard.press("Escape")
    check_hud(in_game=True)
    assert not page.locator("dialog[open]").count()
    page.keyboard.press("Escape")
    page.locator("dialog[open]").wait_for()
    page.keyboard.press("Escape")
    page.locator("dialog[open]").wait_for(state="hidden")
    world_map.click()
    page.locator("[data-player-hud]").wait_for(state="hidden")
    world_map.click()
    check_hud(in_game=True)
    print("Account and in-game gauges, class crest and world map verified")
    # Wait on the authoritative position, even on a slow software renderer.
    with socket.expect_event(
        "framereceived", lambda frame: (position(frame) or 0) < -17.6
    ):
        page.keyboard.down("w")
    with socket.expect_event(
        "framesent", lambda frame: json.loads(frame).get("dy") == 0
    ):
        page.keyboard.up("w")
    stopped = socket.wait_for_event(
        "framereceived", predicate=lambda frame: position(frame) is not None
    )
    assert -18.1 < position(stopped) < -17.6
    print("Stopped at the fountain:", position(stopped))

    page.route("**/api/game-tickets", lambda r: r.fulfill(status=503, json={}), times=1)
    page.reload()
    page.wait_for_selector("main:has(canvas) [role=alert]")
    canvas = page.locator("#toph-game").element_handle()
    socket, restored = join(lambda: page.click("main:has(canvas) section button"))
    assert canvas.evaluate("node => node === document.querySelector('#toph-game')")
    assert restored == position(stopped)
    # Cross the southern bridge past the former world boundary.
    with socket.expect_event(
        "framereceived", lambda frame: (position(frame) or 0) > 135
    ):
        page.keyboard.down("s")
    with socket.expect_event(
        "framesent", lambda frame: json.loads(frame).get("dy") == 0
    ):
        page.keyboard.up("s")
    print("Crossed the bridge towards Maréa")
    page.get_by_role("button", name="Configurações").click()
    page.get_by_role("link", name="Sair do reino").click()
    page.wait_for_url("**/pt/conta")
    assert not errors, f"Client errors: {errors[:5]}"
    print("Retry, persistence and return to account verified")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=3000)
    parser.add_argument("--chromium")
    parser.add_argument(
        "--system-gl",
        action="store_true",
        help="Run Chromium with the system OpenGL driver and a display",
    )
    parser.add_argument("--screenshot")
    parser.add_argument("--archetype", choices=("archer", "warrior"), default="archer")
    args = parser.parse_args()
    with sync_playwright() as play:
        driver = (
            ["--use-angle=gl", "--ignore-gpu-blocklist"]
            if args.system_gl
            else ["--use-angle=swiftshader-webgl", "--enable-unsafe-swiftshader"]
        )
        browser = play.chromium.launch(
            executable_path=args.chromium,
            headless=not args.system_gl,
            args=[*driver, "--disable-gpu-compositing"],
        )
        ctx = browser.new_context(
            base_url=f"http://localhost:{args.port}",
            viewport={"width": 1280, "height": 800},
            locale="pt-BR",
        )
        exercise(ctx, args.screenshot, args.archetype)
        browser.close()
