import assert from "node:assert/strict";
import { test } from "node:test";
import {
    formatBytes, formatGaps, formatOps, gpuSummary,
    plan, programLabel, report, watchDraws, watchFrames,
} from "../../packaging/web/frame-cost.js";

function fakeContext() {
    class Context {
        constructor() {
            this.made = [];
        }
    }
    const { prototype } = Context;
    Object.assign(prototype, { TRIANGLES: 4, TRIANGLE_STRIP: 5 });
    for (const name of [
        "shaderSource", "attachShader", "linkProgram", "useProgram", "viewport",
        "drawArrays", "drawElements", "drawArraysInstanced", "drawElementsInstanced",
    ]) {
        prototype[name] = function (...args) {
            this.made.push([name, ...args]);
        };
    }
    return Context;
}

function linked(gl, source) {
    const [program, shader] = [{}, {}];
    gl.shaderSource(shader, source);
    gl.attachShader(program, shader);
    gl.linkProgram(program);
    gl.made.length = 0;
    return program;
}

test("tells the programs apart and counts what each draws", () => {
    const Context = fakeContext();
    const watch = watchDraws(Context);
    const gl = new Context();
    const plants = linked(gl, "vec2 sway_offset(float t) {}");
    const other = linked(gl, "void main() {}");
    gl.useProgram(plants);
    gl.drawElementsInstanced(gl.TRIANGLES, 30, 0, 0, 5);
    gl.drawElements(gl.TRIANGLES, 6, 0, 0);
    gl.useProgram(other);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    assert.deepEqual([...watch.drawn], [
        ["plants #1", { draws: 2, triangles: 52 }],
        ["other #2", { draws: 1, triangles: 2 }],
    ]);
});

test("leaves out the draws it is asked to, and still counts them", () => {
    const Context = fakeContext();
    const watch = watchDraws(Context);
    const gl = new Context();
    gl.useProgram(linked(gl, "sway_offset"));
    gl.made.length = 0;
    watch.leaveOut = label => label === "plants #1";
    gl.drawArraysInstanced(gl.TRIANGLES, 0, 3, 7);
    assert.deepEqual(gl.made, []);
    assert.equal(watch.drawn.get("plants #1").triangles, 7);
    watch.leaveOut = () => false;
    watch.onePixel = true;
    gl.viewport(0, 0, 800, 600);
    gl.drawArraysInstanced(gl.TRIANGLES, 0, 3, 7);
    assert.deepEqual(gl.made, [
        ["viewport", 0, 0, 1, 1],
        ["drawArraysInstanced", gl.TRIANGLES, 0, 3, 7],
    ]);
});

test("counts a display refresh once however many callbacks it runs", () => {
    let clock = 0;
    const waiting = [];
    const scope = {
        performance: { now: () => clock },
        requestAnimationFrame: callback => waiting.push(callback),
    };
    const watch = watchFrames(scope);
    scope.requestAnimationFrame(() => (clock += 5));
    scope.requestAnimationFrame(() => (clock += 1));
    for (const callback of waiting.splice(0)) callback(100);
    scope.requestAnimationFrame(() => (clock += 2));
    for (const callback of waiting.splice(0)) callback(116);
    assert.deepEqual(watch, { frames: 2, workMs: 8, gaps: [16], afterFrame: null });
    const events = [];
    watch.afterFrame = time => events.push(["after", time]);
    scope.requestAnimationFrame(() => events.push(["frame"]));
    for (const callback of waiting.splice(0)) callback(132);
    scope.requestAnimationFrame(() => events.push(["frame2"]));
    for (const callback of waiting.splice(0)) callback(148);
    assert.deepEqual(events, [["frame"], ["after", 132], ["frame2"]]);
    assert.equal(watch.afterFrame, null);
    assert.deepEqual(watch.gaps, [16, 16, 16]);
});

test("times the costliest programs between two looks at everything", () => {
    const drawn = new Map([
        ["water #3", { draws: 1, triangles: 10 }],
        ["plants #1", { draws: 9, triangles: 900 }],
    ]);
    const steps = plan(drawn);
    assert.deepEqual(steps.map(({ name }) => name), [
        "everything", "nothing drawn", "all in one pixel", "no plants", "no plants #1",
        "everything again", "no water #3", "everything again",
    ]);
    assert.equal(steps[4].leaveOut("plants #1"), true);
    assert.equal(steps[4].leaveOut("water #3"), false);
    assert.equal(programLabel(4, "void main() {}"), "other #4");
    assert.equal(programLabel(5, "Texel ground_at() {}"), "ground tiles #5");
    assert.equal(programLabel(6, "vec3 recent_sample() {} struct GlobeParams {}"), "globe #6");
    assert.equal(programLabel(7, "float plate_drawn_lift_km() {} struct GlobeParams {}"), "plate pieces #7");
    assert.equal(programLabel(8, "float ocean_value() {} struct GlobeParams {}"), "ocean shell #8");
    assert.equal(programLabel(9, "struct SkyParams {} float polar_cap() {}"), "sky #9");
    assert.equal(programLabel(10, "float polar_cap() {} struct GlobeParams {}"), "atmosphere #10");
    assert.equal(programLabel(11, "struct GlobeParams {}"), "globe crossfade #11");
    assert.equal(
        programLabel(12, "mat4 inst_world_from_local() {} vec3 street_block_vertex() {}"),
        "buildings (crowd) #12",
    );
    assert.equal(programLabel(13, "vec3 street_block_vertex() {}"), "buildings #13");
});

