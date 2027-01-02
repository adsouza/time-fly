// What a frame costs on this machine, for a phone nobody can attach a profiler to
// (`?graphics=webgl-timed`). It draws the same view with one shader program left out at a time, and
// times the frames: what a program costs is what the rest does without it. Browsers offer WebGL no
// other way there, as they keep the graphics card's own timers from pages.
//
// Hold still while it runs, and pin what adapts (`&render-scale=0.5&noise=simple`).

const SETTLE_MS = 700;
const TIMED_MS = 3_000;
const MOST_PROGRAMS = 10;
// Everything is timed again after this many steps: a phone that warms up slows down on the way.
const STEPS_BETWEEN = 4;

// A function or struct that only these programs have (assets/shaders). Order matters where a shader
// pulls in a shared helper (`sky` before `atmosphere`, which shares `aurora.wesl`, and
// `globe crossfade` after the other `GlobeParams` users).
const TELLING = [
    ["plants", "sway_offset"],
    ["water", "white_water_foam"],
    ["ground", "lod_tint"],
    ["ground tiles", "ground_at"],
    ["terrain shadows", "draws_relief"],
    ["rocks", "collar_coverage"],
    ["buildings (crowd)", "inst_world_from_local"],
    ["buildings", "street_block_vertex"],
    ["buildings", "filtered_band"],
    ["dragonfly", "flap_phase"],
    ["clouds", "cloud_depth"],
    ["sky", "SkyParams"],
    ["atmosphere", "polar_cap"],
    ["globe", "recent_sample"],
    ["plate pieces", "plate_drawn_lift_km"],
    ["ocean shell", "ocean_value"],
    ["globe crossfade", "GlobeParams"],
    ["interface", "draw_uinode"],
];

export function programLabel(id, source) {
    const [name] = TELLING.find(([, telling]) => source.includes(telling)) ?? ["other"];
    return `${name} #${id}`;
}

export function trianglesOf(gl, mode, count, instances) {
    if (mode === gl.TRIANGLES) return (count / 3) * instances;
    return mode === gl.TRIANGLE_STRIP ? Math.max(0, count - 2) * instances : 0;
}

function viewBytes(data, srcOffset, length) {
    if (!data) return 0;
    if (ArrayBuffer.isView(data)) {
        const bpe = data.BYTES_PER_ELEMENT ?? 1;
        if (typeof length === "number") return Math.max(0, length * bpe);
        if (typeof srcOffset === "number") return Math.max(0, data.byteLength - srcOffset * bpe);
        return data.byteLength;
    }
    if (data instanceof ArrayBuffer) return data.byteLength;
    return 0;
}

const OP_BYTES = {
    bufferData: args => typeof args[1] === "number" ? args[1] : viewBytes(args[1], args[3], args[4]),
    bufferSubData: args => viewBytes(args[2], args[3], args[4]),
    copyBufferSubData: args => typeof args[4] === "number" ? args[4] : 0,
    texImage2D: args => viewBytes(args[8], args[9]),
    texSubImage2D: args => viewBytes(args[8], args[9]),
    texImage3D: args => viewBytes(args[9], args[10]),
    texSubImage3D: args => viewBytes(args[10], args[11]),
};

// Tracked separately from linkProgram, which is already wrapped below to label shaders.
const TRACKED_OPS = [
    ...Object.keys(OP_BYTES),
    "texStorage2D", "texStorage3D",
    "clear", "clearBufferfv", "clearBufferiv", "clearBufferuiv", "clearBufferfi",
    "blitFramebuffer", "copyTexSubImage2D", "copyTexSubImage3D",
    "bindFramebuffer", "framebufferTexture2D", "framebufferTextureLayer", "invalidateFramebuffer",
    "compileShader", "createTexture", "createBuffer", "deleteTexture", "deleteBuffer",
    "fenceSync", "getSyncParameter", "clientWaitSync", "flush", "finish",
];

