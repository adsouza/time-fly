import assert from "node:assert/strict";
import { test } from "node:test";
import { setTimeout as wait } from "node:timers/promises";
import { deflateSync } from "node:zlib";
import { fetchTable } from "../../crates/timefly_shell/src/web_startup.js";

const text = ({ bytes }) => new TextDecoder().decode(bytes);
const quietly = () => {};

// `pieces` as the parts of one zlib stream that each unpack by themselves, and the stream's end.
function packed(pieces) {
    const parts = pieces.map((piece, i) => {
        const text = Buffer.from(piece);
        const head = Buffer.from([0x78, 0x01, 0, 0, 0, 0, 0]);
        head.writeUInt16LE(text.length, 3);
        head.writeUInt16LE(text.length ^ 0xffff, 5);
        return Buffer.concat([i === 0 ? head : head.subarray(2), text]);
    });
    const checksum = deflateSync(pieces.join("")).subarray(-4);
    return [...parts, Buffer.concat([Buffer.from([1, 0, 0, 0xff, 0xff]), checksum])];
}

// A response whose body gives `pieces`, each after `everyMs`, and then ends, stalls or breaks off.
function slowly(pieces, everyMs, { signal, stalls = false, breaks = false }) {
    return new Response(new ReadableStream({
        async start(body) {
            signal.addEventListener("abort", () => body.error(signal.reason));
            const parts = packed(pieces);
            const end = parts.pop();
            for (const part of parts) {
                await wait(everyMs);
                if (signal.aborted) return;
                body.enqueue(part);
            }
            // Till what came is unpacked.
            if (breaks) await wait(20);
            if (!stalls && !breaks) body.enqueue(end);
            if (breaks) body.error(new TypeError("network error"));
            else if (!stalls) body.close();
        },
    }));
}

const once = { quietMs: 20, waitsMs: [] };

for (const phase of ["headers", "body"]) {
    test(`gives up a table whose ${phase} stall, and gets it at the next try`, async t => {
        t.mock.method(console, "warn", () => {});
        t.mock.method(globalThis, "fetch", async (_, { signal, cache }) => {
            if (cache === "reload") {
                assert.equal(signal.aborted, false);
                return new Response(deflateSync("ok"));
            }
            if (phase === "body") return slowly(["o"], 0, { signal, stalls: true });
            return new Promise((_, reject) =>
                signal.addEventListener("abort", () => reject(signal.reason)));
        });
        await assert.rejects(fetchTable("/table", false, "auto", quietly, once), {
            message: "nothing came for 0.02 s, 1 tries in 0 s",
        });
        const again = { ...once, waitsMs: [1] };
        assert.equal(text(await fetchTable("/table", false, "auto", quietly, again)), "ok");
    });
}

test("tells how much of a table has come, from nothing at each try", async t => {
    t.mock.method(console, "warn", () => {});
    t.mock.method(globalThis, "fetch", async (_, { signal, cache }) =>
        slowly(["riv", "ers"], 0, { signal, breaks: cache !== "reload" }));
    const told = [];
    const table = await fetchTable("/table", false, "low", bytes => told.push(bytes), { waitsMs: [1] });
    assert.equal(text(table), "rivers");
    assert.deepEqual(told, [0, 3, 6, 0, 3, 6]);
});

test("a slow table isn't given up, nor one that waits behind it", async t => {
    t.mock.method(globalThis, "fetch", async (url, { signal }) =>
        url === "/slow"
            ? slowly([..."forests"], 50, { signal })
            : slowly(["roads"], 400, { signal }));
    const options = { quietMs: 200, waitsMs: [] };
    const both = ["/slow", "/behind"].map(url => fetchTable(url, false, "auto", quietly, options));
    assert.deepEqual((await Promise.all(both)).map(text), ["forests", "roads"]);
});

test("a table is tried again only once the page is seen", async t => {
    t.mock.method(console, "warn", () => {});
    globalThis.document = { hidden: true };
    t.after(() => delete globalThis.document);
    const fetched = t.mock.method(globalThis, "fetch", async (_, { cache }) => {
        if (cache === "reload") return new Response(deflateSync("ok"));
        throw new TypeError("Failed to fetch");
    });
    const table = fetchTable("/table", false, "auto", quietly, { waitsMs: [1] });
    await wait(50);
    assert.equal(fetched.mock.callCount(), 1);
    globalThis.document.hidden = false;
    assert.equal(text(await table), "ok");
});

test("a table comes with its hash, from the browser's cache if it is there", async t => {
    const fetched = t.mock.method(globalThis, "fetch", async () => new Response(deflateSync("abc")));
    const { sha256 } = await fetchTable("/table", false);
    assert.equal(sha256, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert.equal(fetched.mock.calls[0].arguments[1].cache, "force-cache");
    t.mock.getter(globalThis, "crypto", () => undefined);
    assert.equal((await fetchTable("/table", false)).sha256, undefined, "not a secure page");
});

test("a missing table is an error that says why", async t => {
    t.mock.method(console, "warn", () => {});
    t.mock.method(globalThis, "fetch", async () => new Response("", { status: 404 }));
    await assert.rejects(fetchTable("/table", false, "auto", quietly, { waitsMs: [1, 1] }), {
        message: "HTTP 404, 3 tries in 0 s",
    });
});

test("a table cut short is fetched again", async t => {
    t.mock.method(console, "warn", () => {});
    const whole = deflateSync("rivers and lakes");
    t.mock.method(globalThis, "fetch", async (_, { cache }) =>
        new Response(cache === "reload" ? whole : whole.subarray(0, -6)));
    const table = await fetchTable("/table", false, "auto", quietly, { waitsMs: [1] });
    assert.equal(text(table), "rivers and lakes");
});
