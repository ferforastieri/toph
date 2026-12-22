"use client";

import { useFormatter, useTranslations } from "next-intl";
import { AccountAction } from "@/components/layout/AccountLinks";
import { useLatestRelease } from "@/app/api/_react-query/releases/get-latest-release";
import { PortalPage, PortalIntro } from "@/components/layout/PortalPage";
import { buttonStyles } from "@/components/ui/Button";

function formatBytes(bytes: number) {
  if (bytes < 1024 ** 2) return `${Math.ceil(bytes / 1024)} KB`;
  if (bytes < 1024 ** 3) return `${(bytes / 1024 ** 2).toFixed(1)} MB`;
  return `${(bytes / 1024 ** 3).toFixed(1)} GB`;
}

export default function DownloadPage() {
  const t = useTranslations("Download");
  const format = useFormatter();
  const releaseQuery = useLatestRelease();
  const release = releaseQuery.data ?? null;

  return (
    <PortalPage scene="solmar">
      <PortalIntro kicker={t("kicker")} title={t("title")} description={t("description")}>
        <div className="portal-actions">
          <a className={buttonStyles("primary", true)} href="/game/TophLauncher.exe" download>{t("downloadLauncher")}</a>
          <AccountAction className={buttonStyles("secondary", true)}>{t("createAccount")}</AccountAction>
        </div>
        {release && <a className="text-lg text-ancient-gold underline" href={release.launcherUrl}>{t("releaseDetails", { version: release.version.slice(0, 8), size: formatBytes(release.totalSize), date: format.dateTime(new Date(release.publishedAt)) })} ↓</a>}
      </PortalIntro>
    </PortalPage>
  );
}
