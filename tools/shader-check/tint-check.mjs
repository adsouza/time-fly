// Compiles every composed WGSL variant `dump_composed_wgsl` wrote (crates/timefly/tests/
// shader_compile.rs) with Tint, the WebGPU shader compiler inside Chrome, through Dawn's Node
// bindings on Dawn's null backend (no GPU needed).
//
// Why: Tint enforces rules native builds never see. naga turns WGSL's uniformity analysis off for
// fragment shaders, and rounds an out-of-range f32 literal instead of rejecting it, so a shader
// can pass every native test and still fail to compile in the browser. One failed pipeline blanks
// the whole web game. On 2026-11-30 main's web build was black in Chrome for both reasons: a
// `3.40282347e38` literal (just above f32::MAX) in terrain_cdlod.wesl and an `fwidth` after a
// non-uniform `return` in terrain.wesl.
//
// The variants are the native pipelines' (tests/fixtures/shader_defs.txt); the web build's defs
// may differ, so a def-gated line only the web composes is not covered.
//
// Usage: node tools/shader-check/tint-check.mjs <dump dir>   (tools/dev/tint-check.sh runs it all)
// Exit 0: every variant compiled. 1: a variant failed. 2: the check itself is broken.

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { create, globals } from "webgpu";

Object.assign(globalThis, globals);

const dir = process.argv[2];
if (!dir) {
    console.error("usage: node tint-check.mjs <dump dir from dump_composed_wgsl>");
    process.exit(2);
}

// naga's WGSL writer declares this native-only extension in the dumps, and Tint rejects it as
// unknown. A binding array a shader really used would still fail below.
const NATIVE_ONLY = /^enable wgpu_binding_array;\n/m;

// Held for the whole run: once the GPU object is collected, its adapter and device dangle and
// Dawn crashes (a segfault after a few modules).
const gpu = create(["backend=null"]);
const adapter = await gpu.requestAdapter();
if (!adapter) {
    console.error("tint-check: Dawn gave no null-backend adapter");
    process.exit(2);
}
const device = await adapter.requestDevice();

/** Tint's messages for `code` when it fails to compile (its errors, then the notes that say
 * where the non-uniform branch is); empty when it compiles. */
async function tintErrors(code) {
    device.pushErrorScope("validation");
    const module = device.createShaderModule({ code });
    const info = await module.getCompilationInfo();
    await device.popErrorScope();
    if (!info.messages.some(m => m.type === "error")) return [];
    return info.messages.map(m => `${m.lineNum}:${m.linePos}: ${m.type}: ${m.message}`);
}

// The check must reject what broke the web build, and accept a plain shader, or it proves nothing.
const selfCheck = [
    ["an f32 literal past f32::MAX", true, `const NONE: f32 = 340282346999999984391321947108527833088.0;
@fragment fn f() -> @location(0) vec4f { return vec4f(NONE); }`],
    ["fwidth after a non-uniform return", true, `@fragment fn f(@location(0) g: vec2f) -> @location(0) vec4f {
    if g.x > 0.5 { return vec4f(1.0); }
    return vec4f(fwidth(g), 0.0, 1.0);
}`],
    ["a plain fragment shader", false, `@fragment fn f(@location(0) g: vec2f) -> @location(0) vec4f {
    return vec4f(fwidth(g), 0.0, 1.0);
}`],
];
for (const [name, mustFail, code] of selfCheck) {
    const failed = (await tintErrors(code)).length > 0;
    if (failed !== mustFail) {
        console.error(`tint-check is broken: Tint ${failed ? "rejected" : "accepted"} ${name}`);
        process.exit(2);
    }
}

const index = JSON.parse(readFileSync(join(dir, "index.json"), "utf8"));
if (index.length === 0) {
    console.error(`tint-check: ${dir}/index.json lists no variants`);
    process.exit(2);
}
let failures = 0;
for (const { file, shader, defs } of index) {
    const code = readFileSync(join(dir, file), "utf8").replace(NATIVE_ONLY, "");
    const errors = await tintErrors(code);
    if (errors.length > 0) {
        failures++;
        console.error(`FAIL ${file} (${shader}, ${defs.length} defs: see index.json):`);
        for (const e of errors) console.error(`  ${file}:${e}`);
    }
}
console.log(`tint-check: ${index.length - failures} of ${index.length} composed variants compile in Tint`);
device.destroy();
// Not process.exit(): on macOS a piped stdout is written asynchronously and exit drops the tail.
process.exitCode = failures > 0 ? 1 : 0;
