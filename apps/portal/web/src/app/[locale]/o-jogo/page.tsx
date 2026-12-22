import Image from "next/image";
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
  return pageMetadata({ locale, title: t("gameTitle"), description: t("gameDescription"), path: "/o-jogo", imageAlt: t("socialAlt") });
}

export default async function GamePage({ params }: Props) {
  const { locale } = await params;
  const t = await getTranslations({ locale, namespace: "Game" });
  const pillars = [1, 2, 3].map((item, index) => ({ mark: ["I", "II", "III"][index], title: t(`pillar${item}Title`), text: t(`pillar${item}Text`) }));
  const reconstruction = [[t("accessTitle"), t("accessText")], [t("charactersTitle"), t("charactersText")], [t("worldTitle"), t("worldText")]];
  return (
    <PortalPage scene="solmar">
      <PortalIntro kicker={t("kicker")} title={t("title")} description={t("description")}>
        <div className="portal-actions">
          <Link className={buttonStyles("primary", true)} href={routes.classes}>{t("meetClasses")}</Link>
          <AccountAction className={buttonStyles("secondary", true)}>{t("createAccount")}</AccountAction>
        </div>
      </PortalIntro>
      <section id="sobre" className="scroll-mt-8 text-center">
        <p className="portal-kicker">{t("proposalKicker")}</p>
        <h2 className="portal-heading mx-auto mt-3 max-w-4xl">{t("proposalTitle")}</h2>
        <div className="portal-cards">
          {pillars.map(pillar => (
            <article className="toph-glass-card" id={pillar.mark === "II" ? "skills" : undefined} key={pillar.mark}>
              <span className="font-display text-xl text-ancient-gold">{pillar.mark}</span>
              <h3>{pillar.title}</h3>
              <p>{pillar.text}</p>
            </article>
          ))}
        </div>
      </section>
      <section className="grid items-center gap-10 lg:grid-cols-2">
        <Image className="h-auto w-full border-y border-ancient-gold shadow-xl" src="/media/landing/solmar.webp" alt={t("imageAlt")} width={1920} height={1080} unoptimized />
        <div className="bg-abyss/65 p-5 sm:p-8">
          <p className="portal-kicker">{t("reconstructionKicker")}</p>
          <h2 className="portal-heading mt-3">{t("reconstructionTitle")}</h2>
          {reconstruction.map(([title, text]) => (
            <article className="mt-5 border-l border-ancient-gold pl-5" key={title}>
              <h3 className="font-display text-xl text-ancient-gold">{title}</h3>
              <p className="mt-1 text-lg">{text}</p>
            </article>
          ))}
        </div>
      </section>
      <section className="text-center">
        <p className="portal-kicker">{t("firstStepKicker")}</p>
        <h2 className="portal-heading mt-3">{t("firstStepTitle")}</h2>
        <p className="mx-auto mt-4 max-w-2xl text-balance text-xl">{t("firstStepText")}</p>
        <Link className={`${buttonStyles("primary")} mt-7`} href={routes.classes}>{t("chooseClass")}</Link>
      </section>
    </PortalPage>
  );
}
