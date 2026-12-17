#!/usr/bin/env node
/* Out-of-tree Node host example (B6).
 *
 * Uses ONLY an installed ModuKit package prefix:
 *   <prefix>/bindings/js/modukit_embed.js   generated facade
 *   <prefix>/bindings/js/modukit_js.node    generated napi native bridge
 *   <prefix>/lib/libmodukit_core.so         kernel cdylib (platform name varies)
 *
 * Walks install -> resolve -> start -> state ACTIVE -> service_call -> stop ->
 * in-memory uninstall against a dl bundle manifest. The generated bridge is a
 * platform/Node-ABI-specific .node file (Linux/WSL validated in this round;
 * Windows/macOS unverified). Run from anywhere outside the repository:
 *
 *   node host.mjs --prefix <prefix> --manifest <bundle>/modukit.toml \
 *     --service com.example.demo [--method hello] [--payload hello]
 *
 * Prints `EXTERNAL-JS PASS` on success, exits non-zero otherwise.
 */
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';

function parseArgs(argv) {
  const out = { method: 'hello', payload: 'hello' };
  for (let i = 0; i < argv.length; i += 1) {
    const key = argv[i];
    if (!key.startsWith('--')) throw new Error(`unexpected argument: ${key}`);
    const value = argv[i + 1];
    if (value === undefined) throw new Error(`missing value for ${key}`);
    out[key.slice(2)] = value;
    i += 1;
  }
  return out;
}

const args = parseArgs(process.argv.slice(2));
for (const required of ['prefix', 'manifest', 'service']) {
  if (!args[required]) throw new Error(`missing --${required}`);
}

const prefix = path.resolve(args.prefix);
const bridge = path.join(prefix, 'bindings', 'js', 'modukit_js.node');
const facade = path.join(prefix, 'bindings', 'js', 'modukit_embed.js');
if (!fs.existsSync(bridge)) throw new Error(`missing JS native bridge at ${bridge}`);
if (!fs.existsSync(facade)) throw new Error(`missing generated JS facade at ${facade}`);
const coreCandidates = ['libmodukit_core.so', 'modukit_core.dll', 'libmodukit_core.dylib'];
const core = coreCandidates
  .map((name) => path.join(prefix, 'lib', name))
  .find((candidate) => fs.existsSync(candidate));
if (!core) throw new Error(`no kernel library under ${path.join(prefix, 'lib')}`);

process.env.MODUKIT_JS_BRIDGE = bridge;
process.env.MODUKIT_CORE_SO = core;
const require = createRequire(import.meta.url);
const skin = require(facade);

if (skin.modukit_embed_abi_version() !== 1) throw new Error('embed ABI handshake mismatch');

const manifestPath = path.resolve(args.manifest);
let toml = fs.readFileSync(manifestPath, 'utf8');
const base = path.dirname(manifestPath);
toml = toml
  .split('\n')
  .map((line) => {
    const match = line.match(/^(\s*artifact\s*=\s*")([^"]+)(".*)$/);
    if (match && !path.isAbsolute(match[2])) {
      return `${match[1]}${path.join(base, match[2])}${match[3]}`;
    }
    return line;
  })
  .join('\n');

const installed = skin.modukit_install(toml);
if (installed.raw !== 0 || !installed.out_plugin_id) throw new Error('install failed');
const pid = installed.out_plugin_id;
if (skin.modukit_resolve(pid) !== 0) throw new Error('resolve failed');
if (skin.modukit_start(pid) !== 0) throw new Error('start failed');
const state = skin.modukit_state(pid);
if (state.raw !== 0 || state.out_state !== skin.BundleState.STATE_ACTIVE) {
  throw new Error(`state is not ACTIVE: ${JSON.stringify(state)}`);
}
const payload = Buffer.from(args.payload, 'utf8');
const call = skin.modukit_service_call(args.service, args.method, payload, payload.length + 256);
if (call.raw < 0 || !call.response.subarray(0, call.raw).equals(payload)) {
  throw new Error(`service_call failed: ${JSON.stringify(call.raw)}`);
}
if (skin.modukit_stop(pid) !== 0) throw new Error('stop failed');
if (skin.modukit_uninstall(pid) !== 0) throw new Error('uninstall failed');
console.log('EXTERNAL-JS PASS');
