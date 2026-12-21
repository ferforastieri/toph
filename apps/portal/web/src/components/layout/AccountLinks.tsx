"use client";

import { useAccount } from "@/app/api/_react-query/authentication/get-account";
import type { ReactNode } from "react";
import { useTranslations } from "next-intl";
import { Link } from "@/i18n/navigation";
import { routes } from "@/i18n/routing";
import { LocaleSwitcher } from "./LocaleSwitcher";

export function AccountAction({ className, children }: { className: string; children: ReactNode }) {
  const t = useTranslations("Metadata");
  const account = useAccount();
  return <Link className={className} href={account.data ? routes.client : routes.register}>
    {account.data ? t("clientTitle") : children}
  </Link>;
}

export function SessionLinks({ close }: { close?: () => void }) {
  const t = useTranslations("Navigation");
  const meta = useTranslations("Metadata");
  const account = useAccount();
  const style = close ? "toph-button toph-mobile-sheet__account" : "";
  const primary = close ? `${style} toph-mobile-sheet__account--primary` : "";
  if (account.isPending) return <span role="status">…</span>;
  return account.data ? <>
    <Link className={style} href={routes.client} onClick={close}>{meta("clientTitle")}</Link>
    <Link className={primary} href={routes.shop} onClick={close}>{t("shop")}</Link>
  </> : <>
    <Link className={style} href={routes.login} onClick={close}>{t("login")}</Link>
    <Link className={primary} href={routes.register} onClick={close}>{t("register")}</Link>
  </>;
}

export function AccountLinks() {
  return (
    <div className="toph-account-links">
      <LocaleSwitcher />
      <SessionLinks />
    </div>
  );
}
