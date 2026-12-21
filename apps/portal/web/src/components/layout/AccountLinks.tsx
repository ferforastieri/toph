import { useTranslations } from "next-intl";
import { Link } from "@/i18n/navigation";
import { routes } from "@/i18n/routing";
import { LocaleSwitcher } from "./LocaleSwitcher";

export function AccountLinks() {
  const t = useTranslations("Navigation");
  return (
    <div className="toph-account-links">
      <LocaleSwitcher />
      <Link href={routes.login}>{t("login")}</Link>
      <Link href={routes.register}>{t("register")}</Link>
    </div>
  );
}
