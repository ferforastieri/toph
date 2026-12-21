"use client";

import Image from "next/image";
import { useFormatter, useTranslations } from "next-intl";
import { useState, type FormEvent } from "react";
import { useCreateCharacter } from "@/app/api/_react-query/characters/create-character";
import { useDeleteCharacter } from "@/app/api/_react-query/characters/delete-character";
import { useCharacters, type Character } from "@/app/api/_react-query/characters/get-characters";
import { useRestoreCharacter } from "@/app/api/_react-query/characters/restore-character";
import { ApiError } from "@/app/api/_react-query/http";
import { CharacterHud } from "@/components/game/CharacterHud";
import { ClassCrest } from "@/components/game/ClassCrest";
import { gameClassIds, prestigeTierForLevel, type GameClassId } from "@/components/game/model";
import { Alert } from "@/components/ui/Alert";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";
import { Play } from "./Play";
import styles from "./account.module.css";

export function CharacterPanel() {
  const t = useTranslations("Characters");
  const classes = useTranslations("Classes");
  const play = useTranslations("Play");
  const format = useFormatter();
  const characters = useCharacters();
  const create = useCreateCharacter();
  const remove = useDeleteCharacter();
  const restore = useRestoreCharacter();
  const [message, setMessage] = useState<{ kind: "error" | "success"; text: string }>();
  const [choice, setChoice] = useState<string>();
  const [archetype, setArchetype] = useState<GameClassId>("warrior");
  const [adding, setAdding] = useState(false);
  const values = characters.data ?? [];
  const active = values.find(c => c.id === choice) ?? values.find(c => !c.deletionScheduledAt) ?? values[0];
  const creating = !active || (adding && values.length < 4);
  const current = creating ? archetype : active.archetype;
  const className = (id: string) => classes(`items.${id}.name`);
  const date = (value: string) => format.dateTime(new Date(value), { dateStyle: "medium" });

  function select(id?: string) {
    setChoice(id);
    setAdding(false);
    setMessage(undefined);
  }

  function failure(reason: unknown) {
    const code = reason instanceof ApiError ? reason.code : "service_unavailable";
    setMessage({ kind: "error", text: t.has(`errors.${code}`) ? t(`errors.${code}`) : t("errors.fallback") });
  }

  async function createCharacter(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    try {
      const hero = await create.mutateAsync({ name: String(data.get("name") ?? "").trim(), archetype, gender: String(data.get("gender")) });
      select(hero.id);
      setArchetype("warrior");
      setMessage({ kind: "success", text: t("created") });
    } catch (reason) { failure(reason); }
  }

  async function schedule(event: FormEvent<HTMLFormElement>, character: Character) {
    event.preventDefault();
    const confirmation = String(new FormData(event.currentTarget).get("confirmation") ?? "");
    if (confirmation !== character.name) return failure(new ApiError("character_confirmation_invalid", 400));
    try {
      await remove.mutateAsync(character.id);
      setChoice(character.id);
      setMessage({ kind: "success", text: t("deletionScheduled") });
    } catch (reason) { failure(reason); }
  }

  async function restoreCharacter(id: string) {
    try {
      await restore.mutateAsync(id);
      setMessage({ kind: "success", text: t("deletionCancelled") });
    } catch (reason) { failure(reason); }
  }

  if (characters.isLoading) return <p role="status">{play("loading")}</p>;
  if (characters.isError) return <Button onClick={() => void characters.refetch()}>{play("retry")}</Button>;

  return (
    <section id="personagens" aria-labelledby="characters-title" className={styles.stage}>
      <article className={styles.preview} aria-live="polite">
        {creating ? <>
          <ClassCrest classId={current} tier="bronze" className={styles.emblem} priority />
          <div>
            <p className={styles.kicker}>{classes(`items.${current}.role`)}</p>
            <h2>{className(current)}</h2>
            <p className={styles.epithet}>{classes(`items.${current}.epithet`)}</p>
          </div>
          <p className={styles.description}>{classes(`items.${current}.summary`)}</p>
        </> : <>
          <CharacterHud hero={active} />
          <small>{t("createdAt", { date: date(active.createdAt) })}</small>
        </>}
      </article>
      <div className={styles.panel}>
        <header className={styles.heading}>
          <h1 id="characters-title">{creating ? t("create") : t("title")}</h1>
          <span>{t("slots", { count: values.length })}</span>
        </header>
        {message && <Alert kind={message.kind} role="status">{message.text}</Alert>}
        {creating ? (
          <form className={styles.creator} onSubmit={createCharacter}>
            <fieldset>
              <legend>{classes("chooseAria")}</legend>
              <div className={styles.classes}>
                {gameClassIds.map(id => (
                  <label className="toph-choice" key={id}>
                    <input className="sr-only" type="radio" name="archetype" value={id}
                      checked={id === archetype} onChange={() => setArchetype(id)} />
                    <Image src={`/media/classes/${id}.svg`} alt="" width={400} height={400} unoptimized />
                    <span>{className(id)}</span>
                  </label>
                ))}
              </div>
            </fieldset>
            <div className={styles.fields}>
              <label className={styles.field}>{t("name")}
                <Input name="name" minLength={3} maxLength={24} pattern="[A-Za-zÀ-ÿ0-9]+" autoComplete="off" required />
              </label>
              <fieldset>
                <legend>{t("gender")}</legend>
                <div className={styles.gender}>
                  {["male", "female"].map(value => (
                    <label className="toph-choice" key={value}>
                      <input className="sr-only" type="radio" name="gender" value={value} defaultChecked={value === "male"} />
                      {t(value)}
                    </label>
                  ))}
                </div>
              </fieldset>
            </div>
            <Button type="submit" variant="primary" disabled={create.isPending}>{t(create.isPending ? "creating" : "create")}</Button>
            {active && <button type="button" className={styles.link} disabled={create.isPending} onClick={() => select(active.id)}>← {t("title")}</button>}
          </form>
        ) : (
          <>
            <div className={styles.roster} role="group" aria-label={play("character")}>
              {values.map(hero => (
                <button key={hero.id} className="toph-choice" type="button" aria-pressed={active.id === hero.id}
                  disabled={remove.isPending || restore.isPending} onClick={() => select(hero.id)}>
                  <ClassCrest className="size-16" tier={prestigeTierForLevel(hero.level).id} classId={hero.archetype} />
                  <span><strong>{hero.name}</strong>{className(hero.archetype)}</span>
                  <span>{hero.deletionScheduledAt ? t("blocked", { date: date(hero.deletionScheduledAt) }) : t("level", { level: hero.level })}</span>
                </button>
              ))}
              {values.length < 4 && <button type="button" className={styles.link} disabled={remove.isPending || restore.isPending}
                onClick={() => { setAdding(true); setMessage(undefined); }}><span aria-hidden="true">+ </span>{t("newTraveler")}</button>}
            </div>
            {active.deletionScheduledAt ? (
              <Button type="button" onClick={() => restoreCharacter(active.id)} disabled={restore.isPending}>{t("cancelDeletion")}</Button>
            ) : <>
              <Play character={active.id} />
              <details key={active.id} className={styles.danger}>
                <summary>{t("scheduleDeletion")}</summary>
                <form onSubmit={event => schedule(event, active)}>
                  <label className={styles.field}>{t("confirmName", { name: active.name })}<Input name="confirmation" required /></label>
                  <Button type="submit" variant="danger" disabled={remove.isPending}>{t("deleteInSevenDays")}</Button>
                </form>
              </details>
            </>}
          </>
        )}
      </div>
    </section>
  );
}
