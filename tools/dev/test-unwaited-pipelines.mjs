import assert from "node:assert/strict";
import { test } from "node:test";
import { installUnwaitedPipelines } from "../../crates/timefly/src/web_startup.js";

// A browser whose frames and graphics queue go on when they are told to.
function browser(vendor) {
    const frames = new Map();
    let numbered = 0;
    const answers = [];
    class GPUDevice {
        constructor() {
            this.queue = {
                onSubmittedWorkDone: () => new Promise(resolve => answers.push(resolve)),
            };
        }
        createRenderPipeline(descriptor) {
            return { descriptor };
        }
        createComputePipeline(descriptor) {
            return { descriptor };
        }
        createTexture(descriptor) {
            const [width, height] = descriptor.size;
            return { descriptor, width, height, destroy() { this.destroyed = true; } };
        }
    }
    class GPUCanvasContext {
        constructor(canvas) {
            this.canvas = canvas;
        }
        configure(configuration) {
            this.configuration = configuration;
        }
        getCurrentTexture() {
            return "the canvas";
        }
    }
    return {
        GPUDevice,
        GPUCanvasContext,
        navigator: { vendor },
        requestAnimationFrame(callback) {
            frames.set(++numbered, callback);
            return numbered;
        },
        cancelAnimationFrame(id) {
            frames.delete(id);
        },
        draw(time) {
            const due = [...frames.values()];
            frames.clear();
            for (const callback of due) callback(time);
        },
        async answer() {
            for (const resolve of answers.splice(0)) resolve();
            await new Promise(setImmediate);
        },
    };
}

const safari = browser("Apple Computer, Inc.");

test("other browsers keep their own frames and canvas", () => {
    const chrome = browser("Google Inc.");
    const { requestAnimationFrame } = chrome;
    const { getCurrentTexture } = chrome.GPUCanvasContext.prototype;
    installUnwaitedPipelines(chrome);
    installUnwaitedPipelines({ navigator: { vendor: "Apple Computer, Inc." } });
    assert.equal(chrome.requestAnimationFrame, requestAnimationFrame);
    assert.equal(chrome.GPUCanvasContext.prototype.getCurrentTexture, getCurrentTexture);
    installUnwaitedPipelines(safari);
});

test("a frame waits for the pipelines of the one before", async () => {
    const device = new safari.GPUDevice();
    const drawn = [];
    const ask = () => safari.requestAnimationFrame(time => drawn.push(time));

    ask();
    safari.draw(1);
    assert.deepEqual(drawn, [1]);

    for (const create of ["createRenderPipeline", "createComputePipeline"]) {
        const descriptor = {};
        assert.equal(device[create](descriptor).descriptor, descriptor);
        drawn.length = 0;
        ask();
        safari.draw(2);
        safari.draw(3);
        assert.deepEqual(drawn, []);
        await safari.answer();
        safari.draw(4);
        assert.deepEqual(drawn, [4]);
    }

    // One that is called off meanwhile isn't drawn, by the number it was given.
    drawn.length = 0;
    device.createRenderPipeline({});
    const held = ask();
    safari.draw(5);
    safari.cancelAnimationFrame(held);
    await safari.answer();
    safari.draw(6);
    device.createRenderPipeline({});
    const moved = ask();
    safari.draw(7);
    await safari.answer();
    safari.cancelAnimationFrame(moved);
    safari.draw(8);
    assert.deepEqual(drawn, []);
});

test("behind the loading screen the game draws beside the canvas", () => {
    const device = new safari.GPUDevice();
    const context = new safari.GPUCanvasContext({ width: 8, height: 6 });
    safari.timeFlyStartup = {};
    assert.equal(context.getCurrentTexture(), "the canvas");
    const configuration = { device, format: "bgra8unorm", viewFormats: ["bgra8unorm-srgb"], usage: 0x11 };
    context.configure(configuration);
    assert.equal(context.configuration, configuration);

    const beside = context.getCurrentTexture();
    const { device: _, ...look } = configuration;
    assert.deepEqual(beside.descriptor, { size: [8, 6], ...look });
    assert.equal(context.getCurrentTexture(), beside);
    context.canvas.width = 9;
    const wider = context.getCurrentTexture();
    assert.deepEqual([wider.width, beside.destroyed, wider.destroyed], [9, true, undefined]);

    delete safari.timeFlyStartup;
    assert.equal(context.getCurrentTexture(), "the canvas");
    assert.equal(wider.destroyed, true);
});
