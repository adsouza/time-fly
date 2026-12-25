// Prints the folder that a built site's game looks for its ready rivers in, as its own region worker
// names it (`rivers_folder` in crates/timefly_worker/src/web.rs):
//
//   node tools/dev/rivers-folder.mjs <site folder>
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const site = resolve(process.argv[2]);
const { initSync, rivers_folder } = await import(pathToFileURL(`${site}/timefly_worker.js`));
initSync({ module: await readFile(`${site}/timefly_worker_bg.wasm`) });
const folder = rivers_folder();
if (!/^data\/rivers\/[0-9a-f]{16}$/.test(folder)) throw new Error(`an unexpected folder: ${folder}`);
console.log(folder);
