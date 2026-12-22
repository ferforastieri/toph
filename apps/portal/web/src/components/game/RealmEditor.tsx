"use client";

import { useTranslations } from "next-intl";
import { useCreateRealm } from "@/app/api/_react-query/administration/admin";
import { Input } from "@/components/ui/Input";
import { Button } from "@/components/ui/Button";

export function RealmEditor() {
  const t = useTranslations("Admin");
  const create = useCreateRealm();
  return <form className="mb-5" onSubmit={event => {
    event.preventDefault();
    const form = event.currentTarget;
    const data = new FormData(form);
    create.mutate({ name: String(data.get("name")), region: String(data.get("region")) }, { onSuccess: () => form.reset() });
  }}>
    <fieldset className="grid gap-3" disabled={create.isPending}>
      <label>{t("realmName")}<Input name="name" required minLength={2} maxLength={40} /></label>
      <label>{t("region")}<Input name="region" required pattern="[a-zA-Z0-9\-]{2,12}" defaultValue="BR" /></label>
      <Button type="submit" variant="primary" className="min-w-0!">{t("createRealm")}{create.isPending && "…"}</Button>
    </fieldset>
    {create.isError && <p role="alert">{t("realmError")}</p>}
    {create.isSuccess && <p role="status">{t("realmCreated")}</p>}
  </form>;
}
