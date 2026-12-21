"use client";

import Image from "next/image";
import { useState } from "react";
import { useFormatter, useTranslations } from "next-intl";
import { useNews, type Article } from "@/app/api/_react-query/news";
import type { Locale } from "@/i18n/routing";
import { Button } from "@/components/ui/Button";

type Editor = { edit: (item: Article) => void; remove: (item: Article) => void; busy: boolean };

export function NewsList({ locale, editor }: { locale: Locale; editor?: Editor }) {
  const [page, setPage] = useState(1);
  const news = useNews(locale, page);
  const t = useTranslations("News");
  const format = useFormatter();
  const items = news.data?.items ?? [];
  const compact = "min-h-11! min-w-0! px-7! py-2!";
  return (
    <div className="min-w-0 text-center" aria-busy={news.isFetching}>
      {news.isPending ? <p role="status">{t("loading")}</p> : news.isError ? (
        <div role="alert">
          <p className="mb-3">{t("error")}</p>
          <Button className={compact} onClick={() => news.refetch()}>{t("retry")}</Button>
        </div>
      ) : !items.length ? <p className="text-balance text-xl" role="status">{t("empty")}</p> : (
        <div className={editor ? "grid gap-4" : "news-grid"}>
          {items.map(item => (
            <article className={editor ? "border-t border-ancient-gold/50 pt-4 text-left wrap-anywhere" : "news-article toph-glass-card"} key={item.id}>
              {!editor && <Image className="aspect-[2.4] w-full object-cover" src={`/media/landing/${item.scene}.webp`} width={1920} height={1080} alt="" unoptimized />}
              <div className={editor ? "" : "p-3 sm:p-5"}>
                <p className="text-sm font-medium text-jade-light">{item.category} · <time dateTime={item.publishedAt}>{format.dateTime(new Date(item.publishedAt), { dateStyle: "medium" })}</time></p>
                <h3 className="mt-2 font-display text-xl leading-snug font-semibold text-[#fff3d0]">{item.title}</h3>
                {editor ? (
                  <div className="mt-2 flex flex-wrap gap-2">
                    <Button className={compact} disabled={editor.busy} onClick={() => editor.edit(item)}>{t("edit")}</Button>
                    <Button className={compact} disabled={editor.busy} variant="danger" onClick={() => editor.remove(item)}>{t("remove")}</Button>
                  </div>
                ) : (
                  <div className="mt-3 text-lg leading-relaxed whitespace-pre-wrap">
                    {item.body.length <= 240 ? <p>{item.body}</p> : (
                      <details className="group">
                        <summary className="cursor-pointer list-none">
                          <span className="line-clamp-3 group-open:hidden">{item.body}</span>
                          <span className="mt-3 block text-base text-ancient-gold group-open:hidden">{t("read")} ↓</span>
                          <span className="hidden text-base text-ancient-gold group-open:block">{t("collapse")} ↑</span>
                        </summary>
                        <p>{item.body}</p>
                      </details>
                    )}
                  </div>
                )}
              </div>
            </article>
          ))}
        </div>
      )}
      {(page > 1 || news.data?.hasMore) && (
        <div className="mt-5 flex flex-wrap items-center justify-center gap-3">
          <Button className={compact} disabled={page === 1 || news.isFetching} onClick={() => setPage(page - 1)}>{t("newer")}</Button>
          <span aria-live="polite">{page}</span>
          <Button className={compact} disabled={!news.data?.hasMore || news.isFetching} onClick={() => setPage(page + 1)}>{t("older")}</Button>
        </div>
      )}
    </div>
  );
}
