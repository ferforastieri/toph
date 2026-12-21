"use client";

import Image from "next/image";
import { useTranslations } from "next-intl";
import { useEffect } from "react";
import { Link, useRouter } from "@/i18n/navigation";
import { useAccount } from "@/app/api/_react-query/authentication/get-account";
import { useLogout } from "@/app/api/_react-query/authentication/logout";
import { useGameServers } from "@/app/api/_react-query/game-servers/get-game-servers";
import { useLatestRelease } from "@/app/api/_react-query/releases/get-latest-release";
import { CharacterPanel } from "@/components/account/CharacterPanel";
import { LocaleSwitcher } from "@/components/layout/LocaleSwitcher";
import { MobileNavigation } from "@/components/layout/MobileNavigation";
import { routes } from "@/i18n/routing";
import styles from "@/components/account/account.module.css";

function formatBytes(bytes: number) {
  if (bytes < 1024 ** 2) return `${Math.ceil(bytes / 1024)} KB`;
  if (bytes < 1024 ** 3) return `${(bytes / 1024 ** 2).toFixed(1)} MB`;
  return `${(bytes / 1024 ** 3).toFixed(1)} GB`;
}

export default function ClientPage() {
  const t = useTranslations("Client");
  const nav = useTranslations("Navigation");
  const router = useRouter();
  const account = useAccount();
  const servers = useGameServers();
  const release = useLatestRelease();
  const logout = useLogout();
  useEffect(() => {
    if (!account.isLoading && !account.data) router.replace({ pathname: routes.login, query: { retorno: routes.client } });
  }, [account.data, account.isLoading, router]);
  const user = account.data;
  if (!user) return <main className={styles.page}><p className="m-auto" role="status">{t("loading")}</p></main>;

  return (
    <div className={styles.page}>
      <header className={styles.bar}>
        <div>
          <Link href={routes.home} aria-label={nav("homeAria")}>
            <Image src="/media/branding/t.svg" width={68} height={68} className="size-14 sm:size-17" alt="Toph" preload />
          </Link>
          <nav className={styles.links} aria-label={nav("mainAria")}>
            <Link href={routes.game}>{nav("game")}</Link>
            <Link href={routes.classes}>{nav("characters")}</Link>
            <Link href={routes.realms}>{nav("realms")}</Link>
            <Link href={routes.shop}>{nav("shop")}</Link>
            <Link href={routes.trade}>{nav("trade")}</Link>
            <Link href={routes.community}>{nav("community")}</Link>
          </nav>
          <div className={styles.user}>
            <span title={user.userName}>{user.userName}</span>
            <button disabled={logout.isPending} onClick={() => logout.mutate(undefined, { onSuccess: () => router.push(routes.login) })}>
              {t("logout")}
            </button>
          </div>
          <MobileNavigation inAccount />
        </div>
      </header>
      <main className={styles.content}>
        <CharacterPanel />
      </main>
      <footer className={styles.footer}>
        <details>
          <summary>{t("overviewAria")}</summary>
          <dl>
            <div><dt>{t("account")}</dt><dd>{user.userName} · ID {user.accountId}</dd></div>
            <div><dt>{t("realms")}</dt><dd>{servers.data ? `${t("online", { count: servers.data.filter(s => s.available).length })} · ${t("configured", { count: servers.data.length })}` : "—"}</dd></div>
            <div><dt>{t("alphaRelease")}</dt><dd>{release.data ? `${release.data.version.slice(0, 8)} · ${formatBytes(release.data.totalSize)}` : t("preparing")}</dd></div>
            <div><dt>{t("launcher")}</dt><dd><a href="/game/TophLauncher.exe" download>{t("downloadWindows")} ↓</a></dd></div>
            <div><dt>{t("session")}</dt><dd>{t("sessionDescription")}</dd></div>
          </dl>
        </details>
        {user.role === "Administrator" && <Link href={routes.panel}>{t("openAdmin")} →</Link>}
        <div className={styles.languages}><LocaleSwitcher mobile /></div>
      </footer>
    </div>
  );
}
