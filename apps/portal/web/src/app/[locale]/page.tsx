import Image from "next/image";
import { notFound } from "next/navigation";
import { hasLocale } from "next-intl";
import { getTranslations } from "next-intl/server";
import { Link } from "@/i18n/navigation";
import { SiteFooter } from "@/components/layout/SiteFooter";
import { SiteHeader } from "@/components/layout/SiteHeader";
import { PrestigeEvolution } from "@/components/game/PrestigeEvolution";
import { buttonStyles } from "@/components/ui/Button";
import { SectionTitlePlaque } from "@/components/ui/SectionTitlePlaque";
import { WaterSurface } from "@/components/ui/WaterSurface";
import { JsonLd } from "@/components/system/JsonLd";
import { siteConfig } from "@/lib/seo";
import { localeDetails, routes, routing } from "@/i18n/routing";

export default async function HomePage({ params }: { params: Promise<{ locale: string }> }) {
  const { locale } = await params;
  if (!hasLocale(routing.locales, locale)) notFound();
  const t = await getTranslations({ locale, namespace: "Home" });
  const metadata = await getTranslations({ locale, namespace: "Metadata" });
  const description = metadata("siteDescription");
  const structuredData = [
    { "@context": "https://schema.org", "@type": "WebSite", name: siteConfig.name, url: `${siteConfig.url}/${locale}`, description, inLanguage: localeDetails[locale].htmlLang },
    { "@context": "https://schema.org", "@type": "VideoGame", name: siteConfig.name, url: `${siteConfig.url}/${locale}`, image: `${siteConfig.url}${siteConfig.socialImage.url}`, description, genre: ["MMORPG", "Fantasy"], gamePlatform: "PC", operatingSystem: "Windows", playMode: "MultiPlayer", inLanguage: localeDetails[locale].htmlLang },
  ];
  const news = [1, 2, 3].map((item, index) => ({ category: t(`news${item}Category`), title: t(`news${item}Title`), description: t(`news${item}Description`), href: [routes.classes, routes.realms, routes.game][index] }));

  return (
    <div className="relative min-h-screen overflow-x-hidden bg-[#101417]">
      <JsonLd data={structuredData} />
      <WaterSurface fixed overlay className="opacity-60" />
      <section className="relative isolate grid min-h-[100svh] place-items-center overflow-hidden" id="inicio" aria-labelledby="hero-title">
        <div data-testid="hero-image" className="absolute inset-0 -z-30 animate-hero-arrival bg-[url('/media/landing/solmar.webp')] bg-cover bg-center max-[700px]:bg-[58%_center]" aria-hidden="true" />
        <div className="absolute inset-0 -z-20 bg-[radial-gradient(ellipse_at_50%_43%,rgba(235,255,226,.05)_0_18%,rgba(5,38,31,.12)_44%,rgba(3,24,20,.82)_100%),linear-gradient(180deg,rgba(2,19,16,.2),transparent_35%,rgba(3,24,20,.82)_100%)]" aria-hidden="true" />
        <SiteHeader />

        <div className="relative flex w-[min(920px,calc(100%-32px))] flex-col items-center pb-24 pt-48 text-center max-[900px]:pt-14 max-[700px]:pb-8">
          <p className="mb-3 font-toph text-[clamp(.74rem,1.3vw,.92rem)] font-bold uppercase tracking-[.32em] text-[#cbffdb] [text-shadow:0_2px_4px_#031b16,0_0_8px_#031b16]">{t("kicker")}</p>
          <Image className="h-auto w-[min(560px,82vw,64vh)] drop-shadow-[0_10px_14px_rgba(2,20,17,.95)]" src="/media/branding/toph.svg" alt="Toph" width={1200} height={480} preload />
          <h1 id="hero-title" className="mt-5 font-toph text-[clamp(2.3rem,5.2vw,5.2rem)] font-semibold leading-none text-[#f6f1d9] [text-shadow:0_4px_3px_#04271f,0_0_22px_#04271f]">{t("title")}</h1>
          <p className="mt-7 max-w-[650px] text-[clamp(1rem,1.6vw,1.25rem)] font-medium leading-8 text-[#f3f5eb] [text-shadow:0_1px_3px_#031b16,0_0_7px_#031b16,0_0_12px_#031b16]">{t("description")}</p>
          <div className="mt-9 grid w-[min(900px,100%)] grid-cols-3 gap-3 max-[760px]:w-full max-[760px]:grid-cols-1">
            <a className={`${buttonStyles("primary", true)} w-full`} style={{ minWidth: 0 }} href="#classes">{t("meetClasses")}</a>
            <Link className={`${buttonStyles("secondary", true)} w-full`} style={{ minWidth: 0 }} href={routes.download}>Download</Link>
            <Link className={`${buttonStyles("ghost", true)} w-full`} style={{ minWidth: 0 }} href={routes.register}>{t("createAccount")}</Link>
          </div>
          <a className="mt-6 hidden place-items-center gap-1 font-toph text-[.62rem] uppercase tracking-[.2em] text-[#d7e6d7] max-[700px]:grid" href="#classes">
            {t("choosePath")}<span className="text-xl text-[#72d99c]">↓</span>
          </a>
        </div>
        <a className="absolute bottom-6 left-1/2 grid -translate-x-1/2 place-items-center gap-1 font-toph text-[.62rem] uppercase tracking-[.2em] text-[#d7e6d7] max-[700px]:hidden" href="#classes">
          {t("choosePath")}<span className="text-xl text-[#72d99c]">↓</span>
        </a>
      </section>

      <main>
        <section className="relative isolate flex min-h-[100svh] flex-col overflow-hidden bg-[#101417] px-6 py-[clamp(1rem,3vh,2rem)] max-[700px]:px-4" id="classes">
          <div className="absolute inset-0 -z-20 bg-[url('/media/landing/aurora.webp')] bg-cover bg-center opacity-65" aria-hidden="true" />
          <SectionTitlePlaque
            title={t("charactersTitle")}
            description={t("charactersDescription")}
          />
          <div className="flex flex-1 items-center">
            <PrestigeEvolution />
          </div>
        </section>

        <section className="relative isolate flex min-h-[100svh] flex-col overflow-hidden bg-[url('/media/landing/serena.webp')] bg-cover bg-center px-6 py-[clamp(1rem,3vh,2rem)] text-[#f2f0e2] max-[700px]:bg-[62%_center] max-[700px]:px-4" id="noticias" aria-labelledby="news-title">
          <div className="mx-auto flex min-h-[calc(100svh-clamp(2rem,6vh,4rem))] w-[min(1200px,100%)] flex-col">
            <SectionTitlePlaque title={t("newsTitle")} titleId="news-title" />
            <div className="mb-[clamp(1rem,3vh,2.5rem)] mt-1 text-center">
              <Link className="text-sm uppercase tracking-[.12em] text-[#e8d795] underline decoration-[#a8e5bc] underline-offset-8" href={routes.community}>{t("followCommunity")}</Link>
            </div>

            <div className="grid flex-1 grid-cols-[1.5fr_.85fr] gap-5 max-[980px]:grid-cols-1">
              {news.map((item, index) => (
                <Link className={`group flex flex-col overflow-hidden border border-[#cdb573]/45 bg-[#111719]/90 shadow-[0_24px_55px_rgba(2,10,12,.35)] ${index === 0 ? "row-span-2 min-h-[660px]" : "min-h-[320px]"} max-[980px]:min-h-[520px]`} href={item.href} key={item.title}>
                  <div className={`relative shrink-0 overflow-hidden ${index === 0 ? "h-[360px]" : "h-[132px]"} max-[980px]:h-[230px]`}>
                    <Image className="h-full w-full object-cover transition-transform duration-700 group-focus-visible:scale-[1.02]" src={["/media/landing/aurora.webp", "/media/landing/corsaria.webp", "/media/landing/solmar.webp"][index]} alt="" width={1920} height={1080} sizes={index === 0 ? "(max-width: 980px) 100vw, 62vw" : "(max-width: 980px) 100vw, 35vw"} />
                  </div>
                  <article className={`flex flex-1 flex-col text-[#f1f0e2] ${index === 0 ? "p-10" : "p-6"} max-[700px]:p-7`}>
                    <p className="text-[.62rem] uppercase tracking-[.18em] text-[#99deb4]">{item.category}</p>
                    <h3 className={`mt-4 font-toph leading-tight ${index === 0 ? "text-[clamp(2rem,3vw,3.4rem)]" : "text-[clamp(1.25rem,1.65vw,1.8rem)]"}`}>{item.title}</h3>
                    <p className="mt-5 text-sm leading-6 text-[#c6d4ca]">{item.description}</p>
                    <span className="mt-auto pt-7 text-[.65rem] uppercase tracking-[.12em] text-[#dac17c]">{t("discover")} →</span>
                  </article>
                </Link>
              ))}
            </div>
          </div>
        </section>
      </main>
      <SiteFooter />
    </div>
  );
}
