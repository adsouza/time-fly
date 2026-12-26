import assert from "node:assert/strict";
import { test } from "node:test";
import { fetchTable } from "../../crates/timefly_shell/src/web_startup.js";

for (const phase of ["headers", "body"]) {
    test(`aborts stalled table ${phase} and permits a fresh retry`, async t => {
        t.mock.method(globalThis, "fetch", async (_, { signal, cache }) => {
            if (cache === "reload") {
                assert.equal(signal.aborted, false);
                return new Response("ok");
            }
            const stalled = () => new Promise((_, reject) =>
                signal.addEventListener("abort", () => reject(signal.reason)));
            return phase === "headers" ? stalled() : { ok: true, arrayBuffer: stalled };
        });
        await assert.rejects(fetchTable("/table", false, 10), { name: "AbortError" });
        assert.equal(new TextDecoder().decode(await fetchTable("/table", true)), "ok");
    });
}
