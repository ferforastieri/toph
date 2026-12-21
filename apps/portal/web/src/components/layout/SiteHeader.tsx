import Image from "next/image";
import { useTranslations } from "next-intl";
import type { ComponentProps } from "react";
import { Link } from "@/i18n/navigation";
import { LocaleSwitcher } from "@/components/layout/LocaleSwitcher";
import { cn } from "@/lib/cn";
import { routes } from "@/i18n/routing";

const navItem = "toph-choice toph-nav-item z-10 grid min-h-11 w-[clamp(110px,10vw,154px)] shrink-0 place-items-center px-2";
const accountItem = "toph-choice toph-nav-item grid min-h-11 min-w-[122px] place-items-center px-4";
const dropdownMenuLink = "toph-choice toph-nav-item grid min-h-11 w-[210px] place-items-center px-4";

type DropdownProps = {
  label: string;
  items: ReadonlyArray<{ href: ComponentProps<typeof Link>["href"]; label: string }>;
};

function NavDropdown({ label, items }: DropdownProps) {
  return (
    <div className="toph-nav-dropdown relative shrink-0">
      <button className={navItem} type="button" aria-haspopup="menu">
        <span className="flex items-center justify-center gap-1 leading-none">
          <span>{label}</span>
          <span className="text-[.58rem] text-[#cdb573]" aria-hidden="true">◆</span>
        </span>
      </button>
      <div className="toph-nav-menu absolute left-1/2 top-full z-40 w-[220px] justify-items-center pt-5" role="menu">
        {items.map(item => <Link className={dropdownMenuLink} href={item.href} key={item.label} role="menuitem">{item.label}</Link>)}
      </div>
    </div>
  );
}

export function SiteHeader() {
  const t = useTranslations("Navigation");
  const gameItems = [
    { href: routes.gameAbout, label: t("about") },
    { href: routes.classes, label: t("characters") },
    { href: routes.skills, label: t("skills") },
  ];
  const shopItems = [
    { href: routes.trade, label: t("trade") },
    { href: routes.shop, label: t("shop") },
  ];

  return (
    <header className={cn("absolute inset-x-0 top-0 z-30 w-full pt-6 max-[900px]:pt-3")}>
      <div className="mb-1 flex justify-end gap-2 pr-5 max-[900px]:hidden">
        <LocaleSwitcher />
        <Link className={accountItem} href={routes.login}>{t("login")}</Link>
        <Link className={accountItem} href={routes.register}>{t("register")}</Link>
      </div>

      <nav className="relative grid h-[82px] grid-cols-[minmax(0,1fr)_190px_minmax(0,1fr)] items-center max-[1050px]:grid-cols-[minmax(0,1fr)_170px_minmax(0,1fr)] max-[900px]:h-[68px] max-[900px]:grid-cols-[1fr_92px_1fr]" aria-label={t("mainAria")}>
        <div className="col-start-1 flex min-w-0 items-center justify-end gap-2 max-[900px]:hidden">
          <Link className={navItem} href={routes.home}>{t("home")}</Link>
          <NavDropdown label={t("game")} items={gameItems} />
          <Link className={navItem} href={routes.realms}>{t("realms")}</Link>
        </div>

        <Link className="absolute -top-[72px] left-1/2 z-30 grid h-[214px] w-[180px] -translate-x-1/2 place-items-center max-[1050px]:-top-[58px] max-[1050px]:h-[190px] max-[1050px]:w-[160px] max-[900px]:hidden" href={routes.home} aria-label={t("homeAria")}>
          <Image className="relative z-10 size-[150px] max-[1050px]:size-[130px]" src="/media/branding/seal.svg" alt="" width={620} height={620} preload />
        </Link>

        <div className="col-start-3 flex min-w-0 items-center gap-2 max-[900px]:hidden">
          <Link className={navItem} href={routes.download}>{t("download")}</Link>
          <Link className={navItem} href={routes.community}>{t("community")}</Link>
          <NavDropdown label={t("shop")} items={shopItems} />
        </div>
      </nav>
    </header>
  );
}
