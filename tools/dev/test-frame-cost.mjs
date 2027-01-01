import assert from "node:assert/strict";
import { test } from "node:test";
import {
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
    assert.deepEqual(watch, { frames: 2, workMs: 8 });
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
});
