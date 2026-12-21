"use client";

import { useFormatter, useTranslations } from "next-intl";
import { Link } from "@/i18n/navigation";
import { useLatestRelease } from "@/app/api/_react-query/releases/get-latest-release";
import { PortalPage, PortalIntro } from "@/components/layout/PortalPage";
import { buttonStyles } from "@/components/ui/Button";
import { routes } from "@/i18n/routing";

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
          {release ? <a className={buttonStyles("primary", true)} href={release.launcherUrl}>{t("downloadLauncher")}</a> : <button className={buttonStyles("primary", true)} type="button" disabled>{t("preparing")}</button>}
          <Link className={buttonStyles("secondary", true)} href={routes.register}>{t("createAccount")}</Link>
        </div>
        {release && <p className="text-lg text-ancient-gold">{t("releaseDetails", { version: release.version.slice(0, 8), size: formatBytes(release.totalSize), date: format.dateTime(new Date(release.publishedAt)) })}</p>}
        {releaseQuery.isError && <p role="alert" className="max-w-xl text-lg text-[#ffdfb2]">{t("error")}</p>}
      </PortalIntro>
    </PortalPage>
  );
}
