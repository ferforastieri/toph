"""Exercise the local registration form with deterministic Turnstile and API responses."""

import argparse
import secrets
from shutil import which

from playwright.sync_api import expect, sync_playwright

SCRIPT = "https://challenges.cloudflare.com/turnstile/v0/api.js*"
WIDGET = """
window.widgets = [];
window.turnstile = {
  render(element, options) {
    const id = String(widgets.length);
    const box = document.createElement("div");
    box.dataset.widget = id;
    box.style.width = options.size === "compact" ? "150px" : "300px";
    element.append(box);
    widgets.push({box, options});
    return id;
  },
  remove(id) { widgets[id].box.remove(); }
};
"""


def exercise(page):
    sent = []

    def refuse(route):
        sent.append(route.request.post_data_json["turnstileToken"])
        if len(sent) == 1:
            route.fulfill(status=409, json={"error": "account_name_unavailable"})
        else:
            route.fulfill(status=400, json={"error": "turnstile_failed"})

    page.route("**/api/account", lambda route: route.fulfill(status=401, json={}))
    page.route("**/api/auth/register", refuse)
    page.route(SCRIPT, lambda route: route.fulfill(content_type="application/javascript", body=WIDGET))
    page.goto("/pt/criar-conta")
    submit = page.locator("form button[type=submit]")
    expect(page.locator("[data-widget='0']")).to_be_attached()
    expect(submit).to_be_disabled()
    page.get_by_role("tab").first.click()
    page.wait_for_url("**/pt/entrar")
    expect(submit).to_be_enabled()
    page.get_by_role("tab").last.click()
    page.wait_for_url("**/pt/criar-conta")
    expect(page.locator("[data-widget='1']")).to_be_attached()
    assert page.evaluate("widgets[1].options.size") == "compact"
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")

    password = secrets.token_urlsafe(18)
    page.fill("[name=userName]", "Viajante")
    page.fill("[name=password]", password)
    page.fill("[name=passwordConfirmation]", password)
    for index, event in enumerate(["error-callback", "expired-callback", "timeout-callback"], 1):
        page.evaluate("widgets.at(-1).options.callback('temporary')")
        expect(submit).to_be_enabled()
        page.evaluate("event => widgets.at(-1).options[event]('200500')", event)
        if event == "error-callback":
            expect(page.locator("form [role=alert]")).to_contain_text("Cloudflare 200500")
        expect(submit).to_be_disabled()
        page.get_by_role("button", name="Refazer verificação").click()
        expect(page.locator(f"[data-widget='{index + 1}']")).to_be_attached()
        page.evaluate("widgets.at(-2).options.callback('stale')")
        expect(submit).to_be_disabled()
    assert not sent

    for index, message in enumerate(["em uso", "tentativa anterior"], 1):
        page.evaluate("value => widgets.at(-1).options.callback(value)", f"fresh{index}")
        submit.click()
        expect(page.locator("main [role=alert]")).to_contain_text(message)
        expect(page.locator(f"[data-widget='{index + 4}']")).to_be_attached()
        expect(submit).to_be_disabled()
        assert page.input_value("[name=password]") == password
        assert page.input_value("[name=passwordConfirmation]") == password
        assert page.input_value("[name=userName]") == "Viajante"
    assert sent == ["fresh1", "fresh2"]

    page.route(SCRIPT, lambda route: route.abort())
    for path, reload_label in [("pt/criar-conta", "Recarregar página"),
                               ("en/create-account", "Reload page"),
                               ("es/crear-cuenta", "Recargar página")]:
        page.goto(f"/{path}")
        expect(page.get_by_role("button", name=reload_label)).to_be_visible()
        expect(submit).to_be_disabled()
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")


if __name__ == "__main__":
    args = argparse.ArgumentParser()
    args.add_argument("--port", type=int, default=3000)
    args.add_argument("--chromium", default=which("chromium"))
    options = args.parse_args()
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=options.chromium)
        exercise(browser.new_page(base_url=f"http://localhost:{options.port}",
                                  viewport={"width": 320, "height": 740}, service_workers="block"))
        browser.close()
    print("Registration navigation, retries, single-use tokens and script errors verified.")
