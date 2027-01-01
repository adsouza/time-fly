// GitHub Pages supplies the HTML loader. The development runner has its own page.
export function advanceStartup(stage, message) {
    globalThis.timeFlyStartup?.advance(stage, message);
}

export function finishEngineStartup() {
    // Close the WASM timer at Rust entry, then keep the message through a paint.
    advanceStartup(undefined, "Starting the game engine…");
    installPbrCompatibility();
    installUnwaitedBuffers();
    installUnwaitedPipelines();
    installAudioUnlock();
    installAudioQueue();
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

// The class that has the methods which make audio nodes: `BaseAudioContext`, or an old browser's
// context itself.
function audioPrototype(Base) {
    const base = Object.getPrototypeOf(Base.prototype);
    return base?.createBuffer ? base : Base.prototype;
}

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
    const proto = audioPrototype(Base);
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

// The game's sound is made on the page's main thread, a block of 2,048 samples at a time, by cpal.
// It has two blocks on the way, 0.09 s of sound, and makes the next when one has ended. A frame or
// a load that holds the page longer leaves a gap, and cpal then plays the late blocks over each
// other until its clock has caught up, which crackles.
//
// So the page queues the blocks itself: each starts where the last one ends, and cpal is asked for
// the next at once, not when one has ended, until the queue is as long as it should be. That is
// the longest hold-up of late with a block to spare, for a sound is heard so much later than what
// makes it.
const QUEUE_MIN_S = 0.1;
const QUEUE_MAX_S = 0.35;
// How fast the queue shortens again (seconds a second).
const QUEUE_SHRINK = 0.01;
// After a gap: how soon the sound takes up again, and how long it takes to swell.
const RESTART_S = 0.03;
const SWELL_S = 0.01;

let audioQueueInstalled = false;

export function installAudioQueue(scope = globalThis) {
    const Base = scope.AudioContext ?? scope.webkitAudioContext;
    if (audioQueueInstalled || typeof Base !== "function") return;
    audioQueueInstalled = true;
    const proto = audioPrototype(Base);
    const { createBufferSource } = proto;
    const queues = new WeakMap();
    proto.createBufferSource = function () {
        const source = createBufferSource.call(this);
        const { addEventListener } = source;
        // cpal alone listens for a source's end this way before it starts it.
        source.addEventListener = (type, listener, ...options) => {
            if (type !== "ended") return addEventListener.call(source, type, listener, ...options);
            if (!queues.has(this)) {
                queues.set(this, new BlockQueue(this, () => createBufferSource.call(this)));
            }
            source.start = () => queues.get(this).add(source.buffer, listener);
        };
        return source;
    };
}

class BlockQueue {
    constructor(context, createSource) {
        this.context = context;
        this.createSource = createSource;
        // What makes the next blocks, the ends of the queue and of the last filling, how long
        // the queue should be, and the buffers that have been played.
        this.makers = [];
        this.end = 0;
        this.filled = 0;
        this.length = QUEUE_MIN_S;
        this.spare = [];
        this.filling = false;
    }

    // Queues a copy of `block`, whose buffer cpal fills again for the next one. `makeNext` makes it.
    add(block, makeNext) {
        const { context } = this;
        const late = this.end <= context.currentTime;
        const at = late ? context.currentTime + RESTART_S : this.end;
        const buffer = this.spare.pop()
            ?? context.createBuffer(block.numberOfChannels, block.length, block.sampleRate);
        for (let channel = 0; channel < block.numberOfChannels; channel += 1) {
            const samples = block.getChannelData(channel);
            if (late) swell(samples, SWELL_S * block.sampleRate);
            buffer.copyToChannel(samples, channel);
        }
        const source = this.createSource();
        source.buffer = buffer;
        source.connect(context.destination);
        source.onended = () => {
            this.spare.push(buffer);
            this.fill();
        };
        source.start(at);
        this.end = at + block.length / block.sampleRate;
        this.makers.push(makeNext);
        // cpal is still at work on this block here.
        if (!this.filling) queueMicrotask(() => this.fill());
    }

    fill() {
        const now = this.context.currentTime;
        const since = now - this.filled;
        this.filled = now;
        const block = this.spare[0]?.duration ?? 0;
        this.length = Math.min(
            QUEUE_MAX_S,
            Math.max(QUEUE_MIN_S, since + block, this.length - QUEUE_SHRINK * since),
        );
        this.filling = true;
        try {
            while (this.makers.length > 0 && this.end - this.context.currentTime < this.length) {
                this.makers.shift()();
            }
        } finally {
            this.filling = false;
        }
    }
}

function swell(samples, over) {
    for (let i = 0; i < Math.min(over, samples.length); i += 1) samples[i] *= i / over;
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

// Safari keeps every buffer's memory in its graphics process. A page that asks for some
// (`getMappedRange`) stands still until that process answers, and it does one thing after another:
// while it prepares the game's shaders that took 15 seconds, after which Safari gives up and
// hands out nothing. So there the game asks for none.
export function memoryWaitsForGraphics(scope = globalThis) {
    return scope.navigator?.vendor?.startsWith("Apple") === true;
}

// A buffer made with its first contents (`mappedAtCreation`) lends the page its memory. In Safari
// the page lends memory of its own, and sends the contents along when the buffer is unmapped.
const BUFFER_MAP = 0x1 | 0x2; // GPUBufferUsage.MAP_READ, MAP_WRITE
const BUFFER_COPY_DST = 0x8;

let unwaitedBuffersInstalled = false;

export function installUnwaitedBuffers(scope = globalThis) {
    const prototype = scope.GPUDevice?.prototype;
    if (unwaitedBuffersInstalled || !prototype?.createBuffer || !memoryWaitsForGraphics(scope)) {
        return;
    }
    unwaitedBuffersInstalled = true;

    const create = prototype.createBuffer;
    prototype.createBuffer = function (descriptor) {
        if (!descriptor?.mappedAtCreation || descriptor.usage & BUFFER_MAP) {
            return create.call(this, descriptor);
        }
        const { queue } = this;
        const usage = descriptor.usage | BUFFER_COPY_DST;
        const buffer = create.call(this, { ...descriptor, usage, mappedAtCreation: false });
        const lent = [];
        buffer.getMappedRange = (offset = 0, size = descriptor.size - offset) => {
            const memory = new ArrayBuffer(size);
            lent.push([offset, memory]);
            return memory;
        };
        buffer.unmap = () => {
            delete buffer.getMappedRange;
            delete buffer.unmap;
            for (const [offset, memory] of lent) queue.writeBuffer(buffer, offset, memory);
        };
        return buffer;
    };
}

// Nor does a page wait for its shaders by itself: Safari holds one that drew on its canvas until
// its graphics process has caught up, and that prepares the pipelines a frame asked for one after
// another, some 40 seconds of them on a first visit. So the game draws beside the canvas, and a
// frame that asked for pipelines is shown, and the next one drawn, when they are ready. The page
// and its sound go on meanwhile. The loading screen stays until the game's first picture is shown.
let unwaitedPipelinesInstalled = false;
let startupOver = false;

export function installUnwaitedPipelines(scope = globalThis) {
    const device = scope.GPUDevice?.prototype;
    const canvas = scope.GPUCanvasContext?.prototype;
    if (unwaitedPipelinesInstalled || !device || !canvas || !memoryWaitsForGraphics(scope)) return;
    unwaitedPipelinesInstalled = true;

    let preparing; // The queue that new pipelines hold up.
    for (const name of ["createRenderPipeline", "createComputePipeline"]) {
        const create = device[name];
        device[name] = function (descriptor) {
            preparing = this.queue;
            return create.call(this, descriptor);
        };
    }
    const show = drawBesideCanvas(scope, canvas);

    const { requestAnimationFrame: request, cancelAnimationFrame: cancel } = scope;
    const current = new Map(); // The browser's newest number of a frame, by the one it was given.
    scope.requestAnimationFrame = callback => {
        const next = () => {
            if (current.has(id)) current.set(id, request.call(scope, frame));
        };
        const frame = time => {
            const queue = preparing;
            preparing = undefined;
            if (!queue) {
                current.delete(id);
                callback(time);
                if (!preparing) show();
                return;
            }
            const endNotice = noticePreparation(scope);
            const again = () => {
                endNotice();
                show();
                // The canvas has to be out before the next frame asks for more.
                if (current.has(id)) current.set(id, request.call(scope, next));
            };
            queue.onSubmittedWorkDone().then(again, again);
        };
        const id = request.call(scope, frame);
        current.set(id, id);
        return id;
    };
    scope.cancelAnimationFrame = id => {
        cancel.call(scope, current.get(id) ?? id);
        current.delete(id);
    };
}

const TEXTURE_COPY_SRC = 0x1; // GPUTextureUsage.COPY_SRC, COPY_DST, RENDER_ATTACHMENT
const TEXTURE_COPY_DST = 0x2;
const TEXTURE_RENDER_ATTACHMENT = 0x10;

// Gives the game a texture of the canvas's kind to draw on. Returns what puts it on the canvas.
function drawBesideCanvas(scope, canvas) {
    const { configure, getCurrentTexture } = canvas;
    const configurations = new WeakMap();
    let beside;
    let drawn;
    canvas.configure = function (configuration) {
        const { usage = TEXTURE_RENDER_ATTACHMENT } = configuration;
        configurations.set(this, configuration);
        return configure.call(this, { ...configuration, usage: usage | TEXTURE_COPY_DST });
    };
    canvas.getCurrentTexture = function () {
        const { width, height } = this.canvas;
        const configuration = configurations.get(this);
        if (beside?.width !== width || beside.height !== height) {
            beside?.destroy();
            const { device, format, viewFormats, usage = TEXTURE_RENDER_ATTACHMENT } = configuration;
            beside = device.createTexture({
                size: [width, height],
                format,
                viewFormats,
                usage: usage | TEXTURE_COPY_SRC,
            });
        }
        drawn = { context: this, device: configuration.device };
        return beside;
    };
    return () => {
        if (!drawn || (scope.timeFlyStartup && !startupOver)) return;
        const { context, device } = drawn;
        drawn = undefined;
        const texture = getCurrentTexture.call(context);
        // The canvas may have a new size since: the next frame is drawn for it.
        if (texture.width !== beside.width || texture.height !== beside.height) return;
        const encoder = device.createCommandEncoder();
        encoder.copyTextureToTexture({ texture: beside }, { texture }, [beside.width, beside.height]);
        device.queue.submit([encoder.finish()]);
        if (startupOver) globeIsUp(scope);
        startupOver = false;
    };
}

// Says why the picture stands still, if it does for long. The loading screen has words of its own.
const PREPARING_NOTICE_AFTER_MS = 400;

function noticePreparation(scope) {
    if (scope.timeFlyStartup) return () => {};
    let notice;
    const timer = setTimeout(() => {
        notice = scope.document.createElement("p");
        notice.role = "status";
        notice.textContent = "Preparing graphics…";
        notice.style.cssText = "position: fixed; inset: auto 0 20%; margin: auto; width: fit-content;"
            + "padding: 0.5rem 1rem; border-radius: 0.5rem; background: #101c28cc; color: #fff;"
            + "font: 1rem system-ui, sans-serif; pointer-events: none;";
        scope.document.body.append(notice);
    }, PREPARING_NOTICE_AFTER_MS);
    return () => {
        clearTimeout(timer);
        notice?.remove();
    };
}

// Multisampled edges multiply the cost of small triangles where a browser hands the shaders on in a
// way that runs them more often than once a pixel: with four samples an M4 took 126 ms over New York
// at an iPad's 2360 by 1640 pixels in Safari with WebGPU, and 250 ms in Chrome with WebGL, against
// 10 and 17 with one (2026-12-25). Chrome's WebGPU doesn't mind, and keeps them. True where the game
// is to draw with a single sample (and skip the depth prepass on WebGL2, smoothing with FXAA on
// desktop WebGL2 and Safari WebGPU); `?edges=4x` keeps four samples anywhere.
export function smoothsEdgesAfter(webgl, scope = globalThis) {
    const asked = new URLSearchParams(scope.location?.search).get("edges");
    return asked !== "4x" && (webgl || memoryWaitsForGraphics(scope));
}

const cappedDprScopes = new WeakSet();

// Caps devicePixelRatio on mobile WebGL2 to avoid oversized backing buffers (e.g. DPR 2.6-3.0 on
// high-density phones). Deleting ResizeObserverEntry.prototype.devicePixelContentBoxSize makes
// winit use its contentRect * devicePixelRatio fallback. `?dpr=native` keeps the native ratio.
export function capMobileWebGlDpr(maxDpr = 2, scope = globalThis) {
    try {
        if (!scope || cappedDprScopes.has(scope)) return false;
        const asked = new URLSearchParams(scope.location?.search).get("dpr");
        if (asked === "native") return false;
        const descriptor = Object.getOwnPropertyDescriptor(scope, "devicePixelRatio");
        const protoDescriptor = descriptor
            ? undefined
            : Object.getOwnPropertyDescriptor(Object.getPrototypeOf(scope) ?? {}, "devicePixelRatio");
        const existing = descriptor ?? protoDescriptor;
        const readRealDpr = existing?.get
            ? () => existing.get.call(scope)
            : (() => {
                const raw = existing && "value" in existing ? existing.value : scope.devicePixelRatio;
                return () => raw;
            })();
        const dpr = readRealDpr();
        if (!Number.isFinite(dpr) || dpr <= maxDpr) return false;
        if (existing && existing.configurable === false) return false;
        Object.defineProperty(scope, "devicePixelRatio", {
            configurable: true,
            enumerable: existing?.enumerable ?? true,
            get: () => Math.min(readRealDpr(), maxDpr),
        });
        const entryProto = scope.ResizeObserverEntry?.prototype;
        if (entryProto && "devicePixelContentBoxSize" in entryProto) {
            const boxDesc = Object.getOwnPropertyDescriptor(entryProto, "devicePixelContentBoxSize");
            if (!boxDesc || boxDesc.configurable) {
                delete entryProto.devicePixelContentBoxSize;
            }
        }
        cappedDprScopes.add(scope);
        return true;
    } catch {
        return false;
    }
}

const opaqueWebGlPrototypes = new WeakSet();

// Defaults WebGL2 context options to `{ alpha: false, powerPreference: "high-performance" }` while
// preserving any caller-supplied options and leaving other context types untouched.
export function installOpaqueWebGlContext(scope = globalThis) {
    const prototype = scope?.HTMLCanvasElement?.prototype;
    const original = prototype?.getContext;
    if (typeof original !== "function" || opaqueWebGlPrototypes.has(prototype)) return false;
    opaqueWebGlPrototypes.add(prototype);
    prototype.getContext = function (type, options, ...rest) {
        if (type === "webgl2") {
            const merged = {
                alpha: false,
                powerPreference: "high-performance",
                ...(options && typeof options === "object" ? options : {}),
            };
            return original.call(this, type, merged, ...rest);
        }
        return original.call(this, type, options, ...rest);
    };
    return true;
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

// Counts `name`, which GoatCounter lists as `title`, once a visit (packaging/web/usage.js).
export function countUsage(name, title) {
    globalThis.timeFlyCount?.(name, title);
}

// Ends the loading screen at once, for a message that the page shows.
export function stopStartup() {
    globalThis.timeFlyStartup?.stop();
}

// Ends it for the globe: when its picture is out, where that comes later.
export function showGlobe(scope = globalThis) {
    if (unwaitedPipelinesInstalled) startupOver = true;
    else globeIsUp(scope);
}

function globeIsUp(scope) {
    scope.timeFlyStartup?.stop();
    scope.timeFlyCount?.("loaded", "The globe is up");
}

// Fades out the loading screen's music (packaging/web/loading-music.js), if it is playing.
export function endLoadingMusic() {
    globalThis.timeFlyLoadingMusic?.end();
    delete globalThis.timeFlyLoadingMusic;
}

export function failStartup() {
    globalThis.timeFlyStartup?.fail();
}

// When a piece of any table last came.
let tableBytesAt = -Infinity;

// How long to wait before each further try at a table.
const TABLE_WAITS_MS = [2_000, 5_000, 10_000, 20_000];

const pause = ms => new Promise(resolve => setTimeout(resolve, ms));

// A phone can cut a page's connections while its screen is dark or another app is in front, so a
// further try also waits until the page is seen again.
async function untilRetry(waitMs) {
    await pause(waitMs);
    while (globalThis.document?.hidden) await pause(500);
}

// Fetches a table from its zlib stream at `url`, telling `onBytes` how much of it has come so far,
// as it is once unpacked. Gives its `bytes` and their `sha256`. Each table has its own further
// tries, for a lost connection takes all that are on their way.
export async function fetchTable(url, reload, priority = "auto", onBytes = () => {}, options = {}) {
    const { quietMs = 60_000, waitsMs = TABLE_WAITS_MS } = options;
    const startedAt = performance.now();
    for (let tries = 1; ; tries++) {
        try {
            return await tryTable(url, reload || tries > 1, onBytes, quietMs, priority);
        } catch (error) {
            if (tries > waitsMs.length) {
                const seconds = Math.round((performance.now() - startedAt) / 1000);
                throw new Error(`${error.message}, ${tries} tries in ${seconds} s`);
            }
            console.warn(`${url}: ${error.message}; trying again`);
            await untilRetry(waitsMs[tries - 1]);
        }
    }
}

// The browser works it out beside the page, which a big table would hold up for a while. Only a page
// that came over a secure connection may ask; the game does it itself for any other.
async function sha256(bytes) {
    const digest = await globalThis.crypto?.subtle?.digest("SHA-256", bytes);
    return digest && Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, "0")).join("");
}

// All tables share the connection, which may be slow or serve them one after another, so a table is
// given up only when none has had a byte for `quietMs`.
async function tryTable(url, reload, onBytes, quietMs, priority) {
    const controller = new AbortController();
    const startedAt = performance.now();
    let timer;
    const watch = () => {
        const left = Math.max(startedAt, tableBytesAt) + quietMs - performance.now();
        if (left > 0) timer = setTimeout(watch, left);
        else controller.abort(new Error(`nothing came for ${quietMs / 1000} s`));
    };
    watch();
    onBytes(0);
    try {
        const response = await fetch(url, {
            signal: controller.signal,
            // Its address names its contents, so one that the browser has is never out of date. The
            // game checks it all the same, and asks past the cache for one that is wrong.
            cache: reload ? "reload" : "force-cache",
            priority,
        });
        if (!response.ok) throw new Error(`HTTP ${response.status}`);
        let bytes = 0;
        const counted = new TransformStream({
            transform(piece, out) {
                tableBytesAt = performance.now();
                bytes += piece.byteLength;
                onBytes(bytes);
                out.enqueue(piece);
            },
        });
        const table = response.body.pipeThrough(new DecompressionStream("deflate"));
        const whole = await new Response(table.pipeThrough(counted)).arrayBuffer();
        return { bytes: whole, sha256: await sha256(whole) };
    } finally {
        clearTimeout(timer);
    }
}
