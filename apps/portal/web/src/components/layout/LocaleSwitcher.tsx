"use client";

import { useLocale, useTranslations } from "next-intl";
import { useParams } from "next/navigation";
import { useEffect, useId, useRef, useState } from "react";
import { Link, usePathname } from "@/i18n/navigation";
import { localeDetails, routing, type Locale } from "@/i18n/routing";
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
  pt: { warrior: "guerreiro", guardian: "guardiao", thief: "ladino", priest: "sacerdote", wizard: "mago", archer: "arqueiro", idoll: "idol", magician: "magician", soldier: "soldado" },
  en: { warrior: "warrior", guardian: "guardian", thief: "thief", priest: "priest", wizard: "wizard", archer: "archer", idoll: "idol", magician: "magician", soldier: "soldier" },
  es: { warrior: "guerrero", guardian: "guardian", thief: "picaro", priest: "sacerdote", wizard: "mago", archer: "arquero", idoll: "idolo", magician: "magician", soldier: "soldado" },
};

export function LocaleSwitcher({ mobile = false }: { mobile?: boolean }) {
  const locale = useLocale() as Locale;
  const pathname = usePathname();
  const params = useParams<{ slug?: string }>();
  const t = useTranslations("LocaleSwitcher");
  const [open, setOpen] = useState(false);
  const picker = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const listId = useId();
  useEffect(() => {
    if (!open) return;
    const dismiss = (event: Event) => {
      if (!picker.current?.contains(event.target as Node)) setOpen(false);
    };
    document.addEventListener("pointerdown", dismiss);
    document.addEventListener("focusin", dismiss);
    return () => {
      document.removeEventListener("pointerdown", dismiss);
      document.removeEventListener("focusin", dismiss);
    };
  }, [open]);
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
              className="toph-nav-item grid min-h-12 place-items-center px-2"
              aria-current={locale === item ? "page" : undefined}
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
    <div ref={picker} className="relative" onKeyDown={event => {
      if (event.key === "Escape" && open) {
        setOpen(false);
        trigger.current?.focus();
      }
    }}>
      <button
        className="flex min-h-11 items-center justify-center gap-1.5"
        ref={trigger}
        type="button"
        aria-expanded={open}
        aria-controls={listId}
        aria-label={`${t("label")}: ${t(locale)}`}
        onClick={() => setOpen(!open)}
        title={t(locale)}
      >
        <Pennant locale={locale} />
        {localeDetails[locale].countryCode}
        <span className={`h-3 w-4 bg-[url('/media/controls/chevron.svg')] bg-contain bg-center bg-no-repeat ${open ? "" : "rotate-180"}`} aria-hidden="true" />
      </button>

      <div id={listId} hidden={!open} className="absolute bottom-full left-0 z-40 w-52 rounded-lg border border-ancient-gold/75 bg-abyss p-1 shadow-xl">
        {routing.locales.map(item => {
          return (
            <Link
              className="flex min-h-11 items-center gap-3 rounded px-3 text-sm text-moonsteel hover:bg-emerald-deep aria-[current=page]:text-jade-light"
              href={hrefFor(item) as never}
              locale={item}
              key={item}
              onClick={() => setOpen(false)}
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
