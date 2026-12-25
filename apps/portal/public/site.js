(() => {
  const cursor = document.querySelector(".jade-cursor");
  if (cursor && window.matchMedia("(hover: hover) and (pointer: fine)").matches) {
    const interactiveSelector =
      "a, button:not(:disabled), label, input[type='range'], summary, [role='button']:not([aria-disabled='true'])";
    const nativeSelector = "input:not([type='range']), select, textarea, [contenteditable='true']";
    document.documentElement.dataset.jadeCursor = "active";

    const moveCursor = (event) => {
      const target = event.target instanceof Element ? event.target : null;
      const native = Boolean(target?.closest(nativeSelector));
      const interactive = !native && Boolean(target?.closest(interactiveSelector));
      cursor.style.setProperty("--cursor-x", `${event.clientX}px`);
      cursor.style.setProperty("--cursor-y", `${event.clientY}px`);
      cursor.dataset.visible = native ? "false" : "true";
      cursor.dataset.interactive = interactive ? "true" : "false";
    };
    const hideCursor = () => {
      cursor.dataset.visible = "false";
    };
    window.addEventListener("pointermove", moveCursor, { passive: true });
    document.documentElement.addEventListener("mouseleave", hideCursor);
  }

  const setSheetOpen = (open) => {
    document.querySelectorAll("[data-mobile-sheet]").forEach((sheet) => {
      sheet.hidden = !open;
      sheet.classList.toggle("hidden", !open);
    });
    document.querySelectorAll("[data-mobile-open]").forEach((button) => {
      button.setAttribute("aria-expanded", String(open));
    });
    document.body.style.overflow = open ? "hidden" : "";
    if (open) {
      const firstClose = document.querySelector("[data-mobile-sheet] [data-mobile-close]");
      if (firstClose && firstClose.focus) firstClose.focus();
    }
  };

  document.addEventListener("click", (event) => {
    const target = event.target instanceof Element ? event.target : null;
    if (!target) return;
    if (target.closest("[data-mobile-open]")) {
      setSheetOpen(true);
      return;
    }
    if (target.closest("[data-mobile-close]")) {
      setSheetOpen(false);
    }
  });
  window.addEventListener("keydown", (event) => {
    if (event.key === "Escape") setSheetOpen(false);
  });

  document.querySelectorAll("[data-auto-submit]").forEach((input) => {
    input.addEventListener("change", () => {
      if (input.form) {
        if (input.form.requestSubmit) input.form.requestSubmit();
        else input.form.submit();
      }
    });
  });

  document.querySelectorAll("form[data-confirm]").forEach((form) => {
    form.addEventListener("submit", (event) => {
      if (!window.confirm(form.getAttribute("data-confirm") || "")) event.preventDefault();
    });
  });

  const turnstileBox = document.querySelector("[data-turnstile]");
  if (turnstileBox) initTurnstile(turnstileBox);

  function initTurnstile(box) {
    const target = box.querySelector("[data-turnstile-target]");
    const status = box.querySelector("[data-turnstile-status]");
    const form = box.closest("form");
    const input = form ? form.querySelector("[data-turnstile-input]") : null;
    const submit = form ? form.querySelector("[data-turnstile-submit]") : null;
    const sitekey = box.dataset.sitekey;
    const language = box.dataset.language || "pt-br";
    let widgetId = null;
    let loaded = false;

    const setStatus = (text, withRetry, retryLabel) => {
      if (!status) return;
      status.textContent = text;
      status.hidden = false;
      status.setAttribute("role", "alert");
      let retry = box.querySelector("[data-turnstile-retry]");
      if (!retry) {
        retry = document.createElement("button");
        retry.type = "button";
        retry.className = "min-h-11 text-moonsteel underline underline-offset-4";
        retry.dataset.turnstileRetry = "true";
        box.appendChild(retry);
      }
      retry.hidden = !withRetry;
      retry.textContent = retryLabel || box.dataset.retry || "Retry";
      retry.onclick = () => {
        if (!loaded) {
          window.location.reload();
          return;
        }
        status.hidden = true;
        retry.hidden = true;
        if (window.turnstile && widgetId) window.turnstile.reset(widgetId);
      };
    };

    const setToken = (token) => {
      if (input) input.value = token || "";
      if (submit) submit.disabled = !(token && token.length > 0);
    };
    setToken("");

    const script = document.createElement("script");
    script.src = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";
    script.async = true;
    script.defer = true;
    const timer = window.setTimeout(() => {
      setStatus(box.dataset.unavailable || "Unavailable", true, box.dataset.reload);
    }, 15000);
    script.onload = () => {
      window.clearTimeout(timer);
      if (!window.turnstile) {
        setStatus(box.dataset.unavailable || "Unavailable", true, box.dataset.reload);
        return;
      }
      loaded = true;
      if (status) status.hidden = true;
      try {
        widgetId = window.turnstile.render(target, {
          sitekey,
          theme: "dark",
          language,
          size: target && target.clientWidth < 300 ? "compact" : "normal",
          callback: (token) => {
            setToken(token);
            if (status) status.hidden = true;
          },
          "expired-callback": () => {
            setToken("");
            setStatus(box.dataset.expired || "Expired", true, box.dataset.retry);
          },
          "timeout-callback": () => {
            setToken("");
            setStatus(box.dataset.expired || "Expired", true, box.dataset.retry);
          },
          "error-callback": (code) => {
            setToken("");
            const suffix = /^\d{6}$/.test(String(code)) ? ` (Cloudflare ${code})` : "";
            setStatus((box.dataset.failed || "Failed") + suffix, true, box.dataset.retry);
            return true;
          },
        });
        if (!widgetId) setStatus(box.dataset.failed || "Failed", true, box.dataset.retry);
      } catch {
        setStatus(box.dataset.failed || "Failed", true, box.dataset.retry);
      }
    };
    script.onerror = () => {
      window.clearTimeout(timer);
      setStatus(box.dataset.unavailable || "Unavailable", true, box.dataset.reload);
    };
    document.head.appendChild(script);
  }
})();
