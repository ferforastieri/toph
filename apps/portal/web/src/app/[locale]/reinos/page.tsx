"use client";

import { useTranslations } from "next-intl";
import { Link } from "@/i18n/navigation";
import { useGameServers } from "@/app/api/_react-query/game-servers/get-game-servers";
import { PortalPage, PortalIntro } from "@/components/layout/PortalPage";
import { buttonStyles } from "@/components/ui/Button";
import { routes } from "@/i18n/routing";

export default function RealmsPage() {
  const t = useTranslations("Realms");
  const realmSystems = ["clans", "wars", "territories"].map(item => ({ title: t(`${item}Title`), subtitle: t(`${item}Subtitle`), description: t(`${item}Description`) }));
  const servers = useGameServers();

  return (
    <PortalPage scene="corsaria">
      <PortalIntro kicker={t("kicker")} title={t("title")} description={t("description")}>
        <a className={buttonStyles("primary", true)} href="#reinos-disponiveis">{t("view")}</a>
      </PortalIntro>
      <section className="scroll-mt-8 text-center" id="reinos-disponiveis">
        <p className="portal-kicker">{t("availableKicker")}</p>
        <h2 className="portal-heading mt-3">{t("availableTitle")}</h2>
        <div className="mx-auto mt-8 grid max-w-4xl gap-6">
          {servers.data?.map(server => (
            <article className="toph-glass-card flex flex-wrap items-center justify-between gap-4 p-4 text-left wrap-anywhere" key={server.id}>
              <div>
                <p className="portal-kicker">{server.region}</p>
                <h3 className="mt-1 font-display text-2xl text-[#fff3d0]">{server.name}</h3>
                {!server.available && server.maintenanceMessage && <p className="mt-2 text-lg">{server.maintenanceMessage}</p>}
              </div>
              <span className={`font-display font-semibold ${server.available ? "text-jade-light" : "text-[#ffcaab]"}`}>{t(server.available ? "available" : "maintenance")}</span>
            </article>
          ))}
          {servers.isLoading && <p role="status">{t("loading")}</p>}
          {!servers.isLoading && !servers.data?.length && <p className="text-lg" role="status">{t("empty")}</p>}
        </div>
      </section>
      <section className="text-center">
        <p className="portal-kicker">{t("systemsKicker")}</p>
        <h2 className="portal-heading mt-3">{t("systemsTitle")}</h2>
        <p className="mx-auto mt-4 max-w-2xl text-balance text-xl">{t("systemsText")}</p>
        <div className="portal-cards">
          {realmSystems.map(system => (
            <article className="toph-glass-card" key={system.title}>
              <p className="text-base text-jade-light">{system.subtitle}</p>
              <h3>{system.title}</h3>
              <p>{system.description}</p>
            </article>
          ))}
        </div>
        <Link className={`${buttonStyles("primary")} mt-10`} href={routes.community}>{t("followCommunity")}</Link>
      </section>
    </PortalPage>
  );
}
