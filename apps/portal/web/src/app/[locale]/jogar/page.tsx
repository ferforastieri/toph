import { redirect } from "@/i18n/navigation";
import { routes } from "@/i18n/routing";
import { getLocale } from "next-intl/server";
import { Game } from "./Game";

export const metadata = { title: "Solmar", robots: { index: false, follow: false } };

export default async function PlayPage({ searchParams }: {
  searchParams: Promise<{ server?: string; character?: string }>;
}) {
  const { server, character } = await searchParams;
  if (typeof server !== "string" || typeof character !== "string" || !server || !character) {
    return redirect({ href: routes.client, locale: await getLocale() });
  }
  return <Game server={server} character={character} />;
}
