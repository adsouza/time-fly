// The region worker: generates regions and eras' passes off the page's main thread
// (crates/timefly_worker). The game posts each message as one ArrayBuffer; replies go back the
// same way. Work runs in short slices with a turn of the event loop between them, so a cancel
// from the game is read while a region is in flight. Anything that goes wrong is posted as
// `{ error }`, and the game then makes its regions itself.

// The page starts this script with its build's tag (`?v=<commit>`, index.html); the engine's
// files are asked for with the same tag, so a cached file from another deploy is never mixed in.
const tag = new URL(self.location.href).search;

// Milliseconds of work between turns of the event loop.
const SLICE_MS = 30;

const ready = import(`./timefly_worker.js${tag}`).then(async (engine) => {
  await engine.default({ module_or_path: new URL(`./timefly_worker_bg.wasm${tag}`, self.location.href) });
  return engine;
});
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
  } catch (error) {
    fail(error);
    return;
  }
  pump();
};

ready.catch(fail);
