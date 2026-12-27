import assert from "node:assert/strict";
import { test } from "node:test";
import { installUnwaitedBuffers } from "../../crates/timefly_shell/src/web_startup.js";

// A browser whose buffers say what they were asked.
function browser(vendor) {
    class Buffer {
        constructor(descriptor) {
            this.descriptor = descriptor;
            this.calls = [];
        }
        getMappedRange(...range) {
            this.calls.push(["getMappedRange", ...range]);
        }
        unmap() {
            this.calls.push(["unmap"]);
        }
    }
    class GPUDevice {
        constructor() {
            const written = [];
            this.written = written;
            this.queue = {
                writeBuffer(buffer, offset, memory) {
                    written.push([buffer, offset, [...new Uint8Array(memory)]]);
                },
            };
        }
        createBuffer(descriptor) {
            return new Buffer(descriptor);
        }
    }
    return { GPUDevice, navigator: { vendor } };
}

const VERTEX = 0x20;
const COPY_DST = 0x8;
const MAP_WRITE = 0x2;

test("only Safari's buffers are filled without its graphics process", () => {
    const chrome = browser("Google Inc.");
    const { createBuffer } = chrome.GPUDevice.prototype;
    installUnwaitedBuffers(chrome);
    installUnwaitedBuffers({ navigator: { vendor: "Apple Computer, Inc." } });
    assert.equal(chrome.GPUDevice.prototype.createBuffer, createBuffer);

    const safari = browser("Apple Computer, Inc.");
    installUnwaitedBuffers(safari);
    const device = new safari.GPUDevice();
    const descriptor = Object.freeze({ label: "a mesh", size: 8, usage: VERTEX, mappedAtCreation: true });
    const buffer = device.createBuffer(descriptor);
    assert.deepEqual(buffer.descriptor, {
        ...descriptor,
        usage: VERTEX | COPY_DST,
        mappedAtCreation: false,
    });
    new Uint8Array(buffer.getMappedRange(0, 8)).set([1, 2, 3, 4], 2);
    assert.deepEqual(device.written, []);
    buffer.unmap();
    assert.deepEqual(device.written, [[buffer, 0, [0, 0, 1, 2, 3, 4, 0, 0]]]);
    assert.deepEqual(buffer.calls, []);

    // Mapped again later, it is the browser's own.
    buffer.getMappedRange(0, 4);
    buffer.unmap();
    assert.deepEqual(buffer.calls, [["getMappedRange", 0, 4], ["unmap"]]);
    assert.equal(device.written.length, 1);

    // Parts of it, and all of it without a word.
    const parts = device.createBuffer(descriptor);
    new Uint8Array(parts.getMappedRange(0, 4)).fill(5);
    new Uint8Array(parts.getMappedRange(4)).fill(6);
    parts.unmap();
    assert.deepEqual(device.written.slice(1), [
        [parts, 0, [5, 5, 5, 5]],
        [parts, 4, [6, 6, 6, 6]],
    ]);

    // One that starts empty, and one the page maps itself, are left alone.
    for (const other of [
        { size: 8, usage: VERTEX },
        { size: 8, usage: MAP_WRITE, mappedAtCreation: true },
    ]) {
        assert.equal(device.createBuffer(other).descriptor, other);
    }
});
