"use client";

import { useState } from "react";
import type { AdminAudit } from "@/app/api/_react-query/administration/admin";
import { useTranslations } from "next-intl";
import { useBalance, useUpdateBalance, type Profile, type Stats } from "@/app/api/_react-query/administration/balance";
import { gameClassIds, type GameClassId } from "./model";
import { ApiError } from "@/app/api/_react-query/http";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";

const groups = {
  resources: ["maxHp","maxMana","hpRegen","manaRegen","manaCost","growth"],
  offense: ["physicalAttack","magicAttack","accuracy","crit","critDamage","intervalMs","range"],
  defense: ["physicalDefense","magicDefense","evasion","critEvasion","critReduction"],
  hunting: ["damageBoost","damageReduction","skillBoost","skillReduction","monsterBoost","monsterReduction","xpBoost","extraDrop"],
};
const scaled = ["maxHp","maxMana","physicalAttack","magicAttack","physicalDefense","magicDefense"];

export function BalanceHistory({ entry }: { entry: AdminAudit }) {
  const t = useTranslations("Balance");
  const classes = useTranslations("Classes");
  if (entry.action !== "balance.update" || !gameClassIds.some(id => entry.target === id)) return null;
  let change;
  try {
    change = JSON.parse(entry.details);
  } catch { return null; }
  if (typeof change?.reason !== "string" || !change.before || !change.after) return null;
  const keys = Object.values(groups).flat().filter(key =>
    Number.isFinite(change.before[key]) && Number.isFinite(change.after[key]) && change.before[key] !== change.after[key]);
  return <details className="mt-2 text-sm">
    <summary className="cursor-pointer wrap-anywhere text-jade-light">{classes(`items.${entry.target}.name`)} · {change.reason}</summary>
    <p>#{entry.administratorAccountId}</p>
    {keys.map(key => <p key={key}>{t(`stats.${key}`)}: {change.before[key]} → {change.after[key]}</p>)}
  </details>;
}

export function BalanceEditor() {
  const t = useTranslations("Balance");
  const classes = useTranslations("Classes");
  const [id, setId] = useState<GameClassId>("warrior");
  const query = useBalance();
  const save = useUpdateBalance();
  const data = query.data;
  const profile = data?.classes?.[id];
  return <details className="jade-card mb-7">
    <summary className="cursor-pointer font-display text-2xl text-ancient-gold">{t("title")}</summary>
    <p className="my-4 text-mist">{t("hint")}</p>
    <select className="toph-field" aria-label={t("class")} value={id} disabled={save.isPending}
      onChange={event => {save.reset(); setId(event.target.value as GameClassId);}}>
      {gameClassIds.map(item => <option key={item} value={item}>{classes(`items.${item}.name`)}</option>)}
    </select>
    {query.isPending ? <p role="status">…</p> : !profile || query.isError ?
      <Button onClick={() => query.refetch()}>{t("reload")}</Button> :
      <Editor key={`${id}-${profile.revision}`} profile={profile} min={data.min} max={data.max} busy={save.isPending}
        submit={(stats, reason) => save.mutate({id,revision:profile.revision,reason,stats})} />}
    {save.isSuccess && <p role="status">{t("saved")}</p>}
    {save.isError && <div role="alert">{save.error instanceof ApiError && save.error.status === 409 ? t("conflict") : t("error")}
      <Button onClick={() => {save.reset(); void query.refetch();}}>{t("reload")}</Button></div>}
  </details>;
}

function Editor({ profile, min, max, busy, submit }: {
  profile: Profile; min: Stats; max: Stats; busy: boolean; submit: (draft: Stats, reason: string) => void;
}) {
  const t = useTranslations("Balance");
  const [draft, setDraft] = useState<Stats>(profile.stats);
  const [level, setLevel] = useState(1);
  const changed = Object.keys(draft).filter(key => draft[key] !== profile.stats[key]);
  const preview = (stats: Stats, key: string) => {
    const value = Math.floor(stats[key] * (scaled.includes(key) ? 100+(level-1)*stats.growth : 100)/100);
    return Number.isFinite(value) ? value : "—";
  };
  return <form onSubmit={event => {
    event.preventDefault();
    submit(draft, String(new FormData(event.currentTarget).get("reason")));
  }}>
    <fieldset disabled={busy} className="min-w-0">
      <label className="my-5 flex items-center gap-4">{t("level")} {level}
        <input type="range" min={1} max={110} value={level} onChange={e => setLevel(+e.target.value)} className="w-1/2 accent-jade" />
      </label>
      <div className="grid gap-5 lg:grid-cols-2">
        {Object.entries(groups).map(([name, fields]) => <fieldset className="min-w-0 border-t border-ancient-gold/50" key={name}>
          <legend className="pr-3 text-xl text-ancient-gold">{t(name)}</legend>
          {fields.map(key => <label key={key} className="my-2 grid grid-cols-[1fr_6rem] items-center gap-2">
            <span>{t(`stats.${key}`)}<small className={`block ${changed.includes(key) ? "text-jade-light" : "text-mist"}`}>
              {preview(profile.stats,key)} → {preview(draft,key)}</small></span>
            <Input type="number" name={key} aria-label={t(`stats.${key}`)} required min={min[key]} max={max[key]}
              value={Number.isFinite(draft[key]) ? draft[key] : ""} onChange={e => setDraft({...draft,[key]:e.target.valueAsNumber})} />
          </label>)}
        </fieldset>)}
      </div>
      {draft.manaCost > draft.maxMana && <p role="alert">{t("manaLimit")}</p>}
      <label>{t("reason")}<Input name="reason" minLength={3} required maxLength={160} /></label>
      <p className="my-3">{t("changes",{count:changed.length, revision:profile.revision})}</p>
      <div className="flex flex-wrap gap-2">
        <Button type="submit" variant="primary" disabled={!changed.length || draft.manaCost > draft.maxMana}>{busy ? "…" : t("save")}</Button>
        <Button type="button" onClick={() => setDraft(profile.stats)}>{t("cancel")}</Button>
        <Button type="button" onClick={() => setDraft(profile.initial)}>{t("reset")}</Button>
      </div>
    </fieldset>
  </form>;
}
