const CACHE_NAME = "toph-pwa-v10";
const PRECACHE_URLS = [
  "/pt/sem-conexao",
  "/en/offline",
  "/es/sin-conexion",
  "/icons/app-192.png",
  "/icons/app-512.png",
  "/media/branding/seal.svg",
  "/media/branding/t.svg",
  "/media/branding/toph.svg",
  "/media/branding/quill.svg",
  "/media/controls/wing.svg",
  "/media/controls/wing-mask.svg",
  "/media/landing/solmar.webp",
  "/fonts/crimson-pro.woff2",
  "/fonts/cinzel.woff2",
  "/site.css",
];

self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE_NAME).then((cache) => cache.addAll(PRECACHE_URLS)));
  self.skipWaiting();
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((key) => key !== CACHE_NAME).map((key) => caches.delete(key))))
  );
  self.clients.claim();
});

self.addEventListener("fetch", (event) => {
  const { request } = event;
  if (request.method !== "GET") return;

  if (request.mode === "navigate") {
    const locale = new URL(request.url).pathname.split("/")[1];
    const offlinePaths = { pt: "/pt/sem-conexao", en: "/en/offline", es: "/es/sin-conexion" };
    const offlineUrl = offlinePaths[locale] || offlinePaths.pt;
    event.respondWith(fetch(request).catch(() => caches.match(offlineUrl)));
    return;
  }

  const url = new URL(request.url);
  const isCacheableAsset =
    url.origin === self.location.origin &&
    (url.pathname === "/site.css" ||
      url.pathname === "/site.js" ||
      url.pathname.startsWith("/fonts/") ||
      url.pathname.startsWith("/icons/") ||
      url.pathname.startsWith("/media/"));

  if (!isCacheableAsset) return;

  event.respondWith(
    caches.match(request).then((cached) => {
      if (cached) return cached;
      return fetch(request).then((response) => {
        if (response.ok) {
          const copy = response.clone();
          caches.open(CACHE_NAME).then((cache) => cache.put(request, copy));
        }
        return response;
      });
    })
  );
});
