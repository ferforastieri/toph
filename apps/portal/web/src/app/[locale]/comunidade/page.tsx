import type { Metadata } from "next";
import { getTranslations } from "next-intl/server";
import { Link } from "@/i18n/navigation";
import { AccountAction } from "@/components/layout/AccountLinks";
import { PortalPage, PortalIntro } from "@/components/layout/PortalPage";
import { buttonStyles } from "@/components/ui/Button";
import { pageMetadata } from "@/lib/seo";
import { routes } from "@/i18n/routing";
import type { Locale } from "@/i18n/routing";

type Props = { params: Promise<{ locale: Locale }> };
export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { locale } = await params;
  const t = await getTranslations({ locale, namespace: "Metadata" });
  return pageMetadata({ locale, title: t("communityTitle"), description: t("communityDescription"), path: "/comunidade", index: false, imageAlt: t("socialAlt") });
}

export default async function CommunityPage({ params }: Props) {
  const { locale } = await params;
  const t = await getTranslations({ locale, namespace: "Community" });
  const futureRooms = [[t("guidesTitle"), t("guidesDescription")], [t("clansTitle"), t("clansDescription")], [t("developmentTitle"), t("developmentDescription")]];
  return (
    <PortalPage scene="serena">
      <PortalIntro kicker={t("kicker")} title={t("title")} description={t("description")}>
        <div className="portal-actions">
          <AccountAction className={buttonStyles("primary", true)}>{t("createAccount")}</AccountAction>
          <Link className={buttonStyles("secondary", true)} href={routes.home}>{t("backHome")}</Link>
        </div>
      </PortalIntro>
      <section className="text-center">
        <p className="portal-kicker">{t("doorsKicker")}</p>
        <h2 className="portal-heading mt-3">{t("doorsTitle")}</h2>
        <div className="portal-cards">
          {futureRooms.map(([title, description]) => (
            <article className="toph-glass-card" key={title}>
              <h3>{title}</h3>
              <p>{description}</p>
            </article>
          ))}
        </div>
        <p className="mx-auto mt-9 max-w-2xl text-balance text-lg">{t("notice")}</p>
      </section>
    </PortalPage>
  );
}
