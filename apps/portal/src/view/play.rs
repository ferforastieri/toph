use leptos::prelude::*;

use crate::api::{Account, Character, GameTicket};
use crate::i18n::Page;
use crate::view::{ViewCtx, button_class};

pub use toph_protocol::play::{
    Boot as PlayBoot, BootCharacter as PlayCharacter, BootLabels as PlayLabels,
};

pub fn play_boot(ctx: &ViewCtx, ticket: &GameTicket, character: &Character) -> PlayBoot {
    let exit_url = ctx.path(&Page::Account);
    PlayBoot {
        endpoint: ticket.server.login_endpoint.clone(),
        ticket: ticket.ticket.clone(),
        character: PlayCharacter {
            id: character.id.clone(),
            name: character.name.clone(),
            archetype: character.archetype.clone(),
            level: character.level,
            hp_percent: character.hp_percent,
            mana_percent: character.mana_percent,
        },
        server_id: ticket.server.id.clone(),
        server_name: ticket.server.name.clone(),
        locale: ctx.locale.code().to_string(),
        exit_url,
        labels: PlayLabels {
            unsupported: ctx.t("Play.unsupported"),
            error: ctx.t("Play.error"),
            retry: ctx.t("Play.retry"),
            exit: ctx.t("Play.exit"),
        },
    }
}

pub fn play_page(ctx: &ViewCtx, boot: &PlayBoot, _account: &Account) -> AnyView {
    let boot_json = serde_json::to_string(boot).unwrap_or_else(|_| "{}".into());
    let boot_js = boot_json.replace("</", "<\\/");
    let loading = ctx.t("Play.joining");
    let retry = ctx.t("Play.retry");
    let canvas_label = ctx.t("Play.canvas");
    let script = format!(
        "window.__TOPH_BOOT__ = {boot_js};\n\
         (function(){{ const status=document.getElementById('toph-game-status'); const retry=document.getElementById('toph-game-retry'); if(retry) retry.addEventListener('click',()=>location.reload()); \
         import('/game/toph-game.js?v=2').then(m => m.default({{ module_or_path: '/game/toph-game_bg.wasm?v=2' }})).catch(err => {{ console.error(err); if(status) status.textContent = window.__TOPH_BOOT__.labels.error; if(retry) retry.hidden=false; }}); }})();",
    );
    view! {
        <main class="game-shell">
            <canvas id="toph-game" class="game-canvas" tabindex="0" aria-label=canvas_label></canvas>
            <section class="game-overlay toph-scene-citadel" id="toph-game-overlay" role="status">
                <h1><img src="/media/branding/toph.svg" alt="Toph" width="1200" height="480" class="h-auto w-[min(64vw,25rem)]" /></h1>
                <p class="max-w-md text-balance font-display text-lg font-semibold text-[#fff3d0] [text-shadow:0_2px_5px_#00100d]" id="toph-game-status" role="status">{loading}</p>
                <progress class="w-56 accent-jade" aria-label=ctx.t("Play.loading")></progress>
                <button class=button_class("primary", false) type="button" id="toph-game-retry" hidden="hidden">{retry}</button>
            </section>
            <script type="module" inner_html=script></script>
        </main>
    }
    .into_any()
}

pub fn play_error_page(ctx: &ViewCtx, message: String) -> AnyView {
    let exit = ctx.path(&Page::Account);
    let exit_label = ctx.t("Play.exit");
    view! {
        <main class="game-shell">
            <section class="game-overlay toph-scene-citadel" role="alert">
                <h1><img src="/media/branding/toph.svg" alt="Toph" width="1200" height="480" class="h-auto w-[min(64vw,25rem)]" /></h1>
                <p class="max-w-md text-balance font-display text-lg font-semibold text-[#fff3d0] [text-shadow:0_2px_5px_#00100d]">{message}</p>
                <a class=button_class("primary", false) href=exit>{exit_label}</a>
            </section>
        </main>
    }
    .into_any()
}
