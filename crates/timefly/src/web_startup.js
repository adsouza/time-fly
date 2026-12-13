// GitHub Pages supplies the HTML loader. The development runner has its own page.
export function advanceStartup(stage, message) {
    globalThis.timeFlyStartup?.advance(stage, message);
}

export function finishEngineStartup() {
    // Close the WASM timer at Rust entry, then keep the message through a paint.
    advanceStartup(undefined, "Starting the game engine…");
    installPbrCompatibility();
    return waitForStartupPaint();
}

// Bevy 0.20.1's non-bindless PBR shaders give each texture and sampler a local
// name just before sampling. WebKit rejects the whole module, including vertex
// entry points, without the optional WGSL texture_and_sampler_let feature (#516).
// Match only Bevy's generated binding pairs and their immediately following
// sample, with an optional UV selection. Never substitute across a block boundary.
const pbrSample = new RegExp(
    String.raw`\blet (?<tex>texture|clearcoat_texture) = (?<image>\w+pbr_bindings_\w+_texture);` +
    String.raw`(?<gap>\s*)let (?<smp>sampler_|clearcoat_sampler) = (?<sampler>\w+pbr_bindings_\w+_sampler);` +
    String.raw`(?<call>(?:\s*let \w+ = uv(?:_b)?;)?[^;{}]*?\btextureSample(?:Bias|Grad)\(\s*)` +
    String.raw`\k<tex>,(?<space>\s*)\k<smp>,`,
    "g",
);

let pbrCompatibilityInstalled = false;

function installPbrCompatibility() {
    const prototype = globalThis.GPUDevice?.prototype;
    if (pbrCompatibilityInstalled || !prototype?.createShaderModule ||
        globalThis.navigator?.gpu?.wgslLanguageFeatures?.has("texture_and_sampler_let")) return;

    const create = prototype.createShaderModule;
    prototype.createShaderModule = function (descriptor) {
        const code = descriptor?.code;
        if (typeof code === "string" && code.includes("pbr_bindings_")) {
            // Retain line breaks for the browser's shader diagnostics.
            const direct = code.replace(pbrSample, "$<gap>$<call>$<image>,$<space>$<sampler>,");
            if (direct !== code) return create.call(this, { ...descriptor, code: direct });
        }
        return create.call(this, descriptor);
    };
    pbrCompatibilityInstalled = true;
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
