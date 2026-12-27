import assert from "node:assert/strict";
import { test } from "node:test";
import { setImmediate } from "node:timers/promises";
import { finishEngineStartup } from "../../crates/timefly_shell/src/web_startup.js";

test("web startup inlines Bevy PBR bindings only without texture_and_sampler_let", async t => {
    class Device {
        createShaderModule(descriptor) {
            return { device: this, descriptor };
        }
    }
    const features = new Set(["texture_and_sampler_let"]);
    globalThis.GPUDevice = Device;
    Object.defineProperty(navigator, "gpu", {
        value: { wgslLanguageFeatures: features },
        configurable: true,
    });
    t.after(() => {
        delete navigator.gpu;
        delete globalThis.GPUDevice;
    });
    const original = Device.prototype.createShaderModule;
    await finishEngineStartup();
    assert.equal(Device.prototype.createShaderModule, original);

    features.clear();
    await finishEngineStartup();
    const installed = Device.prototype.createShaderModule;
    await finishEngineStartup();
    assert.equal(Device.prototype.createShaderModule, installed);

    // Two adjacent material blocks reuse the same local names. A prepass
    // samples directly, without the forward shader's choice of UV set.
    const bindings = "_1bevy_pbr_render__1pbr_bindings__";
    const base = bindings + "2base_color";
    const glow = bindings + "1emissive";
    const code = `if (a) {
        let texture = ${base}_texture;
        let sampler_ = ${base}_sampler;
        let coords = uv;
        color *= textureSampleBias(texture, sampler_, coords, bias.mip_bias);
    }
    if (b) {
        let texture = ${glow}_texture;
        let sampler_ = ${glow}_sampler;
        color *= textureSampleBias(texture, sampler_, uv, view.mip_bias);
    }`;
    const descriptor = Object.freeze({ code, label: "plants", compilationHints: [] });
    const device = new Device();
    const result = device.createShaderModule(descriptor);
    assert.equal(result.device, device);
    const patched = result.descriptor.code;
    assert.equal(patched.split("\n").length, code.split("\n").length);
    assert.doesNotMatch(patched, /let (texture|sampler_)/);
    assert.ok(patched.includes(`textureSampleBias(${base}_texture, ${base}_sampler, coords, bias.mip_bias)`));
    assert.ok(patched.includes(`textureSampleBias(${glow}_texture, ${glow}_sampler, uv, view.mip_bias)`));
    assert.deepEqual(result.descriptor, { ...descriptor, code: patched });

    const coat = bindings + "2clearcoat_normal";
    const gradient = `let clearcoat_texture = ${coat}_texture;
        let clearcoat_sampler = ${coat}_sampler;
        let clearcoat_coords = uv_b;
        let n = textureSampleGrad(clearcoat_texture, clearcoat_sampler, clearcoat_coords, dx, dy);`;
    const direct = device.createShaderModule({ code: gradient }).descriptor.code;
    assert.ok(direct.includes(`textureSampleGrad(${coat}_texture, ${coat}_sampler, clearcoat_coords, dx, dy)`));

    const unrelated = { code: code.replaceAll(bindings, "other_") };
    assert.equal(device.createShaderModule(unrelated).descriptor, unrelated);
    const separateBlocks = { code: code.replaceAll("color *=", "} { color *=") };
    assert.equal(device.createShaderModule(separateBlocks).descriptor, separateBlocks);
});

test("WebGPU capture reports an invalid module with its pipeline stages", async () => {
    const { installWebGpuCapture } = await import("../../crates/timefly_shell/src/diagnostics/webgpu.js");
    const failure = new Error("original WebGPU error");
    class Device {
        createRenderPipeline(descriptor) {
            if (!descriptor) throw failure;
            return { device: this, descriptor };
        }

        createRenderPipelineAsync(descriptor) {
            return descriptor.result;
        }
    }

    globalThis.GPUDevice = Device;
    const reports = [];
    installWebGpuCapture(message => reports.push(message));
    installWebGpuCapture(() => assert.fail("capture was installed twice"));

    const device = new Device();
    let queries = 0;
    const shader = {
        label: "terrain",
        async getCompilationInfo() {
            queries++;
            return { messages: [
                { type: "warning", message: "unused variable" },
                { type: "error", lineNum: 27, linePos: 5, message: "invalid type\nnear position" },
            ] };
        },
    };
    const descriptor = {
        label: "terrain warm-up",
        vertex: { module: shader, entryPoint: "mesh_vertex" },
        fragment: { module: shader },
    };
    assert.deepEqual(device.createRenderPipeline(descriptor), { device, descriptor });
    device.createRenderPipeline(descriptor);
    assert.throws(() => device.createRenderPipeline(), error => error === failure);

    const result = Promise.reject(failure);
    assert.equal(device.createRenderPipelineAsync({
        result,
        vertex: { module: { getCompilationInfo: () => Promise.reject(failure) } },
    }), result);
    await assert.rejects(result, error => error === failure);
    await setImmediate();
    device.createRenderPipeline(descriptor);

    assert.equal(queries, 1);
    assert.deepEqual(reports, [
        'WebGPU shader compilation failed shader="terrain" ' +
        'pipeline="terrain warm-up" stage=vertex entry_point="mesh_vertex"; ' +
        'pipeline="terrain warm-up" stage=fragment entry_point="(inferred)" | ' +
        'line=27 column=5 message="invalid type\\nnear position"',
    ]);
});
