import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useTranslations } from "next-intl";
import type { HudCharacter } from "@/components/game/CharacterHud";
import { PlayerHud } from "./PlayerHud";
import styles from "./player.module.css";

export type Combat = {
  hp: number; mana: number; level: number; stats: Record<string, number>;
  xp: number; nextXp: number; crystals: number; potions: number;
  feedback: string; feedbackTick: number; drops: unknown[];
};

const defaults = { resolution: 100, graphics: "high", volume: 65, sensitivity: 100, invert: false, hud: 100, map: true, bars: true };
const storage = "toph.settings.v1";
function preferences() {
  try {
    const values = JSON.parse(localStorage.getItem(storage) ?? "{}");
    if (!values || typeof values !== "object") return defaults;
    const options = { ...defaults };
    if ([50, 75, 100].includes(values.resolution)) options.resolution = values.resolution;
    if (["low", "medium", "high"].includes(values.graphics)) options.graphics = values.graphics;
    for (const key of ["volume", "sensitivity", "hud"] as const) {
      const [min, max] = {volume: [0,100], sensitivity: [25,200], hud: [65,120]}[key];
      if (Number.isInteger(values[key]) && values[key] >= min && values[key] <= max) options[key] = values[key];
    }
    for (const key of ["map", "bars", "invert"] as const) {
      if (typeof values[key] === "boolean") options[key] = values[key];
    }
    return options;
  } catch { return defaults; }
}
function command(name: string) {
  window.tophCommand?.(name);
  document.getElementById("toph-game")?.focus();
}
function toggleMap() {
  window.tophToggleMap?.();
  document.getElementById("toph-game")?.focus();
}
const actions = {
  attack: ["⚔","Space"], skill: ["✦","F"], collect: ["↓","R"], drink: ["✚","H"], camera: ["◎","V"],
} as const;

