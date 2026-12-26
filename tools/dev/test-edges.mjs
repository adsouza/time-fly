import assert from "node:assert/strict";
import { test } from "node:test";
import { smoothsEdgesAfter } from "../../crates/timefly_shell/src/web_startup.js";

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

test("WebGL draws one sample a pixel", () => {
    const scope = browser(chrome);
    assert.equal(smoothsEdgesAfter(true, scope), true);
    // Asked again for the next camera: replaced once.
    assert.equal(smoothsEdgesAfter(true, scope), true);
    const context = new scope.WebGL2RenderingContext();
    context.renderbufferStorageMultisample(1, 4, 2, 640, 480);
    assert.deepEqual(context.stored, [[1, 0, 2, 640, 480]]);
});
