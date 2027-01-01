// The region worker: generates regions and eras' passes off the page's main thread
// (crates/timefly_worker). The game posts each message as one ArrayBuffer; replies go back the
// same way. Work runs in short slices with a turn of the event loop between them, so a cancel
// from the game is read while a region is in flight. The engine keeps regions in files that the
// script opens for it (`openShelf`). `{ loading }` gives the engine's size in
// bytes as its download starts, and `{ working }` comes about once a second while it is busy.
// Anything that goes wrong is posted as `{ error }`: the game then ends this worker, makes its
// regions itself and starts another worker after a while.

// The page starts this script with its build's tag (`?v=<commit>`, index.html); the engine's
// files are asked for with the same tag, so a cached file from another deploy is never mixed in.
const tag = new URL(self.location.href).search;

// Milliseconds of work between turns of the event loop.
const SLICE_MS = 30;

// The engine's download, whose size the game hears first: its time limit for the start follows it.
async function download() {
  const response = await fetch(new URL(`./timefly_worker_bg.wasm${tag}`, self.location.href));
  if (!response.ok) {
    throw new Error(`HTTP ${response.status} fetching timefly_worker_bg.wasm`);
  }
  postMessage({ loading: Number(response.headers.get("content-length")) || 0 });
  return response;
}

const ready = import(`./timefly_worker.js${tag}`).then(async (engine) => {
  await engine.default({ module_or_path: download() });
  return engine;
});

// How many regions the engine may keep on disk (`MADE_MOST` in timefly_core's flight/hop.rs), and
// the free allowance that takes: at 43 MB each, with room to spare for the game's other files.
const SHELF_SLOTS = 13;
const SHELF_NEEDS_BYTES = 1.5e9;

// Opens a file for each region the engine may keep: in a folder of this worker's own, since
// another tab may have the game open too. A lock held for the worker's life says that its folder
// is in use, and the folders that no lock holds, left by visits that are over, go now.
async function openShelf() {
  const { locks, storage } = navigator;
  const root = await storage.getDirectory();
  const shelves = await root.getDirectoryHandle("timefly-regions", { create: true });
  const lockOf = (folder) => `timefly-regions-${folder}`;
  // The folders before the locks: a worker takes its lock before it makes its folder, so one that
  // starts meanwhile is never taken for one that is gone.
  const folders = await Array.fromAsync(shelves.keys());
  const inUse = new Set((await locks.query()).held.map((lock) => lock.name));
  for (const folder of folders) {
    if (inUse.has(lockOf(folder))) continue;
    // One that won't go now goes on the next visit.
    await shelves.removeEntry(folder, { recursive: true }).catch(() => {});
  }
  const { quota = 0, usage = 0 } = await storage.estimate();
  if (quota - usage < SHELF_NEEDS_BYTES) return [];

  const name = crypto.randomUUID();
  let releaseLock;
  await new Promise((held, refused) => {
    const forLife = () => {
      held();
      return new Promise((release) => {
        releaseLock = release;
      });
    };
    locks.request(lockOf(name), forLife).catch(refused);
  });
  try {
    const shelf = await shelves.getDirectoryHandle(name, { create: true });
    const open = async (_, slot) => {
      const file = await shelf.getFileHandle(String(slot), { create: true });
      return file.createSyncAccessHandle();
    };
    const results = await Promise.allSettled(Array.from({ length: SHELF_SLOTS }, open));
    const failed = results.find((r) => r.status === "rejected");
    if (failed) {
      for (const r of results) {
        if (r.status === "fulfilled") {
          try {
            r.value.close();
          } catch {}
        }
      }
      throw failed.reason;
    }
    return results.map((r) => r.value);
  } catch (error) {
    releaseLock?.();
    throw error;
  }
}

// Says about once a second that the worker is still at it, so that the game tells slow work from
// a worker that hangs.
let said = performance.now();
function stillWorking() {
  if (performance.now() - said < 1000) return;
  said = performance.now();
  postMessage({ working: true });
}

const turn = new MessageChannel();
let resume = null;
turn.port1.onmessage = () => {
  const r = resume;
  resume = null;
  if (r) r();
};
// One turn of the event loop, without setTimeout's minimum delay.
const nextTurn = () =>
  new Promise((r) => {
    resume = r;
    turn.port2.postMessage(0);
  });

function send(replies) {
  for (const bytes of replies) postMessage(bytes.buffer, [bytes.buffer]);
}

function fail(error) {
  postMessage({ error: String((error && error.stack) || error) });
}

let pumping = false;
async function pump() {
  if (pumping) return;
  pumping = true;
  try {
    const engine = await ready;
    while (engine.busy()) {
      send(engine.run(SLICE_MS));
      stillWorking();
      await nextTurn();
    }
  } catch (error) {
    fail(error);
  } finally {
    pumping = false;
  }
}

self.onmessage = async (event) => {
  try {
    const engine = await ready;
    send(engine.receive(new Uint8Array(event.data)));
    stillWorking();
  } catch (error) {
    fail(error);
    return;
  }
  pump();
};

ready.catch(fail);

// A browser without such files, or with no room, makes every region when it is needed.
ready
  .then(async (engine) => {
    const files = await openShelf();
    if (files.length > 0) send(engine.open_shelf(files));
  })
  .catch((error) => console.warn(`regions are not kept on disk: ${error}`));
