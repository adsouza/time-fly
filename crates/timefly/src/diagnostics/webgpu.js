const MAX_REPORTS = 16;
const MAX_PIPELINE_USES = 8;
const MAX_ERRORS_PER_MODULE = 4;
let installed = false;

function field(value, fallback, maxLength) {
    return JSON.stringify((value || fallback).slice(0, maxLength));
}

export function installWebGpuCapture(report) {
    const prototype = globalThis.GPUDevice?.prototype;
    if (installed || !prototype) return;
    installed = true;

    // A shader module can be reused by many pipeline variants. Keep its first uses while the
    // browser gathers diagnostics, then remember only that we've already queried it.
    const modules = new WeakMap();
    let reported = 0;

    async function capture(module, uses) {
        try {
            const { messages } = await module.getCompilationInfo();
            const errors = [];
            for (const message of messages) {
                if (message.type !== "error") continue;
                errors.push(`line=${message.lineNum} column=${message.linePos} ` +
                    `message=${field(message.message, "(empty)", 768)}`);
                if (errors.length === MAX_ERRORS_PER_MODULE) break;
            }
            if (errors.length && reported < MAX_REPORTS) {
                reported++;
                const shader = field(module.label, "(unlabeled)", 128);
                report(`WebGPU shader compilation failed shader=${shader} ` +
                    `${[...uses].join("; ")} | ${errors.join("; ")}`);
            }
        } catch {
            // The device can be lost while the diagnostic request is pending.
        } finally {
            modules.set(module, null);
        }
    }

    function watch(pipeline, stageName, stage) {
        const module = stage?.module;
        if (reported >= MAX_REPORTS || typeof module?.getCompilationInfo !== "function") return;
        let uses = modules.get(module);
        if (uses === undefined) {
            uses = new Set();
            modules.set(module, uses);
        }
        if (!uses || uses.size >= MAX_PIPELINE_USES) return;
        const firstUse = uses.size === 0;
        uses.add(`pipeline=${field(pipeline, "(unlabeled)", 128)} stage=${stageName} ` +
            `entry_point=${field(stage.entryPoint, "(inferred)", 128)}`);
        if (firstUse) void capture(module, uses);
    }

    for (const name of ["createRenderPipeline", "createRenderPipelineAsync"]) {
        const original = prototype[name];
        if (typeof original !== "function") continue;
        Reflect.set(prototype, name, function (descriptor) {
            // Keep the browser's normal return value, exceptions, and GPU error scopes.
            const pipeline = original.call(this, descriptor);
            try {
                watch(descriptor.label, "vertex", descriptor.vertex);
                watch(descriptor.label, "fragment", descriptor.fragment);
            } catch {
                // Diagnostic failures must not interrupt rendering.
            }
            return pipeline;
        });
    }
}