test("reports a line for each", () => {
    const text = report([
        { name: "everything", frameMs: 83.34, workMs: 20, frames: 36 },
        { name: "no rocks #25", frameMs: 3000.8, workMs: 43.6, frames: 1, draws: 1, triangles: 66 },
        { name: "no plants #1", frameMs: 40, workMs: 12, draws: 9, triangles: 900 },
    ], "100x200, a phone");
    assert.equal(text, [
        "100x200, a phone",
        "everything: 83.3 ms (page 20.0 ms, 36 frames)",
        "no rocks #25: 3000.8 ms (page 43.6 ms, 1 frame), 1 draws, 66 triangles",
        "no plants #1: 40.0 ms (page 12.0 ms), 9 draws, 900 triangles",
    ].join("\n"));
    const withNotes = report([
        { name: "everything", frameMs: 16, workMs: 4, frames: 2 },
    ], "100x200", ["gpu: Test GPU", "gl.finish(): everything=1.2 ms, nothing drawn=0.3 ms"]);
    assert.equal(withNotes, [
        "100x200",
        "everything: 16.0 ms (page 4.0 ms, 2 frames)",
        "gpu: Test GPU",
        "gl.finish(): everything=1.2 ms, nothing drawn=0.3 ms",
    ].join("\n"));
});

test("tracks non-draw WebGL2 ops, upload bytes, and bypasses counter for watch.finish()", () => {
    const Context = fakeContext();
    for (const name of [
        "bufferData", "bufferSubData", "copyBufferSubData",
        "texSubImage2D", "texSubImage3D", "clear", "bindFramebuffer", "finish",
    ]) {
        Context.prototype[name] = function (...args) {
            this.made.push([name, ...args]);
            return name === "clear" ? undefined : "ok";
        };
    }
    const watch = watchDraws(Context);
    assert.equal(watch.hasFinish, true);
    const gl = new Context();
    linked(gl, "void main() {}");
    gl.bufferData(0, 256, 0);
    gl.bufferData(0, new Float32Array(8), 0);
    gl.bufferSubData(0, 0, new Uint16Array(10), 2, 4);
    gl.copyBufferSubData(0, 1, 0, 0, 64);
    gl.texSubImage2D(0, 0, 0, 0, 2, 2, 0, 0, new Uint8Array(16));
    gl.texSubImage3D(0, 0, 0, 0, 0, 2, 2, 2, 0, 0, new Uint8Array(32));
    gl.clear(0);
    gl.bindFramebuffer(0, null);
    assert.equal(gl.bindFramebuffer(0, null), "ok");
    gl.made.length = 0;
    watch.finish();
    assert.deepEqual(gl.made, [["finish"]]);
    assert.equal(watch.ops.get("finish"), undefined);
    assert.deepEqual([...watch.ops], [
        ["linkProgram", { calls: 1, bytes: 0 }],
        ["bufferData", { calls: 2, bytes: 288 }],
        ["bufferSubData", { calls: 1, bytes: 8 }],
        ["copyBufferSubData", { calls: 1, bytes: 64 }],
        ["texSubImage2D", { calls: 1, bytes: 16 }],
        ["texSubImage3D", { calls: 1, bytes: 32 }],
        ["clear", { calls: 1, bytes: 0 }],
        ["bindFramebuffer", { calls: 2, bytes: 0 }],
    ]);
    gl.finish();
    assert.deepEqual(watch.ops.get("finish"), { calls: 1, bytes: 0 });
    // Partial mock without optional methods still works cleanly.
    const partial = watchDraws(fakeContext());
    assert.equal(partial.hasFinish, false);
    partial.finish();
});

test("formats bytes, ops per frame, and frame gaps", () => {
    assert.equal(formatBytes(512), "512 B");
    assert.equal(formatBytes(2048), "2.0 KB");
    assert.equal(formatBytes(1.5 * 1024 * 1024), "1.50 MB");
    const ops = new Map([
        ["clear", { calls: 2, bytes: 0 }],
        ["bindFramebuffer", { calls: 5, bytes: 0 }],
        ["bufferSubData", { calls: 2, bytes: 4096 }],
        ["unused", { calls: 0, bytes: 0 }],
    ]);
    assert.equal(
        formatOps(ops, 2),
        "bindFramebuffer=2.5, bufferSubData=1 (2.0 KB), clear=1",
    );
    assert.equal(formatOps(new Map(), 1), "none");
    assert.equal(formatGaps([]), "[]");
    assert.equal(formatGaps([16.4, 33.7, 100.1], 2), "[16, 34, …+1]");
});

test("summarizes GPU renderer and environment with fallback when debug extension is absent", () => {
    const scope = {
        devicePixelRatio: 2.5,
        navigator: { deviceMemory: 8 },
        document: {
            visibilityState: "visible",
            hasFocus: () => true,
            activeElement: { tagName: "CANVAS" },
        },
    };
    const withDebug = {
        RENDERER: 0x1f01,
        getExtension: name => name === "WEBGL_debug_renderer_info" ? { UNMASKED_RENDERER_WEBGL: 0x9246 } : null,
        getParameter: p => p === 0x9246 ? "ANGLE (ARM, Immortalis)" : "WebKit WebGL",
    };
    assert.equal(
        gpuSummary(withDebug, scope),
        "gpu: ANGLE (ARM, Immortalis), dpr=2.5, mem=8GB, vis=visible, focus=true/CANVAS",
    );
    const withoutDebug = {
        RENDERER: 0x1f01,
        getExtension: () => null,
        getParameter: p => p === 0x1f01 ? "WebGL 2.0" : null,
    };
    assert.equal(
        gpuSummary(withoutDebug, {}),
        "gpu: WebGL 2.0, dpr=?, mem=?, vis=?, focus=?/none",
    );
});
