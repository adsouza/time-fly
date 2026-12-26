import assert from "node:assert/strict";
import { test } from "node:test";
import { installAudioQueue } from "../../crates/timefly_shell/src/web_startup.js";

const RATE = 48_000;
const BLOCK = 2048;
const BLOCK_S = BLOCK / RATE;

class FakeBuffer {
    constructor(channels, length, sampleRate) {
        this.numberOfChannels = channels;
        this.length = length;
        this.sampleRate = sampleRate;
        this.duration = length / sampleRate;
        this.channels = Array.from({ length: channels }, () => new Float32Array(length));
    }
    getChannelData(channel) {
        return this.channels[channel];
    }
    copyToChannel(samples, channel) {
        this.channels[channel].set(samples);
    }
}

// A stand-in for the browser's Web Audio classes, whose clock the test moves. A source reads its
// buffer as it plays, as Chrome's do.
class FakeBase {
    constructor() {
        this.currentTime = 0;
        this.destination = {};
        this.started = [];
    }
    createBuffer(...args) {
        return new FakeBuffer(...args);
    }
    createBufferSource() {
        const context = this;
        return {
            connect() {},
            addEventListener() {},
            start(at) {
                context.started.push({ at, source: this, first: this.buffer.channels[0][BLOCK - 1] });
            },
        };
    }
    // The page is free at `time`: what has ended by then says so.
    async runTo(time) {
        this.currentTime = time;
        const ended = this.started.filter(s => !s.over && s.at + BLOCK_S <= time);
        for (const s of ended) {
            s.over = true;
            assert.equal(s.source.buffer.channels[0][BLOCK - 1], s.first, "overwritten before its end");
        }
        for (const s of ended) s.source.onended();
        await Promise.resolve();
    }
}
class FakeAudioContext extends FakeBase {}
installAudioQueue({ AudioContext: FakeAudioContext });

// What cpal does: two blocks, each filled again and started when its last playing has ended.
function playLikeCpal(context) {
    let made = 0;
    let busy = false;
    for (let i = 0; i < 2; i += 1) {
        const buffer = context.createBuffer(2, BLOCK, RATE);
        const again = () => {
            assert.ok(!busy, "asked for a block while making one");
            busy = true;
            made += 1;
            for (const channel of [0, 1]) buffer.getChannelData(channel).fill(made);
            const source = context.createBufferSource();
            source.buffer = buffer;
            source.connect(context.destination);
            source.addEventListener("ended", again);
            source.start(0);
            busy = false;
        };
        again();
    }
}

// The silences between the blocks that `context` played.
function gaps(context) {
    const { started } = context;
    return started.slice(1).map((s, i) => s.at - (started[i].at + BLOCK_S)).filter(gap => {
        assert.ok(gap > -1e-9, "two blocks at once");
        return gap > 1e-9;
    });
}

async function run(context, seconds, step) {
    const end = context.currentTime + seconds;
    while (context.currentTime < end) await context.runTo(context.currentTime + step());
}

test("plays every block in order, with nothing between, on a free page", async () => {
    const context = new FakeAudioContext();
    playLikeCpal(context);
    await run(context, 2, () => 0.016);
    assert.deepEqual(gaps(context), []);
    context.started.forEach((s, i) => assert.equal(s.first, i + 1));
    const ahead = context.started.at(-1).at + BLOCK_S - context.currentTime;
    assert.ok(ahead > 0.08 && ahead < 0.16, `${ahead} s ahead`);
});

test("a queue as long as the page's hold-ups outlasts them", async () => {
    const context = new FakeAudioContext();
    playLikeCpal(context);
    let n = 0;
    // Every tenth frame holds the page for 0.2 s.
    await run(context, 10, () => ((n += 1) % 10 === 0 ? 0.2 : 0.016));
    assert.equal(gaps(context).length, 1, "the first hold-up alone is heard");
});

test("a long stall leaves one gap, and the sound swells after it", async () => {
    const context = new FakeAudioContext();
    playLikeCpal(context);
    await run(context, 1, () => 0.016);
    const before = context.started.length;
    await context.runTo(context.currentTime + 3);
    await run(context, 1, () => 0.016);
    assert.equal(gaps(context).length, 1);
    const [first, second] = context.started.slice(before);
    assert.equal(first.source.buffer.channels.length, second.source.buffer.channels.length);
    // It shortens again.
    await run(context, 60, () => 0.016);
    const ahead = context.started.at(-1).at + BLOCK_S - context.currentTime;
    assert.ok(ahead < 0.16, `${ahead} s ahead`);
});

test("other sources are left alone", () => {
    const context = new FakeAudioContext();
    const source = context.createBufferSource();
    source.buffer = context.createBuffer(1, BLOCK, RATE);
    source.start(5);
    assert.deepEqual(context.started.map(s => s.at), [5]);
});
