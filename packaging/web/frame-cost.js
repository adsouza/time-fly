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

// Watches the draws of every context of the class `Context`. `leaveOut(program)` says which are not
// to be made, and `onePixel` squeezes them all into a pixel, which leaves the cost of their corners.
export function watchDraws(Context) {
    const proto = Context.prototype;
    const sources = new WeakMap();
    const programs = new WeakMap();
    const watch = { leaveOut: () => false, onePixel: false, drawn: new Map() };
    let ids = 0;
    let current;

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
        const known = programs.get(program);
        if (known) {
            known.label = programLabel(known.id, known.source);
            known.source = "";
        }
        return original.call(this, program);
    });
    wrap("useProgram", original => function (program) {
        current = programs.get(program);
        return original.call(this, program);
    });
    wrap("viewport", original => function (x, y, width, height) {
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
            const label = current?.label ?? "other";
            const row = watch.drawn.get(label) ?? { draws: 0, triangles: 0 };
            row.draws += 1;
            row.triangles += trianglesOf(this, args[0], args[countAt], args[copiesAt] ?? 1);
            watch.drawn.set(label, row);
            if (!watch.leaveOut(label)) original.apply(this, args);
        });
    }
    return watch;
}

// Counts the frames and how long the page works on each. Not every callback draws, so a frame is
// one display refresh whose callbacks ran.
export function watchFrames(scope) {
    const watch = { frames: 0, workMs: 0 };
    const { requestAnimationFrame } = scope;
    let last;
    scope.requestAnimationFrame = callback => requestAnimationFrame.call(scope, time => {
        if (time !== last) watch.frames += 1;
        last = time;
        const start = scope.performance.now();
        callback(time);
        watch.workMs += scope.performance.now() - start;
    });
    return watch;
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

export function report(rows, about) {
    const lines = rows.map(({ name, frameMs, workMs, frames, draws, triangles }) => {
        const count = frames === undefined ? "" : `, ${frames} ${frames === 1 ? "frame" : "frames"}`;
        const drawn = draws === undefined ? "" : `, ${draws} draws, ${triangles} triangles`;
        return `${name}: ${frameMs.toFixed(1)} ms (page ${workMs.toFixed(1)} ms${count})${drawn}`;
    });
    return [about, ...lines].join("\n");
}

async function time(scope, draws, frames) {
    const pause = ms => new Promise(done => scope.setTimeout(done, ms));
    const measure = async ({ leaveOut, onePixel = false }) => {
        Object.assign(draws, { leaveOut, onePixel });
        await pause(SETTLE_MS);
        Object.assign(frames, { frames: 0, workMs: 0 });
        draws.drawn.clear();
        const start = scope.performance.now();
        await pause(TIMED_MS);
        const count = Math.max(1, frames.frames);
        const drawn = new Map([...draws.drawn].map(([label, row]) => [label, {
            draws: Math.round(row.draws / count),
            triangles: Math.round(row.triangles / count),
        }]));
        return {
            frameMs: (scope.performance.now() - start) / count,
            workMs: frames.workMs / count,
            frames: frames.frames,
            drawn,
        };
    };
    const first = await measure({ leaveOut: () => false });
    const rows = [];
    for (const step of plan(first.drawn)) {
        const { frameMs, workMs, frames: count } = await measure(step);
        rows.push({ name: step.name, frameMs, workMs, frames: count, ...first.drawn.get(step.label) });
    }
    Object.assign(draws, { leaveOut: () => false, onePixel: false });
    return rows;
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
        const rows = await time(scope, draws, frames);
        const size = `${canvas?.width}x${canvas?.height}`;
        text.value = report(rows, `${size}, ${scope.location.search}, ${scope.navigator.userAgent}`);
        text.style.display = "block";
        panel.style.visibility = "visible";
        button.textContent = "Copy the result";
    });
}
