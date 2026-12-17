#!/usr/bin/env bash
# demo-wrap-js (adoption-followups B1): a small EXISTING pure-JS module
# (examples/wrap-js-app/app.mjs, built-in JSON normalization) wrapped as a
# script bundle, mirroring demo-wrap-py.
#
# Stages:
#   [0] regenerate the JS facade through the emission door (D63/D102), compare
#       it with the checked-in golden, build the napi bridge + core cdylib,
#       stage app.mjs + bundle.mjs with an ABSOLUTE interpreter path rendered
#       into the manifest (the runtime skin stays in bindings/js), then
#       [1] embed-sup driver: sup_install (install+resolve+start) -> ACTIVE ->
#           sup_service_call("normalize") must answer the module's real output
#           -> key-count -> sup_stop -> sup_uninstall.
#   [2] falsifiability: the ONE lever is the manifest runner - a non-existent
#       interpreter must be refused at the spawn door. Replayed inline every
#       run; DEMO_WRAP_JS_SABOTAGE=1 puts the bogus runner in the MAIN run so
#       the whole leg reddens.
#
# PASS token: `demo-wrap-js: PASS`. Auto-SKIP only when an instrument is
# absent (no node, no pixi/cargo); a present toolchain that fails is RED (C0).
set -uo pipefail
cd "$(dirname "$0")/.."

export PATH="$PWD/.pixi/envs/default/bin:$HOME/.pixi/bin:$PATH"

if [ -x ".pixi/envs/default/bin/node" ]; then
  NBIN=".pixi/envs/default/bin/node"
elif command -v node >/dev/null 2>&1; then
  NBIN="node"
else
  echo "demo-wrap-js: SKIP (no node: the script bundle has no interpreter)"
  exit 0
fi
if command -v pixi >/dev/null 2>&1; then
  CARGO=(pixi run cargo)
elif command -v cargo >/dev/null 2>&1; then
  CARGO=(cargo)
else
  echo "demo-wrap-js: SKIP (no pixi and no cargo: no build toolchain on this box)"
  exit 0
fi
for f in examples/wrap-js-app/app.mjs examples/wrap-js-app/bundle.mjs \
         bindings/js/bundle_runtime.mjs examples/wrap-js-app/modukit.toml.in; do
  [ -f "$f" ] || { echo "demo-wrap-js: RED (tracked content missing: $f)"; exit 1; }
done

root="$PWD/out/wrap-js-scratch"
rm -rf out/wrap-js-scratch
mkdir -p "$root/stage"
log="$root/log.txt"

red() {
  echo "demo-wrap-js: RED ($1)"
  [ -f "$log" ] && tail -15 "$log"
  exit 1
}

# Absolute interpreter (the manifest runner is a site fact under the current
# spawn door).
case "$NBIN" in
  /*) NABS="$NBIN" ;;
  */*) NABS="$PWD/$NBIN" ;;
  *) NABS=$(command -v "$NBIN") ;;
esac
[ -f "$NABS" ] || red "the interpreter path is not a file: $NABS"

# [0] core cdylib + generated facade + bridge + stage.
"${CARGO[@]}" build -p modukit-core >"$log" 2>&1 || red "modukit-core cdylib build"
"${CARGO[@]}" build -p modukit-js --offline >>"$log" 2>&1 || red "modukit-js bridge build"
core_so=""
for c in target/debug/libmodukit_core.so build/cargo-target/debug/libmodukit_core.so; do
  if [ -f "$c" ]; then core_so="$c"; break; fi
done
[ -n "$core_so" ] || red "no libmodukit_core.so after a green build"
core_abs="$(cd "$(dirname "$core_so")" && pwd)/$(basename "$core_so")"
bridge_so=""
for c in target/debug/libmodukit_js.so build/cargo-target/debug/libmodukit_js.so; do
  if [ -f "$c" ]; then bridge_so="$c"; break; fi
done
[ -n "$bridge_so" ] || red "no libmodukit_js.so after a green build"
cp "$bridge_so" "$root/modukit_js.node"
cmp -s crates/modukit-js/src/lib.rs crates/modukit-codegen/testdata/golden/modukit_embed_bridge.rs ||
  red "crates/modukit-js/src/lib.rs drifted from the generated bridge golden"

scratch="$root/codegen"
"${CARGO[@]}" run -q -p modukit-codegen --bin protoc-gen-modukit -- \
  "@contracts/org.modukit.runtime.proto.fdset" \
  "@contracts/com.modukit.demo.proto.fdset" \
  --embed_header contracts/modukit_embed.h \
  --js_out "$scratch" --output_dir "$scratch" >>"$log" 2>&1 ||
  red "JS facade regeneration"
[ -f "$scratch/modukit_embed.js" ] || red "scratch/modukit_embed.js not regenerated"
cmp -s "$scratch/modukit_embed.js" crates/modukit-codegen/testdata/golden/modukit_embed.js ||
  red "generated JS facade drifted from the checked-in golden"

# app.mjs and bundle.mjs are staged; the runtime skin is NOT copied -
# bundle.mjs locates bindings/js/bundle_runtime.mjs at run time (one source,
# no drift). The runner is rendered by node: a path may carry characters a
# sed delimiter would misread.
cp examples/wrap-js-app/app.mjs examples/wrap-js-app/bundle.mjs "$root/stage/"
node -e 'const fs=require("node:fs"); process.stdout.write(fs.readFileSync(process.argv[2],"utf8").replaceAll("@RUNNER@", process.argv[1]));' \
  "$NABS" examples/wrap-js-app/modukit.toml.in >"$root/stage/modukit.toml"
