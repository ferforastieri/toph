"""Check portal artwork, keyboard controls and layout with local fixture data."""

import argparse
from shutil import which

from playwright.sync_api import expect, sync_playwright


def check_width(page):
    page.evaluate("document.fonts.ready")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    for element in page.locator(".toph-field, .toph-button, .toph-choice, .toph-range, .toph-nav-item, .toph-class-option").all():
        if element.is_visible() and not element.evaluate("e => e.closest('.overflow-x-auto') !== null"):
            assert element.evaluate("""e => {
                const bounds = e.getBoundingClientRect();
                return bounds.left >= -1 && bounds.right <= innerWidth + 1;
            }"""), element.inner_text()


def exercise(page):
    page.goto("/pt", wait_until="networkidle")
    choices = page.locator("#classes [aria-pressed]")
    expect(choices).to_have_count(8)
    for choice in choices.all():
        choice.press("Enter")
        expect(choice).to_have_attribute("aria-pressed", "true")
        icon = choice.locator("img").get_attribute("src")
        badge = page.locator(".prestige-ritual [data-crest]")
        expect(badge.locator(f'img[src="{icon}"]')).to_have_count(1)
        badge.evaluate("e => Promise.all([...e.querySelectorAll('img')].map(i => i.decode()))")
    for path in ("/pt", "/pt/classes/arqueiro"):
        page.goto(path, wait_until="networkidle")
        level = page.get_by_role("slider")
        expect(level).to_be_visible()
        level.press("Home")
        level.press("ArrowRight")
        expect(level).to_have_value("1")
        expect(page.locator('.prestige-ritual__reveal [data-level="1"]')).to_be_visible()
        core = page.locator(".prestige-ritual__reveal .crest-core")
        tint = "e => getComputedStyle(e, '::after').backgroundImage"
        bronze = core.evaluate(tint)
        level.press("End")
        expect(level).to_have_value("110")
        expect(page.locator('.prestige-ritual__reveal [data-level="110"]')).to_be_visible()
        assert bronze != "none" and core.evaluate(tint) not in ("none", bronze)
        check_width(page)

    page.route("**/api/account", lambda r: r.fulfill(json={
        "accountId": 1, "userName": "Teste", "role": "Player", "status": "Active",
    }))
    page.route("**/api/characters", lambda r: r.fulfill(json=[{
        "id": "1", "name": "Valente", "archetype": "archer", "gender": "male",
        "level": 80, "hpPercent": 100, "manaPercent": 100,
        "createdAt": "2026-01-01T00:00:00Z", "deletionScheduledAt": None,
    }]))
    page.route("**/api/game-servers", lambda r: r.fulfill(json=[
        {"id": str(i), "name": f"Teste {i}", "region": "BR", "available": True}
        for i in (1, 2)
    ]))
    page.goto("/pt/conta", wait_until="networkidle")
    select = page.get_by_role("combobox")
    expect(select).to_have_value("1")
    select.focus()
    page.keyboard.press("Alt+ArrowDown")
    page.keyboard.press("ArrowDown")
    page.keyboard.press("Enter")
    expect(select).to_have_value("2")
    assert select.evaluate("s => new FormData(s.form).get('server')") == "2"
    check_width(page)
    page.get_by_role("button", name="Novo viajante").click()
    hero = page.locator('input[name="archetype"]:checked')
    hero.press("ArrowRight")
    expect(page.locator("article [data-crest]")).to_have_attribute("data-crest", hero.input_value())
    page.locator('[name="name"]').fill("Mistral")
    page.keyboard.press("Tab")
    page.keyboard.press("ArrowRight")
    expect(page.locator('[name="gender"][value="female"]')).to_be_checked()
    check_width(page)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=3000)
    parser.add_argument("--chromium", default=which("chromium"))
    args = parser.parse_args()
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=args.chromium)
        for width, scale in [(320, 2), (960, 1), (1440, 1)]:
            page = browser.new_page(base_url=f"http://localhost:{args.port}",
                                    viewport={"width": width, "height": 900},
                                    device_scale_factor=scale, reduced_motion="reduce",
                                    service_workers="block")
            page.set_default_timeout(8000)
            exercise(page)
            page.close()
            print(f"Class art, level, realm and character controls verified at {width}px.")
        browser.close()
