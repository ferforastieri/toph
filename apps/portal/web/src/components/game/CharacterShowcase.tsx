"use client";

import { ClassCrest } from "./ClassCrest";
import { useEffect, useRef, useState } from "react";
import { useTranslations } from "next-intl";
import { Link } from "@/i18n/navigation";
import { PrestigeBadge } from "@/components/game/PrestigeBadge";
import { MAX_CHARACTER_LEVEL, classHref, gameClassIds } from "@/components/game/model";
import { buttonStyles } from "@/components/ui/Button";
import { routes } from "@/i18n/routing";

export function CharacterShowcase() {
  const t = useTranslations("Classes");
  const metadata = useTranslations("Metadata");
  const [classIndex, setClassIndex] = useState(0);
  const [level, setLevel] = useState(0);
  const levelRef = useRef(0);
  const classId = gameClassIds[classIndex];

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      const frame = requestAnimationFrame(() => setLevel(80));
      return () => cancelAnimationFrame(frame);
    }

    const timer = window.setInterval(() => {
      levelRef.current += 1;
      if (levelRef.current > MAX_CHARACTER_LEVEL) {
        levelRef.current = 0;
        setClassIndex(index => (index + 1) % gameClassIds.length);
      }
      setLevel(levelRef.current);
    }, 95);
    return () => window.clearInterval(timer);
  }, []);

  const selectClass = (index: number) => {
    setClassIndex(index);
    levelRef.current = 0;
    setLevel(0);
  };

  return (
    <section className="mx-auto w-[min(1240px,100%)] px-6 pb-20 max-[700px]:px-4 max-[700px]:pb-14" aria-labelledby="character-showcase-title">
      <header className="mx-auto max-w-3xl pb-10 text-center">
        <p className="font-toph text-xs uppercase tracking-[.24em] text-[#9be2b5]">{t("chooseAria")}</p>
        <h1 id="character-showcase-title" className="toph-page-heading mt-4">{metadata("charactersPageTitle")}</h1>
        <p className="mx-auto mt-5 max-w-2xl leading-7 text-[#d4dfd7]">{metadata("charactersPageDescription")}</p>
      </header>

      <div className="grid grid-cols-[minmax(0,.82fr)_minmax(380px,1.18fr)] items-center gap-10 max-[900px]:grid-cols-1">
        <div className="max-[900px]:order-2 max-[900px]:text-center">
          <p className="text-xs uppercase tracking-[.2em] text-[#d6bd78]">{t(`items.${classId}.role`)}</p>
          <h2 className="mt-3 font-toph text-[clamp(3rem,6vw,6rem)] leading-[.82] text-[#f5f0dc]">{t(`items.${classId}.name`)}</h2>
          <p className="mt-4 font-toph text-xl text-[#e5cd8a]">{t(`items.${classId}.epithet`)}</p>
          <p className="mt-6 max-w-xl text-lg leading-8 text-[#c7d5cc] max-[900px]:mx-auto">{t(`items.${classId}.summary`)}</p>

          <dl className="mt-8 grid grid-cols-2 border-y border-[#a58a52]/70 text-left max-[520px]:grid-cols-1">
            {[[t("range"), t(`items.${classId}.range`)], [t("rhythm"), t(`items.${classId}.rhythm`)], [t("specialty"), t(`items.${classId}.specialty`)], [t("level", { level }), `${level}/${MAX_CHARACTER_LEVEL}`]].map(([term, value]) => (
              <div className="border-b border-r border-[#a58a52]/35 p-4" key={term}><dt className="text-[.62rem] uppercase tracking-[.16em] text-[#9be2b5]">{term}</dt><dd className="mt-1 text-lg text-[#f0ead8]">{value}</dd></div>
            ))}
          </dl>

          <div className="mt-8 grid max-w-xl grid-cols-2 gap-3 max-[900px]:mx-auto max-[520px]:grid-cols-1">
            <Link className={`${buttonStyles("primary")} !min-w-0 !px-4`} href={classHref(t(`slugs.${classId}`))}>{t("meet")}</Link>
            <Link className={`${buttonStyles("ghost")} !min-w-0 !px-4`} href={routes.register}>{t("choose")}</Link>
          </div>
        </div>

        <div className="character-showcase__stage relative grid min-h-[560px] place-items-center max-[900px]:min-h-[460px] max-[520px]:min-h-[360px]">
          <span className="character-showcase__glow absolute size-[72%] rounded-full" aria-hidden="true" />
          <span className="character-showcase__ring absolute size-[76%] rotate-45 border border-[#d9c478]/55" aria-hidden="true" />
          <span className="character-showcase__ring character-showcase__ring--reverse absolute size-[90%] rounded-full border border-[#8bcba7]/35" aria-hidden="true" />
          <PrestigeBadge key={classId} classId={classId} className="character-showcase__crest relative z-10 w-full max-w-[530px]" level={level} selected priority />
        </div>
      </div>

      <div className="mx-auto mt-10 flex w-full max-w-5xl flex-nowrap items-start justify-start gap-2 overflow-x-auto px-2 pb-5 lg:justify-center" role="group" aria-label={t("chooseAria")}>
        {gameClassIds.map((item, index) => (
          <button
            className="toph-choice grid w-[88px] shrink-0 place-items-center gap-1 py-2 focus-visible:outline-offset-[-3px] sm:w-[108px]"
            type="button"
            key={item}
            aria-label={t("showEvolution", { name: t(`items.${item}.name`) })}
            aria-pressed={item === classId}
            title={t(`items.${item}.name`)}
            onClick={() => selectClass(index)}
          >
            <ClassCrest className="size-[76px] sm:size-[92px]" classId={item} tier="gold" selected={item === classId} />
            <span className="text-xs font-semibold uppercase tracking-[.04em]">{t(`items.${item}.name`)}</span>
          </button>
        ))}
      </div>
    </section>
  );
}
