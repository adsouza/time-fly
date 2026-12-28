import assert from "node:assert/strict";
import { test } from "node:test";
import { installUnwaitedPipelines, showGlobe } from "../../crates/timefly_shell/src/web_startup.js";

const COPY_SRC = 0x1;
const COPY_DST = 0x2;
const RENDER_ATTACHMENT = 0x10;

// A browser whose frames and graphics queue go on when they are told to.
function browser(vendor) {
    const frames = new Map();
    let numbered = 0;
    const answers = [];
    const shown = [];
    const notices = new Set();
    class GPUDevice {
        constructor() {
            this.queue = {
                onSubmittedWorkDone: () => new Promise(resolve => answers.push(resolve)),
                submit: ([copy]) => shown.push(copy),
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
        createCommandEncoder() {
            let copy;
            return {
                copyTextureToTexture: (from, to, size) => { copy = [from.texture, to.texture, size]; },
                finish: () => copy,
            };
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
            return { canvas: this.canvas, width: this.canvas.width, height: this.canvas.height };
        }
    }
    return {
        GPUDevice,
        GPUCanvasContext,
        navigator: { vendor },
        document: {
            createElement: () => ({ style: {}, remove() { notices.delete(this); } }),
            body: { append: notice => notices.add(notice) },
        },
        shown,
        notices,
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
        // A frame between, for the canvas to go out.
        safari.draw(4);
        assert.deepEqual(drawn, []);
        safari.draw(5);
        assert.deepEqual(drawn, [5]);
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
    safari.draw(8);
    safari.cancelAnimationFrame(moved);
    safari.draw(9);
    assert.deepEqual(drawn, []);
});

test("the game draws beside the canvas, which shows finished frames only", async t => {
    const device = new safari.GPUDevice();
    const canvas = { width: 8, height: 6 };
    const context = new safari.GPUCanvasContext(canvas);
    context.configure({ device, format: "bgra8unorm", viewFormats: ["bgra8unorm-srgb"] });
    assert.deepEqual(context.configuration, {
        device,
        format: "bgra8unorm",
        viewFormats: ["bgra8unorm-srgb"],
        usage: RENDER_ATTACHMENT | COPY_DST,
    });
    let drawn;
    const draw = (then = () => {}) => {
        safari.requestAnimationFrame(() => {
            drawn = context.getCurrentTexture();
            then();
        });
        safari.draw(0);
    };
    const { shown, notices } = safari;
    const goOn = async () => {
        await safari.answer();
        safari.draw(0);
        safari.draw(0);
    };

    // Behind the loading screen nothing is shown.
    safari.timeFlyStartup = {};
    draw(() => device.createRenderPipeline({}));
    assert.deepEqual(drawn.descriptor, {
        size: [8, 6],
        format: "bgra8unorm",
        viewFormats: ["bgra8unorm-srgb"],
        usage: RENDER_ATTACHMENT | COPY_SRC,
    });
    draw();
    await goOn();
    assert.deepEqual(shown, []);

    // It stays until the first picture is out.
    let stopped = 0;
    const counted = [];
    safari.timeFlyCount = step => counted.push(step);
    safari.timeFlyStartup.stop = () => {
        stopped += 1;
        delete safari.timeFlyStartup;
    };
    draw(() => {
        showGlobe(safari);
        device.createRenderPipeline({});
    });
    draw();
    assert.equal(stopped, 0);
    assert.deepEqual(counted, []);
    await goOn();
    assert.equal(stopped, 1);
    assert.deepEqual(counted, ["loaded"]);
    shown.length = 0;

    draw();
    const beside = drawn;
    assert.equal(shown.length, 1);
    const [from, to, size] = shown.pop();
    assert.equal(from, beside);
    assert.equal(to.canvas, canvas);
    assert.deepEqual(size, [8, 6]);

    // A frame that asks for pipelines is shown when they are ready, and a long wait explained.
    t.mock.timers.enable({ apis: ["setTimeout"] });
    draw(() => device.createRenderPipeline({}));
    draw();
    assert.deepEqual(shown, []);
    t.mock.timers.tick(300);
    assert.equal(notices.size, 0);
    t.mock.timers.tick(200);
    assert.deepEqual([...notices].map(notice => notice.textContent), ["Preparing graphics…"]);
    await safari.answer();
    assert.equal(notices.size, 0);
    assert.equal(shown.length, 1);
    safari.draw(0);
    assert.equal(shown.length, 1);
    safari.draw(0);
    assert.equal(shown.length, 2);
    // A short one is not.
    draw(() => device.createRenderPipeline({}));
    draw();
    await safari.answer();
    t.mock.timers.tick(1000);
    assert.equal(notices.size, 0);
    safari.draw(0);
    safari.draw(0);

    // A frame for a canvas that has changed since isn't shown, and the next has its new size.
    shown.length = 0;
    draw(() => { canvas.width = 9; });
    assert.deepEqual(shown, []);
    draw();
    assert.equal(beside.destroyed, true);
    assert.deepEqual(shown.map(([, , wider]) => wider), [[9, 6]]);
});
