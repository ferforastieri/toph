"use client";

import Script from "next/script";
import { useLocale, useTranslations } from "next-intl";
import { useEffect, useRef, useState } from "react";
import { Alert } from "@/components/ui/Alert";

declare global {
  interface Window {
    turnstile?: {
      render(element: HTMLElement, options: Record<string, unknown>): string | undefined;
      remove(widgetId: string): void;
    };
  }
}

type ChallengeFailure = { reason: "expired" | "failed"; code?: string };

export function Turnstile({ onToken, onRetry }: { onToken(token: string): void; onRetry(): void }) {
  const locale = useLocale();
  const t = useTranslations("Turnstile");
  const target = useRef<HTMLDivElement>(null);
  const [script, setScript] = useState<"loading" | "ready" | "unavailable">("loading");
  const [failure, setFailure] = useState<ChallengeFailure | null>(null);
  const siteKey = process.env.NEXT_PUBLIC_TURNSTILE_SITE_KEY;

  function scriptLoaded() {
    setScript(window.turnstile ? "ready" : "unavailable");
  }

  useEffect(() => {
    if (!siteKey) {
      if (process.env.NODE_ENV !== "production") onToken("development-bypass");
      return;
    }
    if (script === "loading") {
      const timeout = window.setTimeout(() => setScript("unavailable"), 15000);
      return () => clearTimeout(timeout);
    }
    const api = window.turnstile;
    const element = target.current;
    if (script !== "ready" || !api || !element) return;

    let active = true;
    function update(token: string, error: ChallengeFailure | null) {
      if (!active) return;
      onToken(token);
      setFailure(error);
    }

    let widget: string | undefined;
    try {
      widget = api.render(element, {
        sitekey: siteKey,
        theme: "dark",
        language: locale === "pt" ? "pt-br" : locale,
        size: element.clientWidth < 300 ? "compact" : "normal",
        callback: (token: string) => update(token, null),
        "expired-callback": () => update("", { reason: "expired" }),
        "timeout-callback": () => update("", { reason: "expired" }),
        "error-callback": (code: string) => {
          update("", { reason: "failed", code: /^\d{6}$/.test(code) ? code : undefined });
          return true;
        },
      });
      if (!widget) update("", { reason: "failed" });
    } catch {
      update("", { reason: "failed" });
    }
    return () => {
      active = false;
      onToken("");
      if (widget) api.remove(widget);
    };
  }, [locale, onToken, script, siteKey]);

  if (!siteKey) return <div className="flex min-h-[65px] w-full items-center justify-center" aria-label={t("aria")}>
    {process.env.NODE_ENV === "production"
      ? <p role="alert" className="text-sm text-danger">{t("notConfigured")}</p>
      : <p className="text-xs uppercase tracking-[.08em] text-mist">{t("development")}</p>}
  </div>;

  const unavailable = script === "unavailable";
  return <div className="min-h-[65px] text-center" role="group" aria-label={t("aria")}>
    <Script src="https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit"
      onReady={scriptLoaded} onLoad={scriptLoaded} onError={() => setScript("unavailable")} />
    {script === "loading" && <p role="status" className="text-sm text-mist">{t("loading")}</p>}
    <div ref={target} className="flex w-full justify-center" />
    {(unavailable || failure) && <>
      <Alert role="alert" className="wrap-anywhere">
        {unavailable ? t("unavailable") : failure && t(failure.reason)}
        {failure?.code && ` (Cloudflare ${failure.code})`}
      </Alert>
      <button type="button" className="min-h-11 text-moonsteel underline underline-offset-4"
        onClick={unavailable ? () => window.location.reload() : onRetry}>
        {t(unavailable ? "reload" : "retry")}
      </button>
    </>}
  </div>;
}
