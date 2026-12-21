import Image from "next/image";
import { useTranslations } from "next-intl";
import { prestigeTierForLevel } from "@/components/game/model";
import type { HudCharacter } from "@/components/game/CharacterHud";
import styles from "./player.module.css";

// One instance, above the game canvas. The ends of both tracks curve back into the crest.
const life = "M82 41H365Q350 45 342 56Q334 64 319 64H82Z";
const magic = "M83 69H331Q321 70 312 81Q305 89 287 89H83Z";

function Inlays() {
  return (
    <defs>
      <linearGradient id="gilt" x2=".12" y2="1">
        <stop stopColor="#fff4be"/><stop offset=".18" stopColor="#bd8139"/>
        <stop offset=".39" stopColor="#ffe2a2"/><stop offset=".56" stopColor="#84502a"/>
        <stop offset=".76" stopColor="#ffdb86"/><stop offset="1" stopColor="#805028"/>
      </linearGradient>
      <linearGradient id="blade" x2=".6" y2="1">
        <stop stopColor="#fff5da"/><stop offset=".4" stopColor="#f3cc78"/>
        <stop offset=".53" stopColor="#794421"/><stop offset="1" stopColor="#ecd391"/>
      </linearGradient>
      <linearGradient id="titleInk">
        <stop stopColor="#061e20"/><stop offset=".78" stopColor="#072329" stopOpacity=".93"/>
        <stop offset="1" stopColor="#071d25" stopOpacity="0"/>
      </linearGradient>
      <radialGradient id="deepJade" cx=".48" cy=".38" r=".66">
        <stop stopColor="#378776"/><stop offset=".59" stopColor="#0d463e"/>
        <stop offset=".87" stopColor="#051d20"/><stop offset="1" stopColor="#010d14"/>
      </radialGradient>
      <linearGradient id="ruby" x2="0" y2="1">
        <stop stopColor="#801024"/><stop offset=".18" stopColor="#ff7274"/>
        <stop offset=".26" stopColor="#e1394c"/><stop offset=".68" stopColor="#920e28"/>
        <stop offset=".92" stopColor="#e2323b"/><stop offset="1" stopColor="#ffa56c"/>
      </linearGradient>
      <linearGradient id="sapphire" x2="0" y2="1">
        <stop stopColor="#132568"/><stop offset=".17" stopColor="#75deff"/>
        <stop offset=".28" stopColor="#1999e8"/><stop offset=".7" stopColor="#163895"/>
        <stop offset="1" stopColor="#53d9fd"/>
      </linearGradient>
      <path id="feather" d="M55 107Q13 103 3 42Q16 59 27 62Q24 87 55 107Z"/>
      <path id="spark" d="M0 -5L1.3 -1.3L5 0L1.3 1.3L0 5L-1.3 1.3L-5 0L-1.3 -1.3Z"/>
    </defs>
  );
}

function Wreath() {
  return (
    <>
      <circle cx="62" cy="60" r="50" fill="#07151d" stroke="#462716" strokeWidth="2"/>
      <circle cx="62" cy="60" r="48" fill="url(#deepJade)" stroke="url(#gilt)" strokeWidth="4"/>
      <circle cx="62" cy="60" r="42" fill="none" stroke="#cd974b" strokeWidth="1.2"/>
      <circle cx="62" cy="60" r="44" fill="none" stroke="#ffe7ae" strokeDasharray=".9 4.86" strokeWidth="1.8"/>
      {[false, true].map(mirror => (
        <g key={String(mirror)} transform={mirror ? "translate(124 0) scale(-1 1)" : undefined}>
          <path d="M12 47Q12 17 55 11L62 4L62 11Q35 16 12 47Z" fill="url(#blade)" stroke="#44210e"/>
          <path d="M14 37Q20 19 40 16Q21 17 16 10Q20 21 14 37" fill="url(#gilt)" stroke="#543117"/>
          {[0, -18, -35].map((angle, i) => (
            <g transform={`rotate(${angle} 62 60)`} key={angle}>
              <use href="#feather" fill={i === 1 ? "url(#blade)" : "url(#deepJade)"} stroke="#382211" strokeWidth="3"/>
              <use href="#feather" fill="none" stroke="url(#gilt)" strokeWidth="1.8"/>
              <path d="M6 49Q19 78 44 99Q26 82 22 65Z" fill="url(#blade)"/>
            </g>
          ))}
        </g>
      ))}
      <path d="M62 1L72 10L62 20L52 10Z" fill="#06362e" stroke="url(#gilt)" strokeWidth="2"/>
      <path d="M62 4L68 10L62 16L56 10Z" fill="#22b78e"/>
      <path d="M62 4V10H56ZM62 10H68L62 16Z" fill="#a0ffca"/>
      <path d="M28 100Q43 100 47 94H77Q82 100 96 100L79 111Q71 114 62 123Q54 114 45 111Z"
        fill="url(#deepJade)" stroke="#382211" strokeWidth="5"/>
      <path d="M28 100Q43 100 47 94H77Q82 100 96 100L79 111Q71 114 62 123Q54 114 45 111Z"
        fill="none" stroke="url(#gilt)" strokeWidth="2.5"/>
      <path d="M40 103L46 108L49 100ZM84 103L78 108L75 100Z" fill="url(#blade)"/>
    </>
  );
}

