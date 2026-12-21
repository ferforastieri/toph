"use client";

import { useLocale, useTranslations } from "next-intl";
import { useParams } from "next/navigation";
import { Link, usePathname } from "@/i18n/navigation";
import { localeDetails, routing, type Locale } from "@/i18n/routing";
import { cn } from "@/lib/cn";
import { gameClassIds, type GameClassId } from "@/components/game/model";

function Pennant({ locale }: { locale: Locale }) {
  return (
    <svg aria-hidden="true" viewBox="0 0 36 32" className="h-5 w-6 shrink-0 drop-shadow-sm">
      <path d="M2 2H34V17Q33 24 18 30Q3 24 2 17Z" stroke="#ffde94" strokeWidth="2"
        fill={locale === "pt" ? "#078451" : locale === "en" ? "#fff9de" : "#bd2334"} />
      {locale === "pt" ? <>
        <path d="M4 14L18 5L32 14L18 24Z" fill="#ffdf46"/>
        <circle cx="18" cy="14" r="5.5" fill="#153178"/>
        <path d="M13 13Q18 12 23 16" fill="none" stroke="white" strokeWidth="1.4"/>
      </> : locale === "en" ? <>
        <path d="M3 5H33M3 10H33M3 15H33M4 20H32M10 25H26" stroke="#b82842" strokeWidth="2.6"/>
        <path d="M3 3H18V16H3Z" fill="#1f3971"/>
        <path d="M10 4L11 8L16 9L11 10L10 15L9 10L4 9L9 8Z" fill="#fff9db"/>
      </> : <>
        <path d="M3 8H33V17L31 20H5L3 17Z" fill="#ffc13d"/>
        <path d="M10 11H17V16L14 18L10 16Z" fill="#9e2839" stroke="#ffefd4"/>
      </>}
    </svg>
  );
}
const classSlugs: Record<Locale, Record<GameClassId, string>> = {
  pt: { warrior: "guerreiro", guardian: "guardiao", thief: "ladino", priest: "sacerdote", wizard: "mago", archer: "arqueiro", idoll: "idol", magician: "magician" },
  en: { warrior: "warrior", guardian: "guardian", thief: "thief", priest: "priest", wizard: "wizard", archer: "archer", idoll: "idol", magician: "magician" },
  es: { warrior: "guerrero", guardian: "guardian", thief: "picaro", priest: "sacerdote", wizard: "mago", archer: "arquero", idoll: "idolo", magician: "magician" },
};

export function LocaleSwitcher({ mobile = false }: { mobile?: boolean }) {
  const locale = useLocale() as Locale;
  const pathname = usePathname();
  const params = useParams<{ slug?: string }>();
  const t = useTranslations("LocaleSwitcher");
  const hrefFor = (targetLocale: Locale) => {
    if (pathname !== "/classes/[slug]") return pathname;
    const classId = gameClassIds.find(id => classSlugs[locale][id] === params.slug);
    return {
      pathname: "/classes/[slug]" as const,
      params: { slug: classId ? classSlugs[targetLocale][classId] : params.slug ?? "" },
    };
  };

  if (mobile) {
    return (
      <div className="grid w-full grid-cols-3 gap-1" role="group" aria-label={t("label")}>
        {routing.locales.map(item => {
          return (
            <Link
              className="toph-button grid min-h-12 place-items-center px-3 font-toph text-[.68rem] font-semibold uppercase text-[#e8eadc] [text-shadow:0_2px_2px_#041b16] hover:text-white focus-visible:text-white"
              href={hrefFor(item) as never}
              locale={item}
              key={item}
              title={t(item)}
            >
              <span className="flex items-center justify-center gap-2" aria-hidden="true">
                <Pennant locale={item} />
                <span>{localeDetails[item].countryCode}</span>
              </span>
              <span className="sr-only">{t(item)}</span>
            </Link>
          );
        })}
      </div>
    );
  }

  return (
    <div className="toph-nav-dropdown relative z-50 w-[180px]" aria-label={t("label")}>
      <button
        className="toph-button grid min-h-10 w-full place-items-center px-8 font-toph text-[.6rem] font-semibold uppercase tracking-[.035em] text-[#e8eadc] [text-shadow:0_2px_2px_#041b16] hover:text-white focus-visible:text-white"
        type="button"
        aria-haspopup="menu"
        title={t(locale)}
      >
        <span className="relative flex w-full min-w-0 items-center justify-center leading-none">
          <span className="absolute left-0"><Pennant locale={locale} /></span>
          <span className="min-w-0 truncate text-center">{localeDetails[locale].countryCode}</span>
          <span className="absolute right-0 text-[.52rem] text-[#cdb573]" aria-hidden="true">◆</span>
        </span>
      </button>

      <div className="toph-nav-menu absolute left-1/2 top-[38px] z-50 w-[230px] justify-items-center pt-5" role="menu">
        {routing.locales.map(item => {
          return (
            <Link
              className={cn(
                "toph-button flex min-h-[48px] w-[220px] items-center justify-center gap-3 px-8 text-center font-toph text-[.57rem] font-semibold uppercase tracking-[.035em] text-[#e8eadc] [text-shadow:0_2px_2px_#041b16] hover:text-white focus-visible:text-white",
                locale === item && "text-white",
              )}
              href={hrefFor(item) as never}
              locale={item}
              key={item}
              role="menuitem"
              aria-current={locale === item ? "page" : undefined}
              title={t(item)}
            >
              <Pennant locale={item} />
              <span className="truncate">{localeDetails[item].label}</span>
            </Link>
          );
        })}
      </div>
    </div>
  );
}
