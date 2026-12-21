import { useTranslations } from "next-intl";
import type { Character } from "@/app/api/_react-query/characters/get-characters";
import { PrestigeBadge } from "./PrestigeBadge";

export type HudCharacter = Pick<Character, "name" | "archetype" | "level" | "hpPercent" | "manaPercent">;

function Gauge({ kind, label, value }: { kind: "hp" | "mana"; label: string; value: number }) {
  const percent = Number.isFinite(value) ? Math.min(100, Math.max(0, value)) : null;
  return (
    <div className={`hud-meter hud-${kind}`} aria-label={label}
      role={percent === null ? "group" : "meter"} aria-valuemin={percent === null ? undefined : 0}
      aria-valuemax={percent === null ? undefined : 100} aria-valuenow={percent ?? undefined}>
      <span className="hud-fill" style={{ clipPath: `inset(0 ${100 - (percent ?? 0)}% 0 0)` }} />
      <span className="relative">{kind === "hp" ? "HP" : label}</span>
      <span className="relative">{percent === null ? "—" : `${percent}%`}</span>
    </div>
  );
}

export function CharacterHud({ hero }: { hero: HudCharacter }) {
  const t = useTranslations("Play");
  const classes = useTranslations("Classes");
  return (
    <div className="character-hud">
      <PrestigeBadge classId={hero.archetype} className="hud-crest" level={hero.level} />
      <div className="grid min-w-0 gap-1">
        <div className="flex min-w-0 items-baseline justify-between gap-1 leading-none">
          <h3 className="truncate font-semibold text-[#ffedbf]" title={hero.name}>{hero.name}</h3>
          <span className="text-xs text-[#b7e9cc]">{classes(`items.${hero.archetype}.name`)}</span>
        </div>
        <Gauge kind="hp" label={t("health")} value={hero.hpPercent} />
        <Gauge kind="mana" label={t("mana")} value={hero.manaPercent} />
      </div>
    </div>
  );
}