function Track({ mana, value }: { mana?: boolean; value: number }) {
  const shape = mana ? magic : life;
  const id = mana ? "sapphire" : "ruby";
  const percent = Number.isFinite(value) ? Math.max(0, Math.min(value, 100)) : 0;
  return (
    <>
      <clipPath id={`${id}-level`}>
        <rect x="104" y="38" height="54" width={percent * (mana ? 2.27 : 2.61)} />
      </clipPath>
      <path d={shape} stroke="#170f0e" strokeWidth="9" />
      <path d={shape} stroke="url(#gilt)" strokeWidth="6" />
      <path d={shape} fill="#101820" stroke="#322016" strokeWidth="2.6" />
      <g clipPath={`url(#${id}-level)`}>
        <path d={shape} fill={`url(#${id})`}/>
        <path d={mana ? "M106 72Q181 81 312 72" : "M105 45Q180 55 345 45"} fill="#fff" opacity=".17"/>
      </g>
      {[.25, .5, .75].map(fraction => (
        <path key={fraction} transform={`translate(${111 + fraction * (mana ? 190 : 222)} ${mana ? 69 : 41})`}
          d="M-2 0H2L0 5ZM-2 0" fill="#ffe7ae" opacity=".78"/>
      ))}
    </>
  );
}

function Readout({ label, value, mana }: { label: string; value: number; mana?: boolean }) {
  const percent = Number.isFinite(value) ? Math.max(0, Math.min(value, 100)) : null;
  return (
    <div className={mana ? styles.mana : styles.hp} aria-label={label}
      role={percent === null ? "group" : "meter"} aria-valuemin={percent === null ? undefined : 0}
      aria-valuemax={percent === null ? undefined : 100} aria-valuenow={percent ?? undefined}>
      <span>{mana ? "MP" : "HP"}</span><span>{percent === null ? "—" : `${percent}%`}</span>
    </div>
  );
}

export function PlayerHud({ hero }: { hero: HudCharacter }) {
  const t = useTranslations("Play");
  const classes = useTranslations("Classes");
  const tier = prestigeTierForLevel(hero.level);
  return (
    <div className={styles.player} data-player-hud data-level={hero.level}>
      <svg viewBox="0 0 384 126" aria-hidden="true">
        <Inlays />
        <path d="M64 11H376L360 39H65Z" fill="url(#titleInk)"/>
        <path d="M81 11Q170 7 312 12L114 13Z" fill="url(#gilt)"/>
        <path d="M84 35H367L343 69Q318 99 264 99H79Z" fill="#051920"/>
        <Track value={hero.hpPercent}/>
        <Track mana value={hero.manaPercent}/>
        <path d="M292 36Q356 39 378 25Q369 55 340 62Q348 57 354 48Q336 52 326 60Q336 45 352 42Z"
          fill="url(#blade)" stroke="#5d391a" strokeWidth="1.3"/>
        <path d="M342 43Q364 42 374 31Q359 53 342 55L354 47Z" fill="url(#deepJade)" stroke="#ffe5a5"/>
        <path d="M205 96Q286 105 324 83Q306 103 258 105L272 101Q228 102 205 96Z" fill="url(#blade)" stroke="#4f331d"/>
        <path d="M113 98Q125 114 159 102Q175 96 189 102C163 88 164 116 143 96L112 92Z" fill="url(#gilt)" stroke="#4c2d19"/>
        <path d="M135 96Q155 106 179 100T237 99" stroke="#ffdf93" fill="none" strokeWidth="1.5"/>
        <use href="#spark" x="361" y="41" fill="#ffffcd"/>
        <use href="#spark" x="186" y="100" fill="#ffc973"/>
        <Wreath />
      </svg>
      <Image className={styles.crest} alt="" width={256} height={256} unoptimized priority
        src={`/media/game-ui/classes/${tier.id}/${hero.archetype}.png`} />
      <span className={styles.level} aria-label={t("level", { level: hero.level })}>{hero.level}</span>
      <div className={styles.name}>
        <h3>{hero.name}</h3><span>{classes(`items.${hero.archetype}.name`)}</span>
      </div>
      <Readout label={t("health")} value={hero.hpPercent} />
      <Readout label={t("mana")} value={hero.manaPercent} mana />
    </div>
  );
}
