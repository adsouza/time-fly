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

// All first attempts share the connection. Allow time for the whole table set,
// including response bodies. A retry gets a fresh controller and deadline.
export async function fetchTable(url, reload, timeoutMs = 120_000) {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), timeoutMs);
    try {
        const response = await fetch(url, {
            signal: controller.signal,
            cache: reload ? "reload" : "default",
        });
        if (!response.ok) throw new Error(`HTTP ${response.status}`);
        return await response.arrayBuffer();
    } finally {
        clearTimeout(timer);
    }
}
