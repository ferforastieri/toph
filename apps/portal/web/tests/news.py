"""Exercise the admin editor and public feed against a local API fixture."""
import argparse
from shutil import which
from urllib.parse import parse_qs, urlparse

from playwright.sync_api import expect, sync_playwright


def exercise(page):
    articles = []
    failing = False

    def api(route):
        req = route.request
        url = urlparse(req.url)
        if url.path == "/api/news":
            if failing:
                return route.fulfill(status=503, json={})
            params = parse_qs(url.query)
            locale = params["locale"][0]
            items = [a for a in articles if a["locale"] == locale]
            offset = 3 * (int(params["page"][0]) - 1)
            return route.fulfill(json={"items": items[offset:offset + 3], "hasMore": len(items) > offset + 3})
        if url.path.startswith("/api/admin/news"):
            if req.method == "POST":
                articles.insert(0, dict(req.post_data_json, id="1", publishedAt="2026-12-21T00:00:00Z"))
                return route.fulfill(status=201, json=articles[0])
            assert url.path == "/api/admin/news/1"
            if req.method == "PUT":
                articles[0].update(req.post_data_json)
            else:
                assert req.method == "DELETE"
                articles.pop()
            return route.fulfill(status=204)
        if url.path == "/api/account":
            return route.fulfill(json={"accountId": 42, "role": "Administrator", "userName": "Editor", "status": "Active"})
        if url.path == "/api/admin/overview":
            return route.fulfill(json={"accounts": 1, "characters": 0, "totalServers": 1, "availableServers": 1})
        if url.path == "/api/admin/accounts":
            return route.fulfill(json={"items": [], "total": 0, "pageSize": 20})
        return route.fulfill(json=[])

    page.route("**/api/**", api)
    page.goto("/pt/administracao")
    editor = page.locator("#news-editor")
    expect(editor.get_by_text("Ainda não há notícias neste idioma.")).to_be_visible()
    expect(editor.get_by_role("button", name="Publicar")).to_be_disabled()
    editor.locator("[name=locale]").select_option("es")
    expect(editor.get_by_text("Ainda não há notícias neste idioma.")).to_be_visible()
    editor.locator("[name=locale]").select_option("pt")
    editor.locator("[name=title]").fill("Aviso de teste")
    editor.locator("[name=category]").fill("Portal")
    editor.locator("[name=scene]").select_option("aurora")
    editor.locator("textarea").fill("<b>Texto simples</b>\n" + "Uma linha. " * 32 + "Fim.")
    editor.get_by_role("button", name="Publicar").click()
    expect(editor.get_by_role("heading", name="Aviso de teste")).to_be_visible()
    assert articles[0]["locale"] == "pt"
    editor.get_by_role("button", name="Editar").click()
    expect(editor.locator("[name=title]")).to_be_focused()
    editor.locator("[name=title]").fill("Aviso atualizado")
    editor.get_by_role("button", name="Salvar alterações").click()
    expect(editor.get_by_role("heading", name="Aviso atualizado")).to_be_visible()
    page.goto("/pt#noticias")
    feed = page.locator("#noticias")
    expect(feed.locator("article h3")).to_have_text("Aviso atualizado")
    expect(feed.locator("article img")).to_have_attribute("src", "/media/landing/aurora.webp")
    feed.locator("summary").press("Enter")
    expect(feed.locator("details p")).to_contain_text("<b>Texto simples</b>")
    expect(feed.locator("details b")).to_have_count(0)
    assert feed.evaluate("e => e.scrollWidth <= e.clientWidth")
    articles.extend(dict(articles[0], id=str(i), title=f"Arquivo {i}") for i in (2, 3, 4))
    page.reload()
    feed.get_by_role("button", name="Anteriores").click()
    expect(feed.locator("article h3")).to_have_text("Arquivo 4")
    feed.get_by_role("button", name="Mais recentes").click()
    expect(feed.locator("article")).to_have_count(3)
    del articles[1:]
    page.goto("/en#noticias")
    expect(feed.get_by_text("No news has been published in this language yet.")).to_be_visible()
    page.goto("/pt/administracao")
    page.once("dialog", lambda dialog: dialog.accept())
    editor.get_by_role("button", name="Excluir").click()
    expect(editor.get_by_text("Notícia excluída.")).to_be_visible()
    assert not articles
    failing = True
    page.goto("/pt#noticias")
    expect(feed.get_by_role("alert")).to_be_visible()
    failing = False
    feed.get_by_role("button", name="Tentar novamente").click()
    expect(feed.get_by_text("Ainda não há notícias neste idioma.")).to_be_visible()


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=3000)
    args = parser.parse_args()
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=which("chromium"))
        for width in (320, 1440):
            page = browser.new_page(base_url=f"http://localhost:{args.port}", reduced_motion="reduce",
                                    viewport={"width": width, "height": 900}, service_workers="block")
            page.set_default_timeout(8000)
            exercise(page)
            page.close()
            print(f"News editor and feed verified at {width}px.")
        browser.close()
