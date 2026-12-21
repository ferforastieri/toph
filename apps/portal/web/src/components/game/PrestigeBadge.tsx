import { ClassCrest } from "./ClassCrest";
import { LevelNumber } from "./LevelNumber";
import { useTranslations } from "next-intl";
import type { CSSProperties } from "react";
import { MAX_CHARACTER_LEVEL, prestigeBlendForLevel, prestigeTierForLevel } from "@/components/game/model";

type PrestigeBadgeProps = {
  classId: string;
  level: number;
  selected?: boolean;
  interpolate?: boolean;
  className?: string;
  priority?: boolean;
};

export function PrestigeBadge({ classId, level, selected = false, interpolate = true, className = "", priority = false }: PrestigeBadgeProps) {
  const prestigeT = useTranslations("Prestige");
  const classesT = useTranslations("Classes");
  const normalizedLevel = Math.max(0, Math.min(MAX_CHARACTER_LEVEL, Math.floor(level)));
  const blend = prestigeBlendForLevel(normalizedLevel);
  const tier = prestigeTierForLevel(normalizedLevel);
  const visibleTier = interpolate ? blend.from : tier;
  const initialBrightness = normalizedLevel < 10 ? 0.85 + blend.progress * 0.15 : 1;
  const style = { "--crest-light": initialBrightness } as CSSProperties;

  return (
    <div
      className={`prestige-badge relative aspect-square shrink-0 ${className}`}
      data-level={normalizedLevel}
      data-tier={tier.id}
      style={style}
      aria-label={`${prestigeT(`tiers.${tier.id}.name`)}, ${classesT("level", { level: normalizedLevel })}`}
    >
      <ClassCrest classId={classId} tier={visibleTier.id} selected={selected} priority={priority}
        className={`absolute inset-0 size-full ${initialBrightness < 1 ? "brightness-[var(--crest-light)]" : ""}`} />
      {interpolate && blend.to.id !== blend.from.id && (
        <ClassCrest classId={classId} tier={blend.to.id} selected={selected}
          className="absolute inset-0 size-full" opacity={blend.progress} />
      )}
      <span className="prestige-badge__plate absolute inset-0" aria-hidden="true" />
      <LevelNumber className="prestige-badge__level" value={normalizedLevel} />
    </div>
  );
}
