import { getTranslations } from "next-intl/server";
import { Link } from "@/i18n/navigation";
import { buttonStyles } from "@/components/ui/Button";
import { PortalPage, PortalIntro } from "@/components/layout/PortalPage";
import { privatePageMetadata } from "@/lib/seo";
import type { Locale } from "@/i18n/routing";

type Props = { params: Promise<{ locale: Locale }> };
export async function generateMetadata({ params }: Props) {
  const { locale } = await params;
  const t = await getTranslations({ locale, namespace: "Metadata" });
  return privatePageMetadata(locale, t("offlineTitle"), t("offlineDescription"));
}

export default async function OfflinePage({ params }: Props) {
  const { locale } = await params;
  const t = await getTranslations({ locale, namespace: "Offline" });
  return (
    <PortalPage scene="solmar">
      <PortalIntro kicker={t("kicker")} title={t("title")} description={t("description")}>
        <Link className={buttonStyles("primary", true)} href="/">{t("retry")}</Link>
      </PortalIntro>
    </PortalPage>
  );
}
