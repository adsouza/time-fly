import assert from "node:assert/strict";
import { test } from "node:test";
import {
    capMobileWebGlDpr,
    installOpaqueWebGlContext,
    smoothsEdgesAfter,
} from "../../crates/timefly_shell/src/web_startup.js";

function browser(vendor, search = "") {
    class WebGL2RenderingContext {
        stored = [];
        renderbufferStorageMultisample(...asked) {
            this.stored.push(asked);
        }
    }
    return { navigator: { vendor }, location: { search }, WebGL2RenderingContext };
}

const chrome = "Google Inc.";
const safari = "Apple Computer, Inc.";

test("only Chrome's WebGPU keeps multisampled edges", () => {
    assert.equal(smoothsEdgesAfter(false, browser(chrome)), false);
    assert.equal(smoothsEdgesAfter(false, browser(safari)), true);
});

test("the address keeps them anywhere", () => {
    const scope = browser(safari, "?graphics=webgl&edges=4x");
    assert.equal(smoothsEdgesAfter(false, scope), false);
    assert.equal(smoothsEdgesAfter(true, scope), false);
    const context = new scope.WebGL2RenderingContext();
    context.renderbufferStorageMultisample(1, 4, 2, 640, 480);
    assert.deepEqual(context.stored, [[1, 4, 2, 640, 480]]);
});

test("WebGL uses single-sample edges without overriding renderbufferStorageMultisample", () => {
    const scope = browser(chrome);
    assert.equal(smoothsEdgesAfter(true, scope), true);
    assert.equal(smoothsEdgesAfter(true, scope), true);
    const context = new scope.WebGL2RenderingContext();
    context.renderbufferStorageMultisample(1, 4, 2, 640, 480);
    assert.deepEqual(context.stored, [[1, 4, 2, 640, 480]]);
});

test("capMobileWebGlDpr caps mobile DPR above max and removes devicePixelContentBoxSize", () => {
    class ResizeObserverEntry {
        get devicePixelContentBoxSize() {
            return [{ inlineSize: 100, blockSize: 100 }];
        }
    }
    const scope = {
        devicePixelRatio: 3.0,
        location: { search: "" },
        ResizeObserverEntry,
    };
    assert.equal(capMobileWebGlDpr(2, scope), true);
    assert.equal(scope.devicePixelRatio, 2);
    assert.equal("devicePixelContentBoxSize" in ResizeObserverEntry.prototype, false);
    // Idempotent when called again.
    assert.equal(capMobileWebGlDpr(2, scope), false);
    assert.equal(scope.devicePixelRatio, 2);
});

test("capMobileWebGlDpr leaves DPR <= 2.0 and ?dpr=native unchanged", () => {
    class ResizeObserverEntry {
        get devicePixelContentBoxSize() {
            return [{ inlineSize: 100, blockSize: 100 }];
        }
    }
    const low = { devicePixelRatio: 2.0, location: { search: "" }, ResizeObserverEntry };
    assert.equal(capMobileWebGlDpr(2, low), false);
    assert.equal(low.devicePixelRatio, 2.0);
    assert.equal("devicePixelContentBoxSize" in ResizeObserverEntry.prototype, true);

    const native = {
        devicePixelRatio: 3.0,
        location: { search: "?dpr=native" },
        ResizeObserverEntry,
    };
    assert.equal(capMobileWebGlDpr(2, native), false);
    assert.equal(native.devicePixelRatio, 3.0);
    assert.equal("devicePixelContentBoxSize" in ResizeObserverEntry.prototype, true);
});

test("installOpaqueWebGlContext defaults WebGL2 options without overriding caller values", () => {
    const calls = [];
    class HTMLCanvasElement {
        getContext(type, options) {
            calls.push([type, options]);
            return { type, options };
        }
    }
    const scope = { HTMLCanvasElement };
    assert.equal(installOpaqueWebGlContext(scope), true);
    // Idempotent.
    assert.equal(installOpaqueWebGlContext(scope), false);

    const canvas = new HTMLCanvasElement();
    canvas.getContext("webgl2");
    canvas.getContext("webgl2", { alpha: true, preserveDrawingBuffer: true });
    canvas.getContext("2d", { alpha: true });
    canvas.getContext("webgpu", { alpha: true });
    assert.deepEqual(calls, [
        ["webgl2", { alpha: false, powerPreference: "high-performance" }],
        ["webgl2", { alpha: true, powerPreference: "high-performance", preserveDrawingBuffer: true }],
        ["2d", { alpha: true }],
        ["webgpu", { alpha: true }],
    ]);
});
