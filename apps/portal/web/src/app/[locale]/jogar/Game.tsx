"use client";

import { useEffect, useRef, useState } from "react";
import Script from "next/script";
import Image from "next/image";
import { useLocale, useTranslations } from "next-intl";
import { useAccount } from "@/app/api/_react-query/authentication/get-account";
import { issueTicket } from "@/app/api/_react-query/game-servers/game-ticket";
import { ApiError } from "@/app/api/_react-query/http";
import { Button } from "@/components/ui/Button";
import type { HudCharacter } from "@/components/game/CharacterHud";
import { FieldTools, type Combat } from "./FieldTools";
import { getPathname } from "@/i18n/navigation";
import { routes } from "@/i18n/routing";

type Engine = { startGame(): Promise<void>; requestQuit(): void };
type Join = (endpoint: string, ticket: string, character: string) => void;
type Phase = "loading" | "joining" | "ready" | "error" | "unsupported";

declare global {
  interface Window {
    Engine: new (config: {
      canvas: HTMLCanvasElement;
      executable: string;
      canvasResizePolicy: number;
      onProgress: (loaded: number, total: number) => void;
    }) => Engine;
    tophJoin?: (join: Join) => void;
    tophStatus?: (...message: ["error"] | ["ready", string, string, number, number, number]) => void;
    tophMap?: (expanded: boolean) => void;
    tophToggleMap?: () => void;
    tophCombat?: (json: string) => void;
    tophCommand?: (name: string, options?: string) => void;
  }
}

export function Game({ character, server }: { character: string; server: string }) {
  const t = useTranslations("Play");
  const locale = useLocale();
  const account = useAccount();
  const login = getPathname({ locale, href: routes.login });
  const [phase, setPhase] = useState<Phase>("loading");
  const [engineReady, setEngineReady] = useState(false);
  const [progress, setProgress] = useState(0);
  const [hero, setHero] = useState<HudCharacter>();
  const [combat, setCombat] = useState<Combat>();
  const [mapOpen, setMapOpen] = useState(false);
  const canvas = useRef<HTMLCanvasElement>(null);
  const retryTicket = useRef<(() => void) | null>(null);
  const user = account.data?.accountId;

  useEffect(() => {
    if (account.data === null) location.replace(login);
  }, [account.data, login]);

  useEffect(() => {
    const surface = canvas.current;
    if (user === undefined || !surface || !engineReady) return;
    let engine: Engine | undefined;
    const controller = new AbortController();
    const { signal } = controller;
    const fail = () => {
      if (signal.aborted) return;
      controller.abort();
      retryTicket.current = null;
      setPhase("error");
      engine?.requestQuit();
    };
    let timeout = window.setTimeout(fail, 120_000);
    async function start(surface: HTMLCanvasElement) {
      if (signal.aborted) return;
      try {
        if (!document.createElement("canvas").getContext("webgl2")) {
          clearTimeout(timeout);
          setPhase("unsupported");
          return;
        }
        window.tophMap = setMapOpen;
        window.tophCombat = json => {
          if (!signal.aborted) setCombat(JSON.parse(json) as Combat);
        };
        window.tophStatus = (...message) => {
          if (signal.aborted) return;
          clearTimeout(timeout);
          setPhase(message[0]);
          if (message[0] === "ready") {
            const [, name, archetype, level, hpPercent, manaPercent] = message;
            setHero({ name, archetype, level, hpPercent, manaPercent });
            setMapOpen(false);
            surface.focus();
          }
        };
        window.tophJoin = join => {
          if (signal.aborted) return;
          delete window.tophJoin;
          // Before a socket opens we can retry without restarting the WebAssembly runtime.
          async function connect() {
            retryTicket.current = null;
            setPhase("joining");
            clearTimeout(timeout);
            timeout = window.setTimeout(fail, 120_000);
            const result = await issueTicket(server, signal).catch(error => {
              if (signal.aborted) return;
              clearTimeout(timeout);
              if (error instanceof ApiError && error.status === 401) {
                location.replace(login);
                return;
              }
              retryTicket.current = connect;
              setPhase("error");
            });
            if (signal.aborted || !result) return;
            try {
              const url = new URL(result.server.loginEndpoint);
              const local = ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname);
              if (url.protocol !== "wss:" && !(local && url.protocol === "ws:")) return fail();
              join(url.href, result.ticket, character);
            } catch { fail(); }
          }
          void connect();
        };
        engine = new window.Engine({
          canvas: surface, executable: "/game/toph", canvasResizePolicy: 2,
          onProgress: (loaded, total) => { if (total > 0) setProgress(Math.floor(100 * loaded / total)); },
        });
        await engine.startGame();
        if (signal.aborted) engine.requestQuit();
      } catch { fail(); }
    }
    void start(surface);
    return () => {
      clearTimeout(timeout);
      controller.abort();
      retryTicket.current = null;
      delete window.tophJoin;
      delete window.tophStatus;
      delete window.tophMap;
      delete window.tophCombat;
      delete window.tophCommand;
      delete window.tophToggleMap;
      engine?.requestQuit();
    };
  }, [character, server, login, user, engineReady]);

  const state = account.isError ? "error" : phase;
  return (
    <main className="fixed inset-0 z-[200] isolate bg-abyss text-moonsteel">
      {user !== undefined && (
        <Script src="/game/toph.js" onReady={() => setEngineReady(true)} onError={() => setPhase("error")} />
      )}
      <canvas id="toph-game" ref={canvas} tabIndex={0} aria-label={t("canvas")} aria-describedby={state === "ready" && !mapOpen ? "controls" : undefined}
        className="block size-full touch-none" onContextMenu={e => e.preventDefault()} />
      {state !== "ready" && (
        <section className="toph-scene-citadel absolute inset-0 grid place-content-center justify-items-center gap-5 bg-abyss px-6 text-center">
          <h1><Image src="/media/branding/toph.svg" alt="Toph" width={1200} height={480} preload className="h-auto w-[min(64vw,25rem)]" /></h1>
          <p className="max-w-md text-balance font-display text-lg font-semibold text-[#fff3d0] [text-shadow:0_2px_5px_#00100d]" role={state === "error" ? "alert" : "status"}>{t(state)}</p>
          {state === "loading" && progress > 0 && <progress className="w-56 accent-jade" aria-label={t("loading")} max={100} value={progress} />}
          {state === "error" && <Button type="button" onClick={() => {
            if (retryTicket.current) retryTicket.current();
            else location.reload();
          }}>{t("retry")}</Button>}
        </section>
      )}
      {state === "ready" && hero && <FieldTools exit={getPathname({ locale, href: routes.client })}
        hero={hero} combat={combat} expanded={mapOpen} />}
      {(state === "error" || state === "unsupported") && <a className="absolute bottom-5 right-5 underline" href={getPathname({ locale, href: routes.client })}>{t("exit")}</a>}
    </main>
  );
}
