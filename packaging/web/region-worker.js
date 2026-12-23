// The region worker: generates regions and eras' passes off the page's main thread
// (crates/timefly_worker). The game posts each message as one ArrayBuffer; replies go back the
// same way. Work runs in short slices with a turn of the event loop between them, so a cancel
// from the game is read while a region is in flight. `{ loading }` gives the engine's size in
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
  postMessage({ loading: Number(response.headers.get("content-length")) || 0 });
  return response;
}

const ready = import(`./timefly_worker.js${tag}`).then(async (engine) => {
  await engine.default({ module_or_path: download() });
  return engine;
});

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
