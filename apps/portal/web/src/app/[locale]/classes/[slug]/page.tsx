import { getTranslations } from "next-intl/server";
import { Link } from "@/i18n/navigation";
import { AccountAction } from "@/components/layout/AccountLinks";
import { notFound } from "next/navigation";
import { PortalPage } from "@/components/layout/PortalPage";
import { PrestigeBadge } from "@/components/game/PrestigeBadge";
import { ClassCrestEvolution } from "@/components/game/ClassCrestEvolution";
import { buttonStyles } from "@/components/ui/Button";
import { classHref, gameClassIds } from "@/components/game/model";
import { pageMetadata } from "@/lib/seo";
import { routes, routing } from "@/i18n/routing";
import type { Locale } from "@/i18n/routing";

export async function generateStaticParams() {
  const slugs = await Promise.all(routing.locales.map(async locale => {
    const t = await getTranslations({ locale, namespace: "Classes" });
    return gameClassIds.map(classId => t(`slugs.${classId}`));
  }));
  return [...new Set(slugs.flat())].map(slug => ({ slug }));
}

type Props = { params: Promise<{ locale: Locale; slug: string }> };
export async function generateMetadata({ params }: Props) {
  const { locale, slug } = await params;
  const metadata = await getTranslations({ locale, namespace: "Metadata" });
  const t = await getTranslations({ locale, namespace: "Classes" });
  const gameClass = gameClassIds.map(id => ({ id, slug: t(`slugs.${id}`) })).find(item => item.slug === slug);
  if (!gameClass) return {};
  const localizedSlugs = Object.fromEntries(await Promise.all(routing.locales.map(async item => {
    const translations = await getTranslations({ locale: item, namespace: "Classes" });
    return [item, translations(`slugs.${gameClass.id}`)] as const;
  }))) as Record<Locale, string>;
  const name = t(`items.${gameClass.id}.name`);
  return pageMetadata({
    locale,
    title: metadata("classTitle", { name }),
    description: metadata("classDescription", { name, epithet: t(`items.${gameClass.id}.epithet`), summary: t(`items.${gameClass.id}.summary`) }),
    path: item => classHref(localizedSlugs[item]),
    imageAlt: metadata("socialAlt"),
  });
}

export default async function ClassPage({ params }: Props) {
  const { locale, slug } = await params;
  const t = await getTranslations({ locale, namespace: "Classes" });
  const gameClasses = gameClassIds.map(id => ({ id, slug: t(`slugs.${id}`) }));
  const gameClass = gameClasses.find(item => item.slug === slug);
  if (!gameClass) notFound();
  const field = (id: typeof gameClass.id, key: string) => t(`items.${id}.${key}`);

  const index = gameClasses.findIndex(item => item.id === gameClass.id);
  const previous = gameClasses[(index - 1 + gameClasses.length) % gameClasses.length];
  const next = gameClasses[(index + 1) % gameClasses.length];

  return (
    <PortalPage scene="aurora">
      <div className="mx-auto grid w-[min(1180px,100%)] grid-cols-2 items-center gap-12 max-[850px]:grid-cols-1 max-[850px]:text-center">
        <div>
          <p className="portal-kicker">{t("path")} · {field(gameClass.id, "role")}</p>
          <h1 className="toph-page-heading my-5">{field(gameClass.id, "name")}</h1>
          <p className="font-toph text-[clamp(1.3rem,2.5vw,2rem)] text-[#d6bc7d]">{field(gameClass.id, "epithet")}</p>
          <p className="mt-7 max-w-xl text-lg leading-8 text-[#d7e3d8] max-[850px]:mx-auto">{field(gameClass.id, "summary")}</p>
          <div className="portal-actions max-[850px]:mx-auto">
            <AccountAction className={buttonStyles("primary", true)}>{t("choose")}</AccountAction>
            <Link className={buttonStyles("secondary", true)} href={routes.classes}>{t("viewAll")}</Link>
          </div>
        </div>
        <div className="relative grid min-h-[400px] place-items-center max-[700px]:min-h-[320px]">
          <div className="absolute size-[72%] rotate-45 border border-[#a9dcb9]/20 bg-[#0c4b3c]/16 shadow-[0_0_65px_rgba(40,185,111,.18)]" aria-hidden="true" />
          <PrestigeBadge classId={gameClass.id} className="relative w-full max-w-[540px]" level={110} selected priority />
        </div>
      </div>
      <div className="mx-auto grid w-[min(1100px,100%)] grid-cols-[.9fr_1.1fr] gap-16 max-[1000px]:grid-cols-1 max-[1000px]:gap-12">
        <div>
          <p className="portal-kicker">{t("identity")}</p>
          <h2 className="portal-heading mt-4">{t("following")}</h2>
          <p className="mt-7 text-lg leading-8 text-moonsteel">{field(gameClass.id, "calling")}</p>
        </div>
        <dl className="toph-glass-card grid grid-cols-2 max-[520px]:grid-cols-1">
          {[[t("role"), field(gameClass.id, "role")], [t("range"), field(gameClass.id, "range")], [t("rhythm"), field(gameClass.id, "rhythm")], [t("specialty"), field(gameClass.id, "specialty")]].map(([term, value]) => (
            <div className="border-b border-r border-jade/35 px-4 py-8 last:border-b-0" key={term}>
              <dt className="text-sm uppercase tracking-[.18em] text-[#d6bd78]">{term}</dt>
              <dd className="mt-2 text-xl wrap-anywhere">{value}</dd>
            </div>
          ))}
        </dl>
      </div>
      <section className="text-center">
        <p className="portal-kicker">{t("crestRise")}</p>
        <h2 className="portal-heading mt-4">{t("achievements")}</h2>
        <ClassCrestEvolution classId={gameClass.id} />
      </section>
      <nav className="grid grid-cols-2 border-y border-[#9c8755] bg-abyss/50 text-[#edf1e7]" aria-label={t("otherAria")}>
        <Link className="border-r border-[#9c8755] px-8 py-6 text-left focus-visible:bg-black/20 max-[600px]:px-2" href={classHref(previous.slug)}><span className="text-xs uppercase tracking-[.16em] text-[#d6bd78]">← {t("previous")}</span><strong className="mt-2 block font-display text-[clamp(.9rem,3.4vw,2.5rem)] wrap-anywhere">{field(previous.id, "name")}</strong></Link>
        <Link className="px-8 py-6 text-right focus-visible:bg-black/20 max-[600px]:px-2" href={classHref(next.slug)}><span className="text-xs uppercase tracking-[.16em] text-[#d6bd78]">{t("next")} →</span><strong className="mt-2 block font-display text-[clamp(.9rem,3.4vw,2.5rem)] wrap-anywhere">{field(next.id, "name")}</strong></Link>
      </nav>
    </PortalPage>
  );
}
