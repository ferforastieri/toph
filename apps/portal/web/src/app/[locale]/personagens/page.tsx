import { getTranslations } from "next-intl/server";
import { CharacterShowcase } from "@/components/game/CharacterShowcase";
import { PortalPage } from "@/components/layout/PortalPage";
import { pageMetadata } from "@/lib/seo";
import type { Locale } from "@/i18n/routing";

type Props = { params: Promise<{ locale: Locale }> };

export async function generateMetadata({ params }: Props) {
  const { locale } = await params;
  const t = await getTranslations({ locale, namespace: "Metadata" });
  return pageMetadata({ locale, title: t("charactersPageTitle"), description: t("charactersPageDescription"), path: "/personagens", imageAlt: t("socialAlt") });
}

export default function CharactersPage() {
  return (
    <PortalPage scene="aurora">
      <CharacterShowcase />
    </PortalPage>
  );
}