// Watches the draws of every context of the class `Context`. `leaveOut(program)` says which are not
// to be made, and `onePixel` squeezes them all into a pixel, which leaves the cost of their corners.
export function watchDraws(Context) {
    const proto = Context.prototype;
    const sources = new WeakMap();
    const programs = new WeakMap();
    const rawFinish = typeof proto.finish === "function" ? proto.finish : null;
    const watch = {
        leaveOut: () => false,
        onePixel: false,
        drawn: new Map(),
        ops: new Map(),
        ctx: null,
        hasFinish: Boolean(rawFinish),
        finish() {
            if (watch.ctx && rawFinish) rawFinish.call(watch.ctx);
        },
    };
    let ids = 0;
    let current;

    const recordOp = (name, bytes = 0) => {
        const row = watch.ops.get(name) ?? { calls: 0, bytes: 0 };
        row.calls += 1;
        row.bytes += bytes;
        watch.ops.set(name, row);
    };

    const wrap = (name, make) => {
        proto[name] = make(proto[name]);
    };
    wrap("shaderSource", original => function (shader, source) {
        sources.set(shader, source);
        return original.call(this, shader, source);
    });
    wrap("attachShader", original => function (program, shader) {
        const known = programs.get(program) ?? { id: ++ids, source: "" };
        known.source += sources.get(shader) ?? "";
        programs.set(program, known);
        return original.call(this, program, shader);
    });
    wrap("linkProgram", original => function (program) {
        watch.ctx = this;
        recordOp("linkProgram");
        const known = programs.get(program);
        if (known) {
            known.label = programLabel(known.id, known.source);
            known.source = "";
        }
        return original.call(this, program);
    });
    wrap("useProgram", original => function (program) {
        watch.ctx = this;
        current = programs.get(program);
        return original.call(this, program);
    });
    wrap("viewport", original => function (x, y, width, height) {
        watch.ctx = this;
        if (watch.onePixel) return original.call(this, 0, 0, 1, 1);
        return original.call(this, x, y, width, height);
    });
    // Where each kind of draw has its count of corners and of copies.
    const draws = {
        drawArrays: [2],
        drawElements: [1],
        drawArraysInstanced: [2, 3],
        drawElementsInstanced: [1, 4],
    };
    for (const [name, [countAt, copiesAt]] of Object.entries(draws)) {
        wrap(name, original => function (...args) {
            watch.ctx = this;
            const label = current?.label ?? "other";
            const row = watch.drawn.get(label) ?? { draws: 0, triangles: 0 };
            row.draws += 1;
            row.triangles += trianglesOf(this, args[0], args[countAt], args[copiesAt] ?? 1);
            watch.drawn.set(label, row);
            if (!watch.leaveOut(label)) original.apply(this, args);
        });
    }
    for (const name of TRACKED_OPS) {
        if (typeof proto[name] !== "function") continue;
        const bytesOf = OP_BYTES[name];
        wrap(name, original => function (...args) {
            watch.ctx = this;
            recordOp(name, bytesOf ? bytesOf(args) : 0);
            return original.apply(this, args);
        });
    }
    return watch;
}

// Counts the frames and how long the page works on each. Not every callback draws, so a frame is
// one display refresh whose callbacks ran.
export function watchFrames(scope) {
    const watch = { frames: 0, workMs: 0, gaps: [], afterFrame: null };
    const { requestAnimationFrame } = scope;
    let last;
    scope.requestAnimationFrame = callback => requestAnimationFrame.call(scope, time => {
        if (time !== last) {
            watch.frames += 1;
            if (last !== undefined) watch.gaps.push(time - last);
        }
        last = time;
        const start = scope.performance.now();
        callback(time);
        watch.workMs += scope.performance.now() - start;
        if (watch.afterFrame) {
            const hook = watch.afterFrame;
            watch.afterFrame = null;
            hook(time);
        }
    });
    return watch;
}

