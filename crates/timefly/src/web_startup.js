// GitHub Pages supplies the HTML loader. The development runner has its own page.
export function advanceStartup(stage, message) {
    globalThis.timeFlyStartup?.advance(stage, message);
}

export function finishEngineStartup() {
    // Close the WASM timer at Rust entry, then keep the message through a paint.
    advanceStartup(undefined, "Starting the game engine…");
    return waitForStartupPaint();
}

export function waitForStartupPaint() {
    if (!globalThis.timeFlyStartup || document.hidden) return Promise.resolve();
    return new Promise(resolve => {
        const timeout = setTimeout(resolve, 100);
        requestAnimationFrame(() => requestAnimationFrame(() => {
            clearTimeout(timeout);
            resolve();
        }));
    });
}

export function handoffStartup() {
    const startup = globalThis.timeFlyStartup;
    if (startup?.globeLoading) startup.globeLoading();
    else startup?.handoff();
}

export function updateGlobeStartup(message, loaded, total) {
    globalThis.timeFlyStartup?.globeStatus?.(message, loaded, total);
}

export function stopStartup() {
    globalThis.timeFlyStartup?.stop();
}

export function failStartup() {
    globalThis.timeFlyStartup?.fail();
}
