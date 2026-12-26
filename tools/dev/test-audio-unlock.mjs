import assert from "node:assert/strict";
import { test } from "node:test";
import { installAudioUnlock } from "../../crates/timefly_shell/src/web_startup.js";

// A stand-in for the browser's Web Audio classes: `createBuffer` lives on BaseAudioContext.
class FakeBase {
    constructor() {
        this.state = "suspended";
        this.resumes = 0;
    }
    createBuffer() {
        return {};
    }
    createBufferSource() {
        return {};
    }
    resume() {
        this.resumes += 1;
        this.state = "running";
        return Promise.resolve();
    }
}
class FakeAudioContext extends FakeBase {}

function fakeWindow() {
    const listeners = new Map();
    return {
        AudioContext: FakeAudioContext,
        navigator: { userActivation: { hasBeenActive: false } },
        addEventListener(type, listener) {
            listeners.set(type, [...(listeners.get(type) ?? []), listener]);
        },
        fire(type) {
            for (const listener of listeners.get(type) ?? []) listener();
        },
    };
}

test("resumes a context made from a constructor captured before the unlock", () => {
    const win = fakeWindow();
    // The generated loader keeps the constructor before the game's startup patches anything.
    const Captured = win.AudioContext;
    installAudioUnlock(win);
    const context = new Captured();
    context.createBuffer(2, 128, 44100);
    assert.equal(context.state, "suspended", "nothing resumes before a gesture");
    win.fire("keydown");
    assert.equal(context.state, "running");
    assert.equal(context.resumes, 1);
    // A later suspension (Safari, after a call) is undone at the next gesture.
    context.state = "suspended";
    win.fire("pointerdown");
    assert.equal(context.resumes, 2);
    // Running contexts are left alone.
    win.fire("touchend");
    assert.equal(context.resumes, 2);
    // A context first used after the page's first gesture resumes at once.
    win.navigator.userActivation.hasBeenActive = true;
    const late = new Captured();
    late.createBufferSource();
    assert.equal(late.state, "running");
});
