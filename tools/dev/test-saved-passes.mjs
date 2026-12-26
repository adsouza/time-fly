import assert from "node:assert/strict";
import { test } from "node:test";
import { savePass, savedPass } from "../../crates/timefly_shell/src/hydro/saved_passes.js";

// The parts of the browser's Cache Storage the module uses.
function storage() {
    const stores = new Map();
    const cache = store => ({
        put: async (url, response) => void store.set(url, response),
        delete: async url => store.delete(url),
        keys: async () => [...store.keys()],
    });
    return {
        keys: async () => [...stores.keys()],
        delete: async name => stores.delete(name),
        open: async name => {
            if (!stores.has(name)) stores.set(name, new Map());
            return cache(stores.get(name));
        },
        match: async (url, { cacheName }) => stores.get(cacheName)?.get(url)?.clone(),
    };
}

const bytes = value => new Uint8Array([value]);
const read = async (build, url) => {
    const found = await savedPass(build, url);
    return found && new Uint8Array(found)[0];
};

test("a saved pass comes back to its own build only", async () => {
    globalThis.caches = storage();
    assert.equal(await savedPass("a", "0"), null);
    await savePass("a", "0", bytes(1));
    assert.equal(await read("a", "0"), 1);
    assert.equal(await read("b", "0"), null);
    await savePass("b", "0", bytes(2));
    assert.deepEqual(await caches.keys(), ["timefly-rivers-b"]);
});

test("other sites' stores stay, and only the last dates are kept", async () => {
    globalThis.caches = storage();
    await caches.open("other");
    for (const age of [1, 2, 3, 4, 1, 5]) await savePass("a", `${age}`, bytes(age));
    const kept = await Promise.all([1, 2, 3, 4, 5].map(age => read("a", `${age}`)));
    assert.deepEqual(kept, [1, null, 3, 4, 5]);
    assert.deepEqual(await caches.keys(), ["other", "timefly-rivers-a"]);
});

test("a browser that keeps nothing is no trouble", async t => {
    t.mock.method(console, "info", () => {});
    globalThis.caches = undefined;
    await savePass("a", "0", bytes(1));
    assert.equal(await savedPass("a", "0"), null);
});
