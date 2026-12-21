"""Local integration test; creates a player in a disposable development realm."""

import argparse
import json
import secrets
import string

from playwright.sync_api import sync_playwright


def exercise(context, screenshot):
    name = "Test" + "".join(secrets.choice(string.ascii_lowercase) for _ in range(8))
    password = secrets.token_urlsafe(20) + "Aa3!"
    registration = context.request.post("/api/auth/register", data={
        "userName": name, "password": password, "turnstileToken": "development-bypass",
    })
    assert registration.ok, f"Registration failed: HTTP {registration.status}"
    context.clear_cookies()
    page = context.new_page()
    page.set_default_timeout(120_000)
    errors = []
    page.on("pageerror", lambda error: errors.append(error.name))
    page.on("console", lambda m: errors.append(m.text[:120]) if m.text.startswith(
        ("ERROR:", "SCRIPT ERROR:")) else None)
    page.goto("/pt/entrar")
    page.fill("[name=userName]", name)
    page.fill("[name=password]", password)
    page.click("form button[type=submit]")
    page.wait_for_url("**/pt/conta")
    page.fill("[name=name]", name)
    page.locator("[name=archetype][value=archer]").evaluate("el => el.click()")
    page.click("#personagens button[type=submit]")
    hero = page.locator("[name=character]").input_value()

    def check_hud(in_game=False):
        panel = page.locator("[data-player-hud]" if in_game else ".character-hud")
        panel.wait_for()
        assert panel.locator("h3").text_content() == name
        assert panel.locator("img").first.get_attribute("src").endswith("/bronze/archer.png")
        if in_game:
            assert panel.get_attribute("data-level") == "1"
            assert page.locator("main .jade-card, main .toph-button, main .character-hud").count() == 0
        for label in ("Vida", "Mana"):
            assert panel.get_by_role("meter", name=label).get_attribute("aria-valuenow") == "100"
        assert panel.evaluate("node => node.scrollWidth <= node.clientWidth + 1")

    check_hud()

    def position(frame):
        return next((p["y"] for p in json.loads(frame).get("players", [])
                     if p["characterId"] == hero), None)

    entries = []

    def record(frame):
        if json.loads(frame)["type"] == "entered_world":
            entries.append(position(frame))

    page.on("websocket", lambda ws: ws.on("framereceived", record) if ws.url.endswith("/ws") else None)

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

    socket, start = join(lambda: page.click("form:has([name=character]) button[type=submit]"))
    assert start == 0 and "/pt/jogar?" in page.url and "ticket" not in page.url
    print("Entered Solmar")
    if screenshot:
        page.mouse.move(1, 799)
        page.screenshot(path=screenshot)
    page.keyboard.press("m")
    page.locator("[data-player-hud]").wait_for(state="hidden")
    page.keyboard.press("Escape")
    check_hud(in_game=True)
    world_map = page.get_by_role("button", name="Mapa do mundo")
    world_map.click()
    page.locator("[data-player-hud]").wait_for(state="hidden")
    world_map.click()
    check_hud(in_game=True)
    print("Account and in-game gauges, class crest and world map verified")
    # Wait on the authoritative position, even on a slow software renderer.
    with socket.expect_event("framereceived", lambda frame: (position(frame) or 0) < -17.6):
        page.keyboard.down("w")
    with socket.expect_event("framesent", lambda frame: json.loads(frame).get("dy") == 0):
        page.keyboard.up("w")
    stopped = socket.wait_for_event("framereceived", predicate=lambda frame: position(frame) is not None)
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
    with socket.expect_event("framereceived", lambda frame: (position(frame) or 0) > 135):
        page.keyboard.down("s")
    with socket.expect_event("framesent", lambda frame: json.loads(frame).get("dy") == 0):
        page.keyboard.up("s")
    print("Crossed the bridge towards Maréa")
    page.click("main:has(canvas) a")
    page.wait_for_url("**/pt/conta")
    assert not errors, f"Client errors: {errors[:5]}"
    print("Retry, persistence and return to account verified")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=3000)
    parser.add_argument("--chromium")
    parser.add_argument("--screenshot")
    args = parser.parse_args()
    with sync_playwright() as play:
        browser = play.chromium.launch(executable_path=args.chromium,
                                       args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
        ctx = browser.new_context(base_url=f"http://localhost:{args.port}",
                                  viewport={"width": 1280, "height": 800}, locale="pt-BR")
        exercise(ctx, args.screenshot)
        browser.close()
