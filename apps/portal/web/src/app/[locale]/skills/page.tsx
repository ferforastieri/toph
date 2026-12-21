import { getTranslations } from "next-intl/server";
import { Link } from "@/i18n/navigation";
import { PrestigeBadge } from "@/components/game/PrestigeBadge";
import { classHref, gameClassIds } from "@/components/game/model";
import { PortalPage, PortalIntro } from "@/components/layout/PortalPage";
import { pageMetadata } from "@/lib/seo";
import type { Locale } from "@/i18n/routing";

type Props = { params: Promise<{ locale: Locale }> };

export async function generateMetadata({ params }: Props) {
  const { locale } = await params;
  const t = await getTranslations({ locale, namespace: "Metadata" });
  return pageMetadata({ locale, title: t("skillsPageTitle"), description: t("skillsPageDescription"), path: "/skills", imageAlt: t("socialAlt") });
}

export default async function SkillsPage({ params }: Props) {
  const { locale } = await params;
  const metadata = await getTranslations({ locale, namespace: "Metadata" });
  const classes = await getTranslations({ locale, namespace: "Classes" });
  const navigation = await getTranslations({ locale, namespace: "Navigation" });

  return (
    <PortalPage scene="aurora">
      <PortalIntro kicker={navigation("skills")} title={metadata("skillsPageTitle")} description={metadata("skillsPageDescription")} />
      <div className="mx-auto grid w-[min(1220px,100%)] grid-cols-4 gap-6 max-[1100px]:grid-cols-2 max-[560px]:grid-cols-1">
        {gameClassIds.map(classId => (
          <Link className="toph-glass-card group flex flex-col p-3 text-center" href={classHref(classes(`slugs.${classId}`))} key={classId}>
            <PrestigeBadge classId={classId} className="mx-auto w-full max-w-44" level={30} selected />
            <h2 className="mt-3 font-display text-[clamp(1.2rem,1.7vw,1.65rem)] font-semibold text-[#f4efdc]">{classes(`items.${classId}.name`)}</h2>
            <p className="mt-2 text-xs uppercase tracking-[.14em] text-jade-light">{classes(`items.${classId}.role`)}</p>
            <dl className="mt-5 grid gap-2 border-t border-[#a58a52]/45 pt-4 text-left text-lg">
              <div><dt className="text-sm uppercase tracking-wider text-jade-light">{classes("range")}</dt><dd className="text-[#d4dfd7]">{classes(`items.${classId}.range`)}</dd></div>
              <div><dt className="text-sm uppercase tracking-wider text-jade-light">{classes("rhythm")}</dt><dd className="text-[#d4dfd7]">{classes(`items.${classId}.rhythm`)}</dd></div>
              <div><dt className="text-sm uppercase tracking-wider text-jade-light">{classes("specialty")}</dt><dd className="text-[#d4dfd7]">{classes(`items.${classId}.specialty`)}</dd></div>
            </dl>
          </Link>
        ))}
      </div>
    </PortalPage>
  );
}