grep -q '^runner = "/' "$root/stage/modukit.toml" ||
  red "the staged manifest carries no absolute runner"
echo "[0] staged $(ls "$root/stage" | tr '\n' ' ')"

# The ONE sabotage point (named): the manifest runner.
RUNNER="$NABS"
if [ "${DEMO_WRAP_JS_SABOTAGE:-}" = "1" ]; then
  echo "[sabotage] DEMO_WRAP_JS_SABOTAGE=1 -> using a non-existent interpreter"
  RUNNER="/nonexistent/node-for-wrap-js"
fi

cat >"$root/driver.cjs" <<'JSEOF'
// Scratch embed-sup driver for scripts/demo-wrap-js.sh: drives the GENERATED
// JS facade over the exe rung. Args: <facade> <stage> <runner> <mode: ok|sabotage>.
'use strict';
const path = require('node:path');
const process = require('node:process');

const [facadePath, stage, runner, mode] = process.argv.slice(2);
const skin = require(path.resolve(facadePath));
const ID = 'com.example.modukit.wrap-json-js';
const VERSION = '0.1.0';
const ACTIVE = skin.BundleState.STATE_ACTIVE;

function manifest(artifact, run) {
  return (
    'id = "' + ID + '"\nversion = "' + VERSION + '"\n[entry]\nkind = "exe"\n' +
    'artifact = "' + artifact + '"\nrunner = "' + run + '"\n'
  );
}

function fail(msg) {
  process.stderr.write('WRAP-JS FAIL: ' + msg + '\n');
  process.exit(1);
}

if (skin.modukit_embed_abi_version() !== 1) {
  fail('embed ABI ' + skin.modukit_embed_abi_version() + ' != 1');
}

const artifact = path.join(stage, 'bundle.mjs');
const installed = skin.modukit_sup_install(manifest(artifact, runner));
if (mode === 'sabotage') {
  if (installed.raw === 0) {
    fail('a non-existent runner was accepted (the spawn door is not load-bearing)');
  }
  console.log('SABOTAGE PASS (bogus runner refused at the spawn door, raw=' + installed.raw + ')');
  process.exit(0);
}
if (installed.raw !== 0 || !installed.out_plugin_id) {
  fail('sup_install -> ' + installed.raw + ' (runner=' + runner + ')');
}
const pid = installed.out_plugin_id;

const state = skin.modukit_sup_state(pid);
if (state.raw !== 0 || state.out_state !== ACTIVE) {
  fail('state=' + state.out_state + ' (want ACTIVE)');
}

function call(method, data) {
  const buf = Buffer.from(data, 'utf-8');
  const res = skin.modukit_sup_service_call(ID, method, buf, buf.length + 4096);
  if (res.raw < 0) {
    fail(method + ' -> raw=' + res.raw);
  }
  return res.response.subarray(0, res.raw);
}

const expected = Buffer.from('{"a":1,"b":2}');
const normalized = call('normalize', '{"b":2,"a":1}');
if (!normalized.equals(expected)) {
  fail('normalize -> ' + normalized.toString());
}
console.log('FIDELITY PASS (built-in JSON normalize answered through the wire)');

const counted = call('key-count', '{"b":2,"a":1}');
if (!counted.equals(Buffer.from('2'))) {
  fail('key-count -> ' + counted.toString());
}

if (skin.modukit_sup_stop(pid) !== 0) fail('sup_stop');
if (skin.modukit_sup_uninstall(pid) !== 0) fail('sup_uninstall');
console.log('WRAP-JS PASS (the wrapped module answered both methods)');
JSEOF

# [1] the green run.
MODUKIT_JS_BRIDGE="$root/modukit_js.node" MODUKIT_CORE_SO="$core_abs" \
  node "$root/driver.cjs" "$scratch/modukit_embed.js" "$root/stage" "$RUNNER" ok \
  >"$root/driver.txt" 2>&1 ||
  { cat "$root/driver.txt"; red "the embed-sup driver failed"; }
grep -q "WRAP-JS PASS" "$root/driver.txt" ||
  { cat "$root/driver.txt"; red "the driver printed no WRAP-JS PASS"; }
echo "[1] wrap-js green (normalize + key-count through the wire)"

# [2] falsifiability, replayed inline every run: a bogus runner must be
# refused; the green refusal is the proof the spawn door checks is_file.
MODUKIT_JS_BRIDGE="$root/modukit_js.node" MODUKIT_CORE_SO="$core_abs" \
  node "$root/driver.cjs" "$scratch/modukit_embed.js" "$root/stage" \
  "/nonexistent/node-for-wrap-js" sabotage >"$root/sabotage.txt" 2>&1 ||
  { cat "$root/sabotage.txt"; red "the sabotage run did not print its PASS marker"; }
grep -q "SABOTAGE PASS (bogus runner refused" "$root/sabotage.txt" ||
  { cat "$root/sabotage.txt"; red "the sabotage run died at the wrong door"; }
echo "[2] $(grep 'SABOTAGE PASS' "$root/sabotage.txt")"

echo "demo-wrap-js: PASS"
