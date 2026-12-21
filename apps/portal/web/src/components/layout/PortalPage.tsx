import type { ReactNode } from "react";
import { SiteFooter } from "./SiteFooter";
import { SiteHeader } from "./SiteHeader";

type PageProps = {
  scene: "aurora" | "corsaria" | "serena" | "solmar";
  children: ReactNode;
};

export function PortalPage({ scene, children }: PageProps) {
  return (
    <div className="toph-page" data-scene={scene}>
      <SiteHeader />
      <main className="portal-content">{children}</main>
      <SiteFooter />
    </div>
  );
}

type IntroProps = {
  kicker: string;
  title: string;
  description: string;
  children?: ReactNode;
};

export function PortalIntro({ kicker, title, description, children }: IntroProps) {
  return (
    <header className="portal-intro">
      <p className="portal-kicker">{kicker}</p>
      <h1 className="toph-page-heading">{title}</h1>
      <p className="mx-auto max-w-2xl text-balance text-[clamp(1.125rem,1.6vw,1.4rem)] leading-relaxed">{description}</p>
      {children}
    </header>
  );
}
