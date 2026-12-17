// bundle.mjs - the script-bundle entry that wraps app.mjs (adoption-followups
// B1). The kernel spawns this file as `<runner> bundle.mjs --fd=0`; the
// control socket IS fd 0 and stdout/stderr are nulled, so this file never
// prints. The wire work lives in the ONE runtime skin
// (bindings/js/bundle_runtime.mjs), located at run time - never copied here.
// The service bodies are the existing module's functions.
import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';
import { fileURLToPath, pathToFileURL } from 'node:url';

import { keyCount, normalize } from './app.mjs';

function findSkin() {
  const cands = [];
  const env = process.env.MODUKIT_JS_SKIN;
  if (env) {
    cands.push(env);
  }
  const here = path.dirname(fileURLToPath(import.meta.url));
  cands.push(path.normalize(path.join(here, '..', '..', 'bindings', 'js')));
  cands.push(path.normalize(path.join(here, '..', '..', '..', 'bindings', 'js')));
  for (const candidate of cands) {
    if (fs.existsSync(path.join(candidate, 'bundle_runtime.mjs'))) {
      return candidate;
    }
  }
  process.exit(5); // no console to complain to: the code IS the diagnosis
}

const skinPath = path.join(findSkin(), 'bundle_runtime.mjs');
const rt = await import(pathToFileURL(skinPath).href);

const ID = 'com.example.modukit.wrap-json-js';
const VERSION = '0.1.0';
const NAME = 'wrap-json-js';

function onCall(method, input) {
  const text = input.toString('utf-8');
  if (method === 'normalize') {
    return [0, Buffer.from(normalize(text), 'utf-8')];
  }
  if (method === 'key-count') {
    return [0, Buffer.from(keyCount(text), 'utf-8')];
  }
  return [-1, Buffer.alloc(0)]; // the child's own code is the unknown-method authority
}

await rt.serve({
  id: ID,
  version: VERSION,
  name: NAME,
  services: { [ID]: ['normalize', 'key-count'] },
  onCall,
});
