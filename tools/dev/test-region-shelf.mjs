import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import vm from "node:vm";

const script = await readFile(new URL("../../packaging/web/region-worker.js", import.meta.url), "utf8");
// The part that opens the files, without the engine's start.
const start = script.indexOf("const SHELF_SLOTS");
const part = script.slice(start, script.indexOf("// Says about once a second"));
const openShelf = navigator => vm.runInNewContext(`${part}; openShelf()`, { navigator, crypto });

// The parts of the browser's own file system and of its locks that the script uses.
function folder(name = "") {
    const entries = new Map();
    const get = make => async key => {
        if (!entries.has(key)) entries.set(key, make(key));
        return entries.get(key);
    };
    return {
        name,
        entries,
        getDirectoryHandle: get(folder),
        getFileHandle: get(key => ({ createSyncAccessHandle: async () => `${name}/${key}` })),
        removeEntry: async key => {
            if (key === "stuck") throw new Error("a file is open");
            entries.delete(key);
        },
        async *keys() {
            yield* [...entries.keys()];
        },
    };
}

function browser({ quota = 10e9, usage = 0 } = {}) {
    const root = folder();
    const held = new Set();
    return {
        root,
        held,
        shelves: async () => [...(await root.getDirectoryHandle("timefly-regions")).entries.keys()],
        navigator: {
            storage: { getDirectory: async () => root, estimate: async () => ({ quota, usage }) },
            locks: {
                query: async () => ({ held: [...held].map(name => ({ name })) }),
                request: async (name, work) => {
                    held.add(name);
                    await work();
                    held.delete(name);
                },
            },
        },
    };
}

test("a worker opens thirteen files in a folder of its own", async () => {
    const { navigator, shelves, held } = browser();
    const files = await openShelf(navigator);
    const [mine] = await shelves();
    assert.deepEqual([...files], Array.from({ length: 13 }, (_, slot) => `${mine}/${slot}`));
    assert.deepEqual([...held], [`timefly-regions-${mine}`]);
});

test("the folders of visits that are over go, and another tab's stays", async () => {
    const { navigator, shelves, held, root } = browser();
    await openShelf(navigator);
    const [other] = await shelves();
    await (await root.getDirectoryHandle("timefly-regions")).getDirectoryHandle("stuck");
    await openShelf(navigator);
    assert.equal((await shelves()).length, 3);
    assert.ok((await shelves()).includes(other));
    // The first tab closes, and with it goes its lock.
    held.delete(`timefly-regions-${other}`);
    await openShelf(navigator);
    assert.ok(!(await shelves()).includes(other));
});

test("without room nothing is kept, and what was left goes all the same", async () => {
    const { navigator, shelves, root } = browser({ quota: 2e9, usage: 1e9 });
    await (await root.getDirectoryHandle("timefly-regions")).getDirectoryHandle("old");
    assert.equal((await openShelf(navigator)).length, 0);
    assert.deepEqual(await shelves(), []);
});
