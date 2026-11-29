// GitHub Pages supplies the HTML loader. The development runner has its own page.
export function advanceStartup(stage, message) {
    globalThis.timeFlyStartup?.advance(stage, message);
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
    globalThis.timeFlyStartup?.handoff();
}

export function stopStartup() {
    globalThis.timeFlyStartup?.stop();
}

export function failStartup() {
    globalThis.timeFlyStartup?.fail();
}
