import { useTranslations } from "next-intl";
import { Link } from "@/i18n/navigation";
import { PortalPage, PortalIntro } from "@/components/layout/PortalPage";
import { buttonStyles } from "@/components/ui/Button";
import { routes } from "@/i18n/routing";

type CommerceScreenProps = {
  eyebrow: string;
  title: string;
  description: string;
};

export function CommerceScreen({ eyebrow, title, description }: CommerceScreenProps) {
  const t = useTranslations("Commerce");
  return (
    <PortalPage scene="corsaria">
      <PortalIntro kicker={eyebrow} title={title} description={description}>
        <Link className={buttonStyles("primary", true)} href={routes.community}>{t("follow")}</Link>
      </PortalIntro>
    </PortalPage>
  );
}
