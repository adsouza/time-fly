import assert from "node:assert/strict";
import { test } from "node:test";
import { countUsage } from "../../packaging/web/usage.js";

function fakePage({
    url = "https://tf.adsouza.net/",
    referrer = "",
    visibilityState = "visible",
    webdriver = false,
    storage = new Map(),
    files = [],
    marks = [],
} = {}) {
    const page = new EventTarget();
    const timers = [];
    let now = 0;
    const document = Object.assign(new EventTarget(), { referrer, visibilityState });
    return Object.assign(page, {
        sent: [],
        performance: {
            now: () => now,
            getEntriesByType: () => files,
            getEntriesByName: () => marks.map(startTime => ({ startTime })),
        },
        setTimeout: (run, ms) => timers.push({ run, at: now + ms }),
        setInterval: (run, every) => timers.push({ run, at: now + every, every }),
        // Lets `ms` pass, running what falls due in turn.
        pass(ms) {
            const until = now + ms;
            for (;;) {
                timers.sort((a, b) => a.at - b.at);
                if (!(timers[0]?.at <= until)) break;
                const timer = timers.shift();
                now = timer.at;
                if (timer.every) timers.push({ ...timer, at: now + timer.every });
                timer.run();
            }
            now = until;
        },
        document,
        location: new URL(url),
        screen: { width: 1280 },
        localStorage: {
            getItem: key => storage.get(key) ?? null,
            setItem: (key, value) => storage.set(key, value),
            removeItem: key => storage.delete(key),
        },
        navigator: {
            webdriver,
            sendBeacon(address) {
                page.sent.push(new URL(address));
                return true;
            },
        },
        // What has been counted, once all of it has had time to go out.
        names() {
            page.pass(5_000);
            return page.sent.map(({ searchParams }) => searchParams.get("p"));
        },
        press: (type, more) => page.dispatchEvent(Object.assign(new Event(type), more)),
    });
}

test("counts a visit and each step of the game once", () => {
    const page = fakePage();
    const count = countUsage(page);
    assert.deepEqual(page.names(), ["/"]);
    page.press("keydown", { key: "w" });
    assert.deepEqual(page.names(), ["/"], "nobody plays the loading screen");
    count("loaded");
    count("loaded");
    page.press("keydown", { key: "Meta" });
    assert.deepEqual(page.names(), ["/", "loaded"]);
    page.press("pointerdown");
    page.press("keydown", { key: "w" });
    count("dived");
    count("dived");
    assert.deepEqual(page.names(), ["/", "loaded", "playing", "dived"]);
    const [visit, ...events] = page.sent.map(({ searchParams }) => searchParams.get("e"));
    assert.equal(visit, null);
    assert.deepEqual(events, ["true", "true", "true"]);
    assert.ok(page.sent.every(({ origin, pathname }) =>
        origin + pathname === "https://okamuza.goatcounter.com/count"));
});

test("never sends where a shared view looks", () => {
    const page = fakePage({
        url: "https://tf.adsouza.net/?view=secret-place",
        referrer: "https://example.org/thread?id=secret-place",
    });
    countUsage(page)("loaded");
    assert.equal(page.names().length, 2);
    assert.ok(page.sent.every(({ href }) => !href.includes("secret")));
    assert.equal(page.sent[0].searchParams.get("r"), "https://example.org");
});

test("counts sightings by name, no faster than GoatCounter takes them", () => {
    const page = fakePage();
    const count = countUsage(page);
    for (let i = 0; i < 10; i += 1) count(`animal/${i}`, `Animal ${i}`);
    count("animal/3", "Animal 3");
    page.pass(1_000);
    assert.ok(page.sent.length <= 4, `${page.sent.length} in a second`);
    assert.equal(page.names().length, 11);
    const [, first] = page.sent.map(({ searchParams }) => searchParams);
    assert.equal(first.get("p"), "animal/0");
    assert.equal(first.get("t"), "Animal 0");
});

test("counts the minutes played, but not those away", () => {
    const page = fakePage();
    const MINUTE = 60_000;
    const minutes = () => page.names().filter(name => name.startsWith("played"));
    const play = n => {
        for (let i = 0; i < n; i += 1) {
            page.press("keydown", { key: "w" });
            page.pass(MINUTE);
        }
    };
    countUsage(page)("loaded");
    page.pass(10 * MINUTE);
    assert.deepEqual(minutes(), [], "nobody there yet");
    play(4);
    assert.deepEqual(minutes(), ["played-3-min"]);
    page.document.visibilityState = "hidden";
    play(30);
    assert.deepEqual(minutes(), ["played-3-min"], "in another tab");
    page.document.visibilityState = "visible";
    play(3);
    assert.deepEqual(minutes(), ["played-3-min", "played-5-min"]);
    // Five more minutes count before the player is taken to have left.
    page.pass(600 * MINUTE);
    assert.deepEqual(minutes().slice(2), ["played-10-min"], "left standing");
    play(60);
    assert.deepEqual(minutes().slice(3), [15, 20, 30, 45].map(n => `played-${n}-min`));
});

