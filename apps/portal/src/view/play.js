const status = document.getElementById('toph-game-status');
const retry = document.getElementById('toph-game-retry');
retry.addEventListener('click', () => location.reload());

async function renderer() {
    if (!navigator.gpu) return '';
    try {
        const response = await fetch('/game/region.json', {cache: 'no-store'});
        if (response.ok && (await response.json()).renderers.webgpu &&
            await navigator.gpu.requestAdapter()) return 'webgpu/';
    } catch {
        // A disabled adapter or a legacy bundle can still use WebGL 2.
    }
    return '';
}

async function join() {
    if (!window.isSecureContext || typeof window.WebTransport !== 'function') {
        status.textContent = window.__TOPH_BOOT__.labels.unsupported;
        retry.hidden = false;
        return;
    }
    const base = '/game/' + await renderer();
    const client = await import(base + 'toph-game.js?v=4');
    await client.default({ module_or_path: base + 'toph-game_bg.wasm?v=4' });
}

join().catch(error => {
    console.error(error);
    status.textContent = window.__TOPH_BOOT__.labels.error;
    retry.hidden = false;
});
