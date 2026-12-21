import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { request } from "./http";
import type { Locale } from "@/i18n/routing";

export const scenes = { solmar: "Solmar", aurora: "Aurora", serena: "Serena", corsaria: "Corsária" };
export type NewsInput = { locale: Locale; title: string; category: string; body: string; scene: keyof typeof scenes };
export type Article = NewsInput & { id: string; publishedAt: string };
type NewsPage = { items: Article[]; hasMore: boolean };
type Change = { method: "POST"; article: NewsInput } | { method: "PUT"; id: string; article: NewsInput } | { method: "DELETE"; id: string };

export function useNews(locale: Locale, page: number) {
  return useQuery({
    queryKey: ["news", locale, page],
    queryFn: () => request<NewsPage>(`/api/news?locale=${locale}&page=${page}`),
    staleTime: 0,
    refetchOnWindowFocus: true,
  });
}

export function useChangeNews() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (change: Change) => request(`/api/admin/news${"id" in change ? `/${encodeURIComponent(change.id)}` : ""}`, {
      method: change.method,
      body: "article" in change ? JSON.stringify(change.article) : undefined,
    }),
    onSuccess: () => Promise.all([
      client.invalidateQueries({ queryKey: ["news"] }),
      client.invalidateQueries({ queryKey: ["admin", "audit"] }),
    ]),
  });
}
