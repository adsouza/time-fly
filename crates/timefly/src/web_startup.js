// GitHub Pages supplies the HTML loader. The development runner has its own page.
export function advanceStartup(stage, message) {
    globalThis.timeFlyStartup?.advance(stage, message);
}

export function finishEngineStartup() {
    // Close the WASM timer at Rust entry, then keep the message through a paint.
    advanceStartup(undefined, "Starting the game engine…");
    installPbrCompatibility();
    installAudioUnlock();
    return waitForStartupPaint();
}

// Browsers start an AudioContext suspended until the page has had a click, tap or key press
// (their autoplay rules). The game's audio backend makes its context at startup, before any
// of those, so keep every context the page uses and resume the suspended ones at each
// gesture (sound plan D6). Later gestures matter too: Safari suspends a context after an
// interruption such as a call.
//
// The contexts are found through the prototype, not by replacing `AudioContext`: the
// generated loader keeps its own reference to the constructor from before this runs
// (`lAudioContext`), so a replaced global never sees the game's context, which then stayed
// suspended for good. The audio backend calls `createBuffer` and `createBufferSource` on its
// context for every block it plays, so a context is known from its first block.
let audioUnlockInstalled = false;

export function installAudioUnlock(scope = globalThis) {
    const Base = scope.AudioContext ?? scope.webkitAudioContext;
    if (audioUnlockInstalled || typeof Base !== "function") return;
    audioUnlockInstalled = true;
    const contexts = new Set();
    const activated = () => scope.navigator?.userActivation?.hasBeenActive === true;
    const wake = context => {
        if (context.state === "suspended") context.resume().catch(() => {});
    };
    const keep = context => {
        if (!(context instanceof Base) || contexts.has(context)) return;
        contexts.add(context);
        // Made after the page's first gesture: resume it now, not at the next one.
        if (activated()) wake(context);
    };
    const proto = Object.getPrototypeOf(Base.prototype)?.createBuffer
        ? Object.getPrototypeOf(Base.prototype)
        : Base.prototype;
    for (const name of ["createBuffer", "createBufferSource", "createGain"]) {
        const original = proto[name];
        if (typeof original !== "function") continue;
        proto[name] = function (...args) {
            keep(this);
            return original.apply(this, args);
        };
    }
    const resume = () => contexts.forEach(wake);
    for (const type of ["pointerdown", "keydown", "touchend"]) {
        scope.addEventListener(type, resume, { capture: true, passive: true });
    }
    return contexts;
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

// Fades out the loading screen's music (packaging/web/loading-music.js), if it is playing.
export function endLoadingMusic() {
    globalThis.timeFlyLoadingMusic?.end();
    delete globalThis.timeFlyLoadingMusic;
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