export function formatBytes(bytes) {
    if (bytes < 1024) return `${Math.round(bytes)} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function formatOps(ops, frames = 1) {
    const count = Math.max(1, frames);
    const items = [...ops]
        .filter(([, row]) => row.calls > 0)
        .sort(([aName, a], [bName, b]) => b.calls - a.calls || aName.localeCompare(bName))
        .map(([name, row]) => {
            const perFrame = row.calls / count;
            const callsStr = Number.isInteger(perFrame) ? String(perFrame) : perFrame.toFixed(1);
            const suffix = row.bytes > 0 ? ` (${formatBytes(row.bytes / count)})` : "";
            return `${name}=${callsStr}${suffix}`;
        });
    return items.length ? items.join(", ") : "none";
}

export function formatGaps(gaps, limit = 12) {
    if (!gaps.length) return "[]";
    const shown = gaps.slice(0, limit).map(g => Math.round(g));
    const extra = gaps.length > limit ? `, …+${gaps.length - limit}` : "";
    return `[${shown.join(", ")}${extra}]`;
}

export function gpuSummary(gl, scope = globalThis) {
    let renderer = "unknown";
    try {
        const ext = gl?.getExtension?.("WEBGL_debug_renderer_info");
        const unmasked = ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : null;
        renderer = unmasked || gl?.getParameter?.(gl.RENDERER) || "unknown";
    } catch {
        renderer = "unknown";
    }
    let dpr;
    let mem;
    let vis = "?";
    let hasFocus = "?";
    let active = "none";
    try {
        dpr = scope?.devicePixelRatio;
        mem = scope?.navigator?.deviceMemory;
        vis = scope?.document?.visibilityState ?? "?";
        hasFocus = typeof scope?.document?.hasFocus === "function" ? scope.document.hasFocus() : "?";
        active = scope?.document?.activeElement?.tagName ?? "none";
    } catch {
        // Leave safe defaults if environment properties throw.
    }
    return `gpu: ${renderer}, dpr=${dpr ?? "?"}, mem=${mem !== undefined ? `${mem}GB` : "?"}, vis=${vis}, focus=${hasFocus}/${active}`;
}

// What to time: everything, nothing, corners alone, then without each of the costliest programs.
export function plan(drawn) {
    const labels = [...drawn]
        .sort(([, a], [, b]) => b.triangles - a.triangles)
        .slice(0, MOST_PROGRAMS)
        .map(([label]) => label);
    const everything = { name: "everything", leaveOut: () => false };
    const steps = [
        { name: "nothing drawn", leaveOut: () => true },
        { name: "all in one pixel", leaveOut: () => false, onePixel: true },
        { name: "no plants", leaveOut: label => label.startsWith("plants") },
        ...labels.map(label => ({ name: `no ${label}`, leaveOut: other => other === label, label })),
    ];
    const again = { ...everything, name: "everything again" };
    return [everything, ...steps.flatMap((step, i) => {
        const pause = (i + 1) % STEPS_BETWEEN === 0 || i + 1 === steps.length;
        return pause ? [step, again] : [step];
    })];
}

export function report(rows, about, notes = []) {
    const lines = rows.map(({ name, frameMs, workMs, frames, draws, triangles }) => {
        const count = frames === undefined ? "" : `, ${frames} ${frames === 1 ? "frame" : "frames"}`;
        const drawn = draws === undefined ? "" : `, ${draws} draws, ${triangles} triangles`;
        return `${name}: ${frameMs.toFixed(1)} ms (page ${workMs.toFixed(1)} ms${count})${drawn}`;
    });
    return [about, ...lines, ...notes].join("\n");
}

async function time(scope, draws, frames) {
    const pause = ms => new Promise(done => scope.setTimeout(done, ms));
    const measure = async ({ leaveOut, onePixel = false }) => {
        Object.assign(draws, { leaveOut, onePixel });
        await pause(SETTLE_MS);
        Object.assign(frames, { frames: 0, workMs: 0 });
        frames.gaps.length = 0;
        draws.drawn.clear();
        draws.ops.clear();
        const start = scope.performance.now();
        await pause(TIMED_MS);
        const count = Math.max(1, frames.frames);
        const drawn = new Map([...draws.drawn].map(([label, row]) => [label, {
            draws: Math.round(row.draws / count),
            triangles: Math.round(row.triangles / count),
        }]));
        const ops = new Map([...draws.ops].map(([name, row]) => [name, { ...row }]));
        return {
            frameMs: (scope.performance.now() - start) / count,
            workMs: frames.workMs / count,
            frames: frames.frames,
            drawn,
            gaps: [...frames.gaps],
            ops,
        };
    };
    const measureFinish = (timeoutMs = 4_000) => {
        if (!draws.ctx || !draws.hasFinish) return Promise.resolve(null);
        return new Promise(resolve => {
            let done = false;
            let timer;
            const run = () => {
                if (done) return;
                done = true;
                if (timer !== undefined) scope.clearTimeout?.(timer);
                if (frames.afterFrame === run) frames.afterFrame = null;
                const t0 = scope.performance.now();
                draws.finish();
                resolve(scope.performance.now() - t0);
            };
            frames.afterFrame = run;
            timer = scope.setTimeout(run, timeoutMs);
        });
    };
    const first = await measure({ leaveOut: () => false });
    const steps = plan(first.drawn);
    let everythingSample = first;
    let nothingSample = { gaps: [], ops: new Map(), frames: 0 };
    let everythingFinishMs = null;
    let nothingFinishMs = null;
    let envLine = null;
    const rows = [];
    for (let i = 0; i < steps.length; i++) {
        const step = steps[i];
        const sample = await measure(step);
        rows.push({
            name: step.name,
            frameMs: sample.frameMs,
            workMs: sample.workMs,
            frames: sample.frames,
            ...first.drawn.get(step.label),
        });
        if (i === 0) {
            everythingSample = sample;
            everythingFinishMs = await measureFinish();
        } else if (step.name === "nothing drawn") {
            nothingSample = sample;
            nothingFinishMs = await measureFinish();
            envLine = gpuSummary(draws.ctx, scope);
        }
    }
    const fmtMs = ms => ms === null ? "n/a" : `${ms.toFixed(1)} ms`;
    const notes = [
        envLine ?? gpuSummary(draws.ctx, scope),
        `gl.finish(): everything=${fmtMs(everythingFinishMs)}, nothing drawn=${fmtMs(nothingFinishMs)}`,
        `gaps (ms): everything=${formatGaps(everythingSample.gaps)}, nothing drawn=${formatGaps(nothingSample.gaps)}`,
        `gl/frame (everything): ${formatOps(everythingSample.ops, everythingSample.frames)}`,
        `gl/frame (nothing drawn): ${formatOps(nothingSample.ops, nothingSample.frames)}`,
    ];
    Object.assign(draws, { leaveOut: () => false, onePixel: false });
    return { rows, notes };
}

// Puts a button on the page that times the view and then shows what to copy.
export function offerFrameCost(scope = globalThis) {
    const draws = watchDraws(scope.WebGL2RenderingContext);
    const frames = watchFrames(scope);
    const { document } = scope;
    const panel = document.createElement("div");
    panel.style.cssText = "position:fixed;left:8px;right:8px;top:35%;z-index:10;text-align:center";
    const button = document.createElement("button");
    button.style.cssText = "font:18px sans-serif;padding:12px 20px";
    button.textContent = "Time this view (about a minute)";
    const text = document.createElement("textarea");
    text.style.cssText = "display:none;width:100%;height:16em;font:12px monospace";
    text.readOnly = true;
    panel.append(button, text);
    document.body.append(panel);
    // The game listens to the whole page.
    for (const type of ["pointerdown", "pointerup", "touchstart", "touchend", "mousedown"]) {
        panel.addEventListener(type, event => event.stopPropagation());
    }
    let copied = false;
    button.addEventListener("click", async () => {
        if (copied) {
            panel.remove();
            return;
        }
        if (text.value) {
            await scope.navigator.clipboard.writeText(text.value);
            copied = true;
            button.textContent = "Copied. Close";
            return;
        }
        panel.style.visibility = "hidden";
        const canvas = document.querySelector("canvas");
        // The tap took the focus, and the game paces its frames otherwise without it.
        canvas?.focus();
        const { rows, notes } = await time(scope, draws, frames);
        const size = `${canvas?.width}x${canvas?.height}`;
        text.value = report(rows, `${size}, ${scope.location.search}, ${scope.navigator.userAgent}`, notes);
        text.style.display = "block";
        panel.style.visibility = "visible";
        button.textContent = "Copy the result";
    });
}