test("counts how long the globe took, by what the browser already had", () => {
    const file = (name, transferSize, responseEnd) =>
        ({ name: `https://tf.adsouza.net/${name}?v=1`, transferSize, responseEnd });
    const startup = (files, { seconds = 17, ...more } = {}) => {
        const page = fakePage({ files, ...more });
        const count = countUsage(page);
        page.pass(seconds * 1_000);
        count("loaded");
        return page.names().filter(name => name.startsWith("startup"));
    };
    const engine = file("timefly_bg.wasm", 31e6, 2_000);
    const table = file("assets/tables/a.bin.z", 21e6, 9_000);
    const kept = file("timefly_bg.wasm", 300, 500);
    const keptTable = file("assets/tables/a.bin.z", 300, 1_000);
    assert.deepEqual(startup([file("usage.js", 2_000, 100), engine, table]),
        ["startup/first-visit/15-20-s", "startup/first-visit/after-downloads/5-10-s"]);
    assert.deepEqual(startup([engine, keptTable], { seconds: 5 }),
        ["startup/new-version/5-10-s", "startup/new-version/after-downloads/2-5-s"]);
    assert.deepEqual(startup([kept, keptTable], { seconds: 1.5 }),
        ["startup/return-visit/under-2-s", "startup/return-visit/after-downloads/under-2-s"]);
    const late = file("assets/tables/b.bin.z", 20e6, 16_000);
    assert.deepEqual(startup([engine, table, late], { marks: [12_000] }),
        ["startup/first-visit/15-20-s", "startup/first-visit/after-downloads/5-10-s"]);
    assert.equal(startup([engine, table], { seconds: 4_000 })[0], "startup/first-visit/over-300-s");
    assert.deepEqual(startup([file("timefly_bg.wasm", undefined, 500)]), [], "an older browser");
    assert.deepEqual(startup([]), []);

    const page = fakePage({ files: [engine, table] });
    const count = countUsage(page);
    for (const state of ["hidden", "visible"]) {
        page.document.visibilityState = state;
        page.document.dispatchEvent(new Event("visibilitychange"));
    }
    count("loaded");
    assert.deepEqual(page.names(), ["/", "loaded"], "not always in view");
});

test("waits until a page opened in the background is looked at", () => {
    const page = fakePage({ visibilityState: "hidden" });
    countUsage(page);
    assert.deepEqual(page.names(), []);
    page.document.visibilityState = "visible";
    page.document.dispatchEvent(new Event("visibilitychange"));
    page.document.dispatchEvent(new Event("visibilitychange"));
    assert.deepEqual(page.names(), ["/"]);
});

test("counts only the published game", () => {
    for (const url of ["http://127.0.0.1:8000/", "http://localhost/", "https://someone.github.io/time-fly/"]) {
        const page = fakePage({ url });
        countUsage(page)("loaded");
        assert.deepEqual(page.names(), [], url);
    }
});

test("remembers that this browser is not to be counted", () => {
    const storage = new Map();
    const names = url => {
        const page = fakePage({ url, storage });
        countUsage(page)("loaded");
        return page.names();
    };
    assert.deepEqual(names("https://tf.adsouza.net/?count=off"), []);
    assert.deepEqual(names("https://tf.adsouza.net/"), []);
    assert.deepEqual(names("https://tf.adsouza.net/?count=on"), ["/", "loaded"]);
    assert.deepEqual(names("https://tf.adsouza.net/"), ["/", "loaded"]);
});

test("does without storage and without beacons", () => {
    const page = fakePage({ url: "https://tf.adsouza.net/?count=off" });
    Object.defineProperty(page, "localStorage", { get() { throw new Error("denied"); } });
    countUsage(page)("loaded");
    assert.deepEqual(page.names(), []);
    const old = fakePage();
    delete old.navigator.sendBeacon;
    countUsage(old)("loaded");
});

test("tells GoatCounter when a program drives the browser", () => {
    const bot = fakePage({ webdriver: true });
    countUsage(bot);
    assert.equal(bot.sent[0].searchParams.get("b"), "153");
});
