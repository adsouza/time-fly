import assert from "node:assert/strict";
import { test } from "node:test";
import { GOES_ROUND_S, musicLevel, offerMusic } from "../../packaging/web/loading-music.js";

test("follows the game's own sound settings", () => {
    const at = (sound, query = "") => musicLevel(JSON.stringify({ sound }), query);
    const usual = 0.7 ** 2;
    assert.equal(musicLevel(null, ""), usual);
    assert.equal(musicLevel("not json", ""), usual);
    assert.equal(musicLevel("null", ""), usual);
    assert.equal(at({ volume: 10 }), 1);
    assert.equal(at({ volume: 0 }), 0);
    assert.equal(at({ volume: 3, ambient_volume: 10 }), 1);
    assert.equal(at({ muted: true }, "?ambient=on"), 0);
    assert.equal(at({ ambient: false }), 0);
    assert.equal(at({ ambient: false }, "?ambient=on"), usual);
    assert.equal(at({}, "?night&ambient=off"), 0);
});

// A page whose audio waits for a gesture, or not if `allowed`.
function fakePage({ allowed = false, status = 200, settings = null } = {}) {
    const listeners = new Set();
    const page = {
        contexts: [],
        fetched: [],
        timers: [],
        location: { search: "" },
        localStorage: { getItem: () => settings },
        addEventListener: (type, listener) => listeners.add([type, listener]),
        removeEventListener(type, listener) {
            for (const entry of listeners) {
                if (entry[0] === type && entry[1] === listener) listeners.delete(entry);
            }
        },
        setTimeout: (run, ms) => page.timers.push({ run, ms }),
        async fetch(url) {
            page.fetched.push(url);
            return { ok: status === 200, status, arrayBuffer: async () => new ArrayBuffer(8) };
        },
        async gesture(type, key) {
            for (const [on, listener] of [...listeners]) if (on === type) listener({ type, key });
            await settled();
        },
        listeners,
    };
    page.AudioContext = class {
        constructor() {
            this.state = allowed ? "running" : "suspended";
            this.currentTime = 5;
            this.sources = [];
            page.contexts.push(this);
        }
        addEventListener(_, listener) {
            this.changed = listener;
        }
        removeEventListener(_, listener) {
            if (this.changed === listener) this.changed = undefined;
        }
        async resume() {
            this.state = "running";
            this.changed?.();
        }
        async close() {
            this.state = "closed";
        }
        async decodeAudioData() {
            return { duration: 68 };
        }
        createBufferSource() {
            const source = { connect: to => to, start() { this.started = true; }, stop(at) { this.stopsAt = at; } };
            this.sources.push(source);
            return source;
        }
        createGain() {
            const gain = { value: 0.3, ramps: [], setValueAtTime() {}, cancelScheduledValues() {} };
            gain.linearRampToValueAtTime = (to, at) => gain.ramps.push([to, at]);
            this.gain = gain;
            return { gain, connect: to => to };
        }
    };
    return page;
}

const settled = () => new Promise(resolve => setImmediate(resolve));
const offer = page => {
    const hint = { style: {} };
    return { hint, music: offerMusic({ url: "music.mp3", hint, scope: page }) };
};

test("waits for a gesture, plays, and makes way for the game", async () => {
    const page = fakePage();
    const { hint, music } = offer(page);
    await settled();
    assert.equal(hint.style.visibility, "visible");
    assert.deepEqual(page.fetched, [], "nothing is fetched unasked");
    await page.gesture("pointerdown");
    await page.gesture("click");
    assert.deepEqual(page.fetched, ["music.mp3"]);
    assert.equal(hint.style.visibility, "hidden");
    const [context] = page.contexts;
    const [source] = context.sources;
    assert.ok(source.started && source.loop);
    assert.deepEqual([source.loopStart, source.loopEnd], GOES_ROUND_S);
    // The loading screen goes: the music plays on until the game ends it, or for a while.
    music.loaded();
    assert.equal(source.stopsAt, undefined);
    assert.equal(page.timers.length, 1);
    music.end();
    music.end();
    page.timers[0].run();
    assert.equal(source.stopsAt, 6.2);
    assert.deepEqual(context.gain.ramps.at(-1), [0, 6.2]);
    source.onended();
    assert.equal(context.state, "closed");
    assert.equal(context.changed, undefined);
    assert.equal(page.listeners.size, 0);
});

test("starts unasked where the browser lets it", async () => {
    const page = fakePage({ allowed: true });
    const { hint } = offer(page);
    await settled();
    assert.equal(page.contexts[0].sources.length, 1);
    assert.equal(hint.style.visibility, "hidden");
});

test("never starts once the game is up, or after N or M", async () => {
    const page = fakePage();
    offer(page).music.loaded();
    await page.gesture("click");
    const other = fakePage();
    offer(other);
    await other.gesture("keydown", "n");
    await other.gesture("click");
    for (const { fetched, contexts } of [page, other]) {
        assert.deepEqual(fetched, []);
        assert.equal(contexts[0].state, "closed");
        assert.equal(contexts[0].changed, undefined);
    }
});

test("loaded() during an in-flight fetch stops playback before start", async () => {
    const page = fakePage();
    let releaseFetch;
    page.fetch = url => {
        page.fetched.push(url);
        return new Promise(resolve => {
            releaseFetch = () => resolve({ ok: true, status: 200, arrayBuffer: async () => new ArrayBuffer(8) });
        });
    };
    const { music } = offer(page);
    await page.gesture("pointerdown");
    music.loaded();
    releaseFetch();
    await settled();
    assert.equal(page.contexts[0].sources.length, 0);
    assert.equal(page.contexts[0].state, "closed");
    assert.equal(page.contexts[0].changed, undefined);
});

test("N stops it while it plays", async () => {
    const page = fakePage();
    offer(page);
    await page.gesture("keydown", " ");
    const [source] = page.contexts[0].sources;
    await page.gesture("keydown", "N");
    assert.equal(source.stopsAt, 6.2);
});

test("does without a recording that won't come, and stays out of the way when unwanted", async () => {
    const page = fakePage({ status: 503 });
    offer(page);
    await page.gesture("click");
    assert.equal(page.contexts[0].state, "closed");
    const quiet = fakePage({ settings: '{"sound":{"ambient":false}}' });
    offer(quiet).music.end();
    assert.equal(quiet.contexts.length, 0);
});
