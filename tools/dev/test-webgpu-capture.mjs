import assert from "node:assert/strict";
import { test } from "node:test";
import { setImmediate } from "node:timers/promises";

test("WebGPU capture reports an invalid module with its pipeline stages", async () => {
    const { installWebGpuCapture } = await import("../../crates/timefly/src/diagnostics/webgpu.js");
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
