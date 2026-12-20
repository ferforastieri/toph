"use client";

import { useTranslations } from "next-intl";
import { useCharacters } from "@/app/api/_react-query/characters/get-characters";
import { useGameServers } from "@/app/api/_react-query/game-servers/get-game-servers";
import { useRouter } from "@/i18n/navigation";
import { routes } from "@/i18n/routing";
import { Button, buttonStyles } from "@/components/ui/Button";

export function Play() {
  const t = useTranslations("Play");
  const router = useRouter();
  const characters = useCharacters();
  const realms = useGameServers();
  const travelers = characters.data?.filter(c => !c.deletionScheduledAt) ?? [];
  const available = realms.data?.filter(s => s.available) ?? [];
  if (characters.isLoading || realms.isLoading) return <p role="status">{t("loading")}</p>;
  if (characters.isError || realms.isError) return (
    <Button type="button" onClick={() => { void characters.refetch(); void realms.refetch(); }}>
      {t("retry")}
    </Button>
  );
  if (!travelers.length) return <a className={buttonStyles()} href="#personagens">{t("create")}</a>;
  if (!available.length) return <p role="status">{t("maintenance")}</p>;
  const select = "max-w-full rounded border border-ancient-gold/60 bg-abyss px-3 py-2 text-base text-moonsteel";
  return (
    <form className="mt-5 flex flex-wrap items-center gap-3" onSubmit={event => {
      event.preventDefault();
      const data = new FormData(event.currentTarget);
      router.push({ pathname: routes.play, query: {
        character: String(data.get("character")), server: String(data.get("server")),
      } });
    }}>
      <select className={select} name="character" aria-label={t("character")}>
        {travelers.map(c => <option value={c.id} key={c.id}>{c.name} · {t("level", { level: c.level })}</option>)}
      </select>
      <select className={select} name="server" aria-label={t("server")}>
        {available.map(s => <option value={s.id} key={s.id}>{s.name} · {s.region}</option>)}
      </select>
      <Button type="submit" variant="primary">{t("action")}</Button>
    </form>
  );
}