export function FieldTools({ exit, expanded, hero, combat }: {
  exit: string; expanded: boolean; hero: HudCharacter; combat?: Combat;
}) {
  const t = useTranslations("Field");
  const play = useTranslations("Play");
  const stats = useTranslations("Balance.stats");
  const [options, setOptions] = useState(preferences);
  const modal = useRef<HTMLDialogElement>(null);
  const soldier = hero.archetype === "soldier";
  function open() {
    window.tophCommand?.("menu");
    modal.current?.showModal();
  }
  useEffect(() => {
    window.tophCommand?.("settings", JSON.stringify(options));
    try { localStorage.setItem(storage, JSON.stringify(options)); } catch { /* session only */ }
  }, [options]);
  useLayoutEffect(() => {
    function keyboard(event: KeyboardEvent) {
      if (event.repeat || event.altKey || event.ctrlKey || event.metaKey || modal.current?.open) return;
      // Route Escape before the canvas sees it, even if the map button has focus.
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        if (expanded) toggleMap();
        else open();
        return;
      }
      if (expanded || event.target instanceof HTMLButtonElement) return;
      const key = ({Space:"attack", KeyF:"skill", KeyR:"collect", KeyH:"drink", KeyV:"camera"} as Record<string,string>)[event.code];
      if (key) { event.preventDefault(); command(key); }
    }
    window.addEventListener("keydown", keyboard, true);
    return () => window.removeEventListener("keydown", keyboard, true);
  }, [expanded]);
  const current = combat ? {...hero, level: combat.level, hpPercent: Math.ceil(100*combat.hp/combat.stats.maxHp), manaPercent: Math.ceil(100*combat.mana/combat.stats.maxMana)} : hero;
  const feedback = combat?.feedback;
  return <>
    {!expanded && <>
      {options.bars && <div className="pointer-events-none absolute inset-0 origin-top-left" style={{transform:`scale(${options.hud/100})`}}>
        <PlayerHud hero={current} />
      </div>}
      <div className={styles.actions}>
        {combat && <p>XP {combat.xp} / {combat.nextXp || "MAX"} · ◆ {combat.crystals} · ✚ {combat.potions}</p>}
        <div className="flex gap-2">
          {(Object.keys(actions) as Array<keyof typeof actions>).map(key => {
            if (key === "camera" && !soldier) return null;
            const label = `${t(key)} · ${actions[key][1]}`;
            return <button className={styles.tool} key={key} aria-label={label} title={label}
              disabled={key === "drink" ? !combat?.potions : key === "collect" && !combat?.drops.length}
              onClick={() => command(key)}>{actions[key][0]}<kbd>{actions[key][1]}</kbd></button>;
          })}
        </div>
      </div>
      {feedback && <p role="status" key={combat.feedbackTick} className={styles.notice}>
        {t.has(feedback) ? t(feedback) : feedback}
      </p>}
    </>}
    <div className={styles.tools}>
      <button className={styles.tool} aria-label={play("map")} aria-pressed={expanded} onClick={toggleMap}>
        ✥<span>{play("map")} · M</span>
      </button>
      {!expanded && <button className={styles.tool} aria-label={t("settings")} onClick={open}>⚙<span>{t("settings")} · Esc</span></button>}
    </div>
    <dialog className={styles.menu} ref={modal} aria-labelledby="game-menu" onClose={() => command("resume")}>
      <div className="flex items-center justify-between gap-3">
        <h2 id="game-menu" className="font-display text-xl text-ancient-gold">{t("settings")}</h2>
        <button className="size-11 text-2xl" aria-label={t("resume")} onClick={() => modal.current?.close()}>×</button>
      </div>
      <div className="grid gap-3 sm:grid-cols-2">
        <label>{t("resolution")}<select className="toph-field" value={options.resolution} onChange={e=>setOptions({...options,resolution:+e.target.value})}>
          {[50,75,100].map(value=><option key={value} value={value}>{value}%</option>)}
        </select></label>
        <label>{t("graphics")}<select className="toph-field" value={options.graphics} onChange={e=>setOptions({...options,graphics:e.target.value})}>
          {["low","medium","high"].map(value=><option key={value} value={value}>{t(value)}</option>)}
        </select></label>
        {(["volume","sensitivity","hud"] as const).map(key=><label key={key}>{t(key)} · {options[key]}%
          <input className="block w-full accent-jade" type="range" min={key==="hud"?65:key==="volume"?0:25} max={key==="sensitivity"?200:key==="hud"?120:100}
            value={options[key]} onChange={e=>setOptions({...options,[key]:+e.target.value})} /></label>)}
        {(["invert","map","bars"] as const).map(key=><label key={key}><input type="checkbox" className="mr-2 accent-jade" checked={options[key]} onChange={e=>setOptions({...options,[key]:e.target.checked})}/>{t(key)}</label>)}
      </div>
      <details className="my-4">
        <summary className="cursor-pointer text-ancient-gold">{play("controls")}</summary>
        <p id="controls">{play("instructions")} {t("aim")}</p>
        {Object.entries(actions).map(([key,[icon,hotkey]])=> (key !== "camera" || soldier) && <p key={key}>{icon} {t(key)} · {hotkey}</p>)}
      </details>
      {combat && <details>
        <summary className="cursor-pointer text-ancient-gold">{t("stats")}</summary>
        <p>{t("crystals")}: {combat.crystals} · {t("potions")}: {combat.potions}</p>
        <p>{play("health")}: {combat.hp} · {play("mana")}: {combat.mana}</p>
        <dl>{Object.entries(combat.stats).map(([key,value])=><div key={key} className="flex justify-between border-b border-jade/20"><dt>{stats(key)}</dt><dd>{value}</dd></div>)}</dl>
      </details>}
      <div className="mt-6 flex flex-wrap justify-between gap-2">
        <button className="p-2 text-jade-light" onClick={()=>modal.current?.close()}>{t("resume")}</button>
        <a className="p-2 text-ancient-gold" href={exit}>{t("leave")}</a>
      </div>
    </dialog>
  </>;
}
