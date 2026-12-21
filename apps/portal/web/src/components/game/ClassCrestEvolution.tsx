"use client";

import { useEffect, useState } from "react";
import { Range } from "@/components/ui/Range";
import { useTranslations } from "next-intl";
import { PrestigeBadge } from "@/components/game/PrestigeBadge";
import { LevelNumber } from "./LevelNumber";
import { MAX_CHARACTER_LEVEL, prestigeTierForLevel, prestigeTiers, type GameClassId } from "@/components/game/model";

type Props = { classId: GameClassId };

export function ClassCrestEvolution({ classId }: Props) {
  const classesT = useTranslations("Classes");
  const prestigeT = useTranslations("Prestige");
  const [level, setLevel] = useState(0);
  const [playing, setPlaying] = useState(true);
  const tier = prestigeTierForLevel(level);
  const nextTier = prestigeTiers.find(item => item.level > level);

  useEffect(() => {
    if (!playing) return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      const frame = requestAnimationFrame(() => setLevel(80));
      return () => cancelAnimationFrame(frame);
    }

    const timer = window.setInterval(() => {
      setLevel(current => current >= MAX_CHARACTER_LEVEL ? 0 : current + 1);
    }, 125);
    return () => window.clearInterval(timer);
  }, [playing]);

  const chooseLevel = (value: number) => {
    setPlaying(false);
    setLevel(value);
  };

  return (
    <div className="mx-auto mt-10 grid w-[min(1060px,100%)] grid-cols-[minmax(320px,.9fr)_minmax(320px,1.1fr)] items-center gap-10 text-left max-[780px]:grid-cols-1 max-[780px]:text-center">
      <div className="relative grid min-h-[480px] place-items-center max-[520px]:min-h-[350px]">
        <span className="character-showcase__glow absolute size-[72%] rounded-full" aria-hidden="true" />
        <span className="character-showcase__ring absolute size-[72%] rotate-45 border border-[#d9c478]/55" aria-hidden="true" />
        <span className="character-showcase__ring character-showcase__ring--reverse absolute size-[88%] rounded-full border border-[#8bcba7]/35" aria-hidden="true" />
        <div className="prestige-ritual__reveal relative z-10 grid w-full max-w-[460px] place-items-center" key={tier.id}>
          <span className="prestige-ritual__beam absolute inset-y-[8%] left-1/2 w-[18%] -translate-x-1/2" aria-hidden="true" />
          <PrestigeBadge classId={classId} className="w-full drop-shadow-[0_24px_28px_rgba(1,13,11,.65)]" level={level} selected interpolate={false} />
        </div>
      </div>

      <div className="max-[780px]:mx-auto max-[780px]:max-w-xl">
        <p className="text-xs uppercase tracking-[.18em] text-jade-light">{prestigeT(`tiers.${tier.id}.stage`)}</p>
        <div className="mt-2 flex items-end gap-5 max-[780px]:justify-center">
          <LevelNumber className="block h-[clamp(3rem,6vw,5rem)] drop-shadow-md" value={level} />
          <div className="pb-1">
            <span className="block text-[.62rem] uppercase tracking-[.18em] text-[#9be2b5]">{classesT("level", { level })}</span>
            <h3 className="mt-1 font-toph text-[clamp(2rem,4vw,3.5rem)] leading-none text-[#f4efdc]">{prestigeT(`tiers.${tier.id}.name`)}</h3>
          </div>
        </div>
        <p className="mt-6 text-base leading-7 text-[#d4dfd7]">{prestigeT(`tiers.${tier.id}.description`)}</p>
        <p className="mt-5 text-sm text-[#e5cd8a]">{nextTier ? classesT("nextCrest", { name: prestigeT(`tiers.${nextTier.id}.name`), level: nextTier.level }) : classesT("finalCrest")}</p>

        <label className="mt-8 grid gap-3 text-[.65rem] uppercase tracking-[.15em] text-[#edf3eb]">
          {classesT("chooseLevel")}
          <Range value={level} max={MAX_CHARACTER_LEVEL} onChange={chooseLevel} />
        </label>
        <div className="flex justify-between text-sm text-jade-light" aria-hidden="true"><span>0</span><span>{MAX_CHARACTER_LEVEL}</span></div>
      </div>
    </div>
  );
}
