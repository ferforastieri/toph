"use client";

import { useTranslations } from "next-intl";
import { useGameServers } from "@/app/api/_react-query/game-servers/get-game-servers";
import { useRouter } from "@/i18n/navigation";
import { routes } from "@/i18n/routing";
import { Button } from "@/components/ui/Button";
import styles from "./account.module.css";

export function Play({ character }: { character: string }) {
  const t = useTranslations("Play");
  const router = useRouter();
  const realms = useGameServers();
  const available = realms.data?.filter(s => s.available) ?? [];
  if (realms.isLoading) return <p role="status">{t("loading")}</p>;
  if (realms.isError) return <Button type="button" onClick={() => void realms.refetch()}>{t("retry")}</Button>;
  if (!available.length) return <p role="status">{t("maintenance")}</p>;
  return (
    <form className={styles.play} onSubmit={event => {
      event.preventDefault();
      const server = String(new FormData(event.currentTarget).get("server"));
      router.push({ pathname: routes.play, query: { character, server } });
    }}>
      <input type="hidden" name="character" value={character} />
      <label className={styles.field}>
        {t("server")}
        <select className="toph-field" name="server" required>
          {available.map(s => <option value={s.id} key={s.id}>{s.name} · {s.region}</option>)}
        </select>
      </label>
      <Button type="submit" variant="primary">{t("action")}</Button>
    </form>
  );
}
