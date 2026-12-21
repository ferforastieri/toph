"use client";

import { useRef, useState, type FormEvent } from "react";
import { useLocale, useTranslations } from "next-intl";
import { scenes, useChangeNews, type Article, type NewsInput } from "@/app/api/_react-query/news";
import { routing, type Locale } from "@/i18n/routing";
import { Alert } from "@/components/ui/Alert";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";
import { NewsList } from "./NewsList";

const languages = { pt: "Português", en: "English", es: "Español" };
const blank = { title: "", category: "", body: "", scene: "solmar" } as const;

export function NewsEditor() {
  const t = useTranslations("News");
  const locale = useLocale() as Locale;
  const [article, setArticle] = useState<NewsInput>({ ...blank, locale });
  const [id, setId] = useState<string>();
  const [revision, setRevision] = useState(0);
  const title = useRef<HTMLInputElement>(null);
  const change = useChangeNews();
  const field = "grid min-w-0 gap-1 text-jade-light";

  function reset() {
    setId(undefined);
    setArticle({ ...blank, locale: article.locale });
  }

  function edit(item: Article) {
    change.reset();
    setId(item.id);
    setArticle({ title: item.title, category: item.category, body: item.body, scene: item.scene, locale: item.locale });
    title.current?.focus();
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    change.mutate(id ? { method: "PUT", id, article } : { method: "POST", article }, {
      onSuccess: () => {
        if (!id) setRevision(value => value + 1);
        reset();
      },
    });
  }

  function remove(item: Article) {
    if (window.confirm(t("confirm", { title: item.title }))) {
      change.mutate({ method: "DELETE", id: item.id }, { onSuccess: () => { if (id === item.id) reset(); } });
    }
  }

  return (
    <section id="news-editor" className="jade-card mb-7" aria-labelledby="editor-title">
      <div className="mb-6 flex flex-wrap items-center justify-between gap-3">
        <h2 id="editor-title">{t("heading")}</h2>
        <label className={field}>{t("language")}
          <select className="toph-field" name="locale" disabled={change.isPending || !!id} value={article.locale}
            onChange={e => { change.reset(); setArticle({ ...article, locale: e.target.value as Locale }); }}>
            {routing.locales.map(key => <option value={key} key={key}>{languages[key]}</option>)}
          </select>
        </label>
      </div>
      <div className="grid gap-8 lg:grid-cols-[1.4fr_1fr]">
        <form onSubmit={submit}>
          <fieldset className="grid min-w-0 gap-4" disabled={change.isPending}>
            <label className={field}>{t("title")}
              <Input ref={title} name="title" required maxLength={140} value={article.title} onChange={e => setArticle({ ...article, title: e.target.value })} />
            </label>
            <div className="grid gap-4 sm:grid-cols-2">
              <label className={field}>{t("category")}
                <Input name="category" required maxLength={40} value={article.category} onChange={e => setArticle({ ...article, category: e.target.value })} />
              </label>
              <label className={field}>{t("scene")}
                <select className="toph-field" name="scene" value={article.scene} onChange={e => setArticle({ ...article, scene: e.target.value as NewsInput["scene"] })}>
                  {Object.entries(scenes).map(([key, name]) => <option key={key} value={key}>{name}</option>)}
                </select>
              </label>
            </div>
            <label className={field}>{t("body")}
              <textarea className="toph-field" rows={6} name="body" required maxLength={4000} value={article.body} onChange={e => setArticle({ ...article, body: e.target.value })} />
            </label>
            <div className="flex flex-wrap gap-2">
              <Button type="submit" variant="primary" disabled={!article.title.trim() || !article.body.trim() || !article.category.trim()}>{t(id ? "save" : "publish")}</Button>
              {id && <Button type="button" onClick={() => { reset(); change.reset(); }}>{t("cancel")}</Button>}
            </div>
          </fieldset>
          {change.isPending && <p role="status">{t("saving")}</p>}
          {change.isError && <Alert role="alert">{t("saveError")}</Alert>}
          {change.isSuccess && <Alert role="status" kind="success">{t(change.variables.method === "DELETE" ? "removed" : "saved")}</Alert>}
        </form>
        <NewsList key={`${article.locale}-${revision}`} locale={article.locale} editor={{ edit, remove, busy: change.isPending }} />
      </div>
    </section>
  );
}
